//! Android QR scanner bridge for importing desktop configuration.
//!
//! This intentionally does not use Google Play Services / ML Kit: the native
//! `QrScannerPlugin.kt` uses CameraX + the pure-Java ZXing core decoder, so
//! scanning works on devices without Google Play services.

#[cfg(target_os = "android")]
#[derive(Clone)]
pub struct AndroidQrHandle(pub tauri::plugin::PluginHandle<tauri::Wry>);

#[cfg(target_os = "android")]
pub fn android_qr_plugin() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    use tauri::Manager;
    tauri::plugin::Builder::<tauri::Wry>::new("cos-qr")
        .setup(|app, api| {
            let handle =
                api.register_android_plugin("com.songxwn.cosrelight", "QrScannerPlugin")?;
            app.manage(AndroidQrHandle(handle));
            Ok(())
        })
        .build()
}

fn map_scan_error(raw: &str) -> String {
    let lower = raw.to_lowercase();
    if lower.contains("cancel") || raw.contains("取消扫码") {
        "已取消扫码。".to_string()
    } else if lower.contains("permission") || raw.contains("相机权限") {
        "需要相机权限才能扫描配置二维码，请在系统设置中允许 CosRelight 使用相机后重试。"
            .to_string()
    } else if raw.contains("无法启动相机") || raw.contains("无法启动扫码") || raw.contains("相机预览") {
        raw.to_string()
    } else {
        format!("扫码失败，请重试：{raw}")
    }
}

#[cfg(target_os = "android")]
pub async fn scan_qr(app: &tauri::AppHandle) -> Result<String, String> {
    use tauri::Manager;
    let handle = app.state::<AndroidQrHandle>();
    let result = handle
        .0
        .run_mobile_plugin_async::<serde_json::Value>("scanQr", serde_json::json!({}))
        .await
        .map_err(|error| map_scan_error(&error.to_string()))?;
    let content = result
        .get("content")
        .and_then(|value| value.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if content.is_empty() {
        Err("没有读取到二维码内容，请重试。".to_string())
    } else {
        Ok(content)
    }
}

#[cfg(not(target_os = "android"))]
pub async fn scan_qr(_app: &tauri::AppHandle) -> Result<String, String> {
    Err("扫码导入配置仅支持 Android 手机 App；桌面端请在设置中生成二维码。".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_errors_are_mapped_to_friendly_messages() {
        assert_eq!(map_scan_error("cancelled"), "已取消扫码。");
        assert_eq!(map_scan_error("InvokeError(cancelled)"), "已取消扫码。");
        assert!(map_scan_error("No permission to use camera").contains("相机权限"));
        assert!(map_scan_error("需要相机权限才能扫描").contains("相机权限"));
        assert_eq!(map_scan_error("无法启动相机：busy"), "无法启动相机：busy");
        assert!(map_scan_error("boom").starts_with("扫码失败，请重试"));
        assert!(!map_scan_error("boom").contains("http"));
    }
}
