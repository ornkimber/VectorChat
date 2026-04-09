// ChatGPT Export Importer - Standalone CLI Tool
// Processes ChatGPT conversations.json exports into SQLite database

use serde_json::Value;
use std::collections::HashMap;
use std::env;
use std::fs::File;
use std::io::Read;
use std::path::Path;
use rusqlite::{Connection, params};
use chrono::{DateTime, Utc};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== ChatGPT Export Importer ===");
    println!("Standalone CLI tool for processing ChatGPT conversation exports\n");

    // Parse command line arguments
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <conversations.json> [output.db]", args[0]);
        eprintln!("Example: {} conversations.json chatgpt_archive.db", args[0]);
        std::process::exit(1);
    }

    let input_path = &args[1];
    let output_db = if args.len() > 2 {
        args[2].clone()
    } else {
        "chatgpt_archive.db".to_string()
    };

    // Validate input file exists
    if !Path::new(input_path).exists() {
        eprintln!("❌ Error: Input file not found: {}", input_path);
        std::process::exit(1);
    }

    println!("📂 Input: {}", input_path);
    println!("💾 Output: {}", output_db);
    println!("🔨 Processing...\n");

    // Process the import
    match process_import(input_path, &output_db) {
        Ok(stats) => {
            println!("\n=== ✅ Import Complete ===");
            println!("Total conversations: {}", stats.conversations);
            if stats.skipped > 0 {
                println!("  Skipped (unchanged): {} | New: {} | Updated: {}",
                    stats.skipped, stats.new_conversations, stats.updated_conversations);
            } else {
                println!("  New: {} | Updated: {}", stats.new_conversations, stats.updated_conversations);
            }
            println!("Total messages: {}", stats.messages);
            println!("  New: {} | Updated: {}", stats.new_messages, stats.updated_messages);
            if stats.new_messages + stats.updated_messages > 0 {
                println!("📊 Messages to vectorize: {}", stats.new_messages + stats.updated_messages);
            }
            println!("Errors encountered: {}", stats.errors);
            println!("Database created: {}", output_db);
            println!("File size: {} bytes", std::fs::metadata(&output_db)?.len());
            Ok(())
        },
        Err(e) => {
            eprintln!("\n❌ Import failed: {}", e);
            std::process::exit(1);
        }
    }
}

struct ImportStats {
    conversations: usize,
    messages: usize,
    errors: usize,
    new_conversations: usize,
    updated_conversations: usize,
    new_messages: usize,
    updated_messages: usize,
    skipped: usize,
}

fn process_import(input_path: &str, output_db: &str) -> Result<ImportStats, Box<dyn std::error::Error>> {
    // Read and parse JSON
    println!("📖 Reading JSON file...");
    let mut file = File::open(input_path)?;
    let mut content = String::new();
    file.read_to_string(&mut content)?;

    println!("📊 File size: {} characters", content.len());
    println!("🔍 Parsing JSON structure...");

    let json_value: Value = serde_json::from_str(&content)?;

    // Create database and schema
    println!("📦 Creating database schema...");
    let conn = Connection::open(output_db)?;

    // Enable foreign keys (required for CASCADE deletes)
    conn.execute("PRAGMA foreign_keys = ON", [])?;

    create_schema(&conn)?;

    // Process conversations
    let conversations = match json_value {
        Value::Array(convs) => convs,
        Value::Object(obj) => {
            if let Some(convs) = obj.get("conversations").and_then(|v| v.as_array()) {
                convs.clone()
            } else {
                vec![Value::Object(obj)]
            }
        },
        _ => {
            return Err("Unknown JSON format".into());
        }
    };

    println!("📝 Found {} conversations", conversations.len());

    let mut stats = ImportStats {
        conversations: 0,
        messages: 0,
        errors: 0,
        new_conversations: 0,
        updated_conversations: 0,
        new_messages: 0,
        updated_messages: 0,
        skipped: 0,
    };

    let total_conversations = conversations.len();

    // Process each conversation
    for (idx, conv_value) in conversations.iter().enumerate() {
        match process_conversation(&conn, conv_value, idx, &mut stats) {
            Ok(msg_count) => {
                let progress = ((idx + 1) as f64 / total_conversations as f64) * 100.0;

                if (idx + 1) % 100 == 0 || idx < 3 {
                    println!("  ✅ [{}/{} {:.1}%] Conversation {}: {} messages",
                        idx + 1, total_conversations, progress, idx + 1, msg_count);
                }
            },
            Err(e) => {
                stats.errors += 1;
                if stats.errors <= 5 {
                    eprintln!("  ❌ Conversation {}: {}", idx + 1, e);
                }
            }
        }

        // Periodic progress saving happens automatically via transactions
        // SQLite commits are expensive, so we rely on database integrity
    }

    // Create indexes for performance
    println!("🔧 Creating database indexes...");
    create_indexes(&conn)?;

    Ok(stats)
}

