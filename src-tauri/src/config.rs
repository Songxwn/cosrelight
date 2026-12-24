use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::models::{PublicSettings, SettingsInput};

const KEYRING_SERVICE: &str = "CosRelight.newapi";
const KEYRING_USER: &str = "api_key";

/// Persistent non-secret configuration. The API key lives in the Windows
/// Credential Manager; `api_key_fallback` is only used if the credential store
/// is unavailable on the machine.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Config {
    pub base_url: String,
    pub model: String,
    pub protocol: String,
    pub output_dir: String,
    pub export_format: String,
    pub export_size: String,
    pub input_edge: u32,
    pub jpeg_quality: u8,
    pub request_timeout_secs: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key_fallback: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            base_url: String::new(),
            model: "gpt-image-1".to_string(),
            protocol: "auto".to_string(),
            output_dir: String::new(),
            export_format: "jpg".to_string(),
            export_size: "native".to_string(),
            input_edge: 1536,
            jpeg_quality: 93,
            request_timeout_secs: 300,
            api_key_fallback: None,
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
        self.base_url = normalize_base_url(&self.base_url);
        self.model = self.model.trim().to_string();
        if self.model.is_empty() {
            self.model = "gpt-image-1".to_string();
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
        if let Some(key) = &self.api_key_fallback {
            if key.trim().is_empty() {
                self.api_key_fallback = None;
            }
        }
    }

    /// Merge a settings form into this config (secrets are handled separately).
    pub fn apply_input(&mut self, input: &SettingsInput) {
        // Empty fields are left untouched so a partial payload can never wipe
        // a working configuration.
        if !input.base_url.trim().is_empty() {
            self.base_url = input.base_url.clone();
        }
        if !input.model.trim().is_empty() {
            self.model = input.model.clone();
        }
        if !input.protocol.trim().is_empty() {
            self.protocol = input.protocol.clone();
        }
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

    pub fn api_root(&self) -> String {
        api_root_from_base(&self.base_url)
    }

    pub fn public(&self, has_api_key: bool) -> PublicSettings {
        PublicSettings {
            base_url: self.base_url.clone(),
            model: self.model.clone(),
            protocol: self.protocol.clone(),
            output_dir: self.output_dir.clone(),
            export_format: self.export_format.clone(),
            export_size: self.export_size.clone(),
            input_edge: self.input_edge,
            jpeg_quality: self.jpeg_quality,
            request_timeout_secs: self.request_timeout_secs,
            has_api_key,
            api_root: self.api_root(),
        }
    }
}

/// Default export location: `%USERPROFILE%\Pictures\CosRelight`.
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

/// Normalise whatever the user pasted into a usable base URL.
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

/// Convert a base URL into the API root. Appends `/v1` unless already present.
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

pub fn keyring_entry() -> Result<keyring::Entry, String> {
    keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER).map_err(|e| format!("无法访问系统凭据库: {e}"))
}

pub fn keyring_get() -> Option<String> {
    keyring_entry()
        .ok()?
        .get_password()
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

pub fn keyring_set(key: &str) -> Result<(), String> {
    keyring_entry()?.set_password(key).map_err(|e| format!("无法写入系统凭据库: {e}"))
}

pub fn keyring_delete() -> Result<(), String> {
    let entry = keyring_entry()?;
    match entry.delete_credential() {
        Ok(()) => Ok(()),
        // Deleting a key that is not there is not an error for the caller.
        Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(format!("无法清除系统凭据: {e}")),
    }
}

/// Effective API key: Windows Credential Manager first, config fallback second.
pub fn effective_api_key(cfg: &Config) -> Option<String> {
    keyring_get().or_else(|| {
        cfg.api_key_fallback
            .as_ref()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    })
}

pub fn has_api_key(cfg: &Config) -> bool {
    effective_api_key(cfg).is_some()
}

/// Store a new secret. Falls back to the local config only if the Windows
/// credential store is unavailable, so the app keeps working everywhere.
pub fn store_api_key(cfg: &mut Config, key: &str) {
    let key = key.trim();
    if key.is_empty() {
        return;
    }
    match keyring_set(key) {
        Ok(()) => cfg.api_key_fallback = None,
        Err(_) => cfg.api_key_fallback = Some(key.to_string()),
    }
}

pub fn clear_api_key(cfg: &mut Config) {
    let _ = keyring_delete();
    cfg.api_key_fallback = None;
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
    fn config_clamps_values_and_keeps_defaults() {
        let mut cfg = Config::default();
        cfg.protocol = "weird".into();
        cfg.export_format = "gif".into();
        cfg.export_size = "8k".into();
        cfg.input_edge = 10;
        cfg.jpeg_quality = 5;
        cfg.request_timeout_secs = 5;
        cfg.output_dir = "".into();
        cfg.normalize(r"C:\Users\me\Pictures\CosRelight");
        assert_eq!(cfg.protocol, "auto");
        assert_eq!(cfg.export_format, "jpg");
        assert_eq!(cfg.export_size, "native");
        assert_eq!(cfg.input_edge, 512);
        assert_eq!(cfg.jpeg_quality, 70);
        assert_eq!(cfg.request_timeout_secs, 30);
        assert_eq!(cfg.output_dir, r"C:\Users\me\Pictures\CosRelight");
    }

    #[test]
    fn settings_roundtrip_never_leaks_secret_to_public_view() {
        let mut cfg = Config::default();
        cfg.api_key_fallback = Some("sk-secret".into());
        let public = cfg.public(has_api_key(&cfg));
        assert!(public.has_api_key);
        let json = serde_json::to_string(&public).unwrap();
        assert!(!json.contains("sk-secret"));
        assert!(json.contains("hasApiKey"));
    }
}
