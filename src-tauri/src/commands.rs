use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::Ordering;
use std::time::Instant;

use chrono::Local;
use image::imageops::FilterType;
use tauri::State;
use uuid::Uuid;

use crate::config::{self, Config};
use crate::image_ops::{
    crop_to_aspect, crop_to_ratio, data_url_jpeg, encode_jpeg, fit_within, is_supported_image,
    load_from_bytes, load_normalized, parse_aspect, request_size, resize_long_edge, save_export,
};
use crate::library::{
    attach_all_previews, attach_thumbs, cleanup_working_files, load_library, preview_files,
    save_library, save_preview_pair,
};
use crate::models::{
    Bootstrap, ImportFailure, ImportResult, Photo, PhotoOptions, PhotoPreview, PhotoStatus,
    PhotoVersion, Preset, RetouchRequest, SettingsInput, TestResult,
};
use crate::newapi::{self, CallContext, CANCELLED_MARKER};
use crate::presets;
use crate::AppState;

const MAX_CUSTOM_PROMPT_CHARS: usize = 1000;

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

#[tauri::command]
pub fn get_bootstrap(state: State<'_, AppState>) -> Result<Bootstrap, String> {
    let cfg = lock_config(&state)?;
    let has_key = config::has_api_key(&cfg);
    let settings = cfg.public(has_key);
    let mut photos = state.photos.lock().map_err(|_| lock_error())?.clone();
    for photo in photos.iter_mut() {
        attach_thumbs(&state.previews_dir, photo);
    }
    Ok(Bootstrap {
        version: env!("CARGO_PKG_VERSION").to_string(),
        settings,
        presets: presets::all(),
        library: photos,
    })
}

#[tauri::command]
pub fn save_settings(input: SettingsInput, state: State<'_, AppState>) -> Result<crate::models::PublicSettings, String> {
    let mut cfg = state.config.lock().map_err(|_| lock_error())?;
    cfg.apply_input(&input);
    cfg.normalize(&state.default_output_dir);

    if input.clear_api_key {
        config::clear_api_key(&mut cfg);
    } else if let Some(key) = input.api_key.as_deref().map(str::trim).filter(|k| !k.is_empty()) {
        config::store_api_key(&mut cfg, key);
    }

    cfg.save(&state.data_dir)?;
    let has_key = config::has_api_key(&cfg);
    Ok(cfg.public(has_key))
}

struct ResolvedConnection {
    root: String,
    api_key: String,
    config: Config,
}

/// Resolve connection fields from the settings form first, then from the
/// already-saved configuration. Used by the "test connection" and "fetch
/// models" buttons before the user commits the form.
fn resolve_connection(state: &AppState, input: &SettingsInput) -> Result<ResolvedConnection, String> {
    let config = lock_config(state)?;
    let base = if input.base_url.trim().is_empty() {
        config.base_url.clone()
    } else {
        input.base_url.clone()
    };
    let root = config::api_root_from_base(&base);
    if root.is_empty() {
        return Err("请先填写 New API 地址，例如 https://your-newapi.example.com".to_string());
    }
    let api_key = input
        .api_key
        .as_deref()
        .map(str::trim)
        .filter(|k| !k.is_empty())
        .map(|k| k.to_string())
        .or_else(|| config::effective_api_key(&config))
        .unwrap_or_default();
    if api_key.is_empty() {
        return Err("请先填写 API Key（sk-...）".to_string());
    }
    Ok(ResolvedConnection {
        root,
        api_key,
        config,
    })
}

#[tauri::command]
pub async fn test_connection(
    input: SettingsInput,
    state: State<'_, AppState>,
) -> Result<TestResult, String> {
    let resolved = resolve_connection(&state, &input)?;
    let model = if input.model.trim().is_empty() {
        resolved.config.model.clone()
    } else {
        input.model.trim().to_string()
    };
    let client = newapi::build_client(resolved.config.request_timeout_secs.min(45).max(20))?;
    newapi::test_connection(&client, &resolved.root, &resolved.api_key, &model).await
}

