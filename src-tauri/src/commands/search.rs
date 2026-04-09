use crate::db::SearchResult;

#[tauri::command]
pub async fn search_conversations(query: String) -> Result<Vec<SearchResult>, String> {
    // Default to 100 results
    let limit = 100;
    crate::db::schema::search_messages(&query, limit)
}

#[tauri::command]
pub async fn search_messages(query: String, limit: i64) -> Result<Vec<SearchResult>, String> {
    crate::db::schema::search_messages(&query, limit as usize)
}

#[tauri::command]
pub async fn search_conversations_semantic(
    query: String,
    limit: Option<i64>,
    include_tool_messages: Option<bool>,
    include_system_messages: Option<bool>,
    min_message_length: Option<usize>
) -> Result<Vec<SearchResult>, String> {
    let limit = limit.unwrap_or(50) as usize;
    let include_tool = include_tool_messages.unwrap_or(false);
    let include_system = include_system_messages.unwrap_or(false);
    let min_length = min_message_length.unwrap_or(0);

    crate::db::schema::search_messages_semantic(
        &query,
        limit,
        include_tool,
        include_system,
        min_length
    ).await
}

#[tauri::command]
pub async fn check_vectorization_status() -> Result<VectorizationStatus, String> {
    crate::db::schema::get_vectorization_status()
}

#[derive(serde::Serialize)]
pub struct VectorizationStatus {
    pub total_messages: i64,
    pub vectorized_messages: i64,
    pub has_vectors: bool,
}