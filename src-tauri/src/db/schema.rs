use rusqlite::{Connection, params};
use crate::db::models::{Conversation, Message, SearchResult, ConversationDetail, ConversationListItem};
use std::path::Path;

// For semantic search
use serde_json::json;

// Semantic search configuration
const OLLAMA_API_URL: &str = "http://localhost:11434";
const EMBEDDING_MODEL: &str = "nomic-embed-text";

// Simple database queries for the viewer app
// The database is created by the standalone importer

pub fn get_database_path() -> String {
    // The database is created by the importer in the project root
    // We need to look for it in the parent directory of src-tauri
    let mut path = std::env::current_dir().unwrap();

    // If we're in src-tauri, go up one level
    if path.ends_with("src-tauri") {
        path.pop();
    }

    path.push("chatgpt_archive.db");
    path.to_string_lossy().to_string()
}

pub fn get_conversation_list(limit: usize, offset: usize) -> Result<Vec<ConversationListItem>, String> {
    let db_path = get_database_path();
    if !Path::new(&db_path).exists() {
        return Err("Database not found. Please run the importer first.".to_string());
    }

    let conn = Connection::open(&db_path)
        .map_err(|e| format!("Failed to open database: {}", e))?;

    let mut stmt = conn.prepare(
        "SELECT id, title, create_time, update_time, message_count,
                (SELECT substr(content, 1, 200) FROM messages WHERE conversation_id = c.id AND content != '' LIMIT 1) as preview
         FROM conversations c
         ORDER BY update_time DESC
         LIMIT ?1 OFFSET ?2"
    ).map_err(|e| format!("Failed to prepare query: {}", e))?;

    let conversations = stmt.query_map(params![limit, offset], |row| {
        Ok(ConversationListItem {
            id: row.get(0)?,
            title: row.get(1)?,
            create_time: row.get(2)?,
            update_time: row.get(3)?,
            message_count: row.get(4)?,
            preview: row.get::<_, Option<String>>(5)?.unwrap_or_default(),
        })
    })
    .map_err(|e| format!("Failed to execute query: {}", e))?
    .collect::<Result<Vec<_>, _>>()
    .map_err(|e| format!("Failed to collect results: {}", e))?;

    Ok(conversations)
}

pub fn get_conversation_count() -> Result<i64, String> {
    let db_path = get_database_path();
    if !Path::new(&db_path).exists() {
        return Ok(0);
    }

    let conn = Connection::open(&db_path)
        .map_err(|e| format!("Failed to open database: {}", e))?;

    conn.query_row("SELECT COUNT(*) FROM conversations", [], |row| row.get(0))
        .map_err(|e| format!("Failed to get count: {}", e))
}

pub fn get_conversation_detail(id: &str) -> Result<ConversationDetail, String> {
    let db_path = get_database_path();
    if !Path::new(&db_path).exists() {
        return Err("Database not found. Please run the importer first.".to_string());
    }

    let conn = Connection::open(&db_path)
        .map_err(|e| format!("Failed to open database: {}", e))?;

    // Get conversation
    let conversation = conn.query_row(
        "SELECT id, title, create_time, update_time, current_node_id, message_count,
                memory_scope, owner, pinned_time, sugar_item_id, sugar_item_visible
         FROM conversations WHERE id = ?1",
        params![id],
        |row| {
            Ok(Conversation {
                id: row.get(0)?,
                title: row.get(1)?,
                create_time: row.get(2)?,
                update_time: row.get(3)?,
                current_node_id: row.get(4)?,
                message_count: row.get(5)?,
                memory_scope: row.get(6)?,
                owner: row.get(7)?,
                pinned_time: row.get(8)?,
                sugar_item_id: row.get(9)?,
                sugar_item_visible: row.get(10)?,
            })
        }
    )
    .map_err(|e| format!("Failed to get conversation: {}", e))?;

    // Get messages
    let mut stmt = conn.prepare(
        "SELECT id, conversation_id, parent_id, author_role, content, content_type,
                create_time, update_time, depth, position, recipient, status,
                end_turn, weight, has_code, has_rich_content
         FROM messages
         WHERE conversation_id = ?1
         ORDER BY position ASC"
    )
    .map_err(|e| format!("Failed to prepare messages query: {}", e))?;

    let messages = stmt.query_map(params![id], |row| {
        Ok(Message {
            id: row.get(0)?,
            conversation_id: row.get(1)?,
            parent_id: row.get(2)?,
            author_role: row.get(3)?,
            content: row.get(4)?,
            content_type: row.get(5)?,
            create_time: row.get(6)?,
            update_time: row.get(7)?,
            depth: row.get(8)?,
            position: row.get(9)?,
            recipient: row.get(10)?,
            status: row.get(11)?,
            end_turn: row.get(12)?,
            weight: row.get(13)?,
            has_code: row.get(14)?,
            has_rich_content: row.get(15)?,
        })
    })
    .map_err(|e| format!("Failed to execute messages query: {}", e))?
    .collect::<Result<Vec<_>, _>>()
    .map_err(|e| format!("Failed to collect messages: {}", e))?;

    Ok(ConversationDetail { conversation, messages })
}

