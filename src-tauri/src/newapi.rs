use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use reqwest::multipart::{Form, Part};
use reqwest::{Client, RequestBuilder, Response};
use serde_json::{json, Value};

use crate::image_ops::decode_base64_image;
use crate::models::TestResult;

pub const CANCELLED_MARKER: &str = "__COSRELIGHT_CANCELLED__";

pub fn build_client(timeout_secs: u64) -> Result<Client, String> {
    Client::builder()
        .connect_timeout(Duration::from_secs(20))
        .timeout(Duration::from_secs(timeout_secs.max(30)))
        .user_agent(format!("CosRelight/{}", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|e| format!("初始化网络客户端失败: {e}"))
}

/// A single interaction step emitted by the protocol layer. The command layer
/// turns these into persisted, broadcast log entries.
#[derive(Debug, Clone)]
pub struct TraceEvent {
    pub level: &'static str,
    pub stage: &'static str,
    pub message: String,
    pub detail: Option<String>,
}

impl TraceEvent {
    pub(crate) fn new(level: &'static str, stage: &'static str, message: impl Into<String>, detail: Option<String>) -> Self {
        Self {
            level,
            stage,
            message: message.into(),
            detail,
        }
    }
}

pub type TraceFn<'a> = &'a (dyn Fn(TraceEvent) + Send + Sync);

#[derive(Clone, Copy)]
pub struct CallContext<'a> {
    pub root: &'a str,
    pub api_key: &'a str,
    pub model: &'a str,
    pub protocol: &'a str,
    pub prompt: &'a str,
    pub size: &'a str,
    pub image_jpeg: &'a [u8],
    /// Optional style reference image (Image 2), already encoded as JPEG.
    pub reference_jpeg: Option<&'a [u8]>,
    pub cancel: &'a AtomicBool,
    pub trace: TraceFn<'a>,
}

fn trace(ctx: &CallContext<'_>, event: TraceEvent) {
    (ctx.trace)(event);
}

fn kb(bytes: usize) -> String {
    format!("{:.1} KB", bytes as f64 / 1024.0)
}

fn reference_bytes<'a>(ctx: &CallContext<'a>) -> Option<&'a [u8]> {
    ctx.reference_jpeg.filter(|bytes| !bytes.is_empty())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ImagesImageForm {
    /// Legacy single-image multipart (`image`), unchanged when no reference.
    Single,
    /// OpenAI multi-image multipart: both files sent as repeated `image[]`.
    ArrayPair,
    /// Compatibility retry for gateways that expect the source as `image` and
    /// the extra reference as `image[]`.
    Mixed,
}

#[derive(Debug, Clone)]
pub struct GeneratedImage {
    pub bytes: Vec<u8>,
    pub protocol: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ParsedImage {
    B64(String),
    Ref(String),
}

#[derive(Debug, Clone)]
struct ApiFailure {
    status: Option<u16>,
    message: String,
    fallback: bool,
}

impl ApiFailure {
    fn cancelled() -> Self {
        Self {
            status: None,
            message: CANCELLED_MARKER.to_string(),
            fallback: false,
        }
    }

    fn is_cancelled(&self) -> bool {
        self.message == CANCELLED_MARKER
    }

    fn transport(message: impl Into<String>) -> Self {
        Self {
            status: None,
            message: message.into(),
            fallback: false,
        }
    }

    fn response(status: Option<u16>, message: impl Into<String>, fallback: bool) -> Self {
        Self {
            status,
            message: message.into(),
            fallback,
        }
    }

    fn from_transport(message: String) -> Self {
        if message == CANCELLED_MARKER {
            Self::cancelled()
        } else {
            Self::transport(message)
        }
    }

    /// Human-friendly explanation that keeps the upstream error text for troubleshooting.
    fn describe(&self) -> String {
        let hint = match self.status {
            Some(401) => "API Key 无效或已过期",
            Some(403) => "当前令牌没有权限访问该模型或接口",
            Some(404) => "接口或模型不存在，请检查 Base URL 与模型名",
            Some(429) => "请求过于频繁或 New API 额度不足",
            Some(400) | Some(422) => "请求被拒绝，可能是模型不支持当前参数或协议",
            Some(code) if code >= 500 => "New API 上游服务暂时不可用",
            _ => "",
        };
        match (self.status, hint.is_empty()) {
            (Some(code), true) => format!("HTTP {code}: {}", self.message),
            (Some(code), false) => format!("{hint}（HTTP {code}）: {}", self.message),
            (None, _) => self.message.clone(),
        }
    }
}

fn check_cancel(cancel: &AtomicBool) -> Result<(), String> {
    if cancel.load(Ordering::Relaxed) {
        Err(CANCELLED_MARKER.to_string())
    } else {
        Ok(())
    }
}

fn map_reqwest_error(err: reqwest::Error) -> String {
    if err.is_timeout() {
        "请求超时：模型生成时间较长，可在设置中提高请求超时后重试。".to_string()
    } else if err.is_connect() {
        "无法连接 New API 服务器，请检查 Base URL、网络或代理设置。".to_string()
    } else if err.is_body() || err.is_decode() {
        // Do not interpolate the raw reqwest error: its Display includes the
        // request URL, which may reveal the user's private gateway address.
        "读取 New API 响应失败，请稍后重试或检查网关设置。".to_string()
    } else {
        "网络请求失败，请检查网络、代理与 New API 设置。".to_string()
    }
}

/// Send a request while polling for the batch-cancel flag. The in-flight HTTP
/// request is dropped immediately when the user stops a batch.
async fn send_cancellable(request: RequestBuilder, cancel: &AtomicBool) -> Result<Response, String> {
    let future = request.send();
    tokio::pin!(future);
    loop {
        tokio::select! {
            result = &mut future => return result.map_err(map_reqwest_error),
            _ = tokio::time::sleep(Duration::from_millis(120)) => {
                if cancel.load(Ordering::Relaxed) {
                    return Err(CANCELLED_MARKER.to_string());
                }
            }
        }
    }
}

fn truncate_chars(text: &str, max: usize) -> String {
    let trimmed = text.trim();
    if trimmed.chars().count() <= max {
        return trimmed.to_string();
    }
    let mut out: String = trimmed.chars().take(max).collect();
    out.push('…');
    out
}

fn strip_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut in_tag = false;
    for ch in input.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                out.push(' ');
            }
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out
}

