use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::models::{PublicSettings, SettingsInput};

pub const PROVIDER_NEWAPI: &str = "newapi";
pub const PROVIDER_BAILIAN: &str = "bailian";
pub const DEFAULT_NEWAPI_MODEL: &str = "gpt-image-1";
pub const DEFAULT_BAILIAN_BASE_URL: &str = "https://dashscope.aliyuncs.com";
pub const DEFAULT_BAILIAN_MODEL: &str = "qwen-image-3.0-pro";

const KEYRING_USER: &str = "api_key";

pub fn normalize_provider(raw: &str) -> String {
    match raw.trim().to_lowercase().as_str() {
        "bailian" | "aliyun" | "dashscope" | "百炼" | "阿里云百炼" => PROVIDER_BAILIAN.to_string(),
        _ => PROVIDER_NEWAPI.to_string(),
    }
}

fn keyring_service(provider: &str) -> &'static str {
    if normalize_provider(provider) == PROVIDER_BAILIAN {
        "CosRelight.bailian"
    } else {
        "CosRelight.newapi"
    }
}

/// Persistent non-secret configuration. API keys never live in this struct on
/// Windows (they are stored in the Windows Credential Manager, one entry per
/// provider). On platforms without a credential store (Android/Linux), the
/// `api_key_fallback*` fields keep the key inside the app-private data file.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Config {
    /// Active retouch platform: `"newapi"` (default) or `"bailian"`.
    pub provider: String,
    /// New API / One API gateway base URL.
    pub base_url: String,
    /// Model used through New API.
    pub model: String,
    /// New API protocol: `"auto"`, `"images"` or `"chat"`.
    pub protocol: String,
    /// Alibaba Cloud Bailian service base URL (legacy or workspace domain).
    pub bailian_base_url: String,
    /// Model used through Alibaba Cloud Bailian.
    pub bailian_model: String,
    pub output_dir: String,
    pub export_format: String,
    pub export_size: String,
    pub input_edge: u32,
    pub jpeg_quality: u8,
    pub request_timeout_secs: u64,
    /// Fallback key for New API when the OS credential store is unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key_fallback: Option<String>,
    /// Fallback key for Alibaba Cloud Bailian on platforms without a credential store.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key_fallback_bailian: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            provider: PROVIDER_NEWAPI.to_string(),
            base_url: String::new(),
            model: DEFAULT_NEWAPI_MODEL.to_string(),
            protocol: "auto".to_string(),
            bailian_base_url: DEFAULT_BAILIAN_BASE_URL.to_string(),
            bailian_model: DEFAULT_BAILIAN_MODEL.to_string(),
            output_dir: String::new(),
            export_format: "jpg".to_string(),
            export_size: "native".to_string(),
            input_edge: 1536,
            jpeg_quality: 93,
            request_timeout_secs: 300,
            api_key_fallback: None,
            api_key_fallback_bailian: None,
        }
    }
}

impl Config {
    pub fn config_path(data_dir: &Path) -> PathBuf {
        data_dir.join("config.json")
    }

