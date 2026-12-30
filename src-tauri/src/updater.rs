//! GitHub Release update checker and one-click self-updater.
//!
//! The app checks the latest public GitHub Release (no token required), compares
//! semantic versions, selects the matching asset for the current platform,
//! downloads it, verifies its SHA-256 digest, and then:
//! - Windows: spawns this executable with `--apply-update`, exits, waits for the
//!   process to end, runs the NSIS installer silently and relaunches the app.
//! - Android: opens the system package installer through `UpdaterPlugin.kt`
//!   (FileProvider + ACTION_VIEW), keeping the downloaded APK in the app cache.

use std::fs;
use std::path::Path;
use std::time::Duration;

use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter, Manager};

pub const GITHUB_REPO: &str = "Songxwn/cosrelight";
pub const UPDATE_EVENT: &str = "cosrelight-update";
const LATEST_RELEASE_API: &str = "https://api.github.com/repos/Songxwn/cosrelight/releases/latest";
const RELEASE_PAGE_BASE: &str = "https://github.com/Songxwn/cosrelight/releases";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub has_update: bool,
    pub release_name: String,
    pub release_notes: String,
    pub published_at: String,
    pub html_url: String,
    pub asset_name: String,
    pub asset_size: u64,
    pub sha256: String,
    pub can_auto_install: bool,
    pub platform: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProgress {
    pub stage: String,
    pub downloaded: u64,
    pub total: u64,
    pub percent: f64,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInstallResult {
    /// `"restarting"` on Windows or `"installer_opened"` on Android.
    pub status: String,
    pub version: String,
    pub asset_name: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ReleaseAsset {
    name: String,
    size: u64,
    url: String,
    /// Lowercase hex digest from GitHub's `digest` field (`sha256:...`).
    sha256: String,
}

#[derive(Debug, Clone)]
struct ReleaseInfo {
    version: String,
    name: String,
    notes: String,
    published_at: String,
    html_url: String,
    assets: Vec<ReleaseAsset>,
}

pub fn platform_name() -> &'static str {
    if cfg!(target_os = "android") {
        "android"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else {
        "other"
    }
}

fn truncate_chars(text: &str, max: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max {
        text.to_string()
    } else {
        let mut out: String = chars.into_iter().take(max).collect();
        out.push('…');
        out
    }
}

fn normalize_version(raw: &str) -> String {
    raw.trim()
        .trim_start_matches(|c| c == 'v' || c == 'V')
        .to_string()
}

fn version_tuple(raw: &str) -> (u64, u64, u64) {
    let normalized = normalize_version(raw);
    let core = normalized
        .split(|c| c == '-' || c == '+')
        .next()
        .unwrap_or("");
    let mut parts = core.split('.').map(|part| {
        part.chars()
            .take_while(|c| c.is_ascii_digit())
            .collect::<String>()
            .parse::<u64>()
            .unwrap_or(0)
    });
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

fn text_field(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string()
}

fn asset_matches(name: &str, platform: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    match platform {
        "windows" => lower.ends_with("_x64-setup.exe"),
        "android" => lower.ends_with("_android-arm64.apk"),
        _ => false,
    }
}

fn select_asset<'a>(assets: &'a [ReleaseAsset], platform: &str) -> Option<&'a ReleaseAsset> {
    assets.iter().find(|asset| asset_matches(&asset.name, platform))
}

fn parse_release(body: &str) -> Result<ReleaseInfo, String> {
    let value: Value = serde_json::from_str(body)
        .map_err(|_| "GitHub 返回了无法解析的更新信息。".to_string())?;
    let tag = text_field(&value, "tag_name");
    if tag.is_empty() {
        return Err("最新 Release 缺少版本号。".to_string());
    }
    let assets: Vec<ReleaseAsset> = value
        .get("assets")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let name = text_field(item, "name");
                    let url = text_field(item, "browser_download_url");
                    if name.is_empty() || url.is_empty() {
                        return None;
                    }
                    let digest = text_field(item, "digest");
                    let sha256 = digest
                        .strip_prefix("sha256:")
                        .unwrap_or("")
                        .to_ascii_lowercase();
                    Some(ReleaseAsset {
                        name,
                        size: item.get("size").and_then(Value::as_u64).unwrap_or(0),
                        url,
                        sha256,
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(ReleaseInfo {
        version: normalize_version(&tag),
        name: text_field(&value, "name"),
        notes: truncate_chars(&text_field(&value, "body"), 6000),
        published_at: text_field(&value, "published_at"),
        html_url: text_field(&value, "html_url"),
        assets,
    })
}

fn build_update_info(release: ReleaseInfo, current_version: &str, platform: &str) -> UpdateInfo {
    let has_update = version_tuple(&release.version) > version_tuple(current_version);
    let asset = select_asset(&release.assets, platform);
    let asset_name = asset.map(|a| a.name.clone()).unwrap_or_default();
    let asset_size = asset.map(|a| a.size).unwrap_or(0);
    let sha256 = asset.map(|a| a.sha256.clone()).unwrap_or_default();
    let can_auto_install = has_update
        && asset.is_some()
        && matches!(platform, "windows" | "android");
    UpdateInfo {
        current_version: current_version.to_string(),
        latest_version: release.version,
        has_update,
        release_name: release.name,
        release_notes: release.notes,
        published_at: release.published_at,
        html_url: release.html_url,
        asset_name,
        asset_size,
        sha256,
        can_auto_install,
        platform: platform.to_string(),
    }
}

async fn fetch_latest_release(client: &reqwest::Client) -> Result<ReleaseInfo, String> {
    let response = client
        .get(LATEST_RELEASE_API)
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .send()
        .await
        .map_err(|err| {
            if err.is_timeout() {
                "检查更新超时，请稍后重试。".to_string()
            } else if err.is_connect() {
                "无法连接 GitHub，请检查网络或代理后再试。".to_string()
            } else {
                "检查更新失败，请稍后重试。".to_string()
            }
        })?;
    let status = response.status();
    let body = response.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(match status.as_u16() {
            404 => "尚未找到 GitHub Release，请稍后再试。".to_string(),
            403 | 429 => "GitHub 接口请求过于频繁，请稍后再试。".to_string(),
            code => format!("检查更新失败（GitHub HTTP {code}）。"),
        });
    }
    parse_release(&body)
}

pub async fn check_update(
    client: &reqwest::Client,
    current_version: &str,
) -> Result<UpdateInfo, String> {
    let release = fetch_latest_release(client).await?;
    Ok(build_update_info(release, current_version, platform_name()))
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}

fn emit_progress(
    app: &AppHandle,
    stage: &str,
    downloaded: u64,
    total: u64,
    percent: f64,
    message: &str,
    version: Option<&str>,
) {
    let _ = app.emit(
        UPDATE_EVENT,
        UpdateProgress {
            stage: stage.to_string(),
            downloaded,
            total,
            percent,
            message: message.to_string(),
            version: version.map(str::to_string),
        },
    );
}

fn cache_updates_dir(app: &AppHandle) -> Result<std::path::PathBuf, String> {
    app.path()
        .app_cache_dir()
        .map(|dir| dir.join("updates"))
        .map_err(|e| format!("无法定位更新缓存目录：{e}"))
}

async fn download_asset(
    app: &AppHandle,
    client: &reqwest::Client,
    asset: &ReleaseAsset,
    dest: &Path,
    version: &str,
) -> Result<(), String> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("无法创建更新缓存目录：{e}"))?;
    }
    // Reuse a previously downloaded, still-valid package (for example after the
    // Android unknown-sources settings detour) without downloading it again.
    if dest.is_file() && !asset.sha256.is_empty() {
        if let Ok(existing) = fs::read(dest) {
            let size_ok = asset.size == 0 || existing.len() as u64 == asset.size;
            if size_ok && sha256_hex(&existing) == asset.sha256 {
                emit_progress(
                    app,
                    "cached",
                    existing.len() as u64,
                    asset.size.max(existing.len() as u64),
                    94.0,
                    "已找到上次下载的更新包并通过校验，直接进入安装。",
                    Some(version),
                );
                return Ok(());
            }
        }
    }
    if dest.is_file() {
        let _ = fs::remove_file(dest);
    }

    emit_progress(
        app,
        "downloading",
        0,
        asset.size,
        4.0,
        "正在从 GitHub 下载更新包…",
        Some(version),
    );
    let response = client
        .get(&asset.url)
        .header("Accept", "application/octet-stream")
        .send()
        .await
        .map_err(|err| {
            if err.is_timeout() {
                "下载更新包超时，请检查网络后重试。".to_string()
            } else {
                "下载更新包失败，请检查网络或代理后重试。".to_string()
            }
        })?;
    let status = response.status();
    if !status.is_success() {
        return Err(format!("下载更新包失败（GitHub HTTP {}）。", status.as_u16()));
    }
    let bytes = response
        .bytes()
        .await
        .map_err(|_| "下载更新包中断，请检查网络后重试。".to_string())?;
    let total = if asset.size > 0 {
        asset.size
    } else {
        bytes.len() as u64
    };
    emit_progress(
        app,
        "verifying",
        bytes.len() as u64,
        total,
        90.0,
        "下载完成，正在校验更新包 SHA-256…",
        Some(version),
    );
    if asset.size > 0 && bytes.len() as u64 != asset.size {
        return Err(format!(
            "更新包大小不一致（预期 {} 字节，实际 {} 字节），已取消更新。",
            asset.size,
            bytes.len()
        ));
    }
    if !asset.sha256.is_empty() {
        let actual = sha256_hex(&bytes);
        if actual != asset.sha256 {
            return Err("更新包 SHA-256 校验失败，文件可能已损坏，请稍后重试。".to_string());
        }
    }
    fs::write(dest, &bytes).map_err(|e| format!("无法保存更新包：{e}"))?;
    emit_progress(
        app,
        "downloaded",
        bytes.len() as u64,
        total,
        96.0,
        "更新包已下载并通过校验。",
        Some(version),
    );
    Ok(())
}

