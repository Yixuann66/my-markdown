// Prevents additional console window on Windows in release
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod config;
mod db;
mod services;
mod ai;

use commands::note_commands;
use commands::ai_commands;
use tracing_subscriber;

fn main() {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    tracing::info!("Starting My Markdown...");

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![
            note_commands::get_notes,
            note_commands::save_note,
            note_commands::delete_note,
            note_commands::search_notes,
            ai_commands::complete_text,
            ai_commands::proofread,
            ai_commands::summarize,
            ai_commands::format_markdown,
        ])
        .setup(|app| {
            // Initialize database
            db::init_db()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
