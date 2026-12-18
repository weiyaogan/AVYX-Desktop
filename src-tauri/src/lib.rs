pub mod ai;
pub mod commands;
pub mod db;
pub mod monitor;
pub mod queue_tests;

use std::sync::Mutex;
use tauri::Manager;
use tauri_plugin_single_instance::init as single_instance_init;
use tokio::sync::watch;

pub struct AppState {
    pub monitor: Mutex<Option<monitor::MonitorEngine>>,
    pub cancel_investigation: Mutex<Option<watch::Sender<bool>>>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Register the single-instance plugin FIRST, before any other plugin
        // or worker setup, so only one AVYX desktop process owns the queue
        // and can start the investigation queue worker.
        .plugin(single_instance_init(|_app, _argv, _cwd| {
            // A second instance was launched. Focus the existing main window
            // instead of starting a second process / queue worker.
            if let Some(window) = _app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .manage(AppState {
            monitor: Mutex::new(None),
            cancel_investigation: Mutex::new(None),
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_overview_state,
            commands::get_incidents,
            commands::get_investigation_report,
            commands::trigger_investigation,
            commands::cancel_investigation,
            commands::get_nvidia_api_key_status,
            commands::set_nvidia_api_key,
            commands::delete_nvidia_api_key,
            commands::test_nvidia_api_key,
            commands::get_nvidia_model,
            commands::get_auto_investigate,
            commands::set_auto_investigate,
            commands::get_cloud_ai_consent,
            commands::set_cloud_ai_consent,
        ])
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }

            // Initialize database first before starting background workers
            if let Err(e) = db::init_db() {
                log::error!("Database initialization failed: {}", e);
                eprintln!("Database initialization failed: {}", e);
                return Err(Box::new(std::io::Error::new(std::io::ErrorKind::Other, format!("Database init error: {}", e))));
            }
            log::info!("Database initialized successfully at {:?}", db::get_db_path());

            // Start Windows Event Log monitoring
            match monitor::start_monitoring(app.handle().clone()) {
                Ok(engine) => {
                    if let Ok(mut lock) = app.state::<AppState>().monitor.lock() {
                        *lock = Some(engine);
                    }
                    log::info!("Windows Event Log engine initialized and active");
                }
                Err(e) => {
                    log::warn!("Could not start Windows Event Log monitor: {}", e);
                }
            }

            // Start AI investigation queue worker
            let app_handle = app.handle().clone();
            let db_path = db::get_db_path();
            tauri::async_runtime::spawn(async move {
                ai::start_queue_worker(
                    app_handle,
                    db_path.as_path(),
                    "https://integrate.api.nvidia.com/v1/chat/completions",
                )
                .await;
            });

            // Window verification & diagnostic
            match app.get_webview_window("main") {
                Some(window) => {
                    log::info!("'main' webview window exists. Is visible: {:?}", window.is_visible());
                    println!("'main' webview window exists. Is visible: {:?}", window.is_visible());
                    if let Err(e) = window.show() {
                        log::error!("Failed to show 'main' window: {}", e);
                        eprintln!("Failed to show 'main' window: {}", e);
                    }
                    if let Err(e) = window.set_focus() {
                        log::error!("Failed to focus 'main' window: {}", e);
                        eprintln!("Failed to focus 'main' window: {}", e);
                    }
                }
                None => {
                    log::warn!("'main' webview window not found in setup. Creating window programmatically...");
                    println!("'main' webview window not found in setup. Creating window programmatically...");
                    match tauri::WebviewWindowBuilder::new(
                        app,
                        "main",
                        tauri::WebviewUrl::App("index.html".into()),
                    )
                    .title("AVYX")
                    .inner_size(1280.0, 800.0)
                    .resizable(true)
                    .fullscreen(false)
                    .visible(true)
                    .build()
                    {
                        Ok(new_window) => {
                            log::info!("Programmatically created 'main' webview window successfully.");
                            println!("Programmatically created 'main' webview window successfully.");
                            let _ = new_window.show();
                            let _ = new_window.set_focus();
                        }
                        Err(e) => {
                            log::error!("Failed to programmatically create 'main' webview window: {}", e);
                            eprintln!("Failed to programmatically create 'main' webview window: {}", e);
                        }
                    }
                }
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while building tauri application");
}
