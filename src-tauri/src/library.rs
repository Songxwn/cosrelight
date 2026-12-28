use std::fs;
use std::path::{Path, PathBuf};

use image::DynamicImage;

use crate::image_ops::{preview_jpeg, read_jpeg_data_url, PREVIEW_EDGE, PREVIEW_QUALITY, THUMB_EDGE, THUMB_QUALITY};
use crate::models::{Photo, PhotoStatus, MAX_OUTPUT_COUNT};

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
        photo.reference_thumb = None;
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
            copy.reference_thumb = None;
            for candidate in copy.candidates.iter_mut() {
                candidate.thumb = None;
            }
            copy
        })
        .collect();
    let bytes = serde_json::to_vec_pretty(&persisted).map_err(|e| format!("队列序列化失败: {e}"))?;
    fs::write(library_path(data_dir), bytes).map_err(|e| format!("无法保存队列: {e}"))
}

/// Thumbnail path for a stored reference image. Keyed by the reference blob's
/// file stem so photos that share a synced reference also share one thumbnail.
pub fn reference_thumb_path(previews_dir: &Path, reference_path: &str) -> PathBuf {
    let stem = Path::new(reference_path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("reference");
    previews_dir.join(format!("reference_{stem}_thumb.jpg"))
}

/// Save the small thumbnail shown in the inspector's reference card.
pub fn save_reference_thumb(
    previews_dir: &Path,
    reference_path: &str,
    img: &DynamicImage,
) -> Result<(), String> {
    fs::create_dir_all(previews_dir).map_err(|e| format!("无法创建参考图缩略图目录: {e}"))?;
    let bytes = preview_jpeg(img, THUMB_EDGE, THUMB_QUALITY)?;
    fs::write(reference_thumb_path(previews_dir, reference_path), bytes)
        .map_err(|e| format!("无法写入参考图缩略图: {e}"))
}

/// Attach the reference thumbnail data URL when a reference is present.
pub fn attach_reference_thumb(previews_dir: &Path, photo: &mut Photo) {
    photo.reference_thumb = photo
        .reference_path
        .as_deref()
        .filter(|path| !path.is_empty())
        .and_then(|path| read_jpeg_data_url(&reference_thumb_path(previews_dir, path)));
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
    attach_reference_thumb(previews_dir, photo);
}

/// Attach both thumbnails and large previews.
pub fn attach_all_previews(previews_dir: &Path, photo: &mut Photo) {
    let files = preview_files(previews_dir, &photo.id);
    photo.before_thumb = read_jpeg_data_url(&files.before_thumb);
    photo.after_thumb = read_jpeg_data_url(&files.after_thumb);
    photo.before_preview = read_jpeg_data_url(&files.before_full);
    photo.after_preview = read_jpeg_data_url(&files.after_full);
    attach_reference_thumb(previews_dir, photo);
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

pub fn candidate_thumb_path(previews_dir: &Path, id: &str, index: usize) -> PathBuf {
    previews_dir.join(format!("{id}_cand_{index}_thumb.jpg"))
}

/// Remove all candidate strip thumbnails for a photo (e.g. before a new run).
pub fn clear_candidate_thumbs(previews_dir: &Path, id: &str) {
    for index in 0..MAX_OUTPUT_COUNT as usize {
        let path = candidate_thumb_path(previews_dir, id, index);
        if path.is_file() {
            let _ = fs::remove_file(path);
        }
    }
}

/// Save the 480px thumbnail shown in the candidate output strip.
pub fn save_candidate_thumb(
    previews_dir: &Path,
    id: &str,
    index: usize,
    img: &DynamicImage,
) -> Result<(), String> {
    fs::create_dir_all(previews_dir).map_err(|e| format!("无法创建候选缩略图目录: {e}"))?;
    let bytes = preview_jpeg(img, THUMB_EDGE, THUMB_QUALITY)?;
    fs::write(candidate_thumb_path(previews_dir, id, index), bytes)
        .map_err(|e| format!("无法写入候选缩略图: {e}"))
}

/// Attach data URLs for candidate strip thumbnails to the candidate list.
pub fn attach_candidate_thumbs(previews_dir: &Path, photo: &mut Photo) {
    for (index, candidate) in photo.candidates.iter_mut().enumerate() {
        candidate.thumb = read_jpeg_data_url(&candidate_thumb_path(previews_dir, &photo.id, index));
    }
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
    for index in 0..MAX_OUTPUT_COUNT as usize {
        let path = candidate_thumb_path(previews_dir, &photo.id, index);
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
        photo.reference_path = Some("references/ref-1.jpg".into());
        photo.reference_name = "style.webp".into();
        photo.reference_width = 1024;
        photo.reference_height = 1536;
        photo.reference_thumb = Some("data:image/jpeg;base64,FFFF".into());
        photo.candidates.push(crate::models::PhotoCandidate {
            output_path: "out_1.jpg".into(),
            width: 1024,
            height: 1536,
            duration_ms: 1000,
            thumb: Some("data:image/jpeg;base64,DDDD".into()),
        });
        photo.candidates.push(crate::models::PhotoCandidate {
            output_path: "out_2.jpg".into(),
            width: 1024,
            height: 1536,
            duration_ms: 1000,
            thumb: Some("data:image/jpeg;base64,EEEE".into()),
        });

        // Tauri serializes this value straight to the webview.
        let frontend = serde_json::to_value(&photo).unwrap();
        assert_eq!(frontend.get("beforeThumb").and_then(|v| v.as_str()), Some("data:image/jpeg;base64,AAAA"));
        assert_eq!(frontend.get("afterPreview").and_then(|v| v.as_str()), Some("data:image/jpeg;base64,CCCC"));
        assert_eq!(frontend.get("referenceThumb").and_then(|v| v.as_str()), Some("data:image/jpeg;base64,FFFF"));

        save_library(&dir, &[photo.clone()]).unwrap();
        let raw = fs::read_to_string(dir.join("library.json")).unwrap();
        assert!(!raw.contains("data:image"));
        assert!(raw.contains("cos.jpg"));
        assert!(raw.contains("referencePath"));
        assert!(raw.contains("style.webp"));

        let loaded = load_library(&dir);
        assert_eq!(loaded.len(), 1);
        assert!(loaded[0].before_thumb.is_none());
        assert!(loaded[0].after_preview.is_none());
        assert!(loaded[0].reference_thumb.is_none());
        assert_eq!(loaded[0].reference_name, "style.webp");
        assert_eq!(loaded[0].reference_width, 1024);
        assert_eq!(loaded[0].reference_path.as_deref(), Some("references/ref-1.jpg"));
        assert_eq!(loaded[0].candidates.len(), 2);
        assert!(loaded[0].candidates.iter().all(|c| c.thumb.is_none()));
        assert_eq!(loaded[0].candidates[1].output_path, "out_2.jpg");
        let _ = fs::remove_dir_all(&dir);
    }
}
