use serde::{Deserialize, Serialize};

/// A retouch recipe shown in the UI and compiled into an image-model prompt.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Preset {
    pub id: String,
    pub slug: String,
    pub name: String,
    pub en: String,
    pub tagline: String,
    pub description: String,
    pub accent: String,
    pub icon: String,
    pub tags: Vec<String>,
    pub goals: Vec<String>,
    pub protects: Vec<String>,
    pub avoids: Vec<String>,
    pub prompt: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum PhotoStatus {
    #[default]
    Pending,
    Processing,
    Done,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PhotoVersion {
    pub output_path: String,
    pub edited_at: String,
    #[serde(default)]
    pub preset_id: String,
    #[serde(default)]
    pub aspect: String,
    #[serde(default)]
    pub width: u32,
    #[serde(default)]
    pub height: u32,
    #[serde(default)]
    pub duration_ms: u64,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub protocol: String,
    #[serde(default)]
    pub prompt: String,
    /// File name of the style reference image used for this version, if any.
    #[serde(default)]
    pub reference_name: String,
}

/// One generated candidate from the latest retouch run. The selected candidate
/// is mirrored into `Photo::output_path` / `after_*` previews so the rest of the
/// app (gallery, export location, history) keeps working unchanged.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PhotoCandidate {
    pub output_path: String,
    #[serde(default)]
    pub width: u32,
    #[serde(default)]
    pub height: u32,
    #[serde(default)]
    pub duration_ms: u64,
    /// Data URL for the candidate strip. Transient, stripped from library.json.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumb: Option<String>,
}

/// Persistent queue item. Preview data URLs are attached on demand and never
/// written into `library.json`, keeping the state file small.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Photo {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub source_path: String,
    #[serde(default)]
    pub stored_path: String,
    #[serde(default)]
    pub width: u32,
    #[serde(default)]
    pub height: u32,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub status: PhotoStatus,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default = "default_preset_id")]
    pub preset_id: String,
    #[serde(default)]
    pub custom_prompt: String,
    #[serde(default = "default_aspect")]
    pub aspect: String,
    #[serde(default = "default_focus")]
    pub crop_focus: String,
    /// High-P direction: `"cg"` (identity-locked cinematic CG transfer, default)
    /// or `"unlimited"` (explicitly authorized unrestricted face/body beauty).
    #[serde(default = "default_highp_variant")]
    pub highp_variant: String,
    /// Pre-crop closer to the subject (85% centre/anchored crop) before retouching.
    #[serde(default)]
    pub zoom_subject: bool,
    /// Number of candidate images requested per retouch run (1..=6, default 2).
    #[serde(default = "default_output_count")]
    pub output_count: u8,
    /// Optional style reference image stored in the app data `references/` dir.
    /// It only guides colour, lighting, makeup finish and overall polish; the
    /// person, costume, pose and background always come from the source photo.
    #[serde(default)]
    pub reference_path: Option<String>,
    #[serde(default)]
    pub reference_name: String,
    #[serde(default)]
    pub reference_width: u32,
    #[serde(default)]
    pub reference_height: u32,
    #[serde(default)]
    pub prompt_used: Option<String>,
    #[serde(default)]
    pub output_path: Option<String>,
    #[serde(default)]
    pub output_width: Option<u32>,
    #[serde(default)]
    pub output_height: Option<u32>,
    #[serde(default)]
    pub edited_at: Option<String>,
    #[serde(default)]
    pub duration_ms: Option<u64>,
    #[serde(default)]
    pub model_used: Option<String>,
    #[serde(default)]
    pub protocol_used: Option<String>,
    #[serde(default)]
    pub versions: Vec<PhotoVersion>,
    /// Candidates produced by the latest retouch run.
    #[serde(default)]
    pub candidates: Vec<PhotoCandidate>,
    #[serde(default)]
    pub selected_candidate: usize,

    // Preview payloads are sent to the webview (and omitted when absent), but
    // `library::save_library` strips them before writing `library.json`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before_thumb: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after_thumb: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before_preview: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after_preview: Option<String>,
    /// Small data URL preview of the attached reference image. Transient,
    /// stripped from library.json like the other previews.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference_thumb: Option<String>,
}

impl Photo {
    pub fn new(id: String, name: String, source_path: String, stored_path: String) -> Self {
        Self {
            id,
            name,
            source_path,
            stored_path,
            width: 0,
            height: 0,
            created_at: String::new(),
            status: PhotoStatus::Pending,
            error: None,
            preset_id: default_preset_id(),
            custom_prompt: String::new(),
            aspect: default_aspect(),
            crop_focus: default_focus(),
            highp_variant: default_highp_variant(),
            zoom_subject: false,
            output_count: default_output_count(),
            reference_path: None,
            reference_name: String::new(),
            reference_width: 0,
            reference_height: 0,
            prompt_used: None,
            output_path: None,
            output_width: None,
            output_height: None,
            edited_at: None,
            duration_ms: None,
            model_used: None,
            protocol_used: None,
            versions: Vec::new(),
            candidates: Vec::new(),
            selected_candidate: 0,
            before_thumb: None,
            after_thumb: None,
            before_preview: None,
            after_preview: None,
            reference_thumb: None,
        }
    }

