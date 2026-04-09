use rusqlite::Connection;
use std::path::Path;

pub struct Database {
    pub path: String,
}

impl Database {
    pub fn new() -> Result<Self, String> {
        let path = super::schema::get_database_path();

        if !Path::new(&path).exists() {
            return Err(format!("Database not found: {}", path));
        }

        Ok(Database { path })
    }

    pub fn get_connection(&self) -> Result<Connection, String> {
        Connection::open(&self.path)
            .map_err(|e| format!("Failed to open database: {}", e))
    }
}

// Re-export schema functions for convenience
pub use super::schema::{
    get_conversation_list,
    get_conversation_count,
    get_conversation_detail,
    search_messages,
    check_database_exists,
};