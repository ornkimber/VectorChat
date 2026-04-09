use std::path::Path;
use std::fs::File;
use std::io::Read;
use serde_json::Value;

#[test]
fn test_debug_json_structure() {
    let export_path = "C:\\dev\\chatarchive\\5b53e126db449429a71c2d3d117bbceb2d523d266238ba790099daaae7dc19f6-2026-01-30-06-01-08-de4277cce1474842a3d0c156d0aae7e5\\conversations.json";

    if !Path::new(export_path).exists() {
        println!("Skipping test - file not found");
        return;
    }

    let mut file = File::open(export_path).expect("Failed to open file");
    let mut content = String::new();
    file.read_to_string(&mut content).expect("Failed to read file");

    // Try to parse as generic JSON array
    match serde_json::from_str::<Vec<Value>>(&content) {
        Ok(conversations) => {
            println!("✅ Successfully parsed as generic JSON array");
            println!("Number of conversations: {}", conversations.len());

            if let Some(first_conv) = conversations.first() {
                println!("First conversation type: {}", first_conv);

                if let Some(obj) = first_conv.as_object() {
                    println!("Keys in first conversation:");
                    for key in obj.keys() {
                        let value = &obj[key];
                        let type_str = match value {
                            Value::String(_) => "string",
                            Value::Number(_) => "number",
                            Value::Bool(_) => "bool",
                            Value::Null => "null",
                            Value::Array(_) => "array",
                            Value::Object(_) => "object",
                        };
                        println!("  - {} ({})", key, type_str);

                        // Show detailed structure for mapping
                        if key == "mapping" && value.is_object() {
                            if let Some(map_obj) = value.as_object() {
                                println!("    Mapping details:");
                                for (node_id, node_data) in map_obj.iter().take(1) {
                                    println!("      Node: {}", node_id);
                                    if let Some(node_obj) = node_data.as_object() {
                                        if let Some(message) = node_obj.get("message") {
                                            println!("        Message type: {}", message);
                                            if message.is_null() {
                                                println!("        Message is null");
                                            } else if let Some(msg_obj) = message.as_object() {
                                                println!("        Message is object with keys:");
                                                for msg_key in msg_obj.keys() {
                                                    println!("          - {}", msg_key);
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        },
        Err(e) => {
            println!("❌ Failed to parse as generic JSON: {}", e);
        }
    }
}