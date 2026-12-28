//! Alibaba Cloud Bailian (Model Studio / DashScope) image-edit provider.
//!
//! Image editing uses the native synchronous multimodal-generation endpoint:
//! `POST {base}/api/v1/services/aigc/multimodal-generation/generation` with a
//! base64 image, a compact Chinese prompt and `parameters.n` (1-6 for the
//! qwen-image-2.0/2.1/3.0 families). The response only contains temporary image
//! URLs, which are downloaded immediately and saved locally.

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use reqwest::{Client, RequestBuilder, Response};
use serde_json::{json, Value};

use crate::config;
use crate::image_ops::decode_base64_image;
use crate::models::TestResult;
use crate::newapi::{GeneratedImage, TraceEvent, TraceFn, CANCELLED_MARKER};

/// Curated Bailian image generation/editing models (all support image-to-image
/// editing and up to 6 output images according to the Bailian model catalogue).
pub const CURATED_MODELS: &[&str] = &[
    "qwen-image-3.0-pro",
    "qwen-image-3.0",
    "qwen-image-2.1-pro",
    "qwen-image-2.1-turbo",
    "qwen-image-2.0-pro",
    "qwen-image-2.0",
];

pub const DEFAULT_MODEL: &str = "qwen-image-3.0-pro";

/// Bailian rejects input images larger than 10 MB; keep a safety margin.
pub const MAX_INPUT_BYTES: usize = 9_500_000;

const ENDPOINT_PATH: &str = "/api/v1/services/aigc/multimodal-generation/generation";

#[derive(Clone, Copy)]
pub struct BailianCallContext<'a> {
    /// Full multimodal-generation endpoint URL.
    pub endpoint: &'a str,
    pub api_key: &'a str,
    pub model: &'a str,
    pub prompt: &'a str,
    /// Size bucket such as `"1536x1024"` (converted to Bailian's `"1536*1024"`).
    pub size: &'a str,
    pub image_jpeg: &'a [u8],
    /// Optional style reference image (Image 2), already encoded as JPEG.
    pub reference_jpeg: Option<&'a [u8]>,
    pub cancel: &'a AtomicBool,
    pub trace: TraceFn<'a>,
}

fn trace(ctx: &BailianCallContext<'_>, event: TraceEvent) {
    (ctx.trace)(event);
}

fn kb(bytes: usize) -> String {
    format!("{:.1} KB", bytes as f64 / 1024.0)
}

fn truncate_chars(text: &str, max: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max {
        text.to_string()
    } else {
        let mut out: String = chars.into_iter().take(max).collect();
        out.push('…');
        out
    }
}

fn clean_text(text: &str) -> String {
    let collapsed: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    truncate_chars(&collapsed, 300)
}

/// Bailian expects `width*height` (asterisk); the app stores `1536x1024`.
pub fn bailian_size(size: &str) -> String {
    let normalized = size.trim().to_lowercase().replace('x', "*");
    if normalized.is_empty() {
        "1024*1024".to_string()
    } else {
        normalized
    }
}

#[derive(Debug, Clone)]
struct Failure {
    status: Option<u16>,
    message: String,
}

impl Failure {
    fn cancelled() -> Self {
        Self {
            status: None,
            message: CANCELLED_MARKER.to_string(),
        }
    }

    fn is_cancelled(&self) -> bool {
        self.message == CANCELLED_MARKER
    }

    fn transport(message: impl Into<String>) -> Self {
        Self {
            status: None,
            message: message.into(),
        }
    }

    fn from_transport(message: String) -> Self {
        if message == CANCELLED_MARKER {
            Self::cancelled()
        } else {
            Self::transport(message)
        }
    }

