use serde::{Deserialize, Serialize};

// Simple models for the viewer app - corresponds to database schema

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Conversation {
    pub id: String,
    pub title: String,
    pub create_time: f64,
    pub update_time: f64,
    pub current_node_id: Option<String>,
    pub message_count: i64,
    // Additional metadata
    pub memory_scope: Option<String>,
    pub owner: Option<String>,
    pub pinned_time: Option<String>,
    pub sugar_item_id: Option<String>,
    pub sugar_item_visible: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Message {
    pub id: String,
    pub conversation_id: String,
    pub parent_id: Option<String>,
    pub author_role: String,
    pub content: String,
    pub content_type: String,
    pub create_time: f64,
    pub update_time: Option<f64>,
    pub depth: i32,
    pub position: i32,
    // Additional metadata
    pub recipient: Option<String>,
    pub status: Option<String>,
    pub end_turn: Option<bool>,
    pub weight: Option<f64>,
    pub has_code: bool,
    pub has_rich_content: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SearchResult {
    pub conversation_id: String,
    pub conversation_title: String,
    pub message_id: String,
    pub content: String,
    pub author_role: String,
    pub rank: f64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ConversationDetail {
    pub conversation: Conversation,
    pub messages: Vec<Message>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ConversationListItem {
    pub id: String,
    pub title: String,
    pub create_time: f64,
    pub update_time: f64,
    pub message_count: i64,
    pub preview: String,
}