fn create_schema(conn: &Connection) -> Result<(), Box<dyn std::error::Error>> {
    // Conversations table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS conversations (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            create_time REAL,
            update_time REAL,
            current_node_id TEXT,
            message_count INTEGER DEFAULT 0,
            -- Additional metadata
            memory_scope TEXT,
            owner TEXT,
            pinned_time TEXT,
            sugar_item_id TEXT,
            sugar_item_visible INTEGER,
            current_node TEXT,
            raw_metadata TEXT
        )",
        []
    )?;

    // Messages table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS messages (
            id TEXT NOT NULL,
            conversation_id TEXT NOT NULL,
            parent_id TEXT,
            author_role TEXT NOT NULL,
            content TEXT NOT NULL,
            content_type TEXT DEFAULT 'text/plain',
            create_time REAL,
            update_time REAL,
            depth INTEGER DEFAULT 0,
            position INTEGER DEFAULT 0,
            -- Additional metadata
            recipient TEXT,
            status TEXT,
            end_turn INTEGER,
            weight REAL,
            has_code INTEGER DEFAULT 0,
            has_rich_content INTEGER DEFAULT 0,
            raw_metadata TEXT,
            PRIMARY KEY (id, conversation_id),
            FOREIGN KEY (conversation_id) REFERENCES conversations(id) ON DELETE CASCADE
        )",
        []
    )?;

    // Migrate: Add incremental import columns if they don't exist
    let has_last_import: bool = conn.query_row(
        "SELECT COUNT(*) FROM pragma_table_info('conversations') WHERE name='last_import_time'",
        [],
        |row| row.get::<_, i32>(0).map(|count| count > 0)
    ).unwrap_or(false);

    if !has_last_import {
        println!("🔧 Migrating conversations table: Adding incremental import columns...");
        conn.execute("ALTER TABLE conversations ADD COLUMN last_import_time REAL", [])?;
        conn.execute("ALTER TABLE conversations ADD COLUMN import_hash TEXT", [])?;
        // Update existing conversations with current timestamp
        conn.execute("UPDATE conversations SET last_import_time = strftime('%s', 'now') WHERE last_import_time IS NULL", [])?;
    }

    // Migrate: Add vectorization columns if they don't exist
    let has_vectorized: bool = conn.query_row(
        "SELECT COUNT(*) FROM pragma_table_info('messages') WHERE name='vectorized'",
        [],
        |row| row.get::<_, i32>(0).map(|count| count > 0)
    ).unwrap_or(false);

    if !has_vectorized {
        println!("🔧 Migrating messages table: Adding vectorization columns...");
        conn.execute("ALTER TABLE messages ADD COLUMN vectorized INTEGER DEFAULT 0", [])?;
        conn.execute("ALTER TABLE messages ADD COLUMN vector_id INTEGER", [])?;
    }

    // Note: message_vectors table is created by the vectorizer tool
    // We don't create it here since it's only needed for vectorization

    // Conversation attachments (for images, files, etc.)
    conn.execute(
        "CREATE TABLE IF NOT EXISTS conversation_attachments (
            id TEXT PRIMARY KEY,
            conversation_id TEXT NOT NULL,
            message_id TEXT,
            attachment_type TEXT,
            url TEXT,
            metadata TEXT,
            FOREIGN KEY (conversation_id) REFERENCES conversations(id) ON DELETE CASCADE,
            FOREIGN KEY (message_id) REFERENCES messages(id) ON DELETE SET NULL
        )",
        []
    )?;

    Ok(())
}