fn collapse_ws(input: &str) -> String {
    input.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn value_to_message(value: &Value) -> Option<String> {
    match value {
        Value::String(s) if !s.trim().is_empty() => Some(s.trim().to_string()),
        Value::Object(map) => {
            for key in ["message", "msg", "detail", "error_msg", "error"] {
                if let Some(inner) = map.get(key) {
                    if let Some(found) = value_to_message(inner) {
                        return Some(found);
                    }
                }
            }
            None
        }
        _ => None,
    }
}

/// Detect OpenAI / New API style error objects, including errors returned with HTTP 200.
fn json_error_message(value: &Value) -> Option<String> {
    if let Some(error) = value.get("error") {
        if !error.is_null() {
            if let Some(message) = value_to_message(error) {
                return Some(message);
            }
        }
    }
    if value.get("success").and_then(Value::as_bool) == Some(false) {
        if let Some(message) = value.get("message").and_then(value_to_message) {
            return Some(message);
        }
    }
    if value.get("data").is_none() && value.get("choices").is_none() {
        if let Some(message) = value.get("message").and_then(value_to_message) {
            return Some(message);
        }
    }
    None
}

fn extract_error_message(body: &str) -> Option<String> {
    let trimmed = body.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Ok(value) = serde_json::from_str::<Value>(trimmed) {
        if let Some(message) = json_error_message(&value) {
            return Some(truncate_chars(&message, 500));
        }
    }
    let plain = collapse_ws(&strip_html(trimmed));
    if plain.is_empty() {
        None
    } else {
        Some(truncate_chars(&plain, 500))
    }
}

fn failure_from_text(status: u16, body: &str) -> ApiFailure {
    let message = extract_error_message(body).unwrap_or_else(|| format!("HTTP {status}"));
    let lower = message.to_lowercase();
    let fallback = matches!(status, 404 | 405 | 501)
        || ((status == 400 || status == 422)
            && [
                "not supported",
                "unsupported",
                "does not support",
                "only support",
                "not implemented",
                "no available channel",
                "无可用渠道",
                "不支持",
                "image_url",
                "modalities",
                "endpoint",
            ]
            .iter()
            .any(|needle| lower.contains(needle)));
    ApiFailure::response(Some(status), message, fallback)
}

fn image_ref_from_string(raw: &str) -> Option<ParsedImage> {
    let text = raw.trim();
    if text.is_empty() {
        return None;
    }
    if text.starts_with("data:") {
        if text.contains(";base64,") {
            return Some(ParsedImage::Ref(text.to_string()));
        }
        return None;
    }
    if text.starts_with("http://") || text.starts_with("https://") {
        return Some(ParsedImage::Ref(text.to_string()));
    }
    let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    if compact.len() >= 64
        && compact
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "+/=-_".contains(c))
    {
        return Some(ParsedImage::B64(compact));
    }
    None
}

fn image_ref_from_value(value: &Value) -> Option<ParsedImage> {
    match value {
        Value::String(s) => image_ref_from_string(s),
        Value::Array(items) => items.iter().find_map(image_ref_from_value),
        Value::Object(map) => {
            for key in ["b64_json", "base64", "b64"] {
                if let Some(s) = map.get(key).and_then(Value::as_str) {
                    if !s.trim().is_empty() {
                        return Some(ParsedImage::B64(s.to_string()));
                    }
                }
            }
            // Anthropic / Gemini style: {type:"base64", media_type:"image/png", data:"..."}
            if let Some(data) = map.get("data").and_then(Value::as_str) {
                let kind = map.get("type").and_then(Value::as_str);
                let typed = matches!(kind, Some("base64") | Some("image"))
                    || map.contains_key("media_type")
                    || map.contains_key("mime_type");
                if typed && !data.trim().is_empty() {
                    return Some(ParsedImage::B64(data.to_string()));
                }
            }
            if let Some(url) = map.get("url").and_then(Value::as_str) {
                if let Some(found) = image_ref_from_string(url) {
                    return Some(found);
                }
            }
            if let Some(image_url) = map.get("image_url") {
                if let Some(s) = image_url.as_str() {
                    if let Some(found) = image_ref_from_string(s) {
                        return Some(found);
                    }
                }
                if let Some(found) = image_ref_from_value(image_url) {
                    return Some(found);
                }
            }
            for key in ["image", "inline_data", "inlineData", "source", "output", "data"] {
                if let Some(inner) = map.get(key) {
                    if let Some(found) = image_ref_from_value(inner) {
                        return Some(found);
                    }
                }
            }
            None
        }
        _ => None,
    }
}