pub fn search_messages(query: &str, limit: usize) -> Result<Vec<SearchResult>, String> {
    let db_path = get_database_path();
    if !Path::new(&db_path).exists() {
        return Err("Database not found. Please run the importer first.".to_string());
    }

    let conn = Connection::open(&db_path)
        .map_err(|e| format!("Failed to open database: {}", e))?;

    let search_pattern = format!("%{}%", query);

    let mut stmt = conn.prepare(
        "SELECT m.conversation_id, c.title, m.id, m.content, m.author_role,
                (CASE WHEN m.content LIKE ?1 THEN 1 ELSE 0 END) as exact_match,
                LENGTH(m.content) as content_length
         FROM messages m
         JOIN conversations c ON m.conversation_id = c.id
         WHERE m.content LIKE ?1
         ORDER BY exact_match DESC, content_length DESC
         LIMIT ?2"
    )
    .map_err(|e| format!("Failed to prepare search query: {}", e))?;

    let results = stmt.query_map(params![search_pattern, limit], |row| {
        Ok(SearchResult {
            conversation_id: row.get(0)?,
            conversation_title: row.get(1)?,
            message_id: row.get(2)?,
            content: row.get(3)?,
            author_role: row.get(4)?,
            rank: row.get::<_, f64>(5)? + (row.get::<_, f64>(6)? as f64 / 10000.0),
        })
    })
    .map_err(|e| format!("Failed to execute search: {}", e))?
    .collect::<Result<Vec<_>, _>>()
    .map_err(|e| format!("Failed to collect search results: {}", e))?;

    Ok(results)
}

pub fn check_database_exists() -> bool {
    let db_path = get_database_path();
    Path::new(&db_path).exists()
}

// Semantic search using vector embeddings with filters
pub async fn search_messages_semantic(
    query: &str,
    limit: usize,
    include_tool_messages: bool,
    include_system_messages: bool,
    min_message_length: usize,
) -> Result<Vec<SearchResult>, String> {
    let db_path = get_database_path();
    if !Path::new(&db_path).exists() {
        return Err("Database not found. Please run the importer first.".to_string());
    }

    // Generate embedding for the search query
    let query_embedding = generate_embedding(query).await
        .map_err(|e| format!("Failed to generate query embedding: {}", e))?;

    let conn = Connection::open(&db_path)
        .map_err(|e| format!("Failed to open database: {}", e))?;

    // Build filter conditions
    let mut filter_conditions = vec!["m.vectorized = 1".to_string()];
    if !include_tool_messages {
        filter_conditions.push("m.author_role != 'tool'".to_string());
    }
    if !include_system_messages {
        filter_conditions.push("m.author_role != 'system'".to_string());
    }
    if min_message_length > 0 {
        filter_conditions.push(format!("LENGTH(m.content) >= {}", min_message_length));
    }

    let where_clause = filter_conditions.join(" AND ");

    // Get all vectors and calculate cosine similarity
    let mut stmt = conn.prepare(
        &format!(
            "SELECT mv.message_id, mv.vector_data, m.conversation_id, c.title,
                    m.content, m.author_role
             FROM message_vectors mv
             JOIN messages m ON mv.message_id = m.id AND mv.conversation_id = m.conversation_id
             JOIN conversations c ON m.conversation_id = c.id
             WHERE {}",
            where_clause
        )
    ).map_err(|e| format!("Failed to prepare vector query: {}", e))?;

    let mut results: Vec<(SearchResult, f64)> = Vec::new();

    let vectors = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?, // message_id
            row.get::<_, Vec<u8>>(1)?, // vector_data
            row.get::<_, String>(2)?, // conversation_id
            row.get::<_, String>(3)?, // conversation_title
            row.get::<_, String>(4)?, // content
            row.get::<_, String>(5)?, // author_role
        ))
    })
    .map_err(|e| format!("Failed to execute vector query: {}", e))?;

    for vector_result in vectors {
        let (message_id, vector_data, conversation_id, conversation_title, content, author_role) = vector_result
            .map_err(|e| format!("Failed to process vector result: {}", e))?;

        // Deserialize vector
        let embedding: Vec<f32> = vector_data
            .chunks(4)
            .map(|chunk| {
                let bytes = [chunk[0], chunk[1], chunk[2], chunk[3]];
                f32::from_le_bytes(bytes)
            })
            .collect();

        // Calculate cosine similarity
        let similarity = cosine_similarity(&query_embedding, &embedding);

        let search_result = SearchResult {
            conversation_id: conversation_id.clone(),
            conversation_title: conversation_title.clone(),
            message_id: message_id.clone(),
            content: content.clone(),
            author_role: author_role.clone(),
            rank: similarity,
        };

        results.push((search_result, similarity));
    }

    // Sort by similarity (descending) and take top results
    results.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

    let final_results: Vec<SearchResult> = results.into_iter()
        .take(limit)
        .map(|(result, _)| result)
        .collect();

    Ok(final_results)
}