    fn response(status: Option<u16>, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
        }
    }

    fn describe(&self) -> String {
        let hint = match self.status {
            Some(401) => "百炼 API Key 无效或已过期",
            Some(403) => "当前 API Key 没有访问该模型或接口的权限",
            Some(404) => "接口或模型不存在，请检查百炼服务地址与模型名",
            Some(429) => "请求过于频繁或百炼额度不足",
            Some(400) | Some(422) => "请求被拒绝，可能是模型不支持当前参数",
            Some(code) if code >= 500 => "阿里云百炼服务暂时不可用",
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

fn map_transport_error(err: reqwest::Error) -> String {
    if err.is_timeout() {
        "请求超时：百炼生成时间较长，可在设置中提高请求超时后重试。".to_string()
    } else if err.is_connect() {
        "无法连接阿里云百炼服务，请检查服务地址、网络或代理设置。".to_string()
    } else if err.is_body() || err.is_decode() {
        // Never interpolate reqwest's Display here: it contains the request URL.
        "读取百炼响应失败，请稍后重试或检查服务地址。".to_string()
    } else {
        "网络请求失败，请检查网络、代理与百炼设置。".to_string()
    }
}

async fn send_cancellable(request: RequestBuilder, cancel: &AtomicBool) -> Result<Response, String> {
    let future = request.send();
    tokio::pin!(future);
    loop {
        tokio::select! {
            result = &mut future => return result.map_err(map_transport_error),
            _ = tokio::time::sleep(Duration::from_millis(120)) => {
                if cancel.load(Ordering::Relaxed) {
                    return Err(CANCELLED_MARKER.to_string());
                }
            }
        }
    }
}

fn error_from_value(value: &Value) -> Option<String> {
    let code = value
        .get("code")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let message = value
        .get("message")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| {
            value
                .get("error")
                .and_then(|err| err.get("message").and_then(Value::as_str).or_else(|| err.as_str()))
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
        });
    match (code, message) {
        (Some(code), Some(message)) => Some(format!("{code}: {message}")),
        (Some(code), None) => Some(code.to_string()),
        (None, Some(message)) => Some(message),
        (None, None) if value.get("error").is_some() => Some("百炼返回了未知错误".to_string()),
        (None, None) => None,
    }
}

fn error_message_from_body(body: &str) -> Option<String> {
    if let Ok(value) = serde_json::from_str::<Value>(body) {
        if let Some(message) = error_from_value(&value) {
            return Some(truncate_chars(&message, 300));
        }
    }
    let text = clean_text(body);
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

fn failure_from_response(status: u16, body: &str) -> Failure {
    let message = error_message_from_body(body).unwrap_or_else(|| format!("HTTP {status}"));
    Failure::response(Some(status), message)
}

fn push_image_ref(raw: &str, images: &mut Vec<String>) {
    let text = raw.trim();
    if text.starts_with("http://") || text.starts_with("https://") || text.starts_with("data:image/") {
        images.push(text.to_string());
    }
}

fn collect_content_images(content: &Value, images: &mut Vec<String>) {
    match content {
        Value::Array(items) => {
            for item in items {
                match item {
                    Value::Object(map) => {
                        if let Some(image) = map.get("image").and_then(Value::as_str) {
                            push_image_ref(image, images);
                        } else if let Some(url) = map.get("url").and_then(Value::as_str) {
                            push_image_ref(url, images);
                        }
                    }
                    Value::String(text) => push_image_ref(text, images),
                    _ => {}
                }
            }
        }
        Value::Object(map) => {
            if let Some(image) = map.get("image").and_then(Value::as_str) {
                push_image_ref(image, images);
            } else if let Some(url) = map.get("url").and_then(Value::as_str) {
                push_image_ref(url, images);
            }
        }
        Value::String(text) => push_image_ref(text, images),
        _ => {}
    }
}

/// Parse a Bailian multimodal-generation response into image URLs / data URLs.
fn parse_bailian_images(value: &Value) -> Result<Vec<String>, String> {
    if let Some(message) = error_from_value(value) {
        return Err(format!("百炼返回错误：{}", truncate_chars(&message, 300)));
    }
    let mut images: Vec<String> = Vec::new();
    if let Some(choices) = value.pointer("/output/choices").and_then(Value::as_array) {
        for choice in choices {
            if let Some(content) = choice.pointer("/message/content") {
                collect_content_images(content, &mut images);
            }
            if let Some(message_images) = choice.pointer("/message/images").and_then(Value::as_array) {
                for item in message_images {
                    match item {
                        Value::Object(map) => {
                            if let Some(url) = map.get("url").and_then(Value::as_str) {
                                push_image_ref(url, &mut images);
                            }
                        }
                        Value::String(url) => push_image_ref(url, &mut images),
                        _ => {}
                    }
                }
            }
        }
    }
    if images.is_empty() {
        if let Some(results) = value.pointer("/output/results").and_then(Value::as_array) {
            for item in results {
                if let Some(url) = item.get("url").or_else(|| item.get("image")).and_then(Value::as_str) {
                    push_image_ref(url, &mut images);
                }
            }
        }
    }
    // Keep order, drop exact duplicates.
    let mut seen = HashSet::new();
    images.retain(|url| seen.insert(url.clone()));
    if images.is_empty() {
        return Err("百炼响应中没有找到生成图片（output.choices[].message.content[].image）".to_string());
    }
    Ok(images)
}

fn extract_model_ids(value: &Value) -> Vec<String> {
    let mut models: Vec<String> = Vec::new();
    let arrays = [
        value.pointer("/output/models"),
        value.pointer("/output/data"),
        value.get("data"),
        value.get("models"),
    ];
    for array in arrays.into_iter().flatten().filter_map(Value::as_array) {
        for item in array {
            let id = item
                .get("model")
                .and_then(Value::as_str)
                .or_else(|| item.get("id").and_then(Value::as_str))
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

fn is_image_model(id: &str) -> bool {
    let lower = id.to_lowercase();
    lower.contains("image") || lower.starts_with("wan") || CURATED_MODELS.iter().any(|m| *m == id)
}

/// Build the JSON request body. Kept as a separate function so the structure is
/// covered by unit tests without any network access. Image 1 is the source
/// photo; an optional Image 2 is the style reference.
fn build_payload(
    model: &str,
    prompt: &str,
    size: &str,
    image_jpeg: &[u8],
    reference_jpeg: Option<&[u8]>,
    n: usize,
) -> Value {
    let source = format!("data:image/jpeg;base64,{}", STANDARD.encode(image_jpeg));
    let mut content = vec![json!({"image": source})];
    if let Some(reference) = reference_jpeg.filter(|bytes| !bytes.is_empty()) {
        let reference_data = format!("data:image/jpeg;base64,{}", STANDARD.encode(reference));
        content.push(json!({"image": reference_data}));
    }
    content.push(json!({"text": prompt}));
    json!({
        "model": model,
        "input": {
            "messages": [{
                "role": "user",
                "content": content
            }]
        },
        "parameters": {
            "n": n.clamp(1, 6),
            "watermark": false,
            "prompt_extend": false,
            "size": bailian_size(size)
        }
    })
}

async fn bailian_post(client: &Client, ctx: &BailianCallContext<'_>, n: usize) -> Result<Value, Failure> {
    check_cancel(ctx.cancel).map_err(|_| Failure::cancelled())?;
    let reference = ctx.reference_jpeg.filter(|bytes| !bytes.is_empty());
    let body = build_payload(ctx.model, ctx.prompt, ctx.size, ctx.image_jpeg, reference, n);
    let image_summary = match reference {
        Some(bytes) => format!(
            "image=data URL ×2（原片 {} + 参考图 {}）",
            kb(ctx.image_jpeg.len()),
            kb(bytes.len())
        ),
        None => format!("image=data URL（{}）", kb(ctx.image_jpeg.len())),
    };
    trace(
        ctx,
        TraceEvent::new(
            "info",
            "request",
            if reference.is_some() {
                "百炼请求已发送：POST /api/v1/services/aigc/multimodal-generation/generation（原片 + 参考图）"
            } else {
                "百炼请求已发送：POST /api/v1/services/aigc/multimodal-generation/generation"
            },
            Some(format!(
                "application/json · model={} · n={} · size={} · {} · prompt={} 字符 · prompt_extend=false · watermark=false · 等待模型响应…",
                ctx.model,
                n.clamp(1, 6),
                bailian_size(ctx.size),
                image_summary,
                ctx.prompt.chars().count()
            )),
        ),
    );
    let request = client
        .post(ctx.endpoint)
        .bearer_auth(ctx.api_key)
        .header("Accept", "application/json")
        .json(&body);
    let response = send_cancellable(request, ctx.cancel)
        .await
        .map_err(Failure::from_transport)?;
    let status = response.status();
    let text = response
        .text()
        .await
        .map_err(|_| Failure::transport("读取百炼响应失败，请稍后重试。"))?;
    if !status.is_success() {
        return Err(failure_from_response(status.as_u16(), &text));
    }
    let value: Value = serde_json::from_str(&text).map_err(|_| {
        Failure::response(
            Some(status.as_u16()),
            format!("百炼返回了非 JSON 内容: {}", clean_text(&text)),
        )
    })?;
    if let Some(message) = error_from_value(&value) {
        return Err(Failure::response(None, format!("百炼返回错误：{}", truncate_chars(&message, 300))));
    }
    Ok(value)
}

async fn materialize(client: &Client, ctx: &BailianCallContext<'_>, reference: &str) -> Result<(Vec<u8>, &'static str), Failure> {
    if reference.starts_with("data:") {
        let bytes = decode_base64_image(reference)
            .map_err(|e| Failure::response(None, format!("百炼返回的图片数据无法解码: {e}")))?;
        if bytes.is_empty() {
            return Err(Failure::response(None, "百炼返回了空的图片数据"));
        }
        return Ok((bytes, "data URL 解码"));
    }
    if reference.starts_with("http://") || reference.starts_with("https://") {
        check_cancel(ctx.cancel).map_err(|_| Failure::cancelled())?;
        // Bailian result URLs are pre-signed OSS links; do not send the API key.
        let request = client.get(reference);
        let response = send_cancellable(request, ctx.cancel)
            .await
            .map_err(Failure::from_transport)?;
        let status = response.status();
        if !status.is_success() {
            return Err(Failure::response(
                Some(status.as_u16()),
                format!("下载百炼生成的图片失败（HTTP {}）", status.as_u16()),
            ));
        }
        let bytes = response
            .bytes()
            .await
            .map_err(|_| Failure::transport("下载百炼生成的图片失败，请稍后重试。"))?
            .to_vec();
        if bytes.is_empty() {
            return Err(Failure::response(None, "百炼返回的图片下载结果为空"));
        }
        return Ok((bytes, "图片 URL 下载"));
    }
    Err(Failure::response(None, "百炼返回了无法识别的图片地址"))
}

/// Generate `count` candidate images through Bailian. The first request asks
/// for `n = count` (Bailian supports 1-6 images per call for qwen-image 2.x/3.x).
/// If a model rejects `n > 1` (older models accept only n=1) or returns fewer
/// images than requested, the remaining candidates are requested one at a time.
/// Cancellation always aborts the whole run.
pub async fn generate_retouch_candidates(
    client: &Client,
    ctx: BailianCallContext<'_>,
    count: usize,
) -> Result<Vec<GeneratedImage>, String> {
    check_cancel(ctx.cancel)?;
    let count = count.clamp(1, 6);
    let started = Instant::now();
    let mut results: Vec<GeneratedImage> = Vec::new();
    let mut errors: Vec<String> = Vec::new();
    let mut force_single = false;
    let mut round = 0usize;

    while results.len() < count {
        check_cancel(ctx.cancel)?;
        round += 1;
        let remaining = count - results.len();
        let req_n = if force_single { 1 } else { remaining };
        if count > 1 {
            trace(
                &ctx,
                TraceEvent::new(
                    "info",
                    "candidate",
                    format!("开始生成候选成片 {}/{}", results.len() + 1, count),
                    Some(format!(
                        "阿里云百炼 · model={} · 本次请求 n={} · size={}",
                        ctx.model,
                        req_n,
                        bailian_size(ctx.size)
                    )),
                ),
            );
        }

        let value = match bailian_post(client, &ctx, req_n).await {
            Ok(value) => value,
            Err(failure) => {
                if failure.is_cancelled() {
                    return Err(CANCELLED_MARKER.to_string());
                }
                let lower = failure.message.to_lowercase();
                let rejected_n = req_n > 1
                    && matches!(failure.status, Some(400) | Some(422))
                    && (lower.contains("n must")
                        || lower.contains("parameter")
                        || lower.contains("count")
                        || lower.contains(" num")
                        || lower.contains("`n`")
                        || lower.contains(" n "));
                if rejected_n {
                    trace(
                        &ctx,
                        TraceEvent::new(
                            "warn",
                            "retry",
                            "百炼多图参数 n 被拒绝，改为逐张生成候选成片",
                            Some(failure.describe()),
                        ),
                    );
                    force_single = true;
                    continue;
                }
                errors.push(failure.describe());
                break;
            }
        };

        let parsed = match parse_bailian_images(&value) {
            Ok(images) => images,
            Err(message) => {
                errors.push(message);
                break;
            }
        };
        let parsed_len = parsed.len();
        let mut got = 0usize;
        for image_ref in parsed {
            if results.len() >= count {
                break;
            }
            check_cancel(ctx.cancel)?;
            match materialize(client, &ctx, &image_ref).await {
                Ok((bytes, source)) => {
                    got += 1;
                    let image_kb = kb(bytes.len());
                    results.push(GeneratedImage {
                        bytes,
                        protocol: "bailian".to_string(),
                    });
                    trace(
                        &ctx,
                        TraceEvent::new(
                            "success",
                            "response",
                            format!(
                                "百炼响应成功 · 已获取候选成片 {}/{}（{}）",
                                results.len(),
                                count,
                                source
                            ),
                            Some(format!(
                                "HTTP 200 · 第 {} 轮 · 请求 n={} · 本次返回 {} 张 · 图片 {} · 耗时 {} ms · protocol=bailian",
                                round,
                                req_n,
                                parsed_len,
                                image_kb,
                                started.elapsed().as_millis()
                            )),
                        ),
                    );
                }
                Err(failure) => {
                    if failure.is_cancelled() {
                        return Err(CANCELLED_MARKER.to_string());
                    }
                    errors.push(failure.describe());
                    break;
                }
            }
        }
        if got == 0 {
            break;
        }
        // A model that only returns fewer images than requested (e.g. n=1 only)
        // switches to single-image requests for the rest of the run.
        if got < req_n {
            force_single = true;
        }
    }

    if results.is_empty() {
        return Err(format!("百炼修图请求失败。{}", errors.join("；")));
    }
    if !errors.is_empty() {
        trace(
            &ctx,
            TraceEvent::new(
                "warn",
                "candidate",
                format!("已保留 {} 张候选成片，其余候选未能生成", results.len()),
                Some(errors.join("；")),
            ),
        );
    }
    Ok(results)
}

struct ModelProbe {
    models: Vec<String>,
    source: &'static str,
}

async fn get_models(
    client: &Client,
    url: &str,
    api_key: &str,
) -> Result<Vec<String>, (Option<u16>, String)> {
    let response = client
        .get(url)
        .bearer_auth(api_key)
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|err| (None, map_transport_error(err)))?;
    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|_| (Some(status.as_u16()), "读取百炼模型列表失败，请稍后重试。".to_string()))?;
    if !status.is_success() {
        let failure = failure_from_response(status.as_u16(), &body);
        return Err((Some(status.as_u16()), failure.describe()));
    }
    let value: Value = serde_json::from_str(&body).map_err(|_| {
        (
            Some(status.as_u16()),
            format!("百炼模型列表返回了非 JSON 内容: {}", clean_text(&body)),
        )
    })?;
    if let Some(message) = error_from_value(&value) {
        return Err((Some(status.as_u16()), format!("百炼返回错误：{}", truncate_chars(&message, 300))));
    }
    Ok(extract_model_ids(&value))
}

async fn probe_models(client: &Client, base_url: &str, api_key: &str) -> Result<ModelProbe, String> {
    let base = config::normalize_bailian_base_url(base_url);
    if base.is_empty() {
        return Err("请先填写百炼服务地址。".to_string());
    }
    let api_root = config::bailian_api_root_from_base(&base);
    let list_url = format!("{api_root}/models?capabilities=IG&page_size=100");
    let first_error = match get_models(client, &list_url, api_key).await {
        Ok(models) => {
            return Ok(ModelProbe {
                models,
                source: "bailian",
            })
        }
        Err((Some(401), message)) | Err((Some(403), message)) => return Err(message),
        Err((_, message)) => message,
    };
    // Some legacy domains do not expose the model-management API. The
    // OpenAI-compatible `/models` endpoint still validates the API key.
    let compat_url = format!("{base}/compatible-mode/v1/models");
    match get_models(client, &compat_url, api_key).await {
        Ok(models) => Ok(ModelProbe {
            models,
            source: "compatible",
        }),
        Err((Some(401), message)) | Err((Some(403), message)) => Err(message),
        Err((_, compat_error)) => Err(format!(
            "无法读取百炼模型列表：{}；兼容模式：{}",
            first_error, compat_error
        )),
    }
}

/// Load Bailian image models for the settings modal: the curated list first,
/// then any additional image models returned by the service.
pub async fn list_models(client: &Client, base_url: &str, api_key: &str) -> Result<Vec<String>, String> {
    let probe = probe_models(client, base_url, api_key).await?;
    let mut models: Vec<String> = CURATED_MODELS.iter().map(|m| m.to_string()).collect();
    for id in probe.models {
        if is_image_model(&id) && !models.contains(&id) {
            models.push(id);
        }
    }
    Ok(models)
}

/// Validate the API key and service address without generating an image.
pub async fn test_connection(
    client: &Client,
    base_url: &str,
    api_key: &str,
    model: &str,
) -> Result<TestResult, String> {
    let started = Instant::now();
    let probe = probe_models(client, base_url, api_key).await?;
    let wanted = model.trim();
    let curated = CURATED_MODELS.iter().any(|m| *m == wanted);
    let listed = probe.models.iter().any(|m| m == wanted);
    let matched = !wanted.is_empty() && (curated || listed);
    let count = if probe.models.is_empty() {
        CURATED_MODELS.len()
    } else {
        probe.models.len()
    };
    let message = if matched {
        format!(
            "连接成功，百炼鉴权有效；当前模型「{}」可用（{}）。",
            wanted,
            if probe.source == "compatible" {
                "兼容模式模型列表"
            } else {
                "百炼模型列表"
            }
        )
    } else {
        format!(
            "连接成功，但模型列表中未找到「{}」，请确认模型名与百炼业务空间权限。",
            wanted
        )
    };
    Ok(TestResult {
        ok: true,
        latency_ms: started.elapsed().as_millis() as u64,
        model_count: count,
        matched_model: matched,
        message,
    })
}

/// Human-readable endpoint path for logs (never includes the service host).
pub fn endpoint_path() -> &'static str {
    ENDPOINT_PATH
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curated_models_include_default_and_are_unique() {
        assert!(CURATED_MODELS.contains(&DEFAULT_MODEL));
        let mut unique = CURATED_MODELS.to_vec();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), CURATED_MODELS.len());
    }

    #[test]
    fn bailian_size_uses_asterisk() {
        assert_eq!(bailian_size("1536x1024"), "1536*1024");
        assert_eq!(bailian_size("1024X1536"), "1024*1536");
        assert_eq!(bailian_size(""), "1024*1024");
    }

    #[test]
    fn payload_uses_data_url_text_and_parameters() {
        let payload = build_payload("qwen-image-2.0-pro", "精修提示词", "1536x1024", b"hello", None, 2);
        assert_eq!(payload["model"], "qwen-image-2.0-pro");
        assert_eq!(payload["parameters"]["n"], 2);
        assert_eq!(payload["parameters"]["size"], "1536*1024");
        assert_eq!(payload["parameters"]["prompt_extend"], false);
        assert_eq!(payload["parameters"]["watermark"], false);
        let content = payload["input"]["messages"][0]["content"].as_array().unwrap();
        assert_eq!(content.len(), 2);
        assert_eq!(content[0]["image"], "data:image/jpeg;base64,aGVsbG8=");
        assert_eq!(content[1]["text"], "精修提示词");
        // n is clamped to the documented 1..=6 range.
        assert_eq!(build_payload("m", "p", "1024x1024", b"x", None, 99)["parameters"]["n"], 6);
        assert_eq!(build_payload("m", "p", "1024x1024", b"x", None, 0)["parameters"]["n"], 1);
    }

    #[test]
    fn payload_adds_reference_as_second_image_before_text() {
        let payload = build_payload("qwen-image-3.0", "参考图风格", "1024x1536", b"source", Some(b"ref"), 2);
        let content = payload["input"]["messages"][0]["content"].as_array().unwrap();
        assert_eq!(content.len(), 3);
        assert_eq!(content[0]["image"], "data:image/jpeg;base64,c291cmNl");
        assert_eq!(content[1]["image"], "data:image/jpeg;base64,cmVm");
        assert_eq!(content[2]["text"], "参考图风格");
        assert_eq!(payload["parameters"]["n"], 2);

        // An empty reference slice is treated as no reference.
        let empty_ref = build_payload("m", "p", "1024x1024", b"source", Some(b""), 1);
        assert_eq!(empty_ref["input"]["messages"][0]["content"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn parses_bailian_edit_response_with_multiple_images() {
        let value = json!({
            "output": {
                "choices": [{
                    "finish_reason": "stop",
                    "message": {
                        "role": "assistant",
                        "content": [
                            {"image": "https://dashscope-result-sh.oss-cn-shanghai.aliyuncs.com/a.png?Expires=1"},
                            {"image": "https://dashscope-result-sh.oss-cn-shanghai.aliyuncs.com/b.png?Expires=2"}
                        ]
                    }
                }]
            },
            "usage": {"image_count": 2, "width": 1536, "height": 1024},
            "request_id": "req-1"
        });
        let images = parse_bailian_images(&value).unwrap();
        assert_eq!(images.len(), 2);
        assert!(images[0].starts_with("https://dashscope-result-sh.oss-cn-shanghai.aliyuncs.com/a.png"));
        assert!(images[1].ends_with("b.png?Expires=2"));
    }

    #[test]
    fn parses_bailian_edit_response_with_data_url_and_dedup() {
        let value = json!({
            "output": {"choices": [{"message": {"content": [
                {"image": "data:image/png;base64,aGVsbG8="},
                {"image": "data:image/png;base64,aGVsbG8="}
            ]}}]}
        });
        let images = parse_bailian_images(&value).unwrap();
        assert_eq!(images, vec!["data:image/png;base64,aGVsbG8=".to_string()]);
    }

    #[test]
    fn bailian_error_payload_is_reported() {
        let value = json!({"request_id": "x", "code": "InvalidParameter", "message": "n must be 1"});
        let err = parse_bailian_images(&value).unwrap_err();
        assert!(err.contains("InvalidParameter"));
        assert!(err.contains("n must be 1"));
        assert_eq!(error_from_value(&json!({"code": "", "message": "", "output": {}})), None);
        assert_eq!(error_from_value(&json!({"code": null, "output": {}})), None);
        // The empty success body is not mistaken for an error.
        assert_eq!(parse_bailian_images(&json!({"output": {}})).unwrap_err().contains("没有找到生成图片"), true);
    }

    #[test]
    fn extracts_model_ids_from_bailian_and_openai_shapes() {
        let bailian = json!({"output": {"total": 3, "models": [
            {"model": "qwen-image-3.0-pro", "name": "Qwen Image 3 Pro"},
            {"model": "qwen-image-2.0-pro"}
        ]}});
        assert_eq!(
            extract_model_ids(&bailian),
            vec!["qwen-image-2.0-pro".to_string(), "qwen-image-3.0-pro".to_string()]
        );
        let openai = json!({"data": [{"id": "qwen-plus"}, {"id": "qwen-image-3.0"}]});
        assert_eq!(extract_model_ids(&openai), vec!["qwen-image-3.0".to_string(), "qwen-plus".to_string()]);
        assert!(is_image_model("qwen-image-3.0-pro"));
        assert!(!is_image_model("qwen-plus"));
        assert_eq!(extract_model_ids(&json!({"output": {"models": []}})), Vec::<String>::new());
    }

    #[test]
    fn body_error_extraction_prefers_json_message() {
        let message = error_message_from_body(r#"{"code":"InvalidApiKey","message":"Invalid API-key provided."}"#).unwrap();
        assert!(message.contains("InvalidApiKey"));
        assert!(message.contains("Invalid API-key"));
        let html = error_message_from_body("<html><body>502 Bad Gateway</body></html>").unwrap();
        assert!(html.contains("502 Bad Gateway"));
        assert_eq!(failure_from_response(401, r#"{"code":"InvalidApiKey","message":"bad"}"#).describe().contains("API Key 无效"), true);
    }
}