fn image_ref_from_text(text: &str) -> Option<ParsedImage> {
    // Markdown images: ![alt](https://...)
    if let Some(start) = text.find("](http") {
        let url_part = &text[start + 2..];
        let end = url_part.find(')').unwrap_or(url_part.len());
        let url = url_part[..end].trim();
        if url.starts_with("http") {
            return Some(ParsedImage::Ref(url.to_string()));
        }
    }
    // Inline data URLs: data:image/png;base64,....
    if let Some(start) = text.find("data:image/") {
        if let Some(rel) = text[start..].find(";base64,") {
            let b64_start = start + rel + ";base64,".len();
            let payload: String = text[b64_start..]
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || "+/=-_".contains(*c))
                .collect();
            if payload.len() >= 16 {
                return Some(ParsedImage::Ref(format!("data:image/png;base64,{payload}")));
            }
        }
    }
    // A bare URL in content.
    let trimmed = text.trim();
    if (trimmed.starts_with("http://") || trimmed.starts_with("https://")) && !trimmed.contains(char::is_whitespace) {
        return Some(ParsedImage::Ref(trimmed.to_string()));
    }
    None
}

fn image_ref_from_content(content: Option<&Value>) -> Option<ParsedImage> {
    let content = content?;
    match content {
        Value::String(s) => image_ref_from_text(s),
        Value::Array(items) => {
            for item in items {
                if let Some(found) = image_ref_from_value(item) {
                    return Some(found);
                }
                let kind = item.get("type").and_then(Value::as_str).unwrap_or_default();
                if kind == "text" || kind == "output_text" {
                    if let Some(text) = item.get("text").and_then(Value::as_str) {
                        if let Some(found) = image_ref_from_text(text) {
                            return Some(found);
                        }
                    }
                }
            }
            None
        }
        Value::Object(map) => {
            if let Some(found) = image_ref_from_value(content) {
                return Some(found);
            }
            map.get("text")
                .and_then(Value::as_str)
                .and_then(image_ref_from_text)
        }
        _ => None,
    }
}

/// Parse an OpenAI Images API response (`/images/edits`, `/images/generations`).
fn parse_images_payload(value: &Value) -> Result<ParsedImage, String> {
    if let Some(message) = json_error_message(value) {
        return Err(message);
    }
    let mut candidates: Vec<&Value> = Vec::new();
    if let Some(data) = value.get("data") {
        match data {
            Value::Array(items) => candidates.extend(items.iter()),
            Value::Object(_) => candidates.push(data),
            _ => {}
        }
    }
    for key in ["images", "output"] {
        if let Some(Value::Array(items)) = value.get(key) {
            candidates.extend(items.iter());
        }
    }
    if candidates.is_empty() {
        candidates.push(value);
    }
    for item in candidates {
        if let Some(found) = image_ref_from_value(item) {
            return Ok(found);
        }
    }
    Err("New API 响应中没有找到图片数据（data[0].b64_json 或 data[0].url）".to_string())
}

/// Parse a Chat Completions response carrying generated images. New API relays
/// Gemini / "nano banana" style models through several shapes; accept them all.
fn parse_chat_payload(value: &Value) -> Result<ParsedImage, String> {
    if let Some(message) = json_error_message(value) {
        return Err(message);
    }
    if let Some(choices) = value.get("choices").and_then(Value::as_array) {
        for choice in choices {
            let message = choice.get("message").unwrap_or(choice);
            if let Some(images) = message.get("images").and_then(Value::as_array) {
                for image in images {
                    if let Some(found) = image_ref_from_value(image) {
                        return Ok(found);
                    }
                }
            }
            if let Some(found) = image_ref_from_content(message.get("content")) {
                return Ok(found);
            }
            if let Some(images) = choice.get("images").and_then(Value::as_array) {
                for image in images {
                    if let Some(found) = image_ref_from_value(image) {
                        return Ok(found);
                    }
                }
            }
        }
    }
    // Defensive: some relays return an Images-style payload even on the chat route.
    if value.get("data").is_some() || value.get("images").is_some() {
        return parse_images_payload(value);
    }
    Err("Chat 响应中没有找到生成图片（支持 choices[].message.images 与 content 中的图片数据）".to_string())
}

async fn materialize_image(
    client: &Client,
    ctx: &CallContext<'_>,
    parsed: ParsedImage,
) -> Result<(Vec<u8>, &'static str), ApiFailure> {
    match parsed {
        ParsedImage::B64(data) => {
            let bytes = decode_base64_image(&data)
                .map_err(|e| ApiFailure::response(None, format!("模型返回的图片数据无法解码: {e}"), false))?;
            if bytes.is_empty() {
                return Err(ApiFailure::response(None, "模型返回了空的图片数据", false));
            }
            Ok((bytes, "base64 直出"))
        }
        ParsedImage::Ref(reference) => {
            if reference.starts_with("data:") {
                let bytes = decode_base64_image(&reference)
                    .map_err(|e| ApiFailure::response(None, format!("模型返回的图片数据无法解码: {e}"), false))?;
                return Ok((bytes, "data URL 解码"));
            }
            if reference.starts_with("http://") || reference.starts_with("https://") {
                check_cancel(ctx.cancel).map_err(|_| ApiFailure::cancelled())?;
                let request = client.get(&reference).bearer_auth(ctx.api_key);
                let response = send_cancellable(request, ctx.cancel)
                    .await
                    .map_err(ApiFailure::from_transport)?;
                let status = response.status();
                if !status.is_success() {
                    return Err(ApiFailure::response(
                        Some(status.as_u16()),
                        format!("下载模型生成的图片失败（HTTP {}）", status.as_u16()),
                        false,
                    ));
                }
                let bytes = response
                    .bytes()
                    .await
                    .map_err(|_| ApiFailure::transport("下载模型生成的图片失败，请稍后重试。"))?
                    .to_vec();
                if bytes.is_empty() {
                    return Err(ApiFailure::response(None, "模型返回的图片下载结果为空", false));
                }
                return Ok((bytes, "图片 URL 下载"));
            }
            Err(ApiFailure::response(None, "模型返回了无法识别的图片地址", false))
        }
    }
}