    pub fn load(data_dir: &Path, default_output: &str) -> Self {
        let path = Self::config_path(data_dir);
        let mut cfg = fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Config>(&bytes).ok())
            .unwrap_or_default();
        cfg.normalize(default_output);
        cfg
    }

    pub fn save(&self, data_dir: &Path) -> Result<(), String> {
        fs::create_dir_all(data_dir).map_err(|e| format!("无法创建配置目录: {e}"))?;
        let path = Self::config_path(data_dir);
        let bytes = serde_json::to_vec_pretty(self).map_err(|e| format!("配置序列化失败: {e}"))?;
        fs::write(&path, bytes).map_err(|e| format!("无法保存配置文件: {e}"))
    }

    pub fn normalize(&mut self, default_output: &str) {
        self.provider = normalize_provider(&self.provider);
        self.base_url = normalize_base_url(&self.base_url);
        self.model = self.model.trim().to_string();
        if self.model.is_empty() {
            self.model = DEFAULT_NEWAPI_MODEL.to_string();
        }
        self.bailian_base_url = normalize_bailian_base_url(&self.bailian_base_url);
        if self.bailian_base_url.is_empty() {
            self.bailian_base_url = DEFAULT_BAILIAN_BASE_URL.to_string();
        }
        self.bailian_model = self.bailian_model.trim().to_string();
        if self.bailian_model.is_empty() {
            self.bailian_model = DEFAULT_BAILIAN_MODEL.to_string();
        }
        self.protocol = match self.protocol.trim().to_lowercase().as_str() {
            "images" => "images".to_string(),
            "chat" => "chat".to_string(),
            _ => "auto".to_string(),
        };
        self.export_format = match self.export_format.trim().to_lowercase().as_str() {
            "png" => "png".to_string(),
            _ => "jpg".to_string(),
        };
        self.export_size = match self.export_size.trim().to_lowercase().as_str() {
            "original" => "original".to_string(),
            "2k" => "2k".to_string(),
            "3k" => "3k".to_string(),
            _ => "native".to_string(),
        };
        if self.input_edge == 0 {
            self.input_edge = 1536;
        }
        self.input_edge = self.input_edge.clamp(512, 4096);
        if self.jpeg_quality == 0 {
            self.jpeg_quality = 93;
        }
        self.jpeg_quality = self.jpeg_quality.clamp(70, 100);
        if self.request_timeout_secs == 0 {
            self.request_timeout_secs = 300;
        }
        self.request_timeout_secs = self.request_timeout_secs.clamp(30, 900);
        self.output_dir = self.output_dir.trim().to_string();
        if self.output_dir.is_empty() {
            self.output_dir = default_output.to_string();
        }
        for fallback in [&mut self.api_key_fallback, &mut self.api_key_fallback_bailian] {
            if let Some(key) = fallback.as_ref() {
                if key.trim().is_empty() {
                    *fallback = None;
                }
            }
        }
    }

    /// Merge a settings form into this config (secrets are handled separately).
    /// The form's Base URL / model apply to the selected provider only, so the
    /// other provider's saved connection details are preserved when switching.
    pub fn apply_input(&mut self, input: &SettingsInput) {
        if !input.provider.trim().is_empty() {
            self.provider = normalize_provider(&input.provider);
        }
        if self.provider == PROVIDER_BAILIAN {
            if !input.base_url.trim().is_empty() {
                self.bailian_base_url = input.base_url.clone();
            }
            if !input.model.trim().is_empty() {
                self.bailian_model = input.model.clone();
            }
        } else {
            if !input.base_url.trim().is_empty() {
                self.base_url = input.base_url.clone();
            }
            if !input.model.trim().is_empty() {
                self.model = input.model.clone();
            }
            if !input.protocol.trim().is_empty() {
                self.protocol = input.protocol.clone();
            }
        }
        // Empty fields are left untouched so a partial payload can never wipe
        // a working configuration.
        if !input.output_dir.trim().is_empty() {
            self.output_dir = input.output_dir.clone();
        }
        if !input.export_format.trim().is_empty() {
            self.export_format = input.export_format.clone();
        }
        if !input.export_size.trim().is_empty() {
            self.export_size = input.export_size.clone();
        }
        if input.input_edge > 0 {
            self.input_edge = input.input_edge;
        }
        if input.jpeg_quality > 0 {
            self.jpeg_quality = input.jpeg_quality;
        }
        if input.request_timeout_secs > 0 {
            self.request_timeout_secs = input.request_timeout_secs;
        }
    }

    /// New API root (`https://host/v1`).
    pub fn api_root(&self) -> String {
        api_root_from_base(&self.base_url)
    }

    /// Alibaba Cloud Bailian multimodal-generation endpoint.
    pub fn bailian_endpoint(&self) -> String {
        bailian_endpoint_from_base(&self.bailian_base_url)
    }

    /// Active provider's model name.
    pub fn active_model(&self) -> &str {
        if self.provider == PROVIDER_BAILIAN {
            &self.bailian_model
        } else {
            &self.model
        }
    }

    pub fn public(&self) -> PublicSettings {
        let has_newapi = provider_has_api_key(self, PROVIDER_NEWAPI);
        let has_bailian = provider_has_api_key(self, PROVIDER_BAILIAN);
        let active_has_key = if self.provider == PROVIDER_BAILIAN {
            has_bailian
        } else {
            has_newapi
        };
        let api_root = if self.provider == PROVIDER_BAILIAN {
            self.bailian_endpoint()
        } else {
            self.api_root()
        };
        PublicSettings {
            provider: self.provider.clone(),
            base_url: self.base_url.clone(),
            model: self.model.clone(),
            protocol: self.protocol.clone(),
            bailian_base_url: self.bailian_base_url.clone(),
            bailian_model: self.bailian_model.clone(),
            output_dir: self.output_dir.clone(),
            export_format: self.export_format.clone(),
            export_size: self.export_size.clone(),
            input_edge: self.input_edge,
            jpeg_quality: self.jpeg_quality,
            request_timeout_secs: self.request_timeout_secs,
            has_api_key: active_has_key,
            has_api_key_newapi: has_newapi,
            has_api_key_bailian: has_bailian,
            api_root,
        }
    }
}

