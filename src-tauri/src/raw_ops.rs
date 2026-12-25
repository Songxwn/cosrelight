use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;

use image::DynamicImage;
use rawler::decoders::RawDecodeParams;
use rawler::imgop::develop::RawDevelop;
use rawler::rawsource::RawSource;

use crate::image_ops::{
    apply_orientation, is_supported_image, load_normalized, SUPPORTED_EXTENSIONS,
};

/// Camera RAW extensions handled by the pure-Rust `rawler` decoder.
/// Kept in sync with `rawler::decoders::supported_extensions()`; covers the
/// common Canon / Nikon / Sony / Fujifilm / Olympus / Panasonic / Pentax /
/// Samsung / Leica / Phase One / Sigma families.
pub const RAW_EXTENSIONS: &[&str] = &[
    "3fr", "ari", "arw", "cr2", "cr3", "crm", "crw", "dcr", "dcs", "dng", "erf", "fff", "iiq",
    "kdc", "mef", "mos", "mrw", "nef", "nrw", "orf", "ori", "pef", "qtk", "raf", "raw", "rw2",
    "rwl", "srw", "x3f",
];

/// Every extension accepted by the import picker: regular images plus RAW.
pub fn picker_extensions() -> Vec<&'static str> {
    SUPPORTED_EXTENSIONS
        .iter()
        .chain(RAW_EXTENSIONS.iter())
        .copied()
        .collect()
}

pub fn is_raw_image(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| RAW_EXTENSIONS.contains(&e.to_lowercase().as_str()))
        .unwrap_or(false)
}

/// True for both regular image formats and camera RAW files.
pub fn is_supported_input(path: &Path) -> bool {
    is_supported_image(path) || is_raw_image(path)
}

/// Decode any accepted import file. Regular images go through the `image`
/// crate with EXIF orientation; camera RAW files are developed with `rawler`
/// and oriented using the RAW's own orientation metadata.
pub fn load_input_normalized(path: &Path) -> Result<DynamicImage, String> {
    if is_raw_image(path) {
        decode_raw_to_image(path)
    } else {
        load_normalized(path)
    }
}

/// Develop a camera RAW file into an 8-bit sRGB image using rawler:
/// decode the sensor data, apply white balance / colour matrix, demosaic,
/// crop to the active area, apply sRGB gamma and finally normalise orientation.
///
/// rawler can panic on rare unsupported camera modes or malformed files, so the
/// whole decode runs inside `catch_unwind`; a bad RAW file produces an import
/// error instead of terminating the app. (The release profile therefore keeps
/// `panic = "unwind"`.)
pub fn decode_raw_to_image(path: &Path) -> Result<DynamicImage, String> {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "RAW".to_string());

    match catch_unwind(AssertUnwindSafe(|| decode_raw_inner(path))) {
        Ok(Ok(image)) => Ok(image),
        Ok(Err(error)) => Err(format!("无法显影 RAW 文件 {name}：{error}")),
        Err(_) => Err(format!(
            "RAW 文件 {name} 无法解码：相机型号或压缩方式可能暂不受支持，或文件已损坏"
        )),
    }
}

fn decode_raw_inner(path: &Path) -> Result<DynamicImage, String> {
    let rawfile = RawSource::new(path).map_err(|e| format!("无法读取文件（{e}）"))?;
    let decoder = rawler::get_decoder(&rawfile).map_err(|e| format!("无法识别该 RAW 格式（{e}）"))?;
    let params = RawDecodeParams::default();
    let rawimage = decoder
        .raw_image(&rawfile, &params, false)
        .map_err(|e| format!("像素解码失败（{e}）"))?;
    let orientation = rawimage.orientation.to_u16();
    let developed = RawDevelop::default()
        .develop_intermediate(&rawimage)
        .map_err(|e| format!("显影失败（{e}）"))?;
    let image = developed
        .to_dynamic_image()
        .ok_or_else(|| "显影结果为空".to_string())?;
    let oriented = apply_orientation(image, u32::from(orientation));
    let rgb = oriented.to_rgb8();
    if rgb.width() == 0 || rgb.height() == 0 {
        return Err("显影结果尺寸为空".to_string());
    }
    Ok(DynamicImage::ImageRgb8(rgb))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn raw_extensions_are_case_insensitive_and_recognised() {
        for name in [
            "DSC01234.ARW",
            "IMG_0001.CR2",
            "IMG_0002.CR3",
            "DSC_0003.NEF",
            "DSC_0004.NRW",
            "P1000123.RW2",
            "DSCF0004.RAF",
            "P0005.ORF",
            "L1000006.DNG",
            "IMGP0007.PEF",
            "SAM0008.SRW",
            "PANASONIC.RAW",
            "HASSELBLAD.3FR",
            "LEICA.RWL",
        ] {
            let path = PathBuf::from(name);
            assert!(is_raw_image(&path), "{name} should be detected as RAW");
            assert!(is_supported_input(&path));
        }
    }

    #[test]
    fn normal_images_are_not_classified_as_raw() {
        for name in ["photo.jpg", "photo.PNG", "photo.webp", "photo.tiff", "notes.txt"] {
            let path = PathBuf::from(name);
            assert!(!is_raw_image(&path), "{name} is not RAW");
        }
        assert!(is_supported_input(&PathBuf::from("photo.jpg")));
        assert!(is_supported_input(&PathBuf::from("photo.PNG")));
        assert!(!is_supported_input(&PathBuf::from("notes.txt")));
        assert!(!is_raw_image(&PathBuf::from("raw")));
        assert!(!is_raw_image(&PathBuf::from("archive.CR2.zip")));
    }

    #[test]
    fn picker_contains_regular_and_raw_formats_without_duplicates() {
        let all = picker_extensions();
        for expected in ["jpg", "jpeg", "png", "webp", "tiff", "gif", "cr2", "cr3", "nef", "arw", "raf", "orf", "rw2", "dng"] {
            assert!(all.contains(&expected), "picker should offer .{expected}");
        }
        let mut unique = all.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), all.len(), "picker extensions must be unique");
    }

    #[test]
    fn bogus_raw_file_returns_error_instead_of_panicking() {
        let dir = std::env::temp_dir().join(format!("cosrelight-raw-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        for name in ["broken.CR2", "broken.NEF", "broken.DNG"] {
            let fake = dir.join(name);
            std::fs::write(&fake, b"this is not a raw file").unwrap();
            let result = decode_raw_to_image(&fake);
            assert!(result.is_err(), "{name} should fail");
            let message = result.unwrap_err();
            assert!(message.contains("无法"), "error should be readable: {message}");
        }
        let missing = dir.join("missing.ARW");
        assert!(decode_raw_to_image(&missing).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