fn image_part(bytes: &[u8], file_name: &str) -> Result<Part, ApiFailure> {
    Part::bytes(bytes.to_vec())
        .file_name(file_name.to_string())
        .mime_str("image/jpeg")
        .map_err(|e| ApiFailure::transport(format!("构造图片上传数据失败: {e}")))
}

async fn images_post(
    client: &Client,
    ctx: &CallContext<'_>,
    include_size: bool,
    image_form: ImagesImageForm,
) -> Result<Value, ApiFailure> {
    check_cancel(ctx.cancel).map_err(|_| ApiFailure::cancelled())?;
    let mut form = Form::new()
        .text("model", ctx.model.to_string())
        .text("prompt", ctx.prompt.to_string())
        .text("n", "1");
    if include_size {
        form = form.text("size", ctx.size.to_string());
    }
    let reference = reference_bytes(ctx);
    match image_form {
        ImagesImageForm::Single => {
            form = form.part("image", image_part(ctx.image_jpeg, "cosplay.jpg")?);
        }
        ImagesImageForm::ArrayPair => {
            form = form.part("image[]", image_part(ctx.image_jpeg, "cosplay.jpg")?);
            if let Some(bytes) = reference {
                form = form.part("image[]", image_part(bytes, "reference.jpg")?);
            }
        }
        ImagesImageForm::Mixed => {
            form = form.part("image", image_part(ctx.image_jpeg, "cosplay.jpg")?);
            if let Some(bytes) = reference {
                form = form.part("image[]", image_part(bytes, "reference.jpg")?);
            }
        }
    }

    let image_summary = match reference {
        Some(bytes) => format!(
            "image=image/jpeg ×2（原片 {} + 参考图 {}）",
            kb(ctx.image_jpeg.len()),
            kb(bytes.len())
        ),
        None => format!("image=image/jpeg（{}）", kb(ctx.image_jpeg.len())),
    };
    let with_reference = reference.is_some();
    trace(
        ctx,
        TraceEvent::new(
            "info",
            "request",
            if !include_size {
                "Images 重试请求已发送：POST /v1/images/edits（不带 size）"
            } else if with_reference {
                "Images 请求已发送：POST /v1/images/edits（原片 + 参考图）"
            } else {
                "Images 请求已发送：POST /v1/images/edits"
            },
            Some(format!(
                "multipart/form-data · model={} · size={} · {} · form={} · prompt={} 字符 · 等待模型响应…",
                ctx.model,
                if include_size { ctx.size } else { "不发送" },
                image_summary,
                match image_form {
                    ImagesImageForm::Single => "image",
                    ImagesImageForm::ArrayPair => "image[]×2",
                    ImagesImageForm::Mixed => "image + image[]",
                },
                ctx.prompt.chars().count()
            )),
        ),
    );

    let request = client
        .post(format!("{}/images/edits", ctx.root))
        .bearer_auth(ctx.api_key)
        .header("Accept", "application/json")
        .multipart(form);
    let response = send_cancellable(request, ctx.cancel)
        .await
        .map_err(ApiFailure::from_transport)?;
    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|_| ApiFailure::transport("读取 New API 响应失败，请稍后重试。"))?;
    if !status.is_success() {
        return Err(failure_from_text(status.as_u16(), &body));
    }
    serde_json::from_str::<Value>(&body).map_err(|_| {
        ApiFailure::response(
            Some(status.as_u16()),
            format!(
                "New API 返回了非 JSON 内容: {}",
                truncate_chars(&collapse_ws(&strip_html(&body)), 300)
            ),
            true,
        )
    })
}

/// Retry an Images request once without `size` when the gateway rejects that
/// parameter. Other failures are returned unchanged.
async fn images_post_with_size_retry(
    client: &Client,
    ctx: &CallContext<'_>,
    image_form: ImagesImageForm,
) -> Result<Value, ApiFailure> {
    match images_post(client, ctx, true, image_form).await {
        Ok(value) => Ok(value),
        Err(failure) => {
            if failure.is_cancelled() {
                return Err(failure);
            }
            // Some OpenAI-compatible gateways reject the `size` parameter.
            // Retry once without it when the error clearly points at size.
            let lower = failure.message.to_lowercase();
            let size_problem = matches!(failure.status, Some(400) | Some(422))
                && ["size", "dimension", "resolution"]
                    .iter()
                    .any(|needle| lower.contains(needle));
            if size_problem {
                trace(
                    ctx,
                    TraceEvent::new(
                        "warn",
                        "retry",
                        "size 参数被网关拒绝，去掉 size 后重试一次",
                        Some(format!(
                            "HTTP {} · {}",
                            failure.status.unwrap_or(0),
                            failure.describe()
                        )),
                    ),
                );
                images_post(client, ctx, false, image_form).await
            } else {
                Err(failure)
            }
        }
    }
}

