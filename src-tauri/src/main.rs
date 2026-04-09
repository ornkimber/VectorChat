// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod db;

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            // Search commands
            commands::search::search_conversations,
            commands::search::search_messages,
            commands::search::search_conversations_semantic,
            commands::search::check_vectorization_status,
            // Conversation commands
            commands::conversations::get_conversation,
            commands::conversations::list_conversations,
            commands::conversations::get_conversation_count,
            commands::conversations::check_database,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}