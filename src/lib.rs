use serde::{Deserialize, Serialize};
use utils::log;
mod utils;

#[derive(Serialize, Deserialize, Debug)]
struct Message {
    role: String,
    content: String,
}

fn parse_input(input: &str) -> Vec<Message> {
    // Parse the input string into a JSON Value
    let parsed: Vec<Message> = serde_json::from_str(input)
        .expect("Failed to parse input JSON");
    parsed
}

fn system_message(content: String) -> Message {
    Message {
        role: "system".to_string(),
        content,
    }
}

fn process_messages(
    system_message: Message,
    mut messages: Vec<Message>) -> Vec<Message> {
    messages.insert(0, system_message);
    messages
}

fn extract_ai_response_content(response: String) -> String {
    // Parse AI service response and extract content
    if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&response) {
        // Try different common response formats
        if let Some(content) = parsed.get("choices")
            .and_then(|c| c.get(0))
            .and_then(|c| c.get("message"))
            .and_then(|m| m.get("content"))
            .and_then(|c| c.as_str()) {
            return content.to_string();
        }
        if let Some(content) = parsed.get("content").and_then(|c| c.as_str()) {
            return content.to_string();
        }
        if let Some(message) = parsed.get("message").and_then(|m| m.as_str()) {
            return message.to_string();
        }
    }
    // Fallback: return original response
    response
}

#[no_mangle]
pub extern "C" fn run() {
    log("Start agent execution!");
    
    //get the input
    let input = utils::read_input();
    let input = String::from_utf8_lossy(&input);
    let input = parse_input(&input);
    
    //create a system message
    let system_message = system_message("You are a UOMI Agent specializing in general assistance and knowledge sharing!".to_string());
    let modified_messages = process_messages(system_message, input);
    
    let ai_input = serde_json::json!({
        "messages": modified_messages,
    }).to_string();
    let ai_input_bytes = ai_input.as_bytes().to_vec();
    
    let ai_response = utils::call_ai_service(1, ai_input_bytes);
    let ai_response_str = String::from_utf8(ai_response.clone()).unwrap();
    let ai_response_content = extract_ai_response_content(ai_response_str);
    let ai_response_content_bytes = ai_response_content.as_bytes().to_vec();
    
    // save output
    utils::save_output(&ai_response_content_bytes);
}