/// Default export location on desktop: `%USERPROFILE%\Pictures\CosRelight`.
pub fn default_output_dir() -> String {
    if let Ok(profile) = std::env::var("USERPROFILE") {
        if !profile.trim().is_empty() {
            return PathBuf::from(profile)
                .join("Pictures")
                .join("CosRelight")
                .to_string_lossy()
                .into_owned();
        }
    }
    std::env::current_dir()
        .map(|p| p.join("CosRelight").to_string_lossy().into_owned())
        .unwrap_or_else(|_| "CosRelight".to_string())
}

fn looks_local(host: &str) -> bool {
    let hostname = host.split(':').next().unwrap_or(host).trim_matches(['[', ']']);
    if hostname.eq_ignore_ascii_case("localhost")
        || hostname == "127.0.0.1"
        || hostname == "0.0.0.0"
        || hostname == "::1"
        || hostname.starts_with("192.168.")
        || hostname.starts_with("10.")
    {
        return true;
    }
    if let Some(rest) = hostname.strip_prefix("172.") {
        if let Some(second) = rest.split('.').next().and_then(|s| s.parse::<u8>().ok()) {
            return (16..=31).contains(&second);
        }
    }
    false
}

/// Normalise whatever the user pasted into a usable New API base URL.
///
/// Accepts `https://newapi.example.com`, `newapi.example.com`, a URL ending in
/// `/v1`, or even a copied endpoint such as `.../v1/images/edits`.
pub fn normalize_base_url(raw: &str) -> String {
    let mut base = raw.trim().trim_end_matches('/').to_string();
    if base.is_empty() {
        return base;
    }
    let lower = base.to_lowercase();
    if !lower.starts_with("http://") && !lower.starts_with("https://") {
        let first = base.split('/').next().unwrap_or(&base).to_string();
        let scheme = if looks_local(&first) { "http://" } else { "https://" };
        base = format!("{scheme}{base}");
    }

    let mut stripped = true;
    while stripped {
        stripped = false;
        let lower = base.to_lowercase();
        for suffix in [
            "/images/edits",
            "/images/generations",
            "/chat/completions",
            "/models",
        ] {
            if lower.ends_with(suffix) {
                let cut = base.len() - suffix.len();
                let candidate = base[..cut].trim_end_matches('/').to_string();
                if candidate.to_lowercase().ends_with("/v1") {
                    base = candidate;
                    stripped = true;
                    break;
                }
            }
        }
    }
    base.trim_end_matches('/').to_string()
}

