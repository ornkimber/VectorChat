use crate::db::{ConversationDetail, ConversationListItem};

#[tauri::command]
pub async fn get_conversation(id: String) -> Result<ConversationDetail, String> {
    crate::db::schema::get_conversation_detail(&id)
}

#[tauri::command]
pub async fn list_conversations(offset: i64, limit: i64) -> Result<Vec<ConversationListItem>, String> {
    crate::db::schema::get_conversation_list(limit as usize, offset as usize)
}

#[tauri::command]
pub async fn get_conversation_count() -> Result<i64, String> {
    crate::db::schema::get_conversation_count()
}

#[tauri::command]
pub async fn check_database() -> Result<bool, String> {
    Ok(crate::db::schema::check_database_exists())
}