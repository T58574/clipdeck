pub mod commands;
pub mod diagnostics;
pub mod domain;
pub mod engine;
pub mod fallback_engine;
pub mod format_resolver;
pub mod processor;
pub mod queue;
pub mod security;
pub mod storage;
pub mod updater;
pub mod url_intelligence;
pub mod validator;

use std::sync::Arc;

use commands::*;
use engine::YtDlpEngine;
use processor::FFmpegProcessor;
use queue::QueueManager;
use storage::Database;
use validator::FFprobeValidator;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let db = Arc::new(Database::new(None).expect("Failed to initialize SQLite database"));
    let settings = db.get_settings().unwrap_or_default();

    let yt_engine = Arc::new(YtDlpEngine::new(
        settings.custom_yt_dlp_path.as_deref(),
        settings.custom_ffmpeg_path.as_deref(),
    ));

    let processor = Arc::new(FFmpegProcessor::new(settings.custom_ffmpeg_path.as_deref()));
    let validator = Arc::new(FFprobeValidator::new(settings.custom_ffprobe_path.as_deref()));

    let queue_manager = Arc::new(QueueManager::new(
        Arc::clone(&db),
        Arc::clone(&yt_engine) as Arc<dyn engine::DownloaderEngine>,
        Arc::clone(&processor) as Arc<dyn processor::MediaProcessor>,
        Arc::clone(&validator) as Arc<dyn validator::MediaValidator>,
        None,
    ));

    let app_state = AppState {
        db: Arc::clone(&db),
        engine: Arc::clone(&yt_engine) as Arc<dyn engine::DownloaderEngine>,
        queue_manager: Arc::clone(&queue_manager),
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(app_state)
        .setup(move |app| {
            use tauri::Manager;
            if let Some(window) = app.get_webview_window("main") {
                if let Some(icon) = app.default_window_icon() {
                    let _ = window.set_icon(icon.clone());
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            analyze_url,
            extract_playlist,
            analyze_batch,
            start_download,
            cancel_download,
            pause_download,
            resume_download,
            retry_download,
            retry_all_failed,
            get_queue,
            clear_completed_queue,
            get_queue_stats,
            get_library,
            delete_library_item,
            toggle_library_favorite,
            check_duplicate,
            get_settings,
            save_settings,
            get_presets,
            save_preset,
            delete_preset,
            run_diagnostics,
            export_diagnostic_report,
            get_engine_status,
            update_engine,
            get_diagnostic_logs,
            open_media_file,
            reveal_in_folder
        ])
        .run(tauri::generate_context!())
        .expect("error while running 0xYTDownload application");
}