/// Make reference-image failures fall back to Chat in auto mode and explain how
/// to recover when the Images endpoint / chosen protocol cannot take two images.
fn with_reference_hint(mut failure: ApiFailure) -> ApiFailure {
    if failure.is_cancelled() {
        return failure;
    }
    if matches!(failure.status, Some(400) | Some(404) | Some(405) | Some(422) | Some(501)) {
        failure.fallback = true;
        let hint = "（参考图需要网关支持多图编辑；如当前 Images 接口不支持，请改用「自动推荐」或「Chat 兼容」协议，或移除参考图后重试）";
        if !failure.message.contains(hint) {
            failure.message.push_str(hint);
        }
    }
    failure
}

async fn call_images_api(
    client: &Client,
    ctx: &CallContext<'_>,
) -> Result<GeneratedImage, ApiFailure> {
    let started = Instant::now();
    let value = if reference_bytes(ctx).is_none() {
        images_post_with_size_retry(client, ctx, ImagesImageForm::Single).await?
    } else {
        match images_post_with_size_retry(client, ctx, ImagesImageForm::ArrayPair).await {
            Ok(value) => value,
            Err(first_failure) => {
                if first_failure.is_cancelled() {
                    return Err(first_failure);
                }
                if matches!(first_failure.status, Some(400) | Some(422)) {
                    trace(
                        ctx,
                        TraceEvent::new(
                            "warn",
                            "retry",
                            "Images 网关不接受 image[] 双图表单，改用 image + image[] 兼容格式重试一次",
                            Some(format!(
                                "HTTP {} · {}",
                                first_failure.status.unwrap_or(0),
                                first_failure.describe()
                            )),
                        ),
                    );
                    match images_post_with_size_retry(client, ctx, ImagesImageForm::Mixed).await {
                        Ok(value) => value,
                        Err(second_failure) => return Err(with_reference_hint(second_failure)),
                    }
                } else {
                    return Err(first_failure);
                }
            }
        }
    };

    if let Some(message) = json_error_message(&value) {
        return Err(ApiFailure::response(None, message, false));
    }

    let parsed = match parse_images_payload(&value) {
        Ok(parsed) => parsed,
        Err(message) => {
            let looks_like_chat = value.get("choices").is_some();
            return Err(ApiFailure::response(None, message, looks_like_chat));
        }
    };
    let (bytes, source) = materialize_image(client, ctx, parsed).await?;
    trace(
        ctx,
        TraceEvent::new(
            "success",
            "response",
            format!("Images 响应成功 · 已获取图片（{source}）"),
            Some(format!(
                "HTTP 200 · 图片 {} · 耗时 {} ms · protocol=images",
                kb(bytes.len()),
                started.elapsed().as_millis()
            )),
        ),
    );
    Ok(GeneratedImage {
        bytes,
        protocol: "images".to_string(),
    })
}

/// Build the Chat Completions body. Image 1 is the source photo; an optional
/// Image 2 is the style reference, appended as a second `image_url` part.
fn build_chat_payload(
    model: &str,
    prompt: &str,
    image_jpeg: &[u8],
    reference_jpeg: Option<&[u8]>,
    include_modalities: bool,
) -> Value {
    let data_uri = format!("data:image/jpeg;base64,{}", STANDARD.encode(image_jpeg));
    let mut content = vec![
        json!({"type": "text", "text": prompt}),
        json!({"type": "image_url", "image_url": {"url": data_uri}}),
    ];
    if let Some(reference) = reference_jpeg.filter(|bytes| !bytes.is_empty()) {
        let reference_uri = format!("data:image/jpeg;base64,{}", STANDARD.encode(reference));
        content.push(json!({"type": "image_url", "image_url": {"url": reference_uri}}));
    }
    let mut body = json!({
        "model": model,
        "stream": false,
        "messages": [{
            "role": "user",
            "content": content
        }]
    });
    if include_modalities {
        body["modalities"] = json!(["image", "text"]);
    }
    body
}

async fn chat_post(
    client: &Client,
    ctx: &CallContext<'_>,
    include_modalities: bool,
) -> Result<Value, ApiFailure> {
    check_cancel(ctx.cancel).map_err(|_| ApiFailure::cancelled())?;
    let reference = reference_bytes(ctx);
    let body = build_chat_payload(
        ctx.model,
        ctx.prompt,
        ctx.image_jpeg,
        reference,
        include_modalities,
    );
    let image_summary = match reference {
        Some(bytes) => format!(
            "image_url ×2（原片 data URL · {} + 参考图 data URL · {}）",
            kb(ctx.image_jpeg.len()),
            kb(bytes.len())
        ),
        None => format!("image_url(data URL · {})", kb(ctx.image_jpeg.len())),
    };
    trace(
        ctx,
        TraceEvent::new(
            "info",
            "request",
            if !include_modalities {
                "Chat 重试请求已发送：POST /v1/chat/completions（不带 modalities）"
            } else if reference.is_some() {
                "Chat 请求已发送：POST /v1/chat/completions（原片 + 参考图）"
            } else {
                "Chat 请求已发送：POST /v1/chat/completions"
            },
            Some(format!(
                "application/json · model={} · modalities={} · messages=[text + {}] · prompt={} 字符 · 等待模型响应…",
                ctx.model,
                if include_modalities { "[\"image\", \"text\"]" } else { "不发送" },
                image_summary,
                ctx.prompt.chars().count()
            )),
        ),
    );
    let request = client
        .post(format!("{}/chat/completions", ctx.root))
        .bearer_auth(ctx.api_key)
        .header("Accept", "application/json")
        .json(&body);
    let response = send_cancellable(request, ctx.cancel)
        .await
        .map_err(ApiFailure::from_transport)?;
    let status = response.status();
    let text = response
        .text()
        .await
        .map_err(|_| ApiFailure::transport("读取 New API 响应失败，请稍后重试。"))?;
    if !status.is_success() {
        return Err(failure_from_text(status.as_u16(), &text));
    }
    serde_json::from_str::<Value>(&text).map_err(|_| {
        ApiFailure::response(
            Some(status.as_u16()),
            format!(
                "New API 返回了非 JSON 内容: {}",
                truncate_chars(&collapse_ws(&strip_html(&text)), 300)
            ),
            true,
        )
    })
}