#[cfg(target_os = "windows")]
fn spawn_windows_update_helper(app: &AppHandle, installer: &Path) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x08000000;
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x00000200;

    let current = std::env::current_exe().map_err(|e| format!("无法定位当前程序：{e}"))?;
    let pid = std::process::id();
    // Prefer the per-user NSIS install location; fall back to the current path
    // (portable build) when no installed copy exists.
    let relaunch = std::env::var_os("LOCALAPPDATA")
        .map(|base| {
            std::path::PathBuf::from(base)
                .join("CosRelight")
                .join("cosrelight.exe")
        })
        .filter(|path| path.is_file())
        .unwrap_or_else(|| current.clone());
    // The installed executable is the very file the NSIS installer replaces.
    // Run the helper from a separate copy so the target exe is not locked by
    // the helper process while NSIS installs and so the relaunch can start
    // immediately afterwards.
    let dir = cache_updates_dir(app)?;
    fs::create_dir_all(&dir).map_err(|e| format!("无法创建更新助手目录：{e}"))?;
    let helper = dir.join("CosRelightUpdateHelper.exe");
    let helper_path = if helper != current {
        match fs::copy(&current, &helper) {
            Ok(_) => helper,
            Err(_) => current.clone(),
        }
    } else {
        current.clone()
    };
    let mut command = std::process::Command::new(&helper_path);
    command
        .arg("--apply-update")
        .arg(installer)
        .arg(pid.to_string())
        .arg(&relaunch);
    command.creation_flags(CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP);
    command
        .spawn()
        .map_err(|e| format!("无法启动更新安装程序：{e}"))?;
    Ok(())
}