fn create_indexes(conn: &Connection) -> Result<(), Box<dyn std::error::Error>> {
    // Existing indexes
    conn.execute("CREATE INDEX IF NOT EXISTS idx_messages_conversation ON messages(conversation_id)", [])?;
    conn.execute("CREATE INDEX IF NOT EXISTS idx_messages_author ON messages(author_role)", [])?;
    conn.execute("CREATE INDEX IF NOT EXISTS idx_messages_create_time ON messages(create_time)", [])?;
    conn.execute("CREATE INDEX IF NOT EXISTS idx_conversations_update_time ON conversations(update_time)", [])?;
    conn.execute("CREATE INDEX IF NOT EXISTS idx_messages_content_type ON messages(content_type)", [])?;

    // New indexes for incremental processing
    conn.execute("CREATE INDEX IF NOT EXISTS idx_messages_vectorized ON messages(vectorized)", [])?;
    conn.execute("CREATE INDEX IF NOT EXISTS idx_messages_vector_id ON messages(vector_id)", [])?;
    conn.execute("CREATE INDEX IF NOT EXISTS idx_conversations_import_time ON conversations(last_import_time)", [])?;
    // Note: message_vectors indexes are created by the vectorizer tool

    Ok(())
}

fn process_conversation(conn: &Connection, conv_value: &Value, idx: usize, stats: &mut ImportStats) -> Result<usize, Box<dyn std::error::Error>> {
    // Extract conversation data
    let title = conv_value.get("title")
        .and_then(|v| v.as_str())
        .unwrap_or("(no title)")
        .to_string();

    let create_time = conv_value.get("create_time").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let update_time = conv_value.get("update_time").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let current_node = conv_value.get("current_node").and_then(|v| v.as_str()).map(String::from);

    // Generate conversation ID if not present
    let conversation_id = if let Some(id) = conv_value.get("id").and_then(|v| v.as_str()) {
        id.to_string()
    } else if let Some(id) = conv_value.get("conversation_id").and_then(|v| v.as_str()) {
        id.to_string()
    } else {
        // Generate ID from title and timestamp
        let input = format!("{}{}", title, create_time);
        let digest = md5::compute(input.as_bytes());
        format!("{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
            digest[0], digest[1], digest[2], digest[3], digest[4], digest[5], digest[6], digest[7],
            digest[8], digest[9], digest[10], digest[11], digest[12], digest[13], digest[14], digest[15])
    };

    // Check if conversation exists and is up-to-date (for resume capability)
    let existing_data: Option<(f64, String)> = conn.query_row(
        "SELECT update_time, COALESCE(import_hash, '') FROM conversations WHERE id = ?1",
        params![&conversation_id],
        |row| Ok((row.get(0)?, row.get(1)?))
    ).ok();

    // Calculate current hash for comparison
    let current_hash = format!("{:x}", md5::compute(format!("{}{}", title, update_time).as_bytes()));

    // Skip if conversation exists and is unchanged
    if let Some((ref existing_time, ref existing_hash)) = existing_data {
        if *existing_time >= update_time && existing_hash == &current_hash {
            stats.skipped += 1;
            stats.conversations += 1;
            // Get existing message count from database
            let msg_count: i64 = conn.query_row(
                "SELECT COUNT(*) FROM messages WHERE conversation_id = ?1",
                params![&conversation_id],
                |row| row.get(0)
            ).unwrap_or(0);
            return Ok(msg_count as usize);
        }
    }

    // Extract metadata
    let memory_scope = conv_value.get("memory_scope").and_then(|v| v.as_str()).map(String::from);
    let owner = conv_value.get("owner").and_then(|v| v.as_str()).map(String::from);
    let pinned_time = conv_value.get("pinned_time").and_then(|v| v.as_str()).map(String::from);
    let sugar_item_id = conv_value.get("sugar_item_id").and_then(|v| v.as_str()).map(String::from);
    let sugar_item_visible = conv_value.get("sugar_item_visible").and_then(|v| v.as_bool());

    // Store raw metadata as JSON
    let raw_metadata = extract_raw_metadata(conv_value);

    // Extract mapping
    let mapping = extract_mapping(conv_value)?;

    // Flatten tree to get messages
    let messages = flatten_tree(&mapping, &conversation_id);

    let is_new = existing_data.is_none();
    let is_updated = existing_data.as_ref().map_or(false, |(existing_time, _)| update_time > *existing_time);

    // UPSERT conversation
    conn.execute(
        "INSERT INTO conversations (
            id, title, create_time, update_time, current_node_id, message_count,
            memory_scope, owner, pinned_time, sugar_item_id, sugar_item_visible, current_node, raw_metadata,
            last_import_time, import_hash
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, strftime('%s', 'now'), ?14)
        ON CONFLICT(id) DO UPDATE SET
            title = excluded.title,
            update_time = excluded.update_time,
            current_node_id = excluded.current_node_id,
            message_count = excluded.message_count,
            memory_scope = excluded.memory_scope,
            owner = excluded.owner,
            pinned_time = excluded.pinned_time,
            sugar_item_id = excluded.sugar_item_id,
            sugar_item_visible = excluded.sugar_item_visible,
            current_node = excluded.current_node,
            raw_metadata = excluded.raw_metadata,
            last_import_time = excluded.last_import_time,
            import_hash = excluded.import_hash",
        params![
            conversation_id,
            title,
            create_time,
            update_time,
            current_node,
            messages.len() as i64,
            memory_scope,
            owner,
            pinned_time,
            sugar_item_id,
            sugar_item_visible,
            conv_value.get("current_node").and_then(|v| v.as_str()),
            raw_metadata,
            current_hash
        ]
    )?;

    // Track stats
    if is_new {
        stats.new_conversations += 1;
    } else if is_updated {
        stats.updated_conversations += 1;
    }
    stats.conversations += 1;

    // Handle messages - delete old ones if conversation was updated
    if is_updated {
        conn.execute(
            "DELETE FROM messages WHERE conversation_id = ?1",
            params![&conversation_id]
        )?;
    }

    // Insert messages
    for (position, message) in messages.iter().enumerate() {
        match insert_message(conn, message, position) {
            Ok(is_new_msg) => {
                stats.messages += 1;
                if is_new_msg {
                    stats.new_messages += 1;
                } else {
                    stats.updated_messages += 1;
                }
            },
            Err(e) => {
                stats.errors += 1;
                if stats.errors <= 5 {
                    eprintln!("  ⚠️  Message {} in conversation {}: {}", message.id, conversation_id, e);
                }
            }
        }
    }

    Ok(messages.len())
}

