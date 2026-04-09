// ChatGPT Message Vectorizer - Standalone CLI Tool
// Generates embeddings for un-vectorized messages using Ollama API

use std::env;
use std::path::Path;
use rusqlite::{Connection, params};
use chrono::Utc;
use serde_json::json;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== ChatGPT Message Vectorizer ===");
    println!("Generates embeddings using Ollama local API\n");

    // Parse command line arguments
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <database.db> [options]", args[0]);
        eprintln!("Options:");
        eprintln!("  --model <name>     Ollama model (default: nomic-embed-text)");
        eprintln!("  --batch-size <n>   Batch size for processing (default: 32)");
        eprintln!("  --force            Re-vectorize all messages");
        eprintln!("  --limit <n>        Limit number of messages to process");
        eprintln!("  --api-url <url>    Ollama API URL (default: http://localhost:11434)");
        eprintln!("\nExample: {} chatgpt_archive.db --batch-size 64", args[0]);
        eprintln!("\nMake sure Ollama is running: ollama serve");
        std::process::exit(1);
    }

    let db_path = &args[1];
    let mut model_name = "nomic-embed-text".to_string();
    let mut batch_size = 32;
    let mut force = false;
    let mut limit: Option<usize> = None;
    let mut api_url = "http://localhost:11434".to_string();

    // Parse options
    let mut i = 2;
    while i < args.len() {
        match args[i].as_str() {
            "--model" => {
                if i + 1 < args.len() {
                    model_name = args[i + 1].clone();
                    i += 2;
                } else {
                    eprintln!("Error: --model requires an argument");
                    std::process::exit(1);
                }
            },
            "--batch-size" => {
                if i + 1 < args.len() {
                    batch_size = args[i + 1].parse::<usize>()?;
                    i += 2;
                } else {
                    eprintln!("Error: --batch-size requires an argument");
                    std::process::exit(1);
                }
            },
            "--force" => {
                force = true;
                i += 1;
            },
            "--limit" => {
                if i + 1 < args.len() {
                    limit = Some(args[i + 1].parse::<usize>()?);
                    i += 2;
                } else {
                    eprintln!("Error: --limit requires an argument");
                    std::process::exit(1);
                }
            },
            "--api-url" => {
                if i + 1 < args.len() {
                    api_url = args[i + 1].clone();
                    i += 2;
                } else {
                    eprintln!("Error: --api-url requires an argument");
                    std::process::exit(1);
                }
            },
            _ => {
                eprintln!("Error: Unknown option {}", args[i]);
                std::process::exit(1);
            }
        }
    }

    // Validate database exists
    if !Path::new(db_path).exists() {
        eprintln!("❌ Error: Database not found: {}", db_path);
        eprintln!("   Please run the importer first to create the database.");
        std::process::exit(1);
    }

    // Test Ollama connection
    println!("🔍 Checking Ollama connection at {}...", api_url);
    match test_ollama_connection(&api_url).await {
        Ok(_) => println!("✅ Ollama is running"),
        Err(e) => {
            eprintln!("❌ Cannot connect to Ollama: {}", e);
            eprintln!("   Make sure Ollama is installed and running:");
            eprintln!("   1. Download from https://ollama.ai");
            eprintln!("   2. Run: ollama serve");
            eprintln!("   3. Pull model: ollama pull {}", model_name);
            std::process::exit(1);
        }
    }

    println!("📂 Database: {}", db_path);
    println!("🤖 Model: {}", model_name);
    println!("📦 Batch size: {}", batch_size);
    if force {
        println!("⚠️  Force mode: Re-vectorizing all messages");
    }
    if let Some(limit) = limit {
        println!("📊 Limit: {} messages", limit);
    }
    println!("🔨 Processing...\n");

    // Process the vectorization
    match process_vectorization(db_path, &model_name, batch_size, force, limit, &api_url).await {
        Ok(stats) => {
            println!("\n=== ✅ Vectorization Complete ===");
            println!("Messages processed: {}", stats.total_processed);
            println!("Successfully vectorized: {}", stats.successful);
            println!("Failed: {}", stats.failed);
            println!("Time elapsed: {:.2}s", stats.duration.num_seconds() as f64 + stats.duration.subsec_nanos() as f64 / 1e9);
            if stats.total_processed > 0 {
                println!("Average time: {:.2}ms per message",
                    (stats.duration.num_milliseconds() as f64) / stats.total_processed as f64);
            }
            Ok(())
        },
        Err(e) => {
            eprintln!("\n❌ Vectorization failed: {}", e);
            std::process::exit(1);
        }
    }
}

struct VectorizerStats {
    total_processed: usize,
    successful: usize,
    failed: usize,
    duration: chrono::Duration,
}