#[cfg(target_os = "android")]
fn install_android_apk(app: &AppHandle, apk: &Path) -> Result<(), String> {
    let handle = app.state::<AndroidUpdaterHandle>();
    let payload = serde_json::json!({ "path": apk.to_string_lossy() });
    handle
        .0
        .run_mobile_plugin::<Value>("installApk", payload)
        .map(|_| ())
        .map_err(|e| format!("无法打开系统安装器：{e}"))
}

/// Download the latest matching release asset, verify it and start the
/// platform installer. `expected_version` guards against the release changing
/// between the check and the click on "update now".
pub async fn download_and_install(
    app: &AppHandle,
    client: &reqwest::Client,
    expected_version: &str,
) -> Result<UpdateInstallResult, String> {
    let current_version = env!("CARGO_PKG_VERSION");
    let platform = platform_name();
    if !matches!(platform, "windows" | "android") {
        return Err("当前平台不支持应用内自动安装，请前往 Release 页面手动下载。".to_string());
    }
    let release = fetch_latest_release(client).await?;
    if version_tuple(&release.version) <= version_tuple(current_version) {
        return Err(format!("当前已是最新版本 v{current_version}。"));
    }
    if !expected_version.trim().is_empty()
        && normalize_version(expected_version) != release.version
    {
        return Err("更新版本已变化，请重新检查更新后再试。".to_string());
    }
    let asset = select_asset(&release.assets, platform)
        .cloned()
        .ok_or_else(|| "最新 Release 中没有找到当前平台的安装包。".to_string())?;
    let version = release.version.clone();
    let dir = cache_updates_dir(app)?;
    let dest = dir.join(&asset.name);
    download_asset(app, client, &asset, &dest, &version).await?;

    #[cfg(target_os = "windows")]
    {
        emit_progress(
            app,
            "installing",
            asset.size,
            asset.size,
            98.0,
            "正在退出应用并启动静默安装，完成后会自动重新打开…",
            Some(&version),
        );
        spawn_windows_update_helper(app, &dest)?;
        let exit_app = app.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(800));
            exit_app.exit(0);
            // AppHandle::exit normally terminates the process. If a debugger or
            // WebView2 remote-debugging attachment keeps it alive, make sure the
            // helper is never left waiting for the old process.
            std::thread::sleep(Duration::from_millis(1500));
            std::process::exit(0);
        });
        Ok(UpdateInstallResult {
            status: "restarting".to_string(),
            version,
            asset_name: asset.name.clone(),
            message: "更新包已下载并校验，应用即将退出并自动安装，完成后会自动重新启动。".to_string(),
        })
    }
    #[cfg(target_os = "android")]
    {
        emit_progress(
            app,
            "installing",
            asset.size,
            asset.size,
            98.0,
            "正在打开系统安装器，请按提示确认覆盖安装…",
            Some(&version),
        );
        install_android_apk(app, &dest)?;
        Ok(UpdateInstallResult {
            status: "installer_opened".to_string(),
            version,
            asset_name: asset.name.clone(),
            message: "更新包已下载并校验，已打开系统安装器。请按提示覆盖安装（不要卸载旧版，以保留设置与队列）。".to_string(),
        })
    }
    #[cfg(not(any(target_os = "windows", target_os = "android")))]
    {
        let _ = (app, client, expected_version, release, asset, dest, version);
        Err("当前平台不支持应用内自动安装，请前往 Release 页面手动下载。".to_string())
    }
}