async fn call_chat_api(
    client: &Client,
    ctx: &CallContext<'_>,
) -> Result<GeneratedImage, ApiFailure> {
    let started = Instant::now();
    let value = match chat_post(client, ctx, true).await {
        Ok(value) => value,
        Err(failure) => {
            if failure.is_cancelled() {
                return Err(failure);
            }
            // Some relays reject the `modalities` field; retry once without it.
            if matches!(failure.status, Some(400) | Some(422)) {
                trace(
                    ctx,
                    TraceEvent::new(
                        "warn",
                        "retry",
                        "modalities 字段被网关拒绝，去掉后重试一次",
                        Some(format!(
                            "HTTP {} · {}",
                            failure.status.unwrap_or(0),
                            failure.describe()
                        )),
                    ),
                );
                match chat_post(client, ctx, false).await {
                    Ok(value) => value,
                    Err(retry_failure) => return Err(retry_failure),
                }
            } else {
                return Err(failure);
            }
        }
    };

    if let Some(message) = json_error_message(&value) {
        return Err(ApiFailure::response(None, message, false));
    }
    let parsed = match parse_chat_payload(&value) {
        Ok(parsed) => parsed,
        Err(message) => {
            // A gateway may route chat models that actually answer with an Images payload.
            let looks_like_images = value.get("data").is_some() || value.get("images").is_some();
            return Err(ApiFailure::response(None, message, looks_like_images));
        }
    };
    let (bytes, source) = materialize_image(client, ctx, parsed).await?;
    trace(
        ctx,
        TraceEvent::new(
            "success",
            "response",
            format!("Chat 响应成功 · 已获取图片（{source}）"),
            Some(format!(
                "HTTP 200 · 图片 {} · 耗时 {} ms · protocol=chat",
                kb(bytes.len()),
                started.elapsed().as_millis()
            )),
        ),
    );
    Ok(GeneratedImage {
        bytes,
        protocol: "chat".to_string(),
    })
}

fn protocol_label(protocol: &str) -> &'static str {
    match protocol {
        "chat" => "Chat 兼容",
        _ => "Images",
    }
}

/// Generate one retouched image through New API. In `auto` mode the app picks
/// the most likely protocol for the model and falls back to the other one on
/// endpoint/protocol errors. 401/403/429/5xx errors never trigger a duplicate
/// billable request.
pub async fn generate_retouch(client: &Client, ctx: CallContext<'_>) -> Result<GeneratedImage, String> {
    check_cancel(ctx.cancel)?;
    let model_lower = ctx.model.to_lowercase();
    let chat_first = model_lower.contains("gemini")
        || model_lower.contains("banana")
        || model_lower.contains("gpt-4o-image")
        || model_lower.contains("image-preview");

    let order: Vec<&str> = match ctx.protocol {
        "images" => vec!["images"],
        "chat" => vec!["chat"],
        _ => {
            if chat_first {
                vec!["chat", "images"]
            } else {
                vec!["images", "chat"]
            }
        }
    };

    let mut failures: Vec<String> = Vec::new();
    for (index, protocol) in order.iter().enumerate() {
        check_cancel(ctx.cancel)?;
        let result = if *protocol == "chat" {
            call_chat_api(client, &ctx).await
        } else {
            call_images_api(client, &ctx).await
        };
        match result {
            Ok(image) => return Ok(image),
            Err(failure) => {
                if failure.is_cancelled() {
                    return Err(CANCELLED_MARKER.to_string());
                }
                failures.push(format!("{} 协议 — {}", protocol_label(protocol), failure.describe()));
                let is_last = index + 1 == order.len();
                if is_last || !failure.fallback {
                    break;
                }
                let next_protocol = order[index + 1];
                trace(
                    &ctx,
                    TraceEvent::new(
                        "warn",
                        "fallback",
                        format!(
                            "{} 协议不可用，自动回退到 {} 协议",
                            protocol_label(protocol),
                            protocol_label(next_protocol)
                        ),
                        Some(format!("原因：{}", failure.describe())),
                    ),
                );
            }
        }
    }
    Err(format!("修图请求失败。{}", failures.join("；")))
}