async fn process_vectorization(
    db_path: &str,
    model_name: &str,
    batch_size: usize,
    force: bool,
    limit: Option<usize>,
    api_url: &str,
) -> Result<VectorizerStats, Box<dyn std::error::Error>> {
    let start_time = Utc::now();
    let conn = Connection::open(db_path)?;

    // Ensure vector tables exist
    create_vector_tables(&conn)?;

    // Get messages to vectorize
    let messages_to_process = get_unvectorized_messages(&conn, force, limit)?;

    println!("📊 Found {} messages to vectorize", messages_to_process.len());

    if messages_to_process.is_empty() {
        return Ok(VectorizerStats {
            total_processed: 0,
            successful: 0,
            failed: 0,
            duration: chrono::Duration::zero(),
        });
    }

    let mut stats = VectorizerStats {
        total_processed: 0,
        successful: 0,
        failed: 0,
        duration: chrono::Duration::zero(),
    };

    // Process messages
    for (idx, message) in messages_to_process.iter().enumerate() {
        match vectorize_message(&conn, message, model_name, api_url).await {
            Ok(_) => {
                stats.successful += 1;
                stats.total_processed += 1;

                if (idx + 1) % batch_size == 0 || idx < 3 {
                    println!("  ✅ [{}/{}] Message {} vectorized",
                        idx + 1, messages_to_process.len(), message.id);
                }
            },
            Err(e) => {
                stats.failed += 1;
                stats.total_processed += 1;
                eprintln!("  ❌ [{}/{}] Message {} failed: {}",
                    idx + 1, messages_to_process.len(), message.id, e);
            }
        }

        if let Some(limit) = limit {
            if stats.total_processed >= limit {
                break;
            }
        }
    }

    let end_time = Utc::now();
    stats.duration = end_time - start_time;

    Ok(stats)
}

#[derive(Clone)]
struct MessageToVectorize {
    id: String,
    conversation_id: String,
    content: String,
    author_role: String,
}

fn create_vector_tables(conn: &Connection) -> Result<(), Box<dyn std::error::Error>> {
    // Check if message_vectors table exists and recreate it if needed
    let table_exists: bool = conn.query_row(
        "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='message_vectors'",
        [],
        |row| row.get::<_, i32>(0).map(|count| count > 0)
    ).unwrap_or(false);

    if table_exists {
        // Drop and recreate the table to ensure clean state
        println!("🔧 Recreating message_vectors table...");
        conn.execute("DROP TABLE IF EXISTS message_vectors", [])?;
    }

    // Create message_vectors table with composite key to handle duplicate message IDs
    // We use (message_id, conversation_id) as unique key since message_id alone may have duplicates
    conn.execute(
        "CREATE TABLE message_vectors (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            message_id TEXT NOT NULL,
            conversation_id TEXT NOT NULL,
            vector_data BLOB NOT NULL,
            embedding_model TEXT NOT NULL,
            vector_dimension INTEGER NOT NULL,
            created_at REAL DEFAULT (strftime('%s', 'now')),
            UNIQUE(message_id, conversation_id)
        )",
        []
    )?;

    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_vectors_message_id ON message_vectors(message_id)",
        []
    )?;

    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_vectors_conversation_id ON message_vectors(conversation_id)",
        []
    )?;

    // Migrate: Add missing columns to messages table if they don't exist
    // Check if vectorized column exists
    let has_vectorized: bool = conn.query_row(
        "SELECT COUNT(*) FROM pragma_table_info('messages') WHERE name='vectorized'",
        [],
        |row| row.get::<_, i32>(0).map(|count| count > 0)
    ).unwrap_or(false);

    if !has_vectorized {
        println!("🔧 Migrating database: Adding vectorization columns...");
        conn.execute("ALTER TABLE messages ADD COLUMN vectorized INTEGER DEFAULT 0", [])?;
        conn.execute("ALTER TABLE messages ADD COLUMN vector_id INTEGER", [])?;
        println!("✅ Migration complete");
    }

    // Check if conversations table needs migration
    let has_import_time: bool = conn.query_row(
        "SELECT COUNT(*) FROM pragma_table_info('conversations') WHERE name='last_import_time'",
        [],
        |row| row.get::<_, i32>(0).map(|count| count > 0)
    ).unwrap_or(false);

    if !has_import_time {
        conn.execute("ALTER TABLE conversations ADD COLUMN last_import_time REAL", [])?;
        conn.execute("ALTER TABLE conversations ADD COLUMN import_hash TEXT", [])?;
        // Update existing conversations with current timestamp
        conn.execute("UPDATE conversations SET last_import_time = strftime('%s', 'now') WHERE last_import_time IS NULL", [])?;
    }

    Ok(())
}

fn get_unvectorized_messages(
    conn: &Connection,
    force: bool,
    limit: Option<usize>,
) -> Result<Vec<MessageToVectorize>, Box<dyn std::error::Error>> {
    let sql = if force {
        // Get all messages if force mode
        "SELECT id, conversation_id, content, author_role
         FROM messages
         WHERE content IS NOT NULL AND content != ''
         ORDER BY create_time DESC"
    } else {
        // Get only un-vectorized messages
        "SELECT id, conversation_id, content, author_role
         FROM messages
         WHERE vectorized = 0 AND content IS NOT NULL AND content != ''
         ORDER BY create_time DESC"
    };

    let mut stmt = conn.prepare(sql)?;

    let messages = stmt.query_map([], |row| {
        Ok(MessageToVectorize {
            id: row.get(0)?,
            conversation_id: row.get(1)?,
            content: row.get(2)?,
            author_role: row.get(3)?,
        })
    })?
    .collect::<Result<Vec<_>, _>>()?;

    // Apply limit if specified
    let limited = if let Some(limit) = limit {
        messages.into_iter().take(limit).collect()
    } else {
        messages
    };

    Ok(limited)
}

