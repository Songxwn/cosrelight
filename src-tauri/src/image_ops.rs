use std::fs::File;
use std::io::{BufReader, Cursor};
use std::path::Path;

use base64::engine::general_purpose::{STANDARD, STANDARD_NO_PAD, URL_SAFE, URL_SAFE_NO_PAD};
use base64::Engine as _;
use exif::{In, Reader as ExifReader, Tag};
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, ExtendedColorType, ImageFormat, ImageReader, Rgb, RgbImage};

pub const PREVIEW_EDGE: u32 = 1600;
pub const THUMB_EDGE: u32 = 480;
pub const PREVIEW_QUALITY: u8 = 86;
pub const THUMB_QUALITY: u8 = 82;

pub const SUPPORTED_EXTENSIONS: &[&str] = &[
    "jpg", "jpeg", "png", "webp", "bmp", "gif", "tif", "tiff",
];

pub fn is_supported_image(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| SUPPORTED_EXTENSIONS.contains(&e.to_lowercase().as_str()))
        .unwrap_or(false)
}

/// Read the EXIF orientation (1..=8) without failing on files that have no EXIF.
fn read_orientation(path: &Path) -> u32 {
    let Ok(file) = File::open(path) else {
        return 1;
    };
    let mut reader = BufReader::new(file);
    match ExifReader::new().read_from_container(&mut reader) {
        Ok(exif) => exif
            .get_field(Tag::Orientation, In::PRIMARY)
            .and_then(|field| field.value.get_uint(0))
            .unwrap_or(1),
        Err(_) => 1,
    }
}

/// Apply an EXIF orientation so portrait phone shots are upright for the model,
/// the preview and the exported file.
pub fn apply_orientation(img: DynamicImage, orientation: u32) -> DynamicImage {
    match orientation {
        2 => img.fliph(),
        3 => img.rotate180(),
        4 => img.flipv(),
        5 => img.rotate90().fliph(),
        6 => img.rotate90(),
        7 => img.rotate270().fliph(),
        8 => img.rotate270(),
        _ => img,
    }
}

/// Decode an image from disk and apply its EXIF orientation.
pub fn load_normalized(path: &Path) -> Result<DynamicImage, String> {
    let reader = ImageReader::open(path)
        .map_err(|e| format!("无法打开图片 {}: {e}", path.display()))?
        .with_guessed_format()
        .map_err(|e| format!("无法识别图片格式 {}: {e}", path.display()))?;
    let img = reader
        .decode()
        .map_err(|e| format!("无法解码图片 {}: {e}", path.display()))?;
    let orientation = read_orientation(path);
    Ok(apply_orientation(img, orientation))
}

/// Decode a model response (PNG / JPEG / WebP / ...) from memory.
pub fn load_from_bytes(bytes: &[u8]) -> Result<DynamicImage, String> {
    image::load_from_memory(bytes).map_err(|e| format!("模型返回的内容不是可识别的图片: {e}"))
}

/// JPEG has no alpha channel; flatten transparent PNGs onto white.
pub fn flatten_rgb(img: &DynamicImage) -> RgbImage {
    if !img.color().has_alpha() {
        return img.to_rgb8();
    }
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let mut out = RgbImage::new(w, h);
    for (x, y, p) in rgba.enumerate_pixels() {
        let a = p[3] as u32;
        let inv = 255 - a;
        out.put_pixel(
            x,
            y,
            Rgb([
                ((p[0] as u32 * a + 255 * inv) / 255) as u8,
                ((p[1] as u32 * a + 255 * inv) / 255) as u8,
                ((p[2] as u32 * a + 255 * inv) / 255) as u8,
            ]),
        );
    }
    out
}

/// Downscale so the longest edge is at most `max_edge`. Never upscales.
pub fn fit_within(img: DynamicImage, max_edge: u32) -> DynamicImage {
    if max_edge == 0 {
        return img;
    }
    let (w, h) = (img.width(), img.height());
    if w.max(h) <= max_edge {
        return img;
    }
    img.resize(max_edge, max_edge, FilterType::Lanczos3)
}

/// Resize so the longest edge equals `long_edge` (up- or downscaling).
pub fn resize_long_edge(img: DynamicImage, long_edge: u32) -> DynamicImage {
    if long_edge == 0 {
        return img;
    }
    let (w, h) = (img.width(), img.height());
    if w == 0 || h == 0 || w.max(h) == long_edge {
        return img;
    }
    let (nw, nh) = if w >= h {
        (
            long_edge,
            (((h as f64) * (long_edge as f64) / (w as f64)).round() as u32).max(1),
        )
    } else {
        (
            (((w as f64) * (long_edge as f64) / (h as f64)).round() as u32).max(1),
            long_edge,
        )
    };
    img.resize_exact(nw, nh, FilterType::Lanczos3)
}

