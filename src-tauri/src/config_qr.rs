//! Desktop → mobile configuration transfer via QR code.
//!
//! The desktop settings dialog can manually generate a QR code containing the
//! non-secret connection/export settings plus the currently saved API keys for
//! both providers. The Android app scans it with the camera, validates the
//! payload and imports it into its own private configuration. The QR payload is
//! never logged.

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use qrcode::render::svg;
use qrcode::{EcLevel, QrCode};
use serde::{Deserialize, Serialize};

use crate::config::{self, Config, PROVIDER_BAILIAN, PROVIDER_NEWAPI};

const APP_TAG: &str = "cosrelight";
const PAYLOAD_VERSION: u8 = 1;
const MAX_PAYLOAD_BYTES: usize = 8192;
const MAX_KEY_CHARS: usize = 512;
const MAX_URL_CHARS: usize = 512;
const MAX_MODEL_CHARS: usize = 120;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ConfigQrPayload {
    #[serde(rename = "app")]
    pub app: String,
    #[serde(rename = "v")]
    pub version: u8,
    #[serde(rename = "p", default)]
    pub provider: String,
    #[serde(rename = "u", default)]
    pub base_url: String,
    #[serde(rename = "m", default)]
    pub model: String,
    #[serde(rename = "pr", default)]
    pub protocol: String,
    #[serde(rename = "bu", default)]
    pub bailian_base_url: String,
    #[serde(rename = "bm", default)]
    pub bailian_model: String,
    #[serde(rename = "k1", default)]
    pub api_key_newapi: String,
    #[serde(rename = "k2", default)]
    pub api_key_bailian: String,
    #[serde(rename = "f", default)]
    pub export_format: String,
    #[serde(rename = "z", default)]
    pub export_size: String,
    #[serde(rename = "e", default)]
    pub input_edge: u32,
    #[serde(rename = "q", default)]
    pub jpeg_quality: u8,
    #[serde(rename = "t", default)]
    pub request_timeout_secs: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigQrResult {
    /// `data:image/svg+xml;base64,...` — a compact, scannable QR code.
    pub data_url: String,
    pub payload_bytes: usize,
    pub provider: String,
    pub has_api_key_newapi: bool,
    pub has_api_key_bailian: bool,
    pub summary: String,
}

fn build_payload(cfg: &Config) -> ConfigQrPayload {
    let key_newapi = config::effective_api_key_for(cfg, PROVIDER_NEWAPI).unwrap_or_default();
    let key_bailian = config::effective_api_key_for(cfg, PROVIDER_BAILIAN).unwrap_or_default();
    ConfigQrPayload {
        app: APP_TAG.to_string(),
        version: PAYLOAD_VERSION,
        provider: config::normalize_provider(&cfg.provider),
        base_url: cfg.base_url.clone(),
        model: cfg.model.clone(),
        protocol: cfg.protocol.clone(),
        bailian_base_url: cfg.bailian_base_url.clone(),
        bailian_model: cfg.bailian_model.clone(),
        api_key_newapi: key_newapi,
        api_key_bailian: key_bailian,
        export_format: cfg.export_format.clone(),
        export_size: cfg.export_size.clone(),
        input_edge: cfg.input_edge,
        jpeg_quality: cfg.jpeg_quality,
        request_timeout_secs: cfg.request_timeout_secs,
    }
}

fn payload_json(payload: &ConfigQrPayload) -> Result<String, String> {
    serde_json::to_string(payload).map_err(|e| format!("配置二维码序列化失败: {e}"))
}

/// Build the QR SVG data URL and a non-secret summary for the settings dialog.
pub fn generate_qr(cfg: &Config) -> Result<ConfigQrResult, String> {
    let payload = build_payload(cfg);
    let json = payload_json(&payload)?;
    let code = QrCode::with_error_correction_level(json.as_bytes(), EcLevel::M)
        .map_err(|e| format!("生成配置二维码失败: {e}"))?;
    let image = code
        .render::<svg::Color>()
        .min_dimensions(280, 280)
        .dark_color(svg::Color("#0d0b16"))
        .light_color(svg::Color("#ffffff"))
        .quiet_zone(true)
        .build();
    let data_url = format!(
        "data:image/svg+xml;base64,{}",
        STANDARD.encode(image.as_bytes())
    );
    let has_new = !payload.api_key_newapi.trim().is_empty();
    let has_bai = !payload.api_key_bailian.trim().is_empty();
    let summary = format!(
        "当前平台 {} · New API {} · 百炼 {}",
        if payload.provider == PROVIDER_BAILIAN {
            "阿里云百炼"
        } else {
            "New API"
        },
        if has_new { "含 Key" } else { "未配置 Key" },
        if has_bai { "含 Key" } else { "未配置 Key" },
    );
    Ok(ConfigQrResult {
        data_url,
        payload_bytes: json.len(),
        provider: payload.provider,
        has_api_key_newapi: has_new,
        has_api_key_bailian: has_bai,
        summary,
    })
}

fn validate_secret(raw: &str, label: &str) -> Result<String, String> {
    let key = raw.trim();
    if key.is_empty() {
        return Ok(String::new());
    }
    if key.chars().count() > MAX_KEY_CHARS {
        return Err(format!("{label} 长度超出限制，二维码可能不是 CosRelight 生成的。"));
    }
    if key.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err(format!("{label} 含有无效空白或控制字符，已取消导入。"));
    }
    Ok(key.to_string())
}

