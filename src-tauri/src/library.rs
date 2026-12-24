use std::fs;
use std::path::{Path, PathBuf};

use image::DynamicImage;

use crate::image_ops::{preview_jpeg, read_jpeg_data_url, PREVIEW_EDGE, PREVIEW_QUALITY, THUMB_EDGE, THUMB_QUALITY};
use crate::models::{Photo, PhotoStatus};

#[derive(Debug, Clone)]
pub struct PreviewFiles {
    pub before_full: PathBuf,
    pub before_thumb: PathBuf,
    pub after_full: PathBuf,
    pub after_thumb: PathBuf,
}

pub fn preview_files(previews_dir: &Path, id: &str) -> PreviewFiles {
    PreviewFiles {
        before_full: previews_dir.join(format!("{id}_before_full.jpg")),
        before_thumb: previews_dir.join(format!("{id}_before_thumb.jpg")),
        after_full: previews_dir.join(format!("{id}_after_full.jpg")),
        after_thumb: previews_dir.join(format!("{id}_after_thumb.jpg")),
    }
}

fn library_path(data_dir: &Path) -> PathBuf {
    data_dir.join("library.json")
}

/// Load the queue, recovering gracefully from an interrupted "processing" state.
pub fn load_library(data_dir: &Path) -> Vec<Photo> {
    let path = library_path(data_dir);
    let mut photos: Vec<Photo> = fs::read(&path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Vec<Photo>>(&bytes).ok())
        .unwrap_or_default();
    for photo in photos.iter_mut() {
        // Preview payloads are transient, never restore stale ones from disk.
        photo.before_preview = None;
        photo.after_preview = None;
        if photo.status == PhotoStatus::Processing {
            photo.status = PhotoStatus::Pending;
            photo.error = Some("上次精修被意外中断，已恢复到待修状态，可重新开始。".to_string());
        }
    }
    photos
}

pub fn save_library(data_dir: &Path, photos: &[Photo]) -> Result<(), String> {
    fs::create_dir_all(data_dir).map_err(|e| format!("无法创建数据目录: {e}"))?;
    // Preview data URLs can be several hundred KB each and are rebuilt from the
    // JPEG preview files on demand, so they must never reach library.json.
    let persisted: Vec<Photo> = photos
        .iter()
        .map(|photo| {
            let mut copy = photo.clone();
            copy.before_thumb = None;
            copy.after_thumb = None;
            copy.before_preview = None;
            copy.after_preview = None;
            copy
        })
        .collect();
    let bytes = serde_json::to_vec_pretty(&persisted).map_err(|e| format!("队列序列化失败: {e}"))?;
    fs::write(library_path(data_dir), bytes).map_err(|e| format!("无法保存队列: {e}"))
}

/// Attach the small thumbnails used by the filmstrip and gallery.
pub fn attach_thumbs(previews_dir: &Path, photo: &mut Photo) {
    let files = preview_files(previews_dir, &photo.id);
    photo.before_thumb = read_jpeg_data_url(&files.before_thumb);
    photo.after_thumb = if photo.output_path.is_some() {
        read_jpeg_data_url(&files.after_thumb)
    } else {
        None
    };
}

/// Attach both thumbnails and large previews.
pub fn attach_all_previews(previews_dir: &Path, photo: &mut Photo) {
    let files = preview_files(previews_dir, &photo.id);
    photo.before_thumb = read_jpeg_data_url(&files.before_thumb);
    photo.after_thumb = read_jpeg_data_url(&files.after_thumb);
    photo.before_preview = read_jpeg_data_url(&files.before_full);
    photo.after_preview = read_jpeg_data_url(&files.after_full);
}

/// Write the 1600px and 480px JPEG previews for a stage (`before` / `after`).
pub fn save_preview_pair(
    previews_dir: &Path,
    id: &str,
    stage: &str,
    img: &DynamicImage,
) -> Result<(), String> {
    fs::create_dir_all(previews_dir).map_err(|e| format!("无法创建预览目录: {e}"))?;
    let files = preview_files(previews_dir, id);
    let (full_path, thumb_path) = if stage == "after" {
        (files.after_full, files.after_thumb)
    } else {
        (files.before_full, files.before_thumb)
    };
    let full = preview_jpeg(img, PREVIEW_EDGE, PREVIEW_QUALITY)?;
    let thumb = preview_jpeg(img, THUMB_EDGE, THUMB_QUALITY)?;
    fs::write(&full_path, full).map_err(|e| format!("无法写入预览图: {e}"))?;
    fs::write(&thumb_path, thumb).map_err(|e| format!("无法写入缩略图: {e}"))?;
    Ok(())
}

/// Remove only the working copies of a photo. Exported final files in the
/// user's output directory are never touched.
pub fn cleanup_working_files(previews_dir: &Path, photo: &Photo) {
    let files = preview_files(previews_dir, &photo.id);
    for path in [
        PathBuf::from(&photo.stored_path),
        files.before_full,
        files.before_thumb,
        files.after_full,
        files.after_thumb,
    ] {
        if path.is_file() {
            let _ = fs::remove_file(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_payloads_reach_the_webview_but_never_library_json() {
        let dir = std::env::temp_dir().join(format!("cosrelight-lib-test-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let mut photo = Photo::new("id-1".into(), "cos.jpg".into(), "src".into(), "stored".into());
        photo.before_thumb = Some("data:image/jpeg;base64,AAAA".into());
        photo.before_preview = Some("data:image/jpeg;base64,BBBB".into());
        photo.after_preview = Some("data:image/jpeg;base64,CCCC".into());

        // Tauri serializes this value straight to the webview.
        let frontend = serde_json::to_value(&photo).unwrap();
        assert_eq!(frontend.get("beforeThumb").and_then(|v| v.as_str()), Some("data:image/jpeg;base64,AAAA"));
        assert_eq!(frontend.get("afterPreview").and_then(|v| v.as_str()), Some("data:image/jpeg;base64,CCCC"));

        save_library(&dir, &[photo.clone()]).unwrap();
        let raw = fs::read_to_string(dir.join("library.json")).unwrap();
        assert!(!raw.contains("data:image"));
        assert!(raw.contains("cos.jpg"));

        let loaded = load_library(&dir);
        assert_eq!(loaded.len(), 1);
        assert!(loaded[0].before_thumb.is_none());
        assert!(loaded[0].after_preview.is_none());
        let _ = fs::remove_dir_all(&dir);
    }
}