fn insert_message(conn: &Connection, msg: &Message, position: usize) -> Result<bool, Box<dyn std::error::Error>> {
    // Check if message already exists
    let existing = conn.query_row(
        "SELECT id FROM messages WHERE id = ?1 AND conversation_id = ?2",
        params![&msg.id, &msg.conversation_id],
        |_| Ok(())
    ).ok();

    let is_new = existing.is_none();

    // Insert or replace message
    conn.execute(
        "INSERT INTO messages (
            id, conversation_id, parent_id, author_role, content, content_type,
            create_time, update_time, depth, position, recipient, status,
            end_turn, weight, has_code, has_rich_content, raw_metadata, vectorized
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, 0)
        ON CONFLICT(id, conversation_id) DO UPDATE SET
            parent_id = excluded.parent_id,
            author_role = excluded.author_role,
            content = excluded.content,
            content_type = excluded.content_type,
            create_time = excluded.create_time,
            update_time = excluded.update_time,
            depth = excluded.depth,
            position = excluded.position,
            recipient = excluded.recipient,
            status = excluded.status,
            end_turn = excluded.end_turn,
            weight = excluded.weight,
            has_code = excluded.has_code,
            has_rich_content = excluded.has_rich_content,
            raw_metadata = excluded.raw_metadata,
            vectorized = 0",
        params![
            msg.id,
            msg.conversation_id,
            msg.parent_id,
            msg.role,
            msg.content,
            msg.content_type,
            msg.timestamp,
            msg.update_time,
            msg.depth as i64,
            position as i64,
            msg.recipient,
            msg.status,
            msg.end_turn,
            msg.weight,
            msg.has_code as i64,
            msg.has_rich_content as i64,
            msg.raw_metadata
        ]
    )?;
    Ok(is_new)
}