pub fn encode_jpeg(img: &DynamicImage, quality: u8) -> Result<Vec<u8>, String> {
    let rgb = flatten_rgb(img);
    let (w, h) = rgb.dimensions();
    if w == 0 || h == 0 {
        return Err("图片尺寸为空".to_string());
    }
    let mut buf = Vec::with_capacity((w as usize * h as usize / 4).max(4096));
    let mut encoder = JpegEncoder::new_with_quality(&mut buf, quality.clamp(1, 100));
    encoder
        .encode(rgb.as_raw(), w, h, ExtendedColorType::Rgb8)
        .map_err(|e| format!("JPEG 编码失败: {e}"))?;
    Ok(buf)
}

pub fn encode_png(img: &DynamicImage) -> Result<Vec<u8>, String> {
    let mut cursor = Cursor::new(Vec::new());
    img.write_to(&mut cursor, ImageFormat::Png)
        .map_err(|e| format!("PNG 编码失败: {e}"))?;
    Ok(cursor.into_inner())
}

pub fn save_export(
    img: &DynamicImage,
    path: &Path,
    format: &str,
    jpeg_quality: u8,
) -> Result<(), String> {
    let bytes = match format {
        "png" => encode_png(img)?,
        _ => encode_jpeg(img, jpeg_quality)?,
    };
    std::fs::write(path, bytes).map_err(|e| format!("无法写入成片 {}: {e}", path.display()))
}

pub fn preview_jpeg(img: &DynamicImage, max_edge: u32, quality: u8) -> Result<Vec<u8>, String> {
    let small = fit_within(img.clone(), max_edge);
    encode_jpeg(&small, quality)
}

pub fn data_url_jpeg(bytes: &[u8]) -> String {
    format!("data:image/jpeg;base64,{}", STANDARD.encode(bytes))
}

/// Read a stored JPEG preview and wrap it as a data URL for the webview.
pub fn read_jpeg_data_url(path: &Path) -> Option<String> {
    std::fs::read(path).ok().map(|bytes| data_url_jpeg(&bytes))
}

/// Parse `"4:5"`, `"16:9"` or `"4x5"`. `"original"` and junk return `None`.
pub fn parse_aspect(aspect: &str) -> Option<(u32, u32)> {
    let normalized = aspect.trim().to_lowercase().replace('x', ":");
    let mut parts = normalized.split(':');
    let w: u32 = parts.next()?.trim().parse().ok()?;
    let h: u32 = parts.next()?.trim().parse().ok()?;
    if parts.next().is_some() || w == 0 || h == 0 {
        return None;
    }
    Some((w, h))
}

/// Crop an image to `rw:rh`. Returns the crop rectangle when a change happened.
/// `focus` only affects top/bottom cropping: `center` (default), `top`, `bottom`.
pub fn crop_to_ratio(
    img: DynamicImage,
    rw: u32,
    rh: u32,
    focus: &str,
) -> (DynamicImage, Option<(u32, u32, u32, u32)>) {
    let (sw, sh) = (img.width(), img.height());
    if sw == 0 || sh == 0 || rw == 0 || rh == 0 {
        return (img, None);
    }
    let lhs = sw as u64 * rh as u64;
    let rhs = sh as u64 * rw as u64;
    // Treat ratios within 0.6% as already matching to avoid pointless re-encoding.
    let delta = (lhs as f64 - rhs as f64).abs();
    if delta / (rhs.max(1) as f64) < 0.006 {
        return (img, None);
    }

    if lhs > rhs {
        // Source is wider than the target: crop the sides, keep full height.
        let cw = ((sh as u64 * rw as u64 + (rh as u64) / 2) / rh as u64).clamp(1, sw as u64) as u32;
        let x = (sw - cw) / 2;
        let cropped = img.crop_imm(x, 0, cw, sh);
        (cropped, Some((x, 0, cw, sh)))
    } else {
        // Source is taller than the target: crop top/bottom according to focus.
        let ch = ((sw as u64 * rh as u64 + (rw as u64) / 2) / rw as u64).clamp(1, sh as u64) as u32;
        let y = match focus.trim().to_lowercase().as_str() {
            "top" => 0,
            "bottom" => sh.saturating_sub(ch),
            _ => (sh - ch) / 2,
        };
        let cropped = img.crop_imm(0, y, sw, ch);
        (cropped, Some((0, y, sw, ch)))
    }
}