fn validate_url(raw: &str, label: &str) -> Result<String, String> {
    let text = raw.trim();
    if text.chars().count() > MAX_URL_CHARS {
        return Err(format!("{label} 过长，已取消导入。"));
    }
    if text.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err(format!("{label} 含有无效空白或控制字符，已取消导入。"));
    }
    Ok(text.to_string())
}

/// Parse and validate a scanned QR payload. Returns a friendly error for
/// unrelated QR codes without echoing the scanned text (it might contain
/// secrets from somewhere else).
pub fn parse_payload(raw: &str) -> Result<ConfigQrPayload, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > MAX_PAYLOAD_BYTES {
        return Err("不是有效的 CosRelight 配置二维码。".to_string());
    }
    let mut payload: ConfigQrPayload = serde_json::from_str(trimmed)
        .map_err(|_| "不是有效的 CosRelight 配置二维码。".to_string())?;
    if payload.app != APP_TAG {
        return Err("这不是 CosRelight 的配置二维码。".to_string());
    }
    if payload.version != PAYLOAD_VERSION {
        return Err("二维码版本不受支持，请先把桌面端与手机端升级到同一版本。".to_string());
    }
    payload.provider = config::normalize_provider(&payload.provider);
    payload.base_url = validate_url(&payload.base_url, "New API 地址")?;
    payload.bailian_base_url = validate_url(&payload.bailian_base_url, "百炼服务地址")?;
    payload.model = payload.model.trim().chars().take(MAX_MODEL_CHARS).collect();
    payload.bailian_model = payload
        .bailian_model
        .trim()
        .chars()
        .take(MAX_MODEL_CHARS)
        .collect();
    if payload.provider == PROVIDER_BAILIAN {
        if payload.bailian_base_url.is_empty() {
            return Err("二维码缺少阿里云百炼服务地址。".to_string());
        }
        if payload.bailian_model.is_empty() {
            return Err("二维码缺少百炼模型名。".to_string());
        }
    } else {
        if payload.base_url.is_empty() {
            return Err("二维码缺少 New API 地址。".to_string());
        }
        if payload.model.is_empty() {
            return Err("二维码缺少 New API 模型名。".to_string());
        }
    }
    payload.api_key_newapi = validate_secret(&payload.api_key_newapi, "New API Key")?;
    payload.api_key_bailian = validate_secret(&payload.api_key_bailian, "百炼 API Key")?;
    Ok(payload)
}