async fn vectorize_message(
    conn: &Connection,
    message: &MessageToVectorize,
    model_name: &str,
    api_url: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    // Try to generate embedding with progressive truncation if needed
    let embedding = generate_embedding_with_retry(&message.content, model_name, api_url).await?;

    // Serialize vector to bytes
    let vector_bytes: Vec<u8> = embedding
        .iter()
        .flat_map(|&v| v.to_le_bytes().to_vec())
        .collect();

    // Insert or replace vector using composite key
    conn.execute(
        "INSERT INTO message_vectors (message_id, conversation_id, vector_data, embedding_model, vector_dimension)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(message_id, conversation_id) DO UPDATE SET
            vector_data = excluded.vector_data,
            embedding_model = excluded.embedding_model,
            vector_dimension = excluded.vector_dimension,
            created_at = strftime('%s', 'now')",
        params![
            message.id,
            message.conversation_id,
            vector_bytes,
            model_name,
            embedding.len() as i32
        ]
    )?;

    // Mark message as vectorized
    conn.execute(
        "UPDATE messages SET vectorized = 1, vector_id = (
            SELECT id FROM message_vectors WHERE message_id = ?1 AND conversation_id = ?2
        ) WHERE id = ?1 AND conversation_id = ?2",
        params![message.id, message.conversation_id]
    )?;

    Ok(())
}

async fn generate_embedding_with_retry(
    text: &str,
    model: &str,
    api_url: &str,
) -> Result<Vec<f32>, Box<dyn std::error::Error>> {
    // Try with different text lengths if we get context length errors
    let text_lengths = [None, Some(25000), Some(15000), Some(8000), Some(4000), Some(2000)];

    for (i, max_length) in text_lengths.iter().enumerate() {
        let truncated_text = match max_length {
            Some(limit) => {
                if text.len() > *limit {
                    if i <= 1 {
                        // First attempts: keep beginning and end
                        let beginning: String = text.chars().take(limit / 2).collect();
                        let ending: String = text.chars().rev().take(limit / 4).collect::<String>()
                            .chars().rev().collect();
                        format!("{}...\n[...truncated...]\n...{}", beginning, ending)
                    } else {
                        // Later attempts: just take the beginning
                        text.chars().take(*limit).collect::<String>()
                    }
                } else {
                    text.to_string()
                }
            },
            None => text.to_string()
        };

        match generate_embedding(&truncated_text, model, api_url).await {
            Ok(embedding) => return Ok(embedding),
            Err(e) => {
                let error_msg = e.to_string();
                if error_msg.contains("context length") {
                    if i < text_lengths.len() - 1 {
                        // Try with shorter text
                        continue;
                    } else {
                        return Err(format!("Message too long even after truncation: {}", error_msg).into());
                    }
                } else {
                    return Err(e);
                }
            }
        }
    }

    Err("All attempts failed".into())
}

async fn generate_embedding(
    text: &str,
    model: &str,
    api_url: &str,
) -> Result<Vec<f32>, Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();
    let url = format!("{}/api/embeddings", api_url);

    // Smart truncation for long messages
    // nomic-embed-text has 8192 token context, roughly 32k characters
    // We'll truncate to ~25k characters to be safe and preserve the most important parts
    let truncated_text = if text.len() > 25000 {
        // For very long messages, take the beginning and end
        let beginning: String = text.chars().take(15000).collect();
        let ending: String = text.chars().rev().take(10000).collect::<String>()
            .chars().rev().collect();

        format!("{}...\n[...truncated...]\n...{}", beginning, ending)
    } else if text.len() > 15000 {
        // For moderately long messages, take the first 15000 characters
        text.chars().take(15000).collect::<String>()
    } else {
        text.to_string()
    };

    let request_body = json!({
        "model": model,
        "prompt": truncated_text
    });

    let response = client
        .post(&url)
        .json(&request_body)
        .send()
        .await?;

    if !response.status().is_success() {
        let error_text = response.text().await?;
        return Err(format!("Ollama API error: {}", error_text).into());
    }

    let response_json: serde_json::Value = response.json().await?;

    // Extract embedding from response
    let embedding = response_json["embedding"]
        .as_array()
        .ok_or("Invalid response format: missing embedding field")?
        .iter()
        .map(|v| v.as_f64().unwrap_or(0.0) as f32)
        .collect();

    Ok(embedding)
}

async fn test_ollama_connection(api_url: &str) -> Result<(), Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();
    let url = format!("{}/api/tags", api_url);

    let response = client
        .get(&url)
        .timeout(std::time::Duration::from_secs(5))
        .send()
        .await?;

    if response.status().is_success() {
        Ok(())
    } else {
        Err(format!("Ollama returned status: {}", response.status()).into())
    }
}