use serde_json::Value;

fn main() {
    // Exact copy of the JSON that's failing
    let json_str = r#"[
  {
    "title": "Cold recovery and immunity",
    "create_time": 1769672297.881447,
    "update_time": 1769678295.903596,
    "mapping": {
      "4026cead-bce4-4fae-b8b2-af2d0486fd23": {
        "id": "4026cead-bce4-4fae-b8b2-af2d0486fd23",
        "message": null,
        "parent": null,
        "children": ["f1d8f1e4-4d86-4f92-ab8c-9ff7624abfbc"]
      },
      "f1d8f1e4-4d86-4f92-ab8c-9ff7624abfbc": {
        "id": "f1d8f1e4-4d86-4f92-ab8c-9ff7624abfbc",
        "message": {
          "id": "f1d8f1e4-4d86-4f92-ab8c-9ff7624abfbc",
          "author": {
            "role": "system",
            "name": null,
            "metadata": {}
          },
          "create_time": null,
          "update_time": null,
          "content": {
            "content_type": "text",
            "parts": [""]
          },
          "status": "finished_successfully",
          "end_turn": true,
          "weight": 0.0,
          "metadata": {"is_visually_hidden_from_conversation": true},
          "recipient": "all",
          "channel": null
        },
        "parent": "4026cead-bce4-4fae-b8b2-af2d0486fd23",
        "children": ["026db354-d28a-4336-908c-b4f7a0e4201a"]
      }
    }
  }
]"#;

    println!("Testing minimal JSON parsing...");

    // First try to parse as generic JSON
    match serde_json::from_str::<Value>(json_str) {
        Ok(value) => {
            println!("✅ Successfully parsed as generic JSON");
            if let Some(arr) = value.as_array() {
                println!("Array length: {}", arr.len());
                if let Some(first) = arr.first() {
                    println!("First item type: {}", first);
                }
            }
        },
        Err(e) => {
            println!("❌ Failed to parse as generic JSON: {}", e);
        }
    }

    // Now try to parse with our structures
    #[derive(Debug, serde::Deserialize)]
    struct Author {
        role: String,
        name: Option<String>,
        metadata: Option<Value>,
    }

    #[derive(Debug, serde::Deserialize)]
    struct Message {
        id: String,
        author: Author,
        content: Option<Value>,
    }

    #[derive(Debug, serde::Deserialize)]
    struct Node {
        id: String,
        message: Option<Message>,
        parent: Option<String>,
        children: Option<Vec<String>>,
    }

    #[derive(Debug, serde::Deserialize)]
    struct Conversation {
        title: Option<String>,
        mapping: Option<std::collections::HashMap<String, Node>>,
    }

    match serde_json::from_str::<Vec<Conversation>>(json_str) {
        Ok(conversations) => {
            println!("✅ Successfully parsed as conversations");
            for conv in conversations {
                println!("  Title: {:?}", conv.title);
                if let Some(mapping) = conv.mapping {
                    println!("  Nodes: {}", mapping.len());
                }
            }
        },
        Err(e) => {
            println!("❌ Failed to parse as conversations: {}", e);
        }
    }
}