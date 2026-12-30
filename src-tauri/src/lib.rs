mod bailian;
mod commands;
mod config;
mod config_qr;
mod image_ops;
mod library;
mod logging;
mod models;
mod newapi;
mod presets;
mod qr_scanner;
mod raw_ops;
mod updater;

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;

use tauri::Manager;

use crate::models::Photo;

/// Shared application state. All file-backed state lives under the app data
/// directory; exported photos go to the user's configured output directory.
pub struct AppState {
    pub data_dir: PathBuf,
    pub originals_dir: PathBuf,
    pub previews_dir: PathBuf,
    pub references_dir: PathBuf,
    pub default_output_dir: String,
    pub config: Mutex<config::Config>,
    pub photos: Mutex<Vec<Photo>>,
    pub cancel: AtomicBool,
}

impl AppState {
    pub fn new(app: &tauri::AppHandle) -> Result<Self, String> {
        let data_dir = app
            .path()
            .app_data_dir()
            .map_err(|e| format!("无法获取应用数据目录: {e}"))?;
        let originals_dir = data_dir.join("originals");
        let previews_dir = data_dir.join("previews");
        let references_dir = data_dir.join("references");
        for dir in [&data_dir, &originals_dir, &previews_dir, &references_dir] {
            std::fs::create_dir_all(dir)
                .map_err(|e| format!("无法创建数据目录 {}: {e}", dir.display()))?;
        }
        // Best-effort cleanup of the updater cache from a previous session
        // (downloaded installers and the temporary update-helper copy). Running
        // app instances never need those files after an update completes.
        #[cfg(target_os = "windows")]
        if let Ok(cache_dir) = app.path().app_cache_dir() {
            let updates_dir = cache_dir.join("updates");
            if let Ok(entries) = std::fs::read_dir(&updates_dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_file() {
                        let _ = std::fs::remove_file(path);
                    }
                }
            }
        }
        // On Android, exports go to the app-specific external Pictures directory
        // (`Android/data/<package>/files/Pictures/CosRelight`), which needs no
        // runtime storage permission and is reachable over USB / file managers.
        // Desktop keeps `%USERPROFILE%\Pictures\CosRelight`.
        #[cfg(target_os = "android")]
        let default_output_dir = app
            .path()
            .picture_dir()
            .map(|dir| dir.join("CosRelight"))
            .unwrap_or_else(|_| data_dir.join("exports"))
            .to_string_lossy()
            .into_owned();
        #[cfg(not(target_os = "android"))]
        let default_output_dir = config::default_output_dir();
        // Drop stale temporary picker copies from an interrupted Android import.
        let _ = std::fs::remove_dir_all(data_dir.join("picked"));
        let config = config::Config::load(&data_dir, &default_output_dir);
        let photos = library::load_library(&data_dir);
        Ok(Self {
            data_dir,
            originals_dir,
            previews_dir,
            references_dir,
            default_output_dir,
            config: Mutex::new(config),
            photos: Mutex::new(photos),
            cancel: AtomicBool::new(false),
        })
    }
}

/// Entry point for the Windows self-update helper process
/// (`cosrelight.exe --apply-update <installer> <parent_pid> <relaunch>`).
pub fn run_update_helper(installer: &str, parent_pid: &str, relaunch: &str) -> i32 {
    updater::run_update_helper(installer, parent_pid, relaunch)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();
    #[cfg(target_os = "android")]
    let builder = builder
        .plugin(tauri_plugin_android_fs::init())
        .plugin(updater::android_updater_plugin())
        .plugin(qr_scanner::android_qr_plugin());
    builder
        .setup(|app| {
            let state = AppState::new(app.handle())
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_bootstrap,
            commands::save_settings,
            commands::test_connection,
            commands::list_models,
            commands::pick_images,
            commands::pick_reference_image,
            commands::pick_output_dir,
            commands::import_images,
            commands::update_photo_options,
            commands::set_photo_reference,
            commands::clear_photo_reference,
            commands::copy_reference,
            commands::remove_photo,
            commands::clear_library,
            commands::get_photo_preview,
            commands::begin_batch,
            commands::cancel_batch,
            commands::retouch_photo,
            commands::select_candidate,
            commands::open_output_dir,
            commands::open_file_location,
            commands::clear_logs,
            commands::check_github_update,
            commands::download_and_install_update,
            commands::open_update_page,
            commands::generate_config_qr,
            commands::import_config_from_qr,
            commands::scan_qr,
        ])
        .run(tauri::generate_context!())
        .expect("error while running CosRelight");
}