/// Open the public GitHub release page in the system browser. Only release
/// URLs constructed from a sanitized version string are accepted.
pub fn open_release_page(app: &AppHandle, version: &str) -> Result<(), String> {
    let clean = normalize_version(version);
    if clean.is_empty() {
        open_url(app, &format!("{RELEASE_PAGE_BASE}/latest"))
    } else if clean
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
    {
        open_url(app, &format!("{RELEASE_PAGE_BASE}/tag/v{clean}"))
    } else {
        Err("发布页版本号无效。".to_string())
    }
}

#[cfg(target_os = "windows")]
fn open_url(app: &AppHandle, url: &str) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x08000000;
    let _ = app;
    std::process::Command::new("cmd")
        .args(["/C", "start", "", url])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("无法打开浏览器：{e}"))
}

#[cfg(target_os = "android")]
fn open_url(app: &AppHandle, url: &str) -> Result<(), String> {
    let handle = app.state::<AndroidUpdaterHandle>();
    handle
        .0
        .run_mobile_plugin::<Value>("openUrl", serde_json::json!({ "url": url }))
        .map(|_| ())
        .map_err(|e| format!("无法打开浏览器：{e}"))
}

#[cfg(not(any(target_os = "windows", target_os = "android")))]
fn open_url(_app: &AppHandle, _url: &str) -> Result<(), String> {
    Err("请手动在浏览器打开发布页面。".to_string())
}

/// Windows update helper entry point. Invoked by `main()` when the current
/// executable is started with `--apply-update <installer> <parent_pid> <relaunch>`.
pub fn run_update_helper(installer: &str, parent_pid: &str, relaunch: &str) -> i32 {
    let _ = (installer, parent_pid, relaunch);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        let pid = parent_pid.parse::<u32>().unwrap_or(0);
        let script = format!(
            "Wait-Process -Id {pid} -Timeout 30 -ErrorAction SilentlyContinue"
        );
        let _ = std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", &script])
            .creation_flags(CREATE_NO_WINDOW)
            .status();
        std::thread::sleep(Duration::from_millis(900));
        let status = std::process::Command::new(installer).arg("/S").status();
        let succeeded = matches!(&status, Ok(exit) if exit.success());
        if succeeded {
            // NSIS can briefly keep the setup file open after returning; retry
            // cleanup and make the relaunch resilient instead of silently failing.
            for _ in 0..6 {
                if std::fs::remove_file(installer).is_ok() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(250));
            }
            std::thread::sleep(Duration::from_millis(1000));
            if !relaunch.is_empty() {
                for _ in 0..5 {
                    if std::process::Command::new(relaunch).spawn().is_ok() {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(700));
                }
            }
            0
        } else {
            1
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        2
    }
}

#[cfg(target_os = "android")]
#[derive(Clone)]
pub struct AndroidUpdaterHandle(pub tauri::plugin::PluginHandle<tauri::Wry>);