// Helper function to calculate cosine similarity
fn cosine_similarity(a: &[f32], b: &[f32]) -> f64 {
    if a.len() != b.len() {
        return 0.0;
    }

    let dot_product: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    let magnitude_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let magnitude_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();

    if magnitude_a == 0.0 || magnitude_b == 0.0 {
        0.0
    } else {
        (dot_product / (magnitude_a * magnitude_b)) as f64
    }
}

// Generate embedding using Ollama API
async fn generate_embedding(text: &str) -> Result<Vec<f32>, Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();
    let url = format!("{}/api/embeddings", OLLAMA_API_URL);

    // Truncate text if needed
    let truncated_text = if text.len() > 8000 {
        text.chars().take(8000).collect::<String>()
    } else {
        text.to_string()
    };

    let request_body = json!({
        "model": EMBEDDING_MODEL,
        "prompt": truncated_text
    });

    let response = client
        .post(&url)
        .json(&request_body)
        .timeout(std::time::Duration::from_secs(30))
        .send()
        .await
        .map_err(|e| format!("Failed to connect to Ollama: {}", e))?;

    if !response.status().is_success() {
        let error_text = response.text().await.unwrap_or_default();
        return Err(format!("Ollama API error: {}", error_text).into());
    }

    let response_json: serde_json::Value = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse response: {}", e))?;

    let embedding = response_json["embedding"]
        .as_array()
        .ok_or("Invalid response format: missing embedding field")?
        .iter()
        .map(|v| v.as_f64().unwrap_or(0.0) as f32)
        .collect();

    Ok(embedding)
}

// Get vectorization status
pub fn get_vectorization_status() -> Result<crate::commands::search::VectorizationStatus, String> {
    let db_path = get_database_path();
    if !Path::new(&db_path).exists() {
        return Ok(crate::commands::search::VectorizationStatus {
            total_messages: 0,
            vectorized_messages: 0,
            has_vectors: false,
        });
    }

    let conn = Connection::open(&db_path)
        .map_err(|e| format!("Failed to open database: {}", e))?;

    // Check if message_vectors table exists
    let has_vectors: bool = conn.query_row(
        "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='message_vectors'",
        [],
        |row| row.get::<_, i32>(0).map(|count| count > 0)
    ).unwrap_or(false);

    if !has_vectors {
        return Ok(crate::commands::search::VectorizationStatus {
            total_messages: 0,
            vectorized_messages: 0,
            has_vectors: false,
        });
    }

    // Get counts
    let total_messages: i64 = conn.query_row(
        "SELECT COUNT(*) FROM messages WHERE content IS NOT NULL AND content != ''",
        [],
        |row| row.get(0)
    ).unwrap_or(0);

    let vectorized_messages: i64 = conn.query_row(
        "SELECT COUNT(*) FROM message_vectors",
        [],
        |row| row.get(0)
    ).unwrap_or(0);

    Ok(crate::commands::search::VectorizationStatus {
        total_messages,
        vectorized_messages,
        has_vectors: true,
    })
}