/// Crop to a named aspect ratio such as `"4:5"`. `"original"` is a no-op.
pub fn crop_to_aspect(
    img: DynamicImage,
    aspect: &str,
    focus: &str,
) -> (DynamicImage, Option<(u32, u32, u32, u32)>) {
    match parse_aspect(aspect) {
        Some((rw, rh)) => crop_to_ratio(img, rw, rh, focus),
        None => (img, None),
    }
}

/// Percentage of width/height kept by the optional "zoom in on subject" crop.
/// 85% linear crop magnifies the subject by about 1.18x.
pub const SUBJECT_ZOOM_PERCENT: u32 = 85;

/// Crop the frame closer to its centre (or top/bottom according to `focus`) so
/// the person appears larger. Horizontal position is always centred; `focus`
/// only changes the vertical anchor. This keeps the same aspect ratio as the
/// input frame, so it composes cleanly after `crop_to_aspect` and preserves
/// same-crop before/after comparison.
pub fn crop_subject_zoom(img: DynamicImage, focus: &str) -> DynamicImage {
    let (w, h) = (img.width(), img.height());
    if w < 4 || h < 4 {
        return img;
    }
    let pct = SUBJECT_ZOOM_PERCENT as u64;
    let cw = (((w as u64 * pct + 50) / 100).clamp(1, w as u64)) as u32;
    let ch = (((h as u64 * pct + 50) / 100).clamp(1, h as u64)) as u32;
    let x = (w - cw) / 2;
    let y = match focus.trim().to_lowercase().as_str() {
        "top" => 0,
        "bottom" => h - ch,
        _ => (h - ch) / 2,
    };
    img.crop_imm(x, y, cw, ch)
}

/// Pick an OpenAI Images API size bucket. Current image models accept the
/// 1024x1024 / 1024x1536 / 1536x1024 trio.
pub fn size_for_ratio(rw: u32, rh: u32) -> &'static str {
    if rw == 0 || rh == 0 {
        return "1024x1024";
    }
    let ratio = rw as f64 / rh as f64;
    if ratio > 1.05 {
        "1536x1024"
    } else if ratio < 0.95 {
        "1024x1536"
    } else {
        "1024x1024"
    }
}

pub fn request_size(aspect: &str, fallback_w: u32, fallback_h: u32) -> &'static str {
    match parse_aspect(aspect) {
        Some((rw, rh)) => size_for_ratio(rw, rh),
        None => size_for_ratio(fallback_w, fallback_h),
    }
}

