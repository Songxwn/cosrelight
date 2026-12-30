use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::Ordering;
use std::time::Instant;

use chrono::Local;
use image::imageops::FilterType;
use image::DynamicImage;
use tauri::{AppHandle, State};
use uuid::Uuid;

use crate::bailian;
use crate::config::{self, Config, PROVIDER_BAILIAN};
use crate::image_ops::{
    crop_subject_zoom, crop_to_aspect, crop_to_ratio, data_url_jpeg, encode_jpeg, fit_within,
    load_from_bytes, load_normalized, parse_aspect, request_size, resize_long_edge, save_export,
};
use crate::library::{
    attach_all_previews, attach_candidate_thumbs, attach_reference_thumb, attach_thumbs,
    cleanup_working_files, clear_candidate_thumbs, preview_files, reference_thumb_path,
    save_candidate_thumb, save_library, save_preview_pair, save_reference_thumb,
};
use crate::logging;
use crate::models::{
    clamp_output_count, Bootstrap, ImportFailure, ImportResult, Photo, PhotoCandidate, PhotoOptions,
    PhotoPreview, PhotoStatus, PhotoVersion, Preset, RetouchRequest, SettingsInput, TestResult,
    MAX_OUTPUT_COUNT,
};
use crate::newapi::{self, CallContext, TraceEvent, CANCELLED_MARKER};
use crate::presets;
use crate::raw_ops::{is_supported_input, load_input_normalized, picker_extensions};
use crate::AppState;

const MAX_CUSTOM_PROMPT_CHARS: usize = 1000;
const REFERENCE_MAX_EDGE: u32 = 2048;
const REFERENCE_JPEG_QUALITY: u8 = 92;

fn lock_config(state: &AppState) -> Result<Config, String> {
    state
        .config
        .lock()
        .map(|guard| guard.clone())
        .map_err(|_| "读取配置失败，请重启应用。".to_string())
}

fn lock_error() -> String {
    "队列状态异常，请重启应用。".to_string()
}

fn sanitize_stem(name: &str) -> String {
    let stem = Path::new(name)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("photo");
    let mut out = String::new();
    for ch in stem.chars().take(48) {
        if ch.is_alphanumeric() || ch == '-' || ch == '_' {
            out.push(ch);
        } else {
            out.push('_');
        }
    }
    let trimmed = out.trim_matches('_').to_string();
    if trimmed.is_empty() {
        "photo".to_string()
    } else {
        trimmed
    }
}

fn clean_prompt(raw: &str) -> String {
    raw.trim().chars().take(MAX_CUSTOM_PROMPT_CHARS).collect()
}

fn clean_highp_variant(raw: &str) -> String {
    if raw.trim().eq_ignore_ascii_case("unlimited") {
        "unlimited".to_string()
    } else {
        "cg".to_string()
    }
}

fn clean_reference_name(raw: &str) -> String {
    let trimmed = raw.trim();
    let mut out: String = trimmed.chars().take(120).collect();
    if out.is_empty() {
        out = "参考图".to_string();
    }
    out
}

/// Delete the temporary copy made for an Android SAF selection once it has been
/// imported or stored as a reference. Desktop paths are left untouched.
fn cleanup_picked_copy(data_dir: &Path, path: &Path) {
    let pick_root = data_dir.join("picked");
    if !path.starts_with(&pick_root) {
        return;
    }
    match path.parent() {
        Some(parent) if parent != pick_root => {
            let _ = fs::remove_dir_all(parent);
        }
        _ => {
            let _ = fs::remove_file(path);
        }
    }
}

/// Remove stored reference blobs (and their thumbnails) no photo points to.
fn gc_reference_files(state: &AppState, photos: &[Photo]) {
    let live: HashSet<String> = photos
        .iter()
        .filter_map(|photo| photo.reference_path.clone())
        .filter(|path| !path.is_empty())
        .collect();
    let Ok(entries) = fs::read_dir(&state.references_dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let path_string = path.to_string_lossy().into_owned();
        if live.contains(&path_string) {
            continue;
        }
        let thumb = reference_thumb_path(&state.previews_dir, &path_string);
        let _ = fs::remove_file(&path);
        if thumb.is_file() {
            let _ = fs::remove_file(thumb);
        }
    }
}

/// Attach transient previews to a photo returned from a reference command.
fn with_preview_payloads(previews_dir: &Path, mut photo: Photo) -> Photo {
    attach_thumbs(previews_dir, &mut photo);
    attach_candidate_thumbs(previews_dir, &mut photo);
    attach_reference_thumb(previews_dir, &mut photo);
    photo
}

fn protocol_display(protocol: &str) -> &'static str {
    match protocol {
        "images" => "Images API",
        "chat" => "Chat 兼容",
        _ => "自动推荐",
    }
}

fn provider_label(provider: &str) -> &'static str {
    if provider == PROVIDER_BAILIAN {
        "阿里云百炼"
    } else {
        "New API"
    }
}

fn platform_name() -> &'static str {
    if cfg!(target_os = "android") {
        "android"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else {
        "other"
    }
}

fn generated_protocol_display(protocol: &str) -> &'static str {
    match protocol {
        "bailian" => "百炼多模态生成",
        "chat" => "Chat 兼容",
        _ => "Images API",
    }
}

fn export_size_display(size: &str) -> &'static str {
    match size {
        "original" => "匹配原图像素",
        "2k" => "2K 长边",
        "3k" => "3K 长边",
        _ => "模型原尺寸",
    }
}

fn preview_chars(text: &str, max: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max {
        text.to_string()
    } else {
        let mut out: String = chars.into_iter().take(max).collect();
        out.push('…');
        out
    }
}

#[tauri::command]
pub fn get_bootstrap(state: State<'_, AppState>) -> Result<Bootstrap, String> {
    let cfg = lock_config(&state)?;
    let settings = cfg.public();
    let mut photos = state.photos.lock().map_err(|_| lock_error())?.clone();
    for photo in photos.iter_mut() {
        attach_thumbs(&state.previews_dir, photo);
        attach_candidate_thumbs(&state.previews_dir, photo);
        attach_reference_thumb(&state.previews_dir, photo);
    }
    let logs = logging::tail_logs(&state.data_dir, 250);
    Ok(Bootstrap {
        version: env!("CARGO_PKG_VERSION").to_string(),
        platform: platform_name().to_string(),
        settings,
        presets: presets::all(),
        library: photos,
        logs,
    })
}

#[tauri::command]
pub fn save_settings(input: SettingsInput, state: State<'_, AppState>) -> Result<crate::models::PublicSettings, String> {
    let mut cfg = state.config.lock().map_err(|_| lock_error())?;
    cfg.apply_input(&input);
    cfg.normalize(&state.default_output_dir);

    // Clearing and replacing can be requested together: remove the old secret
    // first, then store a newly typed key so it is never dropped.
    if input.clear_api_key {
        config::clear_api_key(&mut cfg);
    }
    if let Some(key) = input.api_key.as_deref().map(str::trim).filter(|k| !k.is_empty()) {
        config::store_api_key(&mut cfg, key);
    }

    cfg.save(&state.data_dir)?;
    Ok(cfg.public())
}

struct ResolvedConnection {
    provider: String,
    /// Normalized service base URL (New API base or Bailian base).
    base_url: String,
    /// New API API root (`.../v1`) or Bailian model-list root (`.../api/v1`).
    root: String,
    api_key: String,
    config: Config,
}