#[cfg(target_os = "android")]
pub fn android_updater_plugin() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    tauri::plugin::Builder::<tauri::Wry>::new("cos-updater")
        .setup(|app, api| {
            let handle = api.register_android_plugin("com.songxwn.cosrelight", "UpdaterPlugin")?;
            app.manage(AndroidUpdaterHandle(handle));
            Ok(())
        })
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_release() -> &'static str {
        r#"{
          "tag_name": "v0.5.0",
          "name": "CosRelight v0.5.0",
          "body": "更新说明\n- 参考图\n- 自动更新",
          "published_at": "2026-12-28T05:00:00Z",
          "html_url": "https://github.com/Songxwn/cosrelight/releases/tag/v0.5.0",
          "assets": [
            {"name": "CosRelight_0.5.0_x64-setup.exe", "size": 5584000, "browser_download_url": "https://github.com/Songxwn/cosrelight/releases/download/v0.5.0/CosRelight_0.5.0_x64-setup.exe", "digest": "sha256:AABBCC"},
            {"name": "CosRelight_0.5.0_x64_zh-CN.msi", "size": 8144000, "browser_download_url": "https://example.com/a.msi", "digest": "sha256:DDEE"},
            {"name": "CosRelight_0.5.0_x64_portable.exe", "size": 21900000, "browser_download_url": "https://example.com/p.exe", "digest": "sha256:FF00"},
            {"name": "CosRelight_0.5.0_android-arm64.apk", "size": 19500000, "browser_download_url": "https://example.com/a.apk", "digest": "sha256:1234"}
          ]
        }"#
    }

    #[test]
    fn version_compare_handles_v_prefix_and_prerelease() {
        assert_eq!(version_tuple("v0.4.0"), (0, 4, 0));
        assert_eq!(version_tuple("0.10.2-beta.1"), (0, 10, 2));
        assert!(version_tuple("v0.5.0") > version_tuple("0.4.0"));
        assert!(version_tuple("0.4.10") > version_tuple("0.4.9"));
        assert_eq!(version_tuple("0.4"), (0, 4, 0));
        assert_eq!(normalize_version(" v0.4.0 "), "0.4.0");
    }

    #[test]
    fn parses_release_and_selects_platform_assets() {
        let release = parse_release(sample_release()).unwrap();
        assert_eq!(release.version, "0.5.0");
        assert_eq!(release.name, "CosRelight v0.5.0");
        assert_eq!(release.assets.len(), 4);
        assert_eq!(release.assets[0].sha256, "aabbcc");
        assert!(select_asset(&release.assets, "windows").unwrap().name.ends_with("_x64-setup.exe"));
        assert!(select_asset(&release.assets, "android").unwrap().name.ends_with("_android-arm64.apk"));
        assert!(select_asset(&release.assets, "other").is_none());
        assert!(select_asset(&release.assets, "windows").unwrap().name.starts_with("CosRelight_0.5.0"));
    }

    #[test]
    fn builds_update_info_for_windows_android_and_other() {
        let release = parse_release(sample_release()).unwrap();
        let newer = build_update_info(release.clone(), "0.4.0", "windows");
        assert!(newer.has_update);
        assert!(newer.can_auto_install);
        assert_eq!(newer.latest_version, "0.5.0");
        assert_eq!(newer.asset_name, "CosRelight_0.5.0_x64-setup.exe");
        assert_eq!(newer.asset_size, 5584000);
        assert_eq!(newer.sha256, "aabbcc");
        assert_eq!(newer.platform, "windows");
        assert!(newer.release_notes.contains("参考图"));

        let android = build_update_info(release.clone(), "0.4.0", "android");
        assert!(android.has_update && android.can_auto_install);
        assert_eq!(android.asset_name, "CosRelight_0.5.0_android-arm64.apk");

        let other = build_update_info(release.clone(), "0.4.0", "other");
        assert!(other.has_update);
        assert!(!other.can_auto_install);
        assert_eq!(other.asset_name, "");

        let same = build_update_info(release.clone(), "0.5.0", "windows");
        assert!(!same.has_update);
        assert!(!same.can_auto_install);

        let older = build_update_info(release, "0.3.1", "windows");
        assert!(older.has_update);
    }

    #[test]
    fn release_errors_are_friendly() {
        assert!(parse_release("not json").unwrap_err().contains("无法解析"));
        assert!(parse_release(r#"{"assets": []}"#).unwrap_err().contains("版本号"));
        let no_assets = parse_release(r#"{"tag_name": "v1.0.0"}"#).unwrap();
        assert!(no_assets.assets.is_empty());
    }

    #[test]
    fn sha256_hex_matches_known_vector() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(sha256_hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    }
}