/// Convert a New API base URL into the API root. Appends `/v1` unless already present.
pub fn api_root_from_base(raw: &str) -> String {
    let base = normalize_base_url(raw);
    if base.is_empty() {
        return base;
    }
    if base.to_lowercase().ends_with("/v1") {
        base
    } else {
        format!("{base}/v1")
    }
}

/// Normalise an Alibaba Cloud Bailian base URL. Accepts:
/// - `https://dashscope.aliyuncs.com` (Beijing legacy domain)
/// - `https://dashscope-intl.aliyuncs.com` (Singapore legacy domain)
/// - `https://{WorkspaceId}.cn-beijing.maas.aliyuncs.com` (workspace domain)
/// - any of the above with `/api/v1`, the full multimodal-generation endpoint,
///   or `/compatible-mode/v1` pasted in.
pub fn normalize_bailian_base_url(raw: &str) -> String {
    let mut base = raw.trim().trim_end_matches('/').to_string();
    if base.is_empty() {
        return base;
    }
    let lower = base.to_lowercase();
    if !lower.starts_with("http://") && !lower.starts_with("https://") {
        let host = base.split('/').next().unwrap_or(&base);
        let scheme = if looks_local(host) { "http://" } else { "https://" };
        base = format!("{scheme}{base}");
    }
    loop {
        let lower = base.to_lowercase();
        let mut stripped = false;
        for suffix in [
            "/api/v1/services/aigc/multimodal-generation/generation",
            "/services/aigc/multimodal-generation/generation",
            "/compatible-mode/v1",
            "/api/v1",
        ] {
            if lower.ends_with(suffix) {
                let cut = base.len() - suffix.len();
                base = base[..cut].trim_end_matches('/').to_string();
                stripped = true;
                break;
            }
        }
        if !stripped {
            break;
        }
    }
    base
}

/// Bailian model-management / model-list root (`https://host/api/v1`).
pub fn bailian_api_root_from_base(raw: &str) -> String {
    let base = normalize_bailian_base_url(raw);
    if base.is_empty() {
        return base;
    }
    format!("{base}/api/v1")
}

/// Full Bailian image-edit endpoint.
pub fn bailian_endpoint_from_base(raw: &str) -> String {
    let base = normalize_bailian_base_url(raw);
    if base.is_empty() {
        return base;
    }
    format!("{base}/api/v1/services/aigc/multimodal-generation/generation")
}