/// Resolve connection fields from the settings form first, then from the
/// already-saved configuration. Used by the "test connection" and "fetch
/// models" buttons before the user commits the form.
fn resolve_connection(state: &AppState, input: &SettingsInput) -> Result<ResolvedConnection, String> {
    let config = lock_config(state)?;
    let provider = if input.provider.trim().is_empty() {
        config.provider.clone()
    } else {
        config::normalize_provider(&input.provider)
    };
    let is_bailian = provider == PROVIDER_BAILIAN;
    let raw_base = if input.base_url.trim().is_empty() {
        if is_bailian {
            config.bailian_base_url.clone()
        } else {
            config.base_url.clone()
        }
    } else {
        input.base_url.clone()
    };
    let base_url = if is_bailian {
        config::normalize_bailian_base_url(&raw_base)
    } else {
        config::normalize_base_url(&raw_base)
    };
    if base_url.is_empty() {
        return Err(if is_bailian {
            "请先填写阿里云百炼服务地址，例如 https://dashscope.aliyuncs.com 或业务空间专属域名。".to_string()
        } else {
            "请先填写 New API 地址，例如 https://your-newapi.example.com".to_string()
        });
    }
    let after_scheme = base_url
        .strip_prefix("https://")
        .or_else(|| base_url.strip_prefix("http://"));
    let host_ok = after_scheme
        .map(|rest| {
            let host = rest.split('/').next().unwrap_or("");
            !host.is_empty() && !host.chars().any(char::is_whitespace)
        })
        .unwrap_or(false);
    if !host_ok {
        return Err("服务地址不是有效的 http(s) URL，请检查是否漏写域名。".to_string());
    }
    let root = if is_bailian {
        config::bailian_api_root_from_base(&base_url)
    } else {
        config::api_root_from_base(&base_url)
    };
    let saved_key = config::effective_api_key_for(&config, &provider);
    let api_key = input
        .api_key
        .as_deref()
        .map(str::trim)
        .filter(|k| !k.is_empty())
        .map(|k| k.to_string())
        .or(saved_key)
        .unwrap_or_default();
    if api_key.is_empty() {
        return Err(if is_bailian {
            "请先填写百炼 API Key（sk-...）".to_string()
        } else {
            "请先填写 API Key（sk-...）".to_string()
        });
    }
    Ok(ResolvedConnection {
        provider,
        base_url,
        root,
        api_key,
        config,
    })
}