/// Decode base64 that may be a data URL, standard or URL-safe, padded or not.
pub fn decode_base64_image(raw: &str) -> Result<Vec<u8>, String> {
    let content = if raw.trim_start().starts_with("data:") {
        match raw.find(";base64,") {
            Some(idx) => &raw[idx + 8..],
            None => return Err("data URL 缺少 base64 数据".to_string()),
        }
    } else {
        raw
    };
    let cleaned: String = content.chars().filter(|c| !c.is_whitespace()).collect();
    if cleaned.is_empty() {
        return Err("图片 base64 数据为空".to_string());
    }
    for engine in [&STANDARD, &STANDARD_NO_PAD, &URL_SAFE, &URL_SAFE_NO_PAD] {
        if let Ok(bytes) = engine.decode(&cleaned) {
            return Ok(bytes);
        }
    }
    let mut padded = cleaned.replace('-', "+").replace('_', "/");
    while padded.len() % 4 != 0 {
        padded.push('=');
    }
    STANDARD
        .decode(padded.as_bytes())
        .map_err(|e| format!("base64 解码失败: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aspect_parsing() {
        assert_eq!(parse_aspect("4:5"), Some((4, 5)));
        assert_eq!(parse_aspect("16x9"), Some((16, 9)));
        assert_eq!(parse_aspect("original"), None);
        assert_eq!(parse_aspect("auto"), None);
        assert_eq!(parse_aspect("0:1"), None);
        assert_eq!(parse_aspect("4:5:6"), None);
    }

    #[test]
    fn api_size_buckets_follow_orientation() {
        assert_eq!(size_for_ratio(1200, 800), "1536x1024");
        assert_eq!(size_for_ratio(800, 1200), "1024x1536");
        assert_eq!(size_for_ratio(1000, 1000), "1024x1024");
        assert_eq!(request_size("4:5", 1600, 900), "1024x1536");
        assert_eq!(request_size("original", 1600, 900), "1536x1024");
        assert_eq!(request_size("original", 900, 1600), "1024x1536");
    }

    #[test]
    fn crop_wide_to_portrait_centers_sides() {
        let img = DynamicImage::new_rgb8(1200, 800);
        let (out, rect) = crop_to_ratio(img, 1, 1, "center");
        assert_eq!((out.width(), out.height()), (800, 800));
        assert_eq!(rect, Some((200, 0, 800, 800)));
    }

    #[test]
    fn crop_tall_to_square_honours_focus() {
        let img = DynamicImage::new_rgb8(800, 1200);
        let (_, top) = crop_to_ratio(img.clone(), 1, 1, "top");
        let (_, bottom) = crop_to_ratio(img.clone(), 1, 1, "bottom");
        let (_, center) = crop_to_ratio(img, 1, 1, "center");
        assert_eq!(top, Some((0, 0, 800, 800)));
        assert_eq!(bottom, Some((0, 400, 800, 800)));
        assert_eq!(center, Some((0, 200, 800, 800)));
    }

    #[test]
    fn matching_ratio_is_not_cropped() {
        let img = DynamicImage::new_rgb8(1024, 1536);
        let (out, rect) = crop_to_ratio(img, 2, 3, "center");
        assert!(rect.is_none());
        assert_eq!((out.width(), out.height()), (1024, 1536));
    }

    #[test]
    fn subject_zoom_crops_15_percent_with_focus_anchor() {
        // x stores the source x coordinate, y stores the source y coordinate.
        let img = DynamicImage::ImageRgb8(RgbImage::from_fn(100, 100, |x, y| Rgb([x as u8, y as u8, 0])));
        let center = crop_subject_zoom(img.clone(), "center").to_rgb8();
        assert_eq!((center.width(), center.height()), (85, 85));
        assert_eq!(center.get_pixel(0, 0).0, [7, 7, 0]); // x = (100-85)/2 = 7, y = 7
        let top = crop_subject_zoom(img.clone(), "top").to_rgb8();
        assert_eq!(top.get_pixel(0, 0).0, [7, 0, 0]); // top anchoring keeps y = 0
        let bottom = crop_subject_zoom(img, "bottom").to_rgb8();
        assert_eq!(bottom.get_pixel(0, 0).0, [7, 15, 0]); // bottom anchoring: y = 100 - 85 = 15

        let wide = crop_subject_zoom(DynamicImage::new_rgb8(1000, 800), "center");
        assert_eq!((wide.width(), wide.height()), (850, 680));
    }

    #[test]
    fn fit_within_never_upscales() {
        let small = fit_within(DynamicImage::new_rgb8(640, 480), 1536);
        assert_eq!((small.width(), small.height()), (640, 480));
        let big = fit_within(DynamicImage::new_rgb8(3000, 2000), 1536);
        assert_eq!(big.width().max(big.height()), 1536);
    }

    #[test]
    fn long_edge_resize_works_both_ways() {
        let up = resize_long_edge(DynamicImage::new_rgb8(1024, 1536), 2048);
        assert_eq!((up.width(), up.height()), (1365, 2048));
        let down = resize_long_edge(DynamicImage::new_rgb8(4000, 3000), 2048);
        assert_eq!((down.width(), down.height()), (2048, 1536));
    }

    #[test]
    fn base64_accepts_data_urls_and_url_safe() {
        let bytes = vec![1u8, 2, 3, 250, 251, 252];
        let std = STANDARD.encode(&bytes);
        assert_eq!(decode_base64_image(&std).unwrap(), bytes);
        let data_url = format!("data:image/png;base64,{}", STANDARD.encode(&bytes));
        assert_eq!(decode_base64_image(&data_url).unwrap(), bytes);
        let url_safe = URL_SAFE_NO_PAD.encode(&bytes);
        assert_eq!(decode_base64_image(&url_safe).unwrap(), bytes);
    }

    #[test]
    fn jpeg_roundtrip_has_expected_header() {
        let img = DynamicImage::new_rgb8(64, 48);
        let jpeg = encode_jpeg(&img, 90).unwrap();
        assert_eq!(&jpeg[..3], &[0xFF, 0xD8, 0xFF]);
        let png = encode_png(&img).unwrap();
        assert_eq!(&png[..4], b"\x89PNG");
    }
}