fn extract_raw_metadata(conv_value: &Value) -> Option<String> {
    let metadata_obj = conv_value.as_object()?;
    let mut metadata_map = serde_json::Map::new();

    // Extract metadata fields (exclude main conversation fields)
    let main_fields = ["title", "mapping", "create_time", "update_time", "current_node",
                      "id", "conversation_id", "conversations"];

    for (key, value) in metadata_obj {
        if !main_fields.contains(&key.as_str()) {
            metadata_map.insert(key.clone(), value.clone());
        }
    }

    if metadata_map.is_empty() {
        None
    } else {
        serde_json::to_string(&metadata_map).ok()
    }
}

fn extract_mapping(conv_value: &Value) -> Result<HashMap<String, Value>, Box<dyn std::error::Error>> {
    match conv_value.get("mapping") {
        Some(Value::Object(mapping)) => {
            let mut result = HashMap::new();
            for (key, value) in mapping {
                result.insert(key.clone(), value.clone());
            }
            Ok(result)
        },
        Some(_) => Err("Mapping is not an object".into()),
        None => Err("Mapping field missing".into())
    }
}

fn flatten_tree(mapping: &HashMap<String, Value>, conversation_id: &str) -> Vec<Message> {
    let mut messages = Vec::new();

    // Find root nodes
    let mut roots: Vec<String> = Vec::new();
    for (node_id, node_data) in mapping {
        if let Some(parent) = node_data.get("parent") {
            if parent.is_null() {
                roots.push(node_id.clone());
            }
        } else {
            roots.push(node_id.clone());
        }
    }

    if roots.is_empty() {
        // Process all nodes linearly
        for (node_id, node_data) in mapping {
            if let Some(msg) = extract_message(node_data, node_id, conversation_id) {
                messages.push(msg);
            }
        }
    } else {
        // Process trees
        for root_id in roots {
            traverse_tree(mapping, &root_id, 0, &mut messages, conversation_id);
        }
    }

    messages
}

fn traverse_tree(
    mapping: &HashMap<String, Value>,
    node_id: &str,
    depth: usize,
    messages: &mut Vec<Message>,
    conversation_id: &str
) {
    if let Some(node_data) = mapping.get(node_id) {
        if let Some(msg) = extract_message(node_data, node_id, conversation_id) {
            messages.push(msg);
        }

        if let Some(Value::Array(children)) = node_data.get("children") {
            for child_value in children {
                if let Some(child_id) = child_value.as_str() {
                    traverse_tree(mapping, child_id, depth + 1, messages, conversation_id);
                }
            }
        }
    }
}

fn extract_message(node_data: &Value, node_id: &str, conversation_id: &str) -> Option<Message> {
    let message_data = node_data.get("message")?;
    if message_data.is_null() {
        return None;
    }

    let message_obj = message_data.as_object()?;

    let role = message_obj.get("author")
        .and_then(|a| a.get("role"))
        .and_then(|r| r.as_str())
        .unwrap_or("unknown")
        .to_string();

    let timestamp = message_obj.get("create_time")
        .and_then(|t| t.as_f64())
        .unwrap_or(0.0);

    let update_time = message_obj.get("update_time").and_then(|t| t.as_f64());

    let parent_id = node_data.get("parent")
        .and_then(|p| p.as_str())
        .filter(|s| !s.is_empty())
        .map(String::from);

    let (content, content_type, has_code, has_rich_content) =
        extract_rich_content(message_obj.get("content")?);

    let recipient = message_obj.get("recipient")
        .and_then(|r| r.as_str())
        .map(String::from);

    let status = message_obj.get("status")
        .and_then(|s| s.as_str())
        .map(String::from);

    let end_turn = message_obj.get("end_turn").and_then(|e| e.as_bool());
    let weight = message_obj.get("weight").and_then(|w| w.as_f64());

    // Extract message metadata
    let raw_metadata = extract_message_metadata(message_obj);

    Some(Message {
        id: node_id.to_string(),
        conversation_id: conversation_id.to_string(),
        parent_id,
        role,
        content,
        content_type,
        timestamp,
        update_time,
        depth: 0,
        recipient,
        status,
        end_turn,
        weight,
        has_code,
        has_rich_content,
        raw_metadata,
    })
}