/// Merge a validated payload into the local configuration. Empty API keys in the
/// QR are left untouched locally (never clearing a working key on the phone);
/// output directory is platform-specific and intentionally never imported.
pub fn apply_payload(cfg: &mut Config, payload: &ConfigQrPayload) -> Result<(), String> {
    cfg.provider = payload.provider.clone();
    if !payload.base_url.is_empty() {
        cfg.base_url = payload.base_url.clone();
    }
    if !payload.model.is_empty() {
        cfg.model = payload.model.clone();
    }
    cfg.protocol = payload.protocol.clone();
    if !payload.bailian_base_url.is_empty() {
        cfg.bailian_base_url = payload.bailian_base_url.clone();
    }
    if !payload.bailian_model.is_empty() {
        cfg.bailian_model = payload.bailian_model.clone();
    }
    if !payload.export_format.is_empty() {
        cfg.export_format = payload.export_format.clone();
    }
    if !payload.export_size.is_empty() {
        cfg.export_size = payload.export_size.clone();
    }
    if payload.input_edge > 0 {
        cfg.input_edge = payload.input_edge;
    }
    if payload.jpeg_quality > 0 {
        cfg.jpeg_quality = payload.jpeg_quality;
    }
    if payload.request_timeout_secs > 0 {
        cfg.request_timeout_secs = payload.request_timeout_secs;
    }
    if !payload.api_key_newapi.trim().is_empty() {
        config::store_api_key_for(cfg, PROVIDER_NEWAPI, &payload.api_key_newapi);
    }
    if !payload.api_key_bailian.trim().is_empty() {
        config::store_api_key_for(cfg, PROVIDER_BAILIAN, &payload.api_key_bailian);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_payload() -> ConfigQrPayload {
        ConfigQrPayload {
            app: APP_TAG.to_string(),
            version: PAYLOAD_VERSION,
            provider: "bailian".to_string(),
            base_url: "https://newapi.example.com".to_string(),
            model: "gpt-image-1".to_string(),
            protocol: "auto".to_string(),
            bailian_base_url: "https://dashscope.aliyuncs.com".to_string(),
            bailian_model: "qwen-image-3.0-pro".to_string(),
            api_key_newapi: "sk-newapi-test".to_string(),
            api_key_bailian: "sk-bailian-test".to_string(),
            export_format: "png".to_string(),
            export_size: "2k".to_string(),
            input_edge: 2048,
            jpeg_quality: 95,
            request_timeout_secs: 420,
        }
    }

    #[test]
    fn payload_roundtrip_uses_compact_keys_and_keeps_both_providers() {
        let payload = sample_payload();
        let json = payload_json(&payload).unwrap();
        for needle in ["\"app\":\"cosrelight\"", "\"v\":1", "\"k1\":\"sk-newapi-test\"", "\"k2\":\"sk-bailian-test\""] {
            assert!(json.contains(needle), "missing {needle} in {json}");
        }
        let parsed = parse_payload(&json).unwrap();
        assert_eq!(parsed, payload);
        assert!(json.len() < 600, "json len {}", json.len());
    }

    #[test]
    fn generate_qr_returns_svg_data_url_without_exposing_keys_in_summary() {
        let mut cfg = Config::default();
        cfg.provider = "bailian".to_string();
        cfg.base_url = "https://newapi.example.com".to_string();
        cfg.api_key_fallback = Some("sk-secret-newapi".to_string());
        cfg.api_key_fallback_bailian = Some("sk-secret-bailian".to_string());
        let result = generate_qr(&cfg).unwrap();
        assert!(result.data_url.starts_with("data:image/svg+xml;base64,"));
        let encoded = result.data_url.trim_start_matches("data:image/svg+xml;base64,");
        let svg = String::from_utf8(STANDARD.decode(encoded).unwrap()).unwrap();
        assert!(svg.trim_start().starts_with("<svg") || svg.contains("<svg"));
        assert!(svg.contains("width="));
        assert!(result.payload_bytes > 100);
        assert_eq!(result.provider, "bailian");
        assert!(result.has_api_key_newapi && result.has_api_key_bailian);
        assert!(result.summary.contains("阿里云百炼"));
        assert!(result.summary.contains("含 Key"));
        assert!(!result.summary.contains("sk-secret"));
    }

    #[test]
    fn parse_rejects_unrelated_or_incomplete_qr_codes() {
        assert!(parse_payload("").unwrap_err().contains("不是有效"));
        assert!(parse_payload("https://example.com").unwrap_err().contains("不是有效"));
        assert!(parse_payload(r#"{"app":"other","v":1}"#).unwrap_err().contains("不是 CosRelight"));
        assert!(parse_payload(r#"{"app":"cosrelight","v":2}"#).unwrap_err().contains("版本不受支持"));
        let mut missing_url = sample_payload();
        missing_url.provider = "newapi".to_string();
        missing_url.base_url = String::new();
        let json = payload_json(&missing_url).unwrap();
        assert!(parse_payload(&json).unwrap_err().contains("缺少 New API 地址"));
        let mut bad_key = sample_payload();
        bad_key.api_key_newapi = "sk bad key".to_string();
        let json = payload_json(&bad_key).unwrap();
        let err = parse_payload(&json).unwrap_err();
        assert!(err.contains("New API Key"));
        assert!(!err.contains("sk bad key"));
    }

    #[test]
    fn apply_payload_updates_fields_and_keys_without_touching_output_dir() {
        let mut local = Config::default();
        local.output_dir = "/data/user/0/com.songxwn.cosrelight/files/Pictures/CosRelight".to_string();
        let payload = parse_payload(&payload_json(&sample_payload()).unwrap()).unwrap();
        apply_payload(&mut local, &payload).unwrap();
        local.normalize("/fallback");
        assert_eq!(local.provider, "bailian");
        assert_eq!(local.base_url, "https://newapi.example.com");
        assert_eq!(local.bailian_model, "qwen-image-3.0-pro");
        assert_eq!(local.export_format, "png");
        assert_eq!(local.export_size, "2k");
        assert_eq!(local.input_edge, 2048);
        assert_eq!(local.jpeg_quality, 95);
        assert_eq!(local.request_timeout_secs, 420);
        assert_eq!(local.output_dir, "/data/user/0/com.songxwn.cosrelight/files/Pictures/CosRelight");
        assert_eq!(config::effective_api_key_for(&local, PROVIDER_NEWAPI).as_deref(), Some("sk-newapi-test"));
        assert_eq!(config::effective_api_key_for(&local, PROVIDER_BAILIAN).as_deref(), Some("sk-bailian-test"));
    }

    #[test]
    fn apply_payload_keeps_existing_keys_when_qr_keys_are_empty() {
        let mut local = Config::default();
        local.api_key_fallback = Some("existing-newapi".to_string());
        local.api_key_fallback_bailian = Some("existing-bailian".to_string());
        let mut payload = sample_payload();
        payload.provider = "newapi".to_string();
        payload.api_key_newapi = String::new();
        payload.api_key_bailian = String::new();
        let parsed = parse_payload(&payload_json(&payload).unwrap()).unwrap();
        apply_payload(&mut local, &parsed).unwrap();
        assert_eq!(local.provider, "newapi");
        assert_eq!(config::effective_api_key_for(&local, PROVIDER_NEWAPI).as_deref(), Some("existing-newapi"));
        assert_eq!(config::effective_api_key_for(&local, PROVIDER_BAILIAN).as_deref(), Some("existing-bailian"));
    }
}