#[tauri::command]
pub async fn list_models(
    input: SettingsInput,
    state: State<'_, AppState>,
) -> Result<Vec<String>, String> {
    let resolved = resolve_connection(&state, &input)?;
    let client = newapi::build_client(resolved.config.request_timeout_secs.min(45).max(20))?;
    newapi::list_models(&client, &resolved.root, &resolved.api_key).await
}

#[tauri::command]
pub fn pick_images() -> Vec<String> {
    rfd::FileDialog::new()
        .set_title("选择漫展原片（可多选）")
        .add_filter("图片文件", &["jpg", "jpeg", "png", "webp", "bmp", "tif", "tiff", "gif"])
        .pick_files()
        .map(|paths| {
            paths
                .into_iter()
                .map(|p| p.to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default()
}

#[tauri::command]
pub fn pick_output_dir() -> Option<String> {
    rfd::FileDialog::new()
        .set_title("选择成片保存目录")
        .pick_folder()
        .map(|p| p.to_string_lossy().into_owned())
}

fn import_one(state: &AppState, path: &Path) -> Result<Photo, String> {
    if !path.is_file() {
        return Err("文件不存在或已被移动".to_string());
    }
    if !is_supported_image(path) {
        return Err("不支持的格式，请使用 JPG / PNG / WebP / BMP / TIFF / GIF".to_string());
    }
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "photo".to_string());
    let img = load_normalized(path)?;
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

    for raw in paths {
        let path = PathBuf::from(&raw);
        let fallback_name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| raw.clone());
        match import_one(state_ref, &path) {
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
    let custom_prompt = clean_prompt(&options.custom_prompt);
    let wanted: HashSet<String> = ids.into_iter().collect();

    let mut photos = state.photos.lock().map_err(|_| lock_error())?;
    let mut changed = false;
    for photo in photos.iter_mut() {
        if wanted.contains(&photo.id) {
            photo.preset_id = preset_id.clone();
            photo.custom_prompt = custom_prompt.clone();
            photo.aspect = aspect.clone();
            photo.crop_focus = crop_focus.clone();
            changed = true;
        }
    }
    if changed {
        save_library(&state.data_dir, &photos)?;
    }
    Ok(())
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
                Some(photo)
            }
            None => None,
        }
    };
    if let Some(photo) = removed {
        cleanup_working_files(&state.previews_dir, &photo);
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
    for dir in [&state.previews_dir, &state.originals_dir] {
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
    let img = load_normalized(Path::new(&photo.stored_path))?;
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

#[allow(clippy::too_many_arguments)]
async fn run_retouch(
    state: &AppState,
    cfg: &Config,
    api_key: &str,
    preset: &Preset,
    custom_prompt: &str,
    aspect: &str,
    focus: &str,
    photo: &Photo,
) -> Result<Photo, String> {
    let started = Instant::now();

    // 1. Decode the working copy, apply EXIF orientation and pre-crop to the
    //    chosen aspect so before/after share one frame (same-crop comparison).
    let source = load_normalized(Path::new(&photo.stored_path))?;
    let (framed, _) = crop_to_aspect(source, aspect, focus);
    let (target_w, target_h) = (framed.width(), framed.height());
    if target_w < 32 || target_h < 32 {
        return Err("裁切后的画面过小，请换一个画幅比例。".to_string());
    }

    let api_input = fit_within(framed.clone(), cfg.input_edge);
    let input_jpeg = encode_jpeg(&api_input, 95)?;
    let prompt = presets::build_prompt(preset, custom_prompt, aspect);
    let size = request_size(aspect, target_w, target_h);
    let root = cfg.api_root();

    // 2. Call the external image model through New API.
    let client = newapi::build_client(cfg.request_timeout_secs)?;
    let generated = newapi::generate_retouch(
        &client,
        CallContext {
            root: &root,
            api_key,
            model: &cfg.model,
            protocol: &cfg.protocol,
            prompt: &prompt,
            size,
            image_jpeg: &input_jpeg,
            cancel: &state.cancel,
        },
    )
    .await?;

    // 3. Normalise geometry and apply the requested export size.
    let raw_output = load_from_bytes(&generated.bytes)?;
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

    // 4. Export the final file. Originals are never modified.
    let out_dir = PathBuf::from(&cfg.output_dir);
    fs::create_dir_all(&out_dir)
        .map_err(|e| format!("无法创建成片目录 {}: {e}", out_dir.display()))?;
    let stamp = Local::now().format("%Y%m%d_%H%M%S").to_string();
    let stem = sanitize_stem(&photo.name);
    let ext = if cfg.export_format == "png" { "png" } else { "jpg" };
    let mut output_path = out_dir.join(format!(
        "{stem}_CosRelight_{}_{}.{}",
        preset.slug, stamp, ext
    ));
    let mut counter = 2;
    while output_path.exists() {
        output_path = out_dir.join(format!(
            "{stem}_CosRelight_{}_{}_{}.{}",
            preset.slug, stamp, counter, ext
        ));
        counter += 1;
    }
    save_export(&output, &output_path, ext, cfg.jpeg_quality)?;

    // 5. Refresh previews: "before" is the same-crop source, "after" is the final.
    save_preview_pair(&state.previews_dir, &photo.id, "before", &framed)?;
    save_preview_pair(&state.previews_dir, &photo.id, "after", &output)?;

    let duration_ms = started.elapsed().as_millis() as u64;
    let edited_at = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    let output_path_string = output_path.to_string_lossy().into_owned();

    let mut updated = photo.clone();
    updated.status = PhotoStatus::Done;
    updated.error = None;
    updated.preset_id = preset.id.clone();
    updated.custom_prompt = custom_prompt.to_string();
    updated.aspect = aspect.to_string();
    updated.crop_focus = focus.to_string();
    updated.prompt_used = Some(prompt.clone());
    updated.output_path = Some(output_path_string.clone());
    updated.output_width = Some(out_w);
    updated.output_height = Some(out_h);
    updated.edited_at = Some(edited_at.clone());
    updated.duration_ms = Some(duration_ms);
    updated.model_used = Some(cfg.model.clone());
    updated.protocol_used = Some(generated.protocol.clone());
    updated.versions.push(PhotoVersion {
        output_path: output_path_string,
        edited_at,
        preset_id: preset.id.clone(),
        aspect: aspect.to_string(),
        width: out_w,
        height: out_h,
        duration_ms,
        model: cfg.model.clone(),
        protocol: generated.protocol,
        prompt,
    });
    attach_all_previews(&state.previews_dir, &mut updated);
    Ok(updated)
}

#[tauri::command]
pub async fn retouch_photo(
    req: RetouchRequest,
    state: State<'_, AppState>,
) -> Result<Photo, String> {
    let cfg = lock_config(&state)?;
    let root = cfg.api_root();
    if root.is_empty() {
        return Err("请先在设置中填写 New API Base URL。".to_string());
    }
    if cfg.model.trim().is_empty() {
        return Err("请先在设置中选择修图模型。".to_string());
    }
    let api_key = config::effective_api_key(&cfg).unwrap_or_default();
    if api_key.is_empty() {
        return Err("请先在设置中填写 New API API Key。".to_string());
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
    let custom_prompt = clean_prompt(&req.custom_prompt);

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
        let snapshot = photo.clone();
        let _ = save_library(&state.data_dir, &photos);
        snapshot
    };

    let state_ref: &AppState = &state;
    let result = run_retouch(
        state_ref,
        &cfg,
        &api_key,
        &preset,
        &custom_prompt,
        &aspect,
        &focus,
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

#[cfg(not(target_os = "windows"))]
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