fn extract_message_metadata(message_obj: &serde_json::Map<String, Value>) -> Option<String> {
    let mut metadata_map = serde_json::Map::new();

    let main_fields = ["id", "author", "content", "create_time", "update_time",
                      "recipient", "status", "end_turn", "weight", "channel"];

    for (key, value) in message_obj {
        if !main_fields.contains(&key.as_str()) {
            metadata_map.insert(key.clone(), value.clone());
        }
    }

    if metadata_map.is_empty() {
        None
    } else {
        serde_json::to_string(&metadata_map).ok()
    }
}

fn extract_rich_content(content_value: &Value) -> (String, String, bool, bool) {
    match content_value {
        Value::String(text) => {
            let has_code = text.contains("```") || text.contains("`");
            let has_rich = text.contains("**") || text.contains("*") || text.contains("#") ||
                         text.contains("[") || text.contains("http");
            (text.clone(), "text/markdown".to_string(), has_code, has_rich)
        },
        Value::Object(obj) => {
            let content_type = obj.get("content_type")
                .and_then(|ct| ct.as_str())
                .unwrap_or("text/markdown")
                .to_string();

            if let Some(parts) = obj.get("parts").and_then(|p| p.as_array()) {
                let mut combined_content = String::new();
                let mut has_code = false;
                let mut has_rich = false;

                for part in parts {
                    match part {
                        Value::String(text) => {
                            has_code = has_code || text.contains("```") || text.contains("`");
                            has_rich = has_rich || text.contains("**") || text.contains("*") ||
                                      text.contains("#") || text.contains("[");
                            combined_content.push_str(text);
                            combined_content.push_str("\n");
                        },
                        Value::Object(part_obj) => {
                            if let Some(text) = part_obj.get("text").and_then(|t| t.as_str()) {
                                has_code = has_code || text.contains("```") || text.contains("`");
                                combined_content.push_str(text);
                                combined_content.push_str("\n");
                            }

                            if let Some(_language) = part_obj.get("language") {
                                has_code = true;
                                if let Some(code) = part_obj.get("code").and_then(|c| c.as_str()) {
                                    combined_content.push_str("```");
                                    if let Some(lang) = part_obj.get("language").and_then(|l| l.as_str()) {
                                        combined_content.push_str(lang);
                                    }
                                    combined_content.push_str("\n");
                                    combined_content.push_str(code);
                                    combined_content.push_str("\n```\n");
                                }
                            }

                            if part_obj.get("image_url").is_some() ||
                               part_obj.get("asset_pointer").is_some() {
                                has_rich = true;
                                combined_content.push_str(&format!("[EMBEDDED: {}]",
                                    serde_json::to_string(part_obj).unwrap_or_else(|_| "content".to_string())));
                            }
                        },
                        _ => {}
                    }
                }

                (combined_content, content_type, has_code, has_rich || has_code)
            } else {
                let json_str = serde_json::to_string(obj).unwrap_or_else(|_| "[complex]".to_string());
                (json_str, "application/json".to_string(), false, true)
            }
        },
        _ => ("[unsupported]".to_string(), "text/plain".to_string(), false, false)
    }
}

#[derive(Debug)]
struct Message {
    id: String,
    conversation_id: String,
    parent_id: Option<String>,
    role: String,
    content: String,
    content_type: String,
    timestamp: f64,
    update_time: Option<f64>,
    depth: usize,
    recipient: Option<String>,
    status: Option<String>,
    end_turn: Option<bool>,
    weight: Option<f64>,
    has_code: bool,
    has_rich_content: bool,
    raw_metadata: Option<String>,
}