#[tauri::command]
pub async fn test_connection(
    input: SettingsInput,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<TestResult, String> {
    let resolved = resolve_connection(&state, &input)?;
    let is_bailian = resolved.provider == PROVIDER_BAILIAN;
    let saved_model = if is_bailian {
        resolved.config.bailian_model.clone()
    } else {
        resolved.config.model.clone()
    };
    let model = if input.model.trim().is_empty() {
        saved_model
    } else {
        input.model.trim().to_string()
    };
    let client = newapi::build_client(resolved.config.request_timeout_secs.min(45).max(20))?;
    let result = if is_bailian {
        bailian::test_connection(&client, &resolved.base_url, &resolved.api_key, &model).await
    } else {
        newapi::test_connection(&client, &resolved.root, &resolved.api_key, &model).await
    };
    match result {
        Ok(result) => {
            let matched = if result.matched_model {
                "当前模型在可用列表中"
            } else {
                "当前模型不在返回列表中，请确认模型名或权限"
            };
            let (title, detail) = if is_bailian {
                (
                    "百炼连接测试成功",
                    format!(
                        "GET /api/v1/models（capabilities=IG）或兼容模式 /models · {} 个模型 · 耗时 {} ms · 测试模型：{}（{}）",
                        result.model_count, result.latency_ms, model, matched
                    ),
                )
            } else {
                (
                    "New API 连接测试成功",
                    format!(
                        "GET /v1/models · {} 个可用模型 · 耗时 {} ms · 测试模型：{}（{}）",
                        result.model_count, result.latency_ms, model, matched
                    ),
                )
            };
            logging::emit(&app, &state.data_dir, "success", "test", None, title, Some(detail));
            Ok(result)
        }
        Err(err) => {
            let title = if is_bailian {
                "百炼连接测试失败"
            } else {
                "New API 连接测试失败"
            };
            logging::emit(
                &app,
                &state.data_dir,
                "error",
                "test",
                None,
                title,
                Some(err.clone()),
            );
            Err(err)
        }
    }
}

#[tauri::command]
pub async fn list_models(
    input: SettingsInput,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<Vec<String>, String> {
    let resolved = resolve_connection(&state, &input)?;
    let is_bailian = resolved.provider == PROVIDER_BAILIAN;
    let client = newapi::build_client(resolved.config.request_timeout_secs.min(45).max(20))?;
    let result = if is_bailian {
        bailian::list_models(&client, &resolved.base_url, &resolved.api_key).await
    } else {
        newapi::list_models(&client, &resolved.root, &resolved.api_key).await
    };
    match result {
        Ok(models) => {
            let sample = preview_chars(&models.iter().take(6).cloned().collect::<Vec<_>>().join("、"), 220);
            if is_bailian {
                logging::emit(
                    &app,
                    &state.data_dir,
                    "info",
                    "models",
                    None,
                    format!("百炼图像模型列表已加载 · {} 个模型", models.len()),
                    Some(if sample.is_empty() {
                        "可在设置中手动填写百炼图像模型名。".to_string()
                    } else {
                        format!("百炼内置与在线图像模型 · 示例：{sample}")
                    }),
                );
            } else {
                logging::emit(
                    &app,
                    &state.data_dir,
                    "info",
                    "models",
                    None,
                    format!("模型列表已拉取 · {} 个可用模型", models.len()),
                    if sample.is_empty() {
                        Some("GET /v1/models 返回了空列表，请检查令牌的模型权限。".to_string())
                    } else {
                        Some(format!("GET /v1/models · 示例：{sample}"))
                    },
                );
            }
            Ok(models)
        }
        Err(err) => {
            logging::emit(
                &app,
                &state.data_dir,
                "error",
                "models",
                None,
                if is_bailian {
                    "加载百炼模型列表失败"
                } else {
                    "拉取模型列表失败"
                },
                Some(err.clone()),
            );
            Err(err)
        }
    }
}

#[tauri::command]
pub async fn pick_images(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Vec<String>, String> {
    #[cfg(target_os = "android")]
    {
        return android_pick_images(&app, &state).await;
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = (&app, &state);
        let extensions = picker_extensions();
        Ok(rfd::FileDialog::new()
            .set_title("选择漫展原片（支持 JPG / PNG / WebP / TIFF 与相机 RAW，可多选）")
            .add_filter("图片与相机 RAW", &extensions)
            .pick_files()
            .map(|paths| {
                paths
                    .into_iter()
                    .map(|p| p.to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default())
    }
}

/// Pick a single style reference image. Uses the same formats as source
/// imports (including camera RAW) and the Android SAF picker on mobile.
#[tauri::command]
pub async fn pick_reference_image(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Option<String>, String> {
    #[cfg(target_os = "android")]
    {
        let paths = android_pick_images(&app, &state).await?;
        let mut paths = paths.into_iter();
        let first = paths.next();
        // Keep only the first file if the system picker allowed multiple items.
        for extra in paths {
            cleanup_picked_copy(&state.data_dir, Path::new(&extra));
        }
        Ok(first)
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = (&app, &state);
        let extensions = picker_extensions();
        Ok(rfd::FileDialog::new()
            .set_title("选择参考图（风格参考 · 支持 JPG / PNG / WebP / TIFF 与相机 RAW）")
            .add_filter("图片与相机 RAW", &extensions)
            .pick_file()
            .map(|p| p.to_string_lossy().into_owned()))
    }
}

#[cfg(target_os = "android")]
fn sanitize_picked_file_name(raw: &str) -> String {
    let base = raw.rsplit(['/', '\\']).next().unwrap_or(raw).trim();
    let mut out = String::new();
    for ch in base.chars().take(120) {
        if !matches!(ch, '\0' | '<' | '>' | ':' | '"' | '|' | '?' | '*') && !ch.is_control() {
            out.push(ch);
        }
    }
    let trimmed = out.trim().trim_matches('.').to_string();
    if trimmed.is_empty() {
        "photo".to_string()
    } else {
        trimmed
    }
}

/// Android uses the Storage Access Framework picker. Selected content URIs are
/// copied into the app's private `picked/` cache with their original display
/// names preserved, so the normal import pipeline can decode by extension
/// (including camera RAW) and show the original file name in the UI.
#[cfg(target_os = "android")]
async fn android_pick_images(app: &AppHandle, state: &AppState) -> Result<Vec<String>, String> {
    use tauri_plugin_android_fs::AndroidFsExt;

    let api = app.android_fs_async();
    let uris = api
        .picker()
        .pick_files(None, &["*/*"], false)
        .await
        .map_err(|e| format!("无法打开 Android 文件选择器: {e}"))?;
    if uris.is_empty() {
        return Ok(Vec::new());
    }
    let pick_root = state.data_dir.join("picked");
    std::fs::create_dir_all(&pick_root).map_err(|e| format!("无法创建导入缓存目录: {e}"))?;
    let mut paths = Vec::new();
    for uri in uris {
        let raw_name = api
            .get_name(&uri)
            .await
            .unwrap_or_else(|_| "photo".to_string());
        let name = sanitize_picked_file_name(&raw_name);
        let dir = pick_root.join(Uuid::new_v4().to_string());
        std::fs::create_dir_all(&dir).map_err(|e| format!("无法创建导入缓存目录: {e}"))?;
        let dest = dir.join(&name);
        let mut source = api
            .open_file_readable(&uri)
            .await
            .map_err(|e| format!("无法读取所选文件 {name}: {e}"))?;
        let mut target = fs::File::create(&dest).map_err(|e| format!("无法写入导入缓存 {name}: {e}"))?;
        std::io::copy(&mut source, &mut target).map_err(|e| format!("复制所选文件 {name} 失败: {e}"))?;
        paths.push(dest.to_string_lossy().into_owned());
    }
    Ok(paths)
}

#[tauri::command]
pub fn pick_output_dir() -> Option<String> {
    #[cfg(target_os = "android")]
    {
        None
    }
    #[cfg(not(target_os = "android"))]
    {
        rfd::FileDialog::new()
            .set_title("选择成片保存目录")
            .pick_folder()
            .map(|p| p.to_string_lossy().into_owned())
    }
}

fn import_one(state: &AppState, path: &Path) -> Result<Photo, String> {
    if !path.is_file() {
        return Err("文件不存在或已被移动".to_string());
    }
    if !is_supported_input(path) {
        return Err(
            "不支持的格式，请使用 JPG / PNG / WebP / BMP / TIFF / GIF，或相机 RAW（CR2 / CR3 / NEF / ARW / RAF / ORF / RW2 / DNG 等）"
                .to_string(),
        );
    }
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "photo".to_string());
    // Regular images are decoded with the `image` crate; camera RAW files are
    // developed with `rawler` (demosaic, white balance, colour matrix, sRGB).
    let img = load_input_normalized(path)?;
    let (width, height) = (img.width(), img.height());
    if width < 64 || height < 64 {
        return Err("图片尺寸过小（至少需要 64×64 像素）".to_string());
    }

    let id = Uuid::new_v4().to_string();
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase())
        .unwrap_or_else(|| "jpg".to_string());
    let stored_path = state.originals_dir.join(format!("{id}.{ext}"));
    fs::copy(path, &stored_path).map_err(|e| format!("无法复制原片到工作目录: {e}"))?;

    if let Err(err) = save_preview_pair(&state.previews_dir, &id, "before", &img) {
        let _ = fs::remove_file(&stored_path);
        return Err(err);
    }

    let mut photo = Photo::new(
        id,
        name,
        path.to_string_lossy().into_owned(),
        stored_path.to_string_lossy().into_owned(),
    );
    photo.width = width;
    photo.height = height;
    photo.created_at = Local::now().format("%Y-%m-%d %H:%M").to_string();
    attach_thumbs(&state.previews_dir, &mut photo);
    Ok(photo)
}

#[tauri::command]
pub async fn import_images(
    paths: Vec<String>,
    state: State<'_, AppState>,
) -> Result<ImportResult, String> {
    let state_ref: &AppState = &state;
    let mut imported: Vec<Photo> = Vec::new();
    let mut failed: Vec<ImportFailure> = Vec::new();

    // Android picker copies selected documents into the `picked/` cache; each
    // temporary copy can be deleted once its import attempt has finished.
    for raw in paths {
        let path = PathBuf::from(&raw);
        let fallback_name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| raw.clone());
        let attempt = import_one(state_ref, &path);
        cleanup_picked_copy(&state.data_dir, &path);
        match attempt {
            Ok(photo) => imported.push(photo),
            Err(error) => failed.push(ImportFailure {
                name: fallback_name,
                error,
            }),
        }
    }

    if !imported.is_empty() {
        let mut photos = state.photos.lock().map_err(|_| lock_error())?;
        photos.extend(imported.iter().cloned());
        save_library(&state.data_dir, &photos)?;
    }

    Ok(ImportResult { imported, failed })
}

#[tauri::command]
pub fn update_photo_options(
    ids: Vec<String>,
    options: PhotoOptions,
    state: State<'_, AppState>,
) -> Result<(), String> {
    if ids.is_empty() {
        return Ok(());
    }
    let preset_id = if presets::preset_by_id(&options.preset_id).is_some() {
        options.preset_id
    } else {
        "natural".to_string()
    };
    let aspect = if options.aspect == "original" || parse_aspect(&options.aspect).is_some() {
        options.aspect
    } else {
        "original".to_string()
    };
    let crop_focus = match options.crop_focus.as_str() {
        "top" => "top".to_string(),
        "bottom" => "bottom".to_string(),
        _ => "center".to_string(),
    };
    let highp_variant = clean_highp_variant(&options.highp_variant);
    let custom_prompt = clean_prompt(&options.custom_prompt);
    let zoom_subject = options.zoom_subject;
    let output_count = clamp_output_count(options.output_count);
    let wanted: HashSet<String> = ids.into_iter().collect();

    let mut photos = state.photos.lock().map_err(|_| lock_error())?;
    let mut changed = false;
    for photo in photos.iter_mut() {
        if wanted.contains(&photo.id) {
            photo.preset_id = preset_id.clone();
            photo.custom_prompt = custom_prompt.clone();
            photo.aspect = aspect.clone();
            photo.crop_focus = crop_focus.clone();
            photo.highp_variant = highp_variant.clone();
            photo.zoom_subject = zoom_subject;
            photo.output_count = output_count;
            changed = true;
        }
    }
    if changed {
        save_library(&state.data_dir, &photos)?;
    }
    Ok(())
}

/// Attach (or replace) a style reference image for one or more photos. The
/// selected file is decoded, orientation-normalized and stored as a compact
/// JPEG under `references/`; synced photos share the same stored blob.
#[tauri::command]
pub async fn set_photo_reference(
    ids: Vec<String>,
    source_path: String,
    state: State<'_, AppState>,
) -> Result<Vec<Photo>, String> {
    let state_ref: &AppState = &state;
    let wanted: HashSet<String> = ids.into_iter().filter(|id| !id.is_empty()).collect();
    if wanted.is_empty() {
        return Err("没有可应用参考图的照片。".to_string());
    }
    let source = PathBuf::from(&source_path);

    let prepared = (|| -> Result<(String, String, u32, u32, PathBuf), String> {
        if !source.is_file() {
            return Err("参考图文件不存在或已被移动。".to_string());
        }
        if !is_supported_input(&source) {
            return Err(
                "参考图格式不支持，请使用 JPG / PNG / WebP / BMP / TIFF / GIF，或相机 RAW（CR2 / CR3 / NEF / ARW / RAF / ORF / RW2 / DNG 等）"
                    .to_string(),
            );
        }
        let img = load_input_normalized(&source).map_err(|e| format!("无法读取参考图：{e}"))?;
        if img.width() < 32 || img.height() < 32 {
            return Err("参考图尺寸过小（至少需要 32×32 像素）".to_string());
        }
        let prepared = fit_within(img, REFERENCE_MAX_EDGE);
        let (ref_w, ref_h) = (prepared.width(), prepared.height());
        let bytes = encode_jpeg(&prepared, REFERENCE_JPEG_QUALITY)
            .map_err(|e| format!("参考图编码失败：{e}"))?;
        fs::create_dir_all(&state_ref.references_dir)
            .map_err(|e| format!("无法创建参考图目录: {e}"))?;
        let blob_path = state_ref
            .references_dir
            .join(format!("{}.jpg", Uuid::new_v4()));
        fs::write(&blob_path, bytes).map_err(|e| format!("无法保存参考图: {e}"))?;
        let blob_string = blob_path.to_string_lossy().into_owned();
        if let Err(error) = save_reference_thumb(&state_ref.previews_dir, &blob_string, &prepared) {
            let _ = fs::remove_file(&blob_path);
            return Err(error);
        }
        let name = source
            .file_name()
            .map(|n| clean_reference_name(&n.to_string_lossy()))
            .unwrap_or_else(|| "参考图".to_string());
        Ok((blob_string, name, ref_w, ref_h, blob_path))
    })();

    let (blob_string, name, ref_w, ref_h, blob_path) = match prepared {
        Ok(value) => value,
        Err(error) => {
            cleanup_picked_copy(&state_ref.data_dir, &source);
            return Err(error);
        }
    };
    cleanup_picked_copy(&state_ref.data_dir, &source);

    let updated = {
        let mut photos = state.photos.lock().map_err(|_| lock_error())?;
        let mut updated: Vec<Photo> = Vec::new();
        for photo in photos.iter_mut() {
            if wanted.contains(&photo.id) {
                photo.reference_path = Some(blob_string.clone());
                photo.reference_name = name.clone();
                photo.reference_width = ref_w;
                photo.reference_height = ref_h;
                updated.push(photo.clone());
            }
        }
        if updated.is_empty() {
            let _ = fs::remove_file(&blob_path);
            let _ = fs::remove_file(reference_thumb_path(&state_ref.previews_dir, &blob_string));
            return Err("照片不在队列中，可能已被移除。".to_string());
        }
        if let Err(error) = save_library(&state_ref.data_dir, &photos) {
            let _ = fs::remove_file(&blob_path);
            let _ = fs::remove_file(reference_thumb_path(&state_ref.previews_dir, &blob_string));
            return Err(error);
        }
        let remaining = photos.clone();
        drop(photos);
        gc_reference_files(state_ref, &remaining);
        updated
    };
    let previews_dir = &state_ref.previews_dir;
    Ok(updated
        .into_iter()
        .map(|photo| with_preview_payloads(previews_dir, photo))
        .collect())
}

/// Remove the style reference image from the selected photos.
#[tauri::command]
pub fn clear_photo_reference(
    ids: Vec<String>,
    state: State<'_, AppState>,
) -> Result<Vec<Photo>, String> {
    let state_ref: &AppState = &state;
    let wanted: HashSet<String> = ids.into_iter().filter(|id| !id.is_empty()).collect();
    let updated = {
        let mut photos = state.photos.lock().map_err(|_| lock_error())?;
        let mut updated: Vec<Photo> = Vec::new();
        for photo in photos.iter_mut() {
            if wanted.contains(&photo.id) {
                photo.reference_path = None;
                photo.reference_name.clear();
                photo.reference_width = 0;
                photo.reference_height = 0;
                photo.reference_thumb = None;
                updated.push(photo.clone());
            }
        }
        if !updated.is_empty() {
            save_library(&state_ref.data_dir, &photos)?;
        }
        let remaining = photos.clone();
        drop(photos);
        if !updated.is_empty() {
            gc_reference_files(state_ref, &remaining);
        }
        updated
    };
    let previews_dir = &state_ref.previews_dir;
    Ok(updated
        .into_iter()
        .map(|photo| with_preview_payloads(previews_dir, photo))
        .collect())
}

/// Copy the reference fields (including "none") from one photo to others. Used
/// by "sync all" and by newly imported photos inheriting the current style.
#[tauri::command]
pub fn copy_reference(
    ids: Vec<String>,
    from_id: String,
    state: State<'_, AppState>,
) -> Result<Vec<Photo>, String> {
    let state_ref: &AppState = &state;
    let wanted: HashSet<String> = ids.into_iter().filter(|id| !id.is_empty()).collect();
    let updated = {
        let mut photos = state.photos.lock().map_err(|_| lock_error())?;
        let source = photos
            .iter()
            .find(|photo| photo.id == from_id)
            .cloned()
            .ok_or_else(|| "参考图来源照片不在队列中，可能已被移除。".to_string())?;
        let mut changed = false;
        let mut updated: Vec<Photo> = Vec::new();
        for photo in photos.iter_mut() {
            if !wanted.contains(&photo.id) {
                continue;
            }
            if photo.reference_path != source.reference_path
                || photo.reference_name != source.reference_name
                || photo.reference_width != source.reference_width
                || photo.reference_height != source.reference_height
            {
                changed = true;
            }
            photo.reference_path = source.reference_path.clone();
            photo.reference_name = source.reference_name.clone();
            photo.reference_width = source.reference_width;
            photo.reference_height = source.reference_height;
            updated.push(photo.clone());
        }
        if changed {
            save_library(&state_ref.data_dir, &photos)?;
        }
        let remaining = photos.clone();
        drop(photos);
        if changed {
            gc_reference_files(state_ref, &remaining);
        }
        updated
    };
    let previews_dir = &state_ref.previews_dir;
    Ok(updated
        .into_iter()
        .map(|photo| with_preview_payloads(previews_dir, photo))
        .collect())
}

#[tauri::command]
pub fn remove_photo(id: String, state: State<'_, AppState>) -> Result<(), String> {
    let removed = {
        let mut photos = state.photos.lock().map_err(|_| lock_error())?;
        let position = photos.iter().position(|p| p.id == id);
        match position {
            Some(index) => {
                let photo = photos.remove(index);
                save_library(&state.data_dir, &photos)?;
                let remaining = photos.clone();
                (Some(photo), remaining)
            }
            None => (None, Vec::new()),
        }
    };
    let (photo, remaining) = removed;
    if let Some(photo) = photo {
        cleanup_working_files(&state.previews_dir, &photo);
        gc_reference_files(&state, &remaining);
    }
    Ok(())
}

#[tauri::command]
pub fn clear_library(state: State<'_, AppState>) -> Result<(), String> {
    state.cancel.store(true, Ordering::SeqCst);
    let removed = {
        let mut photos = state.photos.lock().map_err(|_| lock_error())?;
        let items = std::mem::take(&mut *photos);
        save_library(&state.data_dir, &items[..0])?;
        items
    };
    for photo in &removed {
        cleanup_working_files(&state.previews_dir, photo);
    }
    // Sweep any orphaned working files as well (never touches exported files).
    for dir in [&state.previews_dir, &state.originals_dir, &state.references_dir] {
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file() {
                    let _ = fs::remove_file(path);
                }
            }
        }
    }
    Ok(())
}

fn ensure_before_preview(state: &AppState, photo: &Photo) -> Result<(), String> {
    let files = preview_files(&state.previews_dir, &photo.id);
    if files.before_full.is_file() && files.before_thumb.is_file() {
        return Ok(());
    }
    // stored_path may be a regular image or the untouched RAW working copy.
    let img = load_input_normalized(Path::new(&photo.stored_path))?;
    save_preview_pair(&state.previews_dir, &photo.id, "before", &img)
}

/// Regenerate the result previews from the exported file if they were removed.
fn ensure_after_preview(state: &AppState, photo: &Photo) -> Result<(), String> {
    let files = preview_files(&state.previews_dir, &photo.id);
    if files.after_full.is_file() && files.after_thumb.is_file() {
        return Ok(());
    }
    let Some(output_path) = photo.output_path.as_deref() else {
        return Ok(());
    };
    let path = Path::new(output_path);
    if !path.is_file() {
        return Err("成片文件不存在，可能已被移动或删除。".to_string());
    }
    let img = load_normalized(path)?;
    save_preview_pair(&state.previews_dir, &photo.id, "after", &img)
}

#[tauri::command]
pub async fn get_photo_preview(
    id: String,
    state: State<'_, AppState>,
) -> Result<PhotoPreview, String> {
    let photo = {
        let photos = state.photos.lock().map_err(|_| lock_error())?;
        photos
            .iter()
            .find(|p| p.id == id)
            .cloned()
            .ok_or_else(|| "照片不在队列中，可能已被移除。".to_string())?
    };
    ensure_before_preview(&state, &photo)?;
    if photo.output_path.is_some() {
        // Best-effort: an absent exported file only hides the "after" preview,
        // the original preview and retouch flow still work.
        let _ = ensure_after_preview(&state, &photo);
    }
    let files = preview_files(&state.previews_dir, &photo.id);
    let before_bytes = fs::read(&files.before_full).map_err(|e| format!("无法读取原图预览: {e}"))?;
    let before = data_url_jpeg(&before_bytes);
    let after = if photo.output_path.is_some() {
        fs::read(&files.after_full).ok().map(|bytes| data_url_jpeg(&bytes))
    } else {
        None
    };
    Ok(PhotoPreview { before, after })
}

#[tauri::command]
pub fn begin_batch(state: State<'_, AppState>) -> Result<(), String> {
    state.cancel.store(false, Ordering::SeqCst);
    Ok(())
}

#[tauri::command]
pub fn cancel_batch(state: State<'_, AppState>) -> Result<(), String> {
    state.cancel.store(true, Ordering::SeqCst);
    Ok(())
}

/// Encode the upload copy. For Bailian an explicit byte limit is enforced by
/// progressively scaling down to 3072px / 2048px and lowering JPEG quality.
fn encode_upload(
    img: &DynamicImage,
    limit_bytes: Option<usize>,
) -> Result<(Vec<u8>, u32, u32), String> {
    let mut candidate = img.clone();
    let mut quality = 95u8;
    loop {
        let bytes = encode_jpeg(&candidate, quality)?;
        let fits = limit_bytes.map(|limit| bytes.len() <= limit).unwrap_or(true);
        if fits {
            return Ok((bytes, candidate.width(), candidate.height()));
        }
        let max_edge = candidate.width().max(candidate.height());
        if max_edge > 3072 {
            candidate = fit_within(candidate.clone(), 3072);
            continue;
        }
        if quality > 85 {
            quality = quality.saturating_sub(5).max(85);
            continue;
        }
        if max_edge > 2048 {
            candidate = fit_within(candidate.clone(), 2048);
            quality = 90;
            continue;
        }
        return Err(
            "上传图片压缩后仍超过百炼 10 MB 限制，请降低「发送给模型的长边」后重试。".to_string(),
        );
    }
}

fn unique_export_path(
    out_dir: &Path,
    stem: &str,
    slug: &str,
    stamp: &str,
    ext: &str,
    candidate_index: usize,
    candidate_count: usize,
) -> PathBuf {
    let base = if candidate_count > 1 {
        format!("{stem}_CosRelight_{slug}_{stamp}_{}", candidate_index + 1)
    } else {
        format!("{stem}_CosRelight_{slug}_{stamp}")
    };
    let mut path = out_dir.join(format!("{base}.{ext}"));
    let mut counter = 2;
    while path.exists() {
        path = out_dir.join(format!("{base}_{counter}.{ext}"));
        counter += 1;
    }
    path
}

fn render_output_candidate(
    bytes: &[u8],
    cfg: &Config,
    target_w: u32,
    target_h: u32,
) -> Result<(DynamicImage, u32, u32, u32, u32), String> {
    let raw_output = load_from_bytes(bytes)?;
    let (raw_w, raw_h) = (raw_output.width(), raw_output.height());
    let (mut output, _) = crop_to_ratio(raw_output, target_w, target_h, "center");
    output = match cfg.export_size.as_str() {
        "original" => {
            if output.width() != target_w || output.height() != target_h {
                output.resize_exact(target_w, target_h, FilterType::Lanczos3)
            } else {
                output
            }
        }
        "2k" => resize_long_edge(output, 2048),
        "3k" => resize_long_edge(output, 3072),
        _ => output,
    };
    let (out_w, out_h) = (output.width(), output.height());
    Ok((output, out_w, out_h, raw_w, raw_h))
}

#[allow(clippy::too_many_arguments)]
async fn run_retouch(
    app: &AppHandle,
    state: &AppState,
    cfg: &Config,
    api_key: &str,
    preset: &Preset,
    custom_prompt: &str,
    aspect: &str,
    focus: &str,
    highp_variant: &str,
    zoom_subject: bool,
    output_count: usize,
    photo: &Photo,
) -> Result<Photo, String> {
    let started = Instant::now();
    let is_highp = preset.id == "highp";
    let is_bailian = cfg.provider == PROVIDER_BAILIAN;
    let output_count = output_count.clamp(1, MAX_OUTPUT_COUNT as usize);
    let variant_note = if is_highp {
        format!(" · 高P方向：{}", presets::highp_variant_label(highp_variant))
    } else {
        String::new()
    };
    let zoom_note = if zoom_subject { " · 拉近人物" } else { "" };
    let aspect_label = if aspect == "original" {
        "原幅".to_string()
    } else {
        aspect.to_string()
    };

    // 1. Decode the working copy (RAW files are developed here), apply
    //    orientation and pre-crop to the chosen aspect so before/after share one
    //    frame (same-crop comparison). The optional subject zoom then crops a
    //    further 85% window to make the person larger.
    let source = load_input_normalized(Path::new(&photo.stored_path))?;
    let (src_w, src_h) = (source.width(), source.height());
    let (aspect_framed, _) = crop_to_aspect(source, aspect, focus);
    let (framed, zoom_applied) = if zoom_subject {
        (crop_subject_zoom(aspect_framed, focus), true)
    } else {
        (aspect_framed, false)
    };
    let (target_w, target_h) = (framed.width(), framed.height());
    if target_w < 32 || target_h < 32 {
        return Err("裁切后的画面过小，请换一个画幅比例或关闭拉近人物。".to_string());
    }

    let api_input = fit_within(framed.clone(), cfg.input_edge);
    let limit = if is_bailian {
        Some(bailian::MAX_INPUT_BYTES)
    } else {
        None
    };
    let (input_jpeg, api_w, api_h) = encode_upload(&api_input, limit)?;

    // Optional style reference: decoded from the stored normalized copy, fitted
    // to the upload edge and encoded as its own JPEG. It is never cropped with
    // the source and never affects the before/after comparison framing.
    let reference = match photo.reference_path.as_deref().filter(|path| !path.is_empty()) {
        Some(path) => {
            let ref_path = Path::new(path);
            if !ref_path.is_file() {
                return Err("参考图文件不存在，请移除参考图或重新选择。".to_string());
            }
            let ref_img = load_normalized(ref_path).map_err(|e| format!("无法读取参考图：{e}"))?;
            let ref_fit = fit_within(ref_img, cfg.input_edge);
            let (ref_jpeg, ref_w, ref_h) = encode_upload(&ref_fit, limit)
                .map_err(|e| format!("参考图无法压缩上传：{e}"))?;
            Some((ref_jpeg, ref_w, ref_h))
        }
        None => None,
    };
    let has_reference = reference.is_some();
    let reference_name = if has_reference {
        let name = photo.reference_name.trim();
        if name.is_empty() {
            "参考图".to_string()
        } else {
            name.to_string()
        }
    } else {
        String::new()
    };
    let reference_jpeg: Option<&[u8]> = reference.as_ref().map(|(bytes, _, _)| bytes.as_slice());
    let prompt = if is_bailian {
        presets::build_bailian_prompt(
            preset,
            custom_prompt,
            aspect,
            highp_variant,
            zoom_subject,
            has_reference,
        )
    } else {
        let mut text =
            presets::build_prompt_with_reference(preset, custom_prompt, aspect, highp_variant, has_reference);
        if zoom_subject {
            text.push_str(presets::SUBJECT_ZOOM_PROMPT_EN);
        }
        text
    };
    let ref_note = if has_reference { " · 参考图" } else { "" };
    let size = request_size(aspect, target_w, target_h);
    let active_model = cfg.active_model().to_string();
    let provider = provider_label(&cfg.provider);
    let protocol_text = if is_bailian {
        "百炼多模态生成"
    } else {
        protocol_display(&cfg.protocol)
    };
    let zoom_detail = if zoom_applied {
        " → 主体拉近（裁至 85%）"
    } else {
        ""
    };
    let reference_detail = match reference.as_ref() {
        Some((ref_jpeg, ref_w, ref_h)) => format!(
            " · 参考图「{}」（仅风格参考，上传 {ref_w}×{ref_h} · {:.0} KB）",
            preview_chars(&reference_name, 40),
            ref_jpeg.len() as f64 / 1024.0
        ),
        None => String::new(),
    };

    logging::emit(
        app,
        &state.data_dir,
        "info",
        "start",
        Some(photo),
        format!(
            "开始精修 · {}{}{}{} · {} 张候选",
            preset.name, variant_note, zoom_note, ref_note, output_count
        ),
        Some(format!(
            "原片 {src_w}×{src_h}{zoom_detail} → 送修 {aspect_label} {target_w}×{target_h} · 上传副本 {api_w}×{api_h}（{:.0} KB）{reference_detail} · 导出 {}/{} · 平台 {} · 模型 {} · 协议 {}",
            input_jpeg.len() as f64 / 1024.0,
            cfg.export_format.to_uppercase(),
            export_size_display(&cfg.export_size),
            provider,
            active_model,
            protocol_text,
        )),
    );
    let contract_name = if is_highp {
        if highp_variant == "unlimited" {
            "高P · 无底线美颜契约"
        } else {
            "高P · CG 电影感契约（严格身份保真）"
        }
    } else {
        "保真契约"
    };
    logging::emit(
        app,
        &state.data_dir,
        "info",
        "prompt",
        Some(photo),
        format!("提示词已编译 · {} 字符", prompt.chars().count()),
        Some(format!(
            "方案：{}{}{}{} · 规则：{} · 平台：{} · 补充要求：{} 字符\n{}",
            preset.name,
            variant_note,
            zoom_note,
            ref_note,
            contract_name,
            provider,
            custom_prompt.chars().count(),
            preview_chars(&prompt, 320),
        )),
    );

    // 2. Call the selected provider (New API or Alibaba Cloud Bailian) for the
    //    requested number of candidate images. Protocol-layer steps are streamed
    //    through `trace` into the persisted interaction log and live HUD.
    let client = newapi::build_client(cfg.request_timeout_secs)?;
    let trace_app = app.clone();
    let trace_data_dir = state.data_dir.clone();
    let trace_photo = photo.clone();
    let trace = move |event: TraceEvent| {
        logging::emit(
            &trace_app,
            &trace_data_dir,
            event.level,
            event.stage,
            Some(&trace_photo),
            event.message,
            event.detail,
        );
    };
    let generated_images = if is_bailian {
        let endpoint = cfg.bailian_endpoint();
        bailian::generate_retouch_candidates(
            &client,
            bailian::BailianCallContext {
                endpoint: &endpoint,
                api_key,
                model: &cfg.bailian_model,
                prompt: &prompt,
                size,
                image_jpeg: &input_jpeg,
                reference_jpeg,
                cancel: &state.cancel,
                trace: &trace,
            },
            output_count,
        )
        .await?
    } else {
        let root = cfg.api_root();
        newapi::generate_retouch_candidates(
            &client,
            CallContext {
                root: &root,
                api_key,
                model: &cfg.model,
                protocol: &cfg.protocol,
                prompt: &prompt,
                size,
                image_jpeg: &input_jpeg,
                reference_jpeg,
                cancel: &state.cancel,
                trace: &trace,
            },
            output_count,
        )
        .await?
    };
    if generated_images.is_empty() {
        return Err("模型没有返回任何图片，请检查模型与网关设置后重试。".to_string());
    }
    let protocol_used = generated_images
        .first()
        .map(|g| g.protocol.clone())
        .unwrap_or_else(|| "images".to_string());
    let actual_protocol = generated_protocol_display(&protocol_used);
    let returned_kb: f64 = generated_images
        .iter()
        .map(|g| g.bytes.len() as f64)
        .sum::<f64>()
        / 1024.0;

    logging::emit(
        app,
        &state.data_dir,
        "info",
        "result",
        Some(photo),
        format!(
            "模型返回 {} 张候选图片已接收，开始整理成片",
            generated_images.len()
        ),
        Some(format!(
            "实际协议：{} · 返回候选 {} 张 · 共 {:.0} KB · 目标画幅 {} · 导出 {}/{}",
            actual_protocol,
            generated_images.len(),
            returned_kb,
            aspect_label,
            cfg.export_format.to_uppercase(),
            export_size_display(&cfg.export_size),
        )),
    );

    // 3. Normalise geometry, export every valid candidate and keep them in the
    //    candidate list. Originals are never modified.
    let out_dir = PathBuf::from(&cfg.output_dir);
    fs::create_dir_all(&out_dir)
        .map_err(|e| format!("无法创建成片目录 {}: {e}", out_dir.display()))?;
    let stamp = Local::now().format("%Y%m%d_%H%M%S").to_string();
    let stem = sanitize_stem(&photo.name);
    let ext = if cfg.export_format == "png" { "png" } else { "jpg" };
    clear_candidate_thumbs(&state.previews_dir, &photo.id);
    let mut built: Vec<(PathBuf, DynamicImage, u32, u32, u32, u32)> = Vec::new();
    let mut render_errors: Vec<String> = Vec::new();
    let requested_count = generated_images.len();
    for (index, generated) in generated_images.iter().enumerate() {
        match render_output_candidate(&generated.bytes, cfg, target_w, target_h) {
            Ok((output, out_w, out_h, raw_w, raw_h)) => {
                let output_path = unique_export_path(
                    &out_dir,
                    &stem,
                    &preset.slug,
                    &stamp,
                    ext,
                    index,
                    requested_count,
                );
                if let Err(error) = save_export(&output, &output_path, ext, cfg.jpeg_quality) {
                    render_errors.push(format!("候选 {}/{}：{error}", index + 1, requested_count));
                    continue;
                }
                let _ = save_candidate_thumb(&state.previews_dir, &photo.id, built.len(), &output);
                built.push((output_path, output, out_w, out_h, raw_w, raw_h));
            }
            Err(error) => {
                render_errors.push(format!("候选 {}/{}：{error}", index + 1, requested_count));
            }
        }
    }
    if built.is_empty() {
        return Err(format!(
            "模型返回的图片无法整理为有效成片。{}",
            render_errors.join("；")
        ));
    }
    if !render_errors.is_empty() {
        logging::emit(
            app,
            &state.data_dir,
            "warn",
            "candidate",
            Some(photo),
            format!("已保留 {} 张有效候选成片，其余返回图片无法整理", built.len()),
            Some(render_errors.join("；")),
        );
    }
    let candidate_total = built.len();
    for (index, (output_path, _, out_w, out_h, _, _)) in built.iter().enumerate() {
        let file_name = output_path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "output".to_string());
        let file_kb = fs::metadata(output_path)
            .map(|m| m.len() as f64 / 1024.0)
            .unwrap_or(0.0);
        let message = if candidate_total > 1 {
            format!("成片候选 {}/{} 已保存：{file_name}", index + 1, candidate_total)
        } else {
            format!("成片已保存：{file_name}")
        };
        logging::emit(
            app,
            &state.data_dir,
            "success",
            "save",
            Some(photo),
            message,
            Some(format!(
                "成片 {out_w}×{out_h} · {} · {:.0} KB · 候选 {}/{} · 已写入成片目录（不覆盖原片）",
                ext.to_uppercase(),
                file_kb,
                index + 1,
                candidate_total,
            )),
        );
    }

    // 4. Refresh previews: "before" is the same-crop source (including zoom),
    //    "after" is the first/selected candidate.
    let (first_path, first_output, first_w, first_h, _, _) = &built[0];
    save_preview_pair(&state.previews_dir, &photo.id, "before", &framed)?;
    save_preview_pair(&state.previews_dir, &photo.id, "after", first_output)?;

    let duration_ms = started.elapsed().as_millis() as u64;
    let edited_at = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    let mut candidates: Vec<PhotoCandidate> = Vec::new();
    let mut new_versions: Vec<PhotoVersion> = Vec::new();
    for (output_path, _, out_w, out_h, _, _) in &built {
        let output_path_string = output_path.to_string_lossy().into_owned();
        candidates.push(PhotoCandidate {
            output_path: output_path_string.clone(),
            width: *out_w,
            height: *out_h,
            duration_ms,
            thumb: None,
        });
        new_versions.push(PhotoVersion {
            output_path: output_path_string,
            edited_at: edited_at.clone(),
            preset_id: preset.id.clone(),
            aspect: aspect.to_string(),
            width: *out_w,
            height: *out_h,
            duration_ms,
            model: active_model.clone(),
            protocol: protocol_used.clone(),
            prompt: prompt.clone(),
            reference_name: reference_name.clone(),
        });
    }

    let mut updated = photo.clone();
    updated.status = PhotoStatus::Done;
    updated.error = None;
    updated.preset_id = preset.id.clone();
    updated.custom_prompt = custom_prompt.to_string();
    updated.aspect = aspect.to_string();
    updated.crop_focus = focus.to_string();
    updated.highp_variant = clean_highp_variant(highp_variant);
    updated.zoom_subject = zoom_subject;
    updated.output_count = output_count as u8;
    updated.prompt_used = Some(prompt.clone());
    updated.output_path = Some(first_path.to_string_lossy().into_owned());
    updated.output_width = Some(*first_w);
    updated.output_height = Some(*first_h);
    updated.edited_at = Some(edited_at);
    updated.duration_ms = Some(duration_ms);
    updated.model_used = Some(active_model.clone());
    updated.protocol_used = Some(protocol_used);
    updated.candidates = candidates;
    updated.selected_candidate = 0;
    updated.versions.extend(new_versions);
    attach_candidate_thumbs(&state.previews_dir, &mut updated);
    attach_all_previews(&state.previews_dir, &mut updated);
    logging::emit(
        app,
        &state.data_dir,
        "success",
        "done",
        Some(photo),
        format!("精修完成 · 总耗时 {:.1}s", duration_ms as f64 / 1000.0),
        Some(format!(
            "方案：{}{}{}{} · 平台：{} · 模型：{} · 实际协议：{} · 候选 {candidate_total} 张（已选 1/{candidate_total}） · 当前成片 {first_w}×{first_h} · 历史版本：{}",
            preset.name,
            variant_note,
            zoom_note,
            ref_note,
            provider,
            active_model,
            actual_protocol,
            updated.versions.len(),
        )),
    );
    Ok(updated)
}

#[tauri::command]
pub async fn retouch_photo(
    req: RetouchRequest,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<Photo, String> {
    let cfg = lock_config(&state)?;
    let is_bailian = cfg.provider == PROVIDER_BAILIAN;
    if is_bailian {
        if cfg.bailian_endpoint().is_empty() {
            return Err("请先在设置中填写阿里云百炼服务地址。".to_string());
        }
        if cfg.bailian_model.trim().is_empty() {
            return Err("请先在设置中选择百炼修图模型。".to_string());
        }
    } else {
        if cfg.api_root().is_empty() {
            return Err("请先在设置中填写 New API Base URL。".to_string());
        }
        if cfg.model.trim().is_empty() {
            return Err("请先在设置中选择修图模型。".to_string());
        }
    }
    let api_key = config::effective_api_key(&cfg).unwrap_or_default();
    if api_key.is_empty() {
        return Err(if is_bailian {
            "请先在设置中填写阿里云百炼 API Key。".to_string()
        } else {
            "请先在设置中填写 New API API Key。".to_string()
        });
    }
    let preset = presets::preset_by_id(&req.preset_id)
        .ok_or_else(|| format!("未知的修图方案: {}", req.preset_id))?;
    let aspect = if req.aspect == "original" || parse_aspect(&req.aspect).is_some() {
        req.aspect.clone()
    } else {
        "original".to_string()
    };
    let focus = match req.crop_focus.as_str() {
        "top" => "top".to_string(),
        "bottom" => "bottom".to_string(),
        _ => "center".to_string(),
    };
    let highp_variant = clean_highp_variant(&req.highp_variant);
    let custom_prompt = clean_prompt(&req.custom_prompt);
    let zoom_subject = req.zoom_subject;
    let output_count = clamp_output_count(req.output_count) as usize;

    // Mark the item as processing and persist the chosen options before the
    // (potentially long) network call. The guard is dropped before awaiting.
    let snapshot = {
        let mut photos = state.photos.lock().map_err(|_| lock_error())?;
        let photo = photos
            .iter_mut()
            .find(|p| p.id == req.photo_id)
            .ok_or_else(|| "照片不在队列中，可能已被移除。".to_string())?;
        if photo.status == PhotoStatus::Processing {
            return Err("这张照片正在处理中，请稍候。".to_string());
        }
        photo.status = PhotoStatus::Processing;
        photo.error = None;
        photo.preset_id = preset.id.clone();
        photo.custom_prompt = custom_prompt.clone();
        photo.aspect = aspect.clone();
        photo.crop_focus = focus.clone();
        photo.highp_variant = highp_variant.clone();
        photo.zoom_subject = zoom_subject;
        photo.output_count = output_count as u8;
        let snapshot = photo.clone();
        let _ = save_library(&state.data_dir, &photos);
        snapshot
    };

    let state_ref: &AppState = &state;
    let result = run_retouch(
        &app,
        state_ref,
        &cfg,
        &api_key,
        &preset,
        &custom_prompt,
        &aspect,
        &focus,
        &highp_variant,
        zoom_subject,
        output_count,
        &snapshot,
    )
    .await;

    match result {
        Ok(updated) => {
            {
                let mut photos = state.photos.lock().map_err(|_| lock_error())?;
                if let Some(slot) = photos.iter_mut().find(|p| p.id == req.photo_id) {
                    *slot = updated.clone();
                } else {
                    return Err("照片在精修期间被移除，成片文件已写入成片目录。".to_string());
                }
                save_library(&state.data_dir, &photos)?;
            }
            Ok(updated)
        }
        Err(message) => {
            if message == CANCELLED_MARKER {
                logging::emit(
                    &app,
                    &state.data_dir,
                    "warn",
                    "cancel",
                    Some(&snapshot),
                    format!("已停止 · {}", snapshot.name),
                    Some("在途请求已中止，本张照片恢复为待修状态，未生成成片。".to_string()),
                );
            } else {
                logging::emit(
                    &app,
                    &state.data_dir,
                    "error",
                    "error",
                    Some(&snapshot),
                    format!("精修失败 · {}", snapshot.name),
                    Some(message.clone()),
                );
            }
            if let Ok(mut photos) = state.photos.lock() {
                if let Some(slot) = photos.iter_mut().find(|p| p.id == req.photo_id) {
                    if message == CANCELLED_MARKER {
                        slot.status = PhotoStatus::Pending;
                        slot.error = None;
                    } else {
                        slot.status = PhotoStatus::Failed;
                        slot.error = Some(message.clone());
                    }
                }
                let _ = save_library(&state.data_dir, &photos);
            }
            Err(message)
        }
    }
}

/// Switch the selected candidate for a photo, refresh the after preview (and
/// gallery thumbnail) and persist the choice. Used by the candidate strip in
/// the studio view.
#[tauri::command]
pub fn select_candidate(
    id: String,
    index: usize,
    state: State<'_, AppState>,
) -> Result<Photo, String> {
    let mut photos = state.photos.lock().map_err(|_| lock_error())?;
    let photo = photos
        .iter_mut()
        .find(|p| p.id == id)
        .ok_or_else(|| "照片不在队列中，可能已被移除。".to_string())?;
    if photo.status == PhotoStatus::Processing {
        return Err("这张照片正在处理中，请稍候再切换候选成片。".to_string());
    }
    let candidate = photo
        .candidates
        .get(index)
        .cloned()
        .ok_or_else(|| "候选成片不存在，请重新精修。".to_string())?;
    let path = PathBuf::from(&candidate.output_path);
    if !path.is_file() {
        return Err("候选成片文件不存在，可能已被移动或删除。".to_string());
    }
    let img = load_normalized(&path)?;
    save_preview_pair(&state.previews_dir, &photo.id, "after", &img)?;
    photo.selected_candidate = index;
    photo.output_path = Some(candidate.output_path);
    photo.output_width = Some(candidate.width);
    photo.output_height = Some(candidate.height);
    photo.duration_ms = Some(candidate.duration_ms);
    attach_candidate_thumbs(&state.previews_dir, photo);
    attach_all_previews(&state.previews_dir, photo);
    let updated = photo.clone();
    save_library(&state.data_dir, &photos)?;
    Ok(updated)
}

#[cfg(target_os = "android")]
fn reveal_in_explorer(_path: &Path) -> Result<(), String> {
    Err("Android 版成片保存在应用专属目录，请在「作品库」中查看，或连接电脑后到 Android/data/com.songxwn.cosrelight/files/Pictures/CosRelight 取出。".to_string())
}

#[cfg(target_os = "windows")]
fn reveal_in_explorer(path: &Path) -> Result<(), String> {
    use std::os::windows::process::CommandExt;

    let mut command = Command::new("explorer.exe");
    if path.is_file() {
        let normalized = path.to_string_lossy().replace('/', "\\");
        command.raw_arg(format!("/select,\"{normalized}\""));
    } else {
        command.arg(path);
    }
    command
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("无法打开资源管理器: {e}"))
}

#[cfg(not(any(target_os = "windows", target_os = "android")))]
fn reveal_in_explorer(path: &Path) -> Result<(), String> {
    let dir = if path.is_file() {
        path.parent().unwrap_or(path)
    } else {
        path
    };
    Command::new("xdg-open")
        .arg(dir)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("无法打开文件管理器: {e}"))
}