/// Generate up to `count` candidate images through New API. Each candidate is a
/// separate request (n=1 in the model payload) so it works with every gateway,
/// Images or Chat protocol, and with models that only return one image.
///
/// Cancellation aborts the whole run. A failure on a later candidate keeps the
/// candidates that already succeeded (the first failure stops further requests);
/// if no candidate succeeds the regular error is returned.
pub async fn generate_retouch_candidates(
    client: &Client,
    ctx: CallContext<'_>,
    count: usize,
) -> Result<Vec<GeneratedImage>, String> {
    let count = count.clamp(1, 6);
    check_cancel(ctx.cancel)?;
    if count == 1 {
        return Ok(vec![generate_retouch(client, ctx).await?]);
    }
    let mut outputs: Vec<GeneratedImage> = Vec::new();
    let mut errors: Vec<String> = Vec::new();
    for index in 0..count {
        check_cancel(ctx.cancel)?;
        trace(
            &ctx,
            TraceEvent::new(
                "info",
                "candidate",
                format!("开始生成候选成片 {}/{}", index + 1, count),
                Some(format!("New API · Images / Chat 自动选择 · model={}", ctx.model)),
            ),
        );
        match generate_retouch(client, ctx).await {
            Ok(image) => outputs.push(image),
            Err(error) => {
                if error == CANCELLED_MARKER {
                    return Err(CANCELLED_MARKER.to_string());
                }
                errors.push(format!("候选 {}/{}：{}", index + 1, count, error));
                trace(
                    &ctx,
                    TraceEvent::new(
                        "warn",
                        "candidate",
                        format!("候选成片 {}/{} 生成失败，停止继续请求", index + 1, count),
                        Some(error),
                    ),
                );
                break;
            }
        }
    }
    if outputs.is_empty() {
        return Err(format!("修图请求失败。{}", errors.join("；")));
    }
    if !errors.is_empty() {
        trace(
            &ctx,
            TraceEvent::new(
                "warn",
                "candidate",
                format!("已保留 {} 张候选成片，其余候选未能生成", outputs.len()),
                Some(errors.join("；")),
            ),
        );
    }
    Ok(outputs)
}

fn models_from_payload(value: &Value) -> Vec<String> {
    let mut models = Vec::new();
    let array = value
        .get("data")
        .and_then(Value::as_array)
        .or_else(|| value.get("models").and_then(Value::as_array));
    if let Some(items) = array {
        for item in items {
            let id = item
                .get("id")
                .and_then(Value::as_str)
                .or_else(|| item.get("name").and_then(Value::as_str))
                .or_else(|| item.as_str());
            if let Some(id) = id {
                let id = id.trim();
                if !id.is_empty() {
                    models.push(id.to_string());
                }
            }
        }
    }
    models.sort();
    models.dedup();
    models
}

/// Fetch the model IDs enabled for this token on the New API gateway.
pub async fn list_models(client: &Client, root: &str, api_key: &str) -> Result<Vec<String>, String> {
    let response = client
        .get(format!("{root}/models"))
        .bearer_auth(api_key)
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(map_reqwest_error)?;
    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|_| "读取模型列表失败，请稍后重试。".to_string())?;
    if !status.is_success() {
        return Err(format!("拉取模型列表失败 — {}", failure_from_text(status.as_u16(), &body).describe()));
    }
    let value: Value = serde_json::from_str(&body).map_err(|_| {
        format!(
            "模型列表不是有效 JSON: {}",
            truncate_chars(&collapse_ws(&strip_html(&body)), 200)
        )
    })?;
    if let Some(message) = json_error_message(&value) {
        return Err(format!("New API 返回错误: {}", truncate_chars(&message, 300)));
    }
    Ok(models_from_payload(&value))
}

pub async fn test_connection(
    client: &Client,
    root: &str,
    api_key: &str,
    model: &str,
) -> Result<TestResult, String> {
    let started = Instant::now();
    let models = list_models(client, root, api_key).await?;
    let wanted = model.trim();
    let matched = !wanted.is_empty() && models.iter().any(|m| m == wanted);
    let message = if models.is_empty() {
        "连接成功，但当前令牌没有可用模型，请检查 New API 令牌的模型权限。".to_string()
    } else if matched {
        format!("连接成功，共 {} 个模型，当前模型可用。", models.len())
    } else {
        format!(
            "连接成功，共 {} 个模型；列表中没有「{}」，如为手工填写请确认模型名或令牌权限。",
            models.len(),
            wanted
        )
    };
    Ok(TestResult {
        ok: true,
        latency_ms: started.elapsed().as_millis() as u64,
        model_count: models.len(),
        matched_model: matched,
        message,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_images_b64_and_url_payloads() {
        let b64 = json!({"created": 1, "data": [{"b64_json": "aGVsbG8="}]});
        assert_eq!(parse_images_payload(&b64).unwrap(), ParsedImage::B64("aGVsbG8=".into()));

        let url = json!({"data": [{"url": "https://cdn.example.com/out.png", "revised_prompt": "x"}]});
        assert_eq!(
            parse_images_payload(&url).unwrap(),
            ParsedImage::Ref("https://cdn.example.com/out.png".into())
        );

        let data_object = json!({"data": {"b64_json": "aGVsbG8="}});
        assert_eq!(
            parse_images_payload(&data_object).unwrap(),
            ParsedImage::B64("aGVsbG8=".into())
        );
    }

    #[test]
    fn images_error_payload_is_rejected() {
        let value = json!({"error": {"message": "quota exceeded", "type": "insufficient_quota"}});
        let err = parse_images_payload(&value).unwrap_err();
        assert!(err.contains("quota exceeded"));
    }

    #[test]
    fn parses_chat_payload_shapes() {
        let with_images = json!({
            "choices": [{
                "message": {
                    "role": "assistant",
                    "content": "",
                    "images": [{"type": "image_url", "image_url": {"url": "data:image/png;base64,aGVsbG8="}}]
                }
            }]
        });
        assert_eq!(
            parse_chat_payload(&with_images).unwrap(),
            ParsedImage::Ref("data:image/png;base64,aGVsbG8=".into())
        );

        let content_array = json!({
            "choices": [{
                "message": {
                    "content": [
                        {"type": "text", "text": "done"},
                        {"type": "image_url", "image_url": {"url": "https://cdn.example.com/a.webp"}}
                    ]
                }
            }]
        });
        assert_eq!(
            parse_chat_payload(&content_array).unwrap(),
            ParsedImage::Ref("https://cdn.example.com/a.webp".into())
        );

        let markdown = json!({
            "choices": [{"message": {"content": "Here you go ![result](https://cdn.example.com/b.png)"}}]
        });
        assert_eq!(
            parse_chat_payload(&markdown).unwrap(),
            ParsedImage::Ref("https://cdn.example.com/b.png".into())
        );

        let data_uri = json!({
            "choices": [{"message": {"content": "![x](data:image/png;base64,aGVsbG8gd29ybGQhIQ==)"}}]
        });
        assert_eq!(
            parse_chat_payload(&data_uri).unwrap(),
            ParsedImage::Ref("data:image/png;base64,aGVsbG8gd29ybGQhIQ==".into())
        );

        let inline = json!({
            "choices": [{
                "message": {
                    "content": [{"type": "image", "source": {"type": "base64", "media_type": "image/png", "data": "aGVsbG8="}}]
                }
            }]
        });
        assert_eq!(parse_chat_payload(&inline).unwrap(), ParsedImage::B64("aGVsbG8=".into()));
    }

    #[test]
    fn chat_payload_falls_back_to_images_shape() {
        let value = json!({"data": [{"b64_json": "aGVsbG8="}]});
        assert_eq!(parse_chat_payload(&value).unwrap(), ParsedImage::B64("aGVsbG8=".into()));
    }

    #[test]
    fn error_message_extraction_handles_json_and_html() {
        assert_eq!(
            extract_error_message(r#"{"error":{"message":"invalid api key"}}"#).as_deref(),
            Some("invalid api key")
        );
        assert_eq!(
            extract_error_message(r#"{"message":"token expired"}"#).as_deref(),
            Some("token expired")
        );
        let html = extract_error_message("<html><body><h1>502 Bad Gateway</h1></body></html>").unwrap();
        assert!(html.contains("502 Bad Gateway"));
    }

    #[test]
    fn failure_descriptions_are_actionable() {
        let failure = failure_from_text(401, r#"{"error":{"message":"bad key"}}"#);
        let text = failure.describe();
        assert!(text.contains("API Key 无效"));
        assert!(text.contains("bad key"));
        assert!(!failure.fallback);

        let not_found = failure_from_text(404, r#"{"error":{"message":"not found"}}"#);
        assert!(not_found.fallback);

        let unsupported = failure_from_text(400, r#"{"error":{"message":"model does not support images edits endpoint"}}"#);
        assert!(unsupported.fallback);

        let rate_limited = failure_from_text(429, r#"{"error":{"message":"too many requests"}}"#);
        assert!(!rate_limited.fallback);
    }

    #[test]
    fn models_payload_supports_objects_and_strings() {
        let value = json!({"data": [{"id": "gpt-image-1"}, {"id": "gemini-2.5-flash-image"}, "gpt-image-1"]});
        let models = models_from_payload(&value);
        assert_eq!(models, vec!["gemini-2.5-flash-image", "gpt-image-1"]);
    }

    #[test]
    fn chat_payload_appends_style_reference_as_second_image() {
        let plain = build_chat_payload("gemini-2.5-flash-image", "修图", b"source", None, true);
        let content = plain["messages"][0]["content"].as_array().unwrap();
        assert_eq!(content.len(), 2);
        assert_eq!(content[0]["type"], "text");
        assert_eq!(content[1]["image_url"]["url"], "data:image/jpeg;base64,c291cmNl");
        assert_eq!(plain["modalities"], json!(["image", "text"]));

        let with_ref = build_chat_payload("gemini-2.5-flash-image", "修图", b"source", Some(b"ref"), false);
        let content = with_ref["messages"][0]["content"].as_array().unwrap();
        assert_eq!(content.len(), 3);
        assert_eq!(content[1]["image_url"]["url"], "data:image/jpeg;base64,c291cmNl");
        assert_eq!(content[2]["type"], "image_url");
        assert_eq!(content[2]["image_url"]["url"], "data:image/jpeg;base64,cmVm");
        assert!(with_ref.get("modalities").is_none());

        // An empty reference slice is treated as no reference.
        let empty_ref = build_chat_payload("m", "p", b"source", Some(b""), false);
        assert_eq!(empty_ref["messages"][0]["content"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn reference_images_failures_get_fallback_and_actionable_hint() {
        let failure = ApiFailure::response(Some(422), "only one image is supported", false);
        let hinted = with_reference_hint(failure);
        assert!(hinted.fallback);
        assert!(hinted.message.contains("参考图需要网关支持多图编辑"));
        assert!(hinted.describe().contains("Chat 兼容"));

        let auth = with_reference_hint(ApiFailure::response(Some(401), "bad key", false));
        assert!(!auth.fallback);
        assert!(!auth.message.contains("参考图需要网关支持多图编辑"));

        let cancelled = with_reference_hint(ApiFailure::cancelled());
        assert!(cancelled.is_cancelled());
    }
}