// Unit tests use an in-memory fallback instead of touching the real Windows
// Credential Manager, so `cargo test` never reads or overwrites user secrets.
#[cfg(all(target_os = "windows", not(test)))]
fn keyring_get_for(provider: &str) -> Option<String> {
    keyring::Entry::new(keyring_service(provider), KEYRING_USER)
        .ok()?
        .get_password()
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

#[cfg(any(not(target_os = "windows"), test))]
fn keyring_get_for(_provider: &str) -> Option<String> {
    None
}

#[cfg(all(target_os = "windows", not(test)))]
fn keyring_set_for(provider: &str, key: &str) -> Result<(), String> {
    keyring::Entry::new(keyring_service(provider), KEYRING_USER)
        .map_err(|e| format!("无法访问系统凭据库: {e}"))?
        .set_password(key)
        .map_err(|e| format!("无法写入系统凭据库: {e}"))
}

#[cfg(any(not(target_os = "windows"), test))]
fn keyring_set_for(_provider: &str, _key: &str) -> Result<(), String> {
    // Android, other non-Windows platforms and unit tests fall back to the
    // app-private config.
    Err("system credential store unavailable".to_string())
}

#[cfg(all(target_os = "windows", not(test)))]
fn keyring_delete_for(provider: &str) -> Result<(), String> {
    let entry = keyring::Entry::new(keyring_service(provider), KEYRING_USER)
        .map_err(|e| format!("无法访问系统凭据库: {e}"))?;
    match entry.delete_credential() {
        Ok(()) => Ok(()),
        // Deleting a key that is not there is not an error for the caller.
        Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(format!("无法清除系统凭据: {e}")),
    }
}

#[cfg(any(not(target_os = "windows"), test))]
fn keyring_delete_for(_provider: &str) -> Result<(), String> {
    Ok(())
}

fn fallback_key(cfg: &Config, provider: &str) -> Option<String> {
    let slot = if normalize_provider(provider) == PROVIDER_BAILIAN {
        &cfg.api_key_fallback_bailian
    } else {
        &cfg.api_key_fallback
    };
    slot.as_ref()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn set_fallback_key(cfg: &mut Config, provider: &str, key: Option<String>) {
    if normalize_provider(provider) == PROVIDER_BAILIAN {
        cfg.api_key_fallback_bailian = key;
    } else {
        cfg.api_key_fallback = key;
    }
}

/// Effective API key for a given provider: OS credential store first (Windows
/// Credential Manager), app-private fallback second.
pub fn effective_api_key_for(cfg: &Config, provider: &str) -> Option<String> {
    keyring_get_for(provider).or_else(|| fallback_key(cfg, provider))
}

/// Effective API key for the currently active provider.
pub fn effective_api_key(cfg: &Config) -> Option<String> {
    effective_api_key_for(cfg, &cfg.provider)
}

pub fn provider_has_api_key(cfg: &Config, provider: &str) -> bool {
    effective_api_key_for(cfg, provider).is_some()
}

pub fn has_api_key(cfg: &Config) -> bool {
    effective_api_key(cfg).is_some()
}

/// Store a new secret for a specific provider. On Windows it goes to Windows
/// Credential Manager (falling back to config only if that fails); on Android
/// and other platforms it is kept in the app-private config fallback field.
pub fn store_api_key_for(cfg: &mut Config, provider: &str, key: &str) {
    let key = key.trim();
    if key.is_empty() {
        return;
    }
    let provider = normalize_provider(provider);
    match keyring_set_for(&provider, key) {
        Ok(()) => set_fallback_key(cfg, &provider, None),
        Err(_) => set_fallback_key(cfg, &provider, Some(key.to_string())),
    }
}

/// Store a new secret for the active provider.
pub fn store_api_key(cfg: &mut Config, key: &str) {
    let provider = cfg.provider.clone();
    store_api_key_for(cfg, &provider, key);
}

pub fn clear_api_key(cfg: &mut Config) {
    let provider = cfg.provider.clone();
    let _ = keyring_delete_for(&provider);
    set_fallback_key(cfg, &provider, None);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_url_normalisation_handles_common_user_inputs() {
        assert_eq!(
            api_root_from_base("https://newapi.example.com"),
            "https://newapi.example.com/v1"
        );
        assert_eq!(
            api_root_from_base("https://newapi.example.com/"),
            "https://newapi.example.com/v1"
        );
        assert_eq!(
            api_root_from_base("https://newapi.example.com/v1"),
            "https://newapi.example.com/v1"
        );
        assert_eq!(
            api_root_from_base("https://newapi.example.com/v1/images/edits"),
            "https://newapi.example.com/v1"
        );
        assert_eq!(
            api_root_from_base("https://newapi.example.com/api/v1/chat/completions"),
            "https://newapi.example.com/api/v1"
        );
        assert_eq!(
            api_root_from_base("newapi.example.com"),
            "https://newapi.example.com/v1"
        );
        assert_eq!(
            api_root_from_base("localhost:3000"),
            "http://localhost:3000/v1"
        );
        assert_eq!(
            api_root_from_base("192.168.1.20:3000"),
            "http://192.168.1.20:3000/v1"
        );
        assert_eq!(api_root_from_base("   "), "");
    }

    #[test]
    fn bailian_base_url_normalisation_accepts_legacy_workspace_and_full_endpoints() {
        assert_eq!(
            normalize_bailian_base_url("https://dashscope.aliyuncs.com"),
            "https://dashscope.aliyuncs.com"
        );
        assert_eq!(
            normalize_bailian_base_url("dashscope-intl.aliyuncs.com/"),
            "https://dashscope-intl.aliyuncs.com"
        );
        assert_eq!(
            normalize_bailian_base_url(
                "https://ws123.cn-beijing.maas.aliyuncs.com/api/v1/services/aigc/multimodal-generation/generation"
            ),
            "https://ws123.cn-beijing.maas.aliyuncs.com"
        );
        assert_eq!(
            normalize_bailian_base_url("https://ws123.cn-beijing.maas.aliyuncs.com/api/v1"),
            "https://ws123.cn-beijing.maas.aliyuncs.com"
        );
        assert_eq!(
            normalize_bailian_base_url("https://dashscope.aliyuncs.com/compatible-mode/v1"),
            "https://dashscope.aliyuncs.com"
        );
        assert_eq!(
            bailian_api_root_from_base("https://ws123.cn-beijing.maas.aliyuncs.com"),
            "https://ws123.cn-beijing.maas.aliyuncs.com/api/v1"
        );
        assert_eq!(
            bailian_endpoint_from_base("http://127.0.0.1:8791"),
            "http://127.0.0.1:8791/api/v1/services/aigc/multimodal-generation/generation"
        );
        assert_eq!(bailian_endpoint_from_base("  "), "");
    }

    #[test]
    fn providers_are_normalised_and_defaults_are_valid() {
        assert_eq!(normalize_provider("阿里云百炼"), PROVIDER_BAILIAN);
        assert_eq!(normalize_provider("dashscope"), PROVIDER_BAILIAN);
        assert_eq!(normalize_provider("newapi"), PROVIDER_NEWAPI);
        assert_eq!(normalize_provider("anything-else"), PROVIDER_NEWAPI);
        let cfg = Config::default();
        assert_eq!(cfg.provider, PROVIDER_NEWAPI);
        assert_eq!(cfg.bailian_base_url, DEFAULT_BAILIAN_BASE_URL);
        assert_eq!(cfg.bailian_model, "qwen-image-3.0-pro");
    }

    #[test]
    fn config_clamps_values_and_keeps_defaults() {
        let mut cfg = Config::default();
        cfg.protocol = "weird".into();
        cfg.export_format = "gif".into();
        cfg.export_size = "8k".into();
        cfg.input_edge = 10;
        cfg.jpeg_quality = 5;
        cfg.request_timeout_secs = 5;
        cfg.output_dir = "".into();
        cfg.bailian_base_url = "".into();
        cfg.bailian_model = "  ".into();
        cfg.provider = "bogus".into();
        cfg.normalize(r"C:\Users\me\Pictures\CosRelight");
        assert_eq!(cfg.provider, PROVIDER_NEWAPI);
        assert_eq!(cfg.protocol, "auto");
        assert_eq!(cfg.export_format, "jpg");
        assert_eq!(cfg.export_size, "native");
        assert_eq!(cfg.input_edge, 512);
        assert_eq!(cfg.jpeg_quality, 70);
        assert_eq!(cfg.request_timeout_secs, 30);
        assert_eq!(cfg.output_dir, r"C:\Users\me\Pictures\CosRelight");
        assert_eq!(cfg.bailian_base_url, DEFAULT_BAILIAN_BASE_URL);
        assert_eq!(cfg.bailian_model, DEFAULT_BAILIAN_MODEL);
    }

    #[test]
    fn switching_provider_preserves_each_providers_connection_fields() {
        let mut cfg = Config::default();
        cfg.apply_input(&SettingsInput {
            provider: "newapi".into(),
            base_url: "https://newapi.example.com".into(),
            model: "gpt-image-1".into(),
            protocol: "chat".into(),
            ..Default::default()
        });
        cfg.normalize("C:/out");
        assert_eq!(cfg.base_url, "https://newapi.example.com");
        assert_eq!(cfg.model, "gpt-image-1");
        assert_eq!(cfg.protocol, "chat");

        cfg.apply_input(&SettingsInput {
            provider: "bailian".into(),
            base_url: "https://ws123.cn-beijing.maas.aliyuncs.com".into(),
            model: "qwen-image-2.0-pro".into(),
            ..Default::default()
        });
        cfg.normalize("C:/out");
        assert_eq!(cfg.provider, PROVIDER_BAILIAN);
        assert_eq!(cfg.bailian_base_url, "https://ws123.cn-beijing.maas.aliyuncs.com");
        assert_eq!(cfg.bailian_model, "qwen-image-2.0-pro");
        // New API values survive while Bailian is active.
        assert_eq!(cfg.base_url, "https://newapi.example.com");
        assert_eq!(cfg.model, "gpt-image-1");

        cfg.apply_input(&SettingsInput {
            provider: "newapi".into(),
            base_url: "https://newapi2.example.com".into(),
            model: "gpt-image-2".into(),
            ..Default::default()
        });
        cfg.normalize("C:/out");
        assert_eq!(cfg.provider, PROVIDER_NEWAPI);
        assert_eq!(cfg.base_url, "https://newapi2.example.com");
        assert_eq!(cfg.model, "gpt-image-2");
        assert_eq!(cfg.bailian_base_url, "https://ws123.cn-beijing.maas.aliyuncs.com");
        assert_eq!(cfg.bailian_model, "qwen-image-2.0-pro");
    }

    #[test]
    fn settings_roundtrip_never_leaks_secret_to_public_view() {
        let mut cfg = Config::default();
        cfg.api_key_fallback = Some("sk-secret".into());
        cfg.api_key_fallback_bailian = Some("sk-bailian".into());
        let public = cfg.public();
        assert!(public.has_api_key);
        assert!(public.has_api_key_newapi);
        assert!(public.has_api_key_bailian);
        let json = serde_json::to_string(&public).unwrap();
        assert!(!json.contains("sk-secret"));
        assert!(!json.contains("sk-bailian"));
        assert!(json.contains("hasApiKey"));
        assert!(json.contains("hasApiKeyBailian"));
        assert_eq!(public.provider, PROVIDER_NEWAPI);
    }

    #[test]
    fn per_provider_fallbacks_and_active_key_flags_are_independent() {
        let mut cfg = Config::default();
        cfg.api_key_fallback = Some("sk-newapi".into());
        cfg.apply_input(&SettingsInput {
            provider: "bailian".into(),
            ..Default::default()
        });
        let public = cfg.public();
        assert_eq!(cfg.provider, PROVIDER_BAILIAN);
        assert!(public.has_api_key_newapi);
        assert!(!public.has_api_key_bailian);
        assert!(!public.has_api_key);
        assert_eq!(effective_api_key_for(&cfg, PROVIDER_NEWAPI).as_deref(), Some("sk-newapi"));
        assert_eq!(effective_api_key_for(&cfg, PROVIDER_BAILIAN), None);

        store_api_key(&mut cfg, "sk-bailian");
        assert_eq!(cfg.api_key_fallback_bailian.as_deref(), Some("sk-bailian"));
        assert_eq!(cfg.api_key_fallback.as_deref(), Some("sk-newapi"));
        assert_eq!(effective_api_key(&cfg).as_deref(), Some("sk-bailian"));

        clear_api_key(&mut cfg);
        assert_eq!(cfg.api_key_fallback_bailian, None);
        assert_eq!(cfg.api_key_fallback.as_deref(), Some("sk-newapi"));
    }
}