#[tauri::command]
pub fn open_output_dir(state: State<'_, AppState>) -> Result<(), String> {
    let cfg = lock_config(&state)?;
    let dir = PathBuf::from(&cfg.output_dir);
    fs::create_dir_all(&dir).map_err(|e| format!("无法创建成片目录 {}: {e}", dir.display()))?;
    reveal_in_explorer(&dir)
}

#[tauri::command]
pub fn open_file_location(path: String) -> Result<(), String> {
    let target = PathBuf::from(path.trim());
    if target.as_os_str().is_empty() {
        return Err("路径为空".to_string());
    }
    if !target.exists() {
        return Err("文件不存在，可能已被移动或删除。".to_string());
    }
    reveal_in_explorer(&target)
}

#[tauri::command]
pub fn clear_logs(state: State<'_, AppState>) -> Result<(), String> {
    logging::clear_logs(&state.data_dir)
}

#[tauri::command]
pub async fn check_github_update(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<crate::updater::UpdateInfo, String> {
    let client = newapi::build_client(45)?;
    match crate::updater::check_update(&client, env!("CARGO_PKG_VERSION")).await {
        Ok(info) => {
            if info.has_update {
                let asset_note = if info.can_auto_install {
                    format!(" · 安装包 {}", info.asset_name)
                } else {
                    " · 当前平台没有可自动安装的安装包".to_string()
                };
                logging::emit(
                    &app,
                    &state.data_dir,
                    "info",
                    "update",
                    None,
                    format!(
                        "发现新版本 v{}（当前 v{}）",
                        info.latest_version, info.current_version
                    ),
                    Some(format!("GitHub Release · 可一键自动更新{asset_note}")),
                );
            }
            Ok(info)
        }
        Err(error) => {
            logging::emit(
                &app,
                &state.data_dir,
                "warn",
                "update",
                None,
                "检查 GitHub 更新失败",
                Some(error.clone()),
            );
            Err(error)
        }
    }
}

#[tauri::command]
pub async fn download_and_install_update(
    version: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<crate::updater::UpdateInstallResult, String> {
    let client = newapi::build_client(300)?;
    logging::emit(
        &app,
        &state.data_dir,
        "info",
        "update",
        None,
        format!("开始下载 GitHub 更新 v{version}"),
        Some("从 GitHub Release 下载当前平台安装包，校验 SHA-256 后自动安装。".to_string()),
    );
    match crate::updater::download_and_install(&app, &client, &version).await {
        Ok(result) => {
            logging::emit(
                &app,
                &state.data_dir,
                "success",
                "update",
                None,
                format!("更新 v{} 已下载并校验，准备安装", result.version),
                Some(format!("安装包 {} · {}", result.asset_name, result.message)),
            );
            Ok(result)
        }
        Err(error) => {
            logging::emit(
                &app,
                &state.data_dir,
                "error",
                "update",
                None,
                format!("更新 v{version} 下载或安装失败"),
                Some(error.clone()),
            );
            Err(error)
        }
    }
}

#[tauri::command]
pub fn open_update_page(app: AppHandle, version: String) -> Result<(), String> {
    crate::updater::open_release_page(&app, &version)
}

/// Manually generate a configuration QR code (desktop → mobile transfer). The
/// SVG data URL embeds the saved API keys, so it is only created on demand and
/// never logged or persisted.
#[tauri::command]
pub fn generate_config_qr(
    state: State<'_, AppState>,
) -> Result<crate::config_qr::ConfigQrResult, String> {
    let cfg = lock_config(&state)?;
    crate::config_qr::generate_qr(&cfg)
}

/// Open the self-contained Android camera QR scanner (CameraX + ZXing, no
/// Google Play services) and resolve with the decoded text. The scanner handles
/// the CAMERA runtime permission itself; cancellation rejects with a friendly
/// "已取消扫码" message.
#[tauri::command]
pub async fn scan_qr(app: AppHandle) -> Result<String, String> {
    crate::qr_scanner::scan_qr(&app).await
}

/// Validate and import a scanned configuration QR payload on the phone. Only
/// connection/export preferences and non-empty API keys are applied; the local
/// output directory and any existing key not present in the QR are preserved.
#[tauri::command]
pub fn import_config_from_qr(
    payload: String,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<crate::models::PublicSettings, String> {
    let parsed = crate::config_qr::parse_payload(&payload)?;
    let mut cfg = state.config.lock().map_err(|_| lock_error())?;
    crate::config_qr::apply_payload(&mut cfg, &parsed)?;
    cfg.normalize(&state.default_output_dir);
    cfg.save(&state.data_dir)?;
    let public = cfg.public();
    drop(cfg);
    let provider_label = if public.provider == PROVIDER_BAILIAN {
        "阿里云百炼"
    } else {
        "New API"
    };
    logging::emit(
        &app,
        &state.data_dir,
        "success",
        "config",
        None,
        "已从二维码导入配置",
        Some(format!(
            "当前平台 {} · New API {} · 百炼 {}（登录密钥未写入日志）",
            provider_label,
            if public.has_api_key_newapi { "已配置" } else { "未配置" },
            if public.has_api_key_bailian { "已配置" } else { "未配置" },
        )),
    );
    Ok(public)
}