    /// Options-only view used to sync the inspector across the queue.
    pub fn options(&self) -> PhotoOptions {
        PhotoOptions {
            preset_id: self.preset_id.clone(),
            custom_prompt: self.custom_prompt.clone(),
            aspect: self.aspect.clone(),
            crop_focus: self.crop_focus.clone(),
            highp_variant: self.highp_variant.clone(),
            zoom_subject: self.zoom_subject,
            output_count: self.output_count,
        }
    }
}

fn default_preset_id() -> String {
    "natural".to_string()
}

fn default_aspect() -> String {
    "original".to_string()
}

fn default_focus() -> String {
    "center".to_string()
}

fn default_highp_variant() -> String {
    "cg".to_string()
}

fn default_output_count() -> u8 {
    2
}

pub const MAX_OUTPUT_COUNT: u8 = 6;

pub fn clamp_output_count(value: u8) -> u8 {
    value.clamp(1, MAX_OUTPUT_COUNT)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PhotoOptions {
    #[serde(default = "default_preset_id")]
    pub preset_id: String,
    #[serde(default)]
    pub custom_prompt: String,
    #[serde(default = "default_aspect")]
    pub aspect: String,
    #[serde(default = "default_focus")]
    pub crop_focus: String,
    #[serde(default = "default_highp_variant")]
    pub highp_variant: String,
    #[serde(default)]
    pub zoom_subject: bool,
    #[serde(default = "default_output_count")]
    pub output_count: u8,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PhotoPreview {
    pub before: String,
    pub after: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportFailure {
    pub name: String,
    pub error: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    pub imported: Vec<Photo>,
    pub failed: Vec<ImportFailure>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RetouchRequest {
    pub photo_id: String,
    #[serde(default = "default_preset_id")]
    pub preset_id: String,
    #[serde(default)]
    pub custom_prompt: String,
    #[serde(default = "default_aspect")]
    pub aspect: String,
    #[serde(default = "default_focus")]
    pub crop_focus: String,
    #[serde(default = "default_highp_variant")]
    pub highp_variant: String,
    #[serde(default)]
    pub zoom_subject: bool,
    #[serde(default = "default_output_count")]
    pub output_count: u8,
}

/// Non-secret settings sent to the webview.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicSettings {
    /// Active platform: `"newapi"` or `"bailian"`.
    pub provider: String,
    /// New API base URL.
    pub base_url: String,
    /// New API model.
    pub model: String,
    pub protocol: String,
    /// Alibaba Cloud Bailian service base URL.
    pub bailian_base_url: String,
    /// Alibaba Cloud Bailian model.
    pub bailian_model: String,
    pub output_dir: String,
    pub export_format: String,
    pub export_size: String,
    pub input_edge: u32,
    pub jpeg_quality: u8,
    pub request_timeout_secs: u64,
    /// Whether the currently active provider has a saved API key.
    pub has_api_key: bool,
    pub has_api_key_newapi: bool,
    pub has_api_key_bailian: bool,
    pub api_root: String,
}

/// Settings form payload. An empty `api_key` keeps the stored secret.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SettingsInput {
    /// `"newapi"` or `"bailian"`; empty keeps the current provider.
    #[serde(default)]
    pub provider: String,
    /// Base URL / model of the selected provider.
    #[serde(default)]
    pub base_url: String,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub protocol: String,
    #[serde(default)]
    pub output_dir: String,
    #[serde(default)]
    pub export_format: String,
    #[serde(default)]
    pub export_size: String,
    #[serde(default)]
    pub input_edge: u32,
    #[serde(default)]
    pub jpeg_quality: u8,
    #[serde(default)]
    pub request_timeout_secs: u64,
    #[serde(default)]
    pub api_key: Option<String>,
    #[serde(default)]
    pub clear_api_key: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TestResult {
    pub ok: bool,
    pub latency_ms: u64,
    pub model_count: usize,
    pub matched_model: bool,
    pub message: String,
}

/// One step of an interaction with the external model gateway. Entries are
/// streamed to the UI and persisted locally; they never contain API secrets or
/// the gateway address.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogEntry {
    pub id: String,
    pub ts: String,
    pub level: String,
    pub stage: String,
    #[serde(default)]
    pub photo_id: Option<String>,
    #[serde(default)]
    pub photo_name: Option<String>,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Bootstrap {
    pub version: String,
    /// `"windows"`, `"android"` or `"other"`.
    pub platform: String,
    pub settings: PublicSettings,
    pub presets: Vec<Preset>,
    pub library: Vec<Photo>,
    pub logs: Vec<LogEntry>,
}
