use crate::tools::{needs_approval, Action, APPS};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::time::Duration;

const FAST: &str = "gemini-3.5-flash-lite";
const SMART: &str = "gemini-3.1-flash-lite";

#[derive(Deserialize)]
pub struct Msg { role: String, text: String }

#[derive(Serialize)]
pub struct Reply { text: String, action: Option<Action>, approval: bool }

pub async fn generate(body: Value) -> Result<Vec<Value>, String> {
    let key = crate::entry()?.get_password().map_err(|e| format!("API key পড়া যায়নি: {e}"))?;
    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(8))
        .timeout(Duration::from_secs(25))
        .build().map_err(|e| e.to_string())?;
    let mut last = String::new();
    for model in [FAST, SMART] {
        let sent = client
            .post(format!("https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent"))
            .header("x-goog-api-key", &key)
            .json(&body)
            .send().await;
        let res = match sent {
            Ok(r) => r,
            Err(e) => { last = format!("Network error: {e:?}"); continue; }
        };
        let status = res.status();
        let data: Value = res.json().await.unwrap_or_default();
        if status.is_success() {
            return Ok(data["candidates"][0]["content"]["parts"].as_array().cloned().unwrap_or_default());
        }
        last = format!("Gemini error {status}: {}", data["error"]["message"].as_str().unwrap_or("unknown"));
        if ![404, 429, 500, 503].contains(&status.as_u16()) { break; }
    }
    Err(last)
}

#[tauri::command]
pub async fn transcribe(audio: String) -> Result<String, String> {
    let parts = generate(json!({"contents": [{"role": "user", "parts": [
        {"text": "Transcribe this speech from a Bangladeshi speaker (Bangla, English or mixed). Write Bangla in Bangla script, English words and names in Latin script, never Devanagari. Output only the words, nothing if silent."},
        {"inlineData": {"mimeType": "audio/webm", "data": audio}}
    ]}]})).await?;
    Ok(parts.iter().filter_map(|p| p["text"].as_str()).collect::<String>().trim().to_string())
}

fn tool(name: &str, description: &str, properties: Value) -> Value {
    let required: Vec<&String> = properties.as_object().unwrap().keys().collect();
    json!({"name": name, "description": description, "parameters": {"type": "OBJECT", "properties": properties.clone(), "required": required}})
}

#[tauri::command]
pub async fn ask_gemini(history: Vec<Msg>, text: String) -> Result<Reply, String> {
    let mut contents: Vec<Value> = history.iter().map(|m| json!({"role": m.role, "parts": [{"text": m.text}]})).collect();
    contents.push(json!({"role": "user", "parts": [{"text": text}]}));
    let string = json!({"type": "STRING"});
    let folder = json!({"type": "STRING", "enum": ["Desktop", "Documents", "Downloads"]});
    let parts = generate(json!({
        "systemInstruction": {"parts": [{"text": "You are SkyPilot, a Windows assistant. Reply briefly in the user's style. Call one matching tool right away. Use open_app, open_website or create_file only when opening is the whole request. If the user also wants to play, scroll, click, write inside or do anything after opening, use the agent tool with the full request. For a search alone use open_website with a search URL. (Google, or YouTube results)."}]},
        "contents": contents,
        "tools": [{"functionDeclarations": [
            tool("agent", "Use for anything needing several steps, finding a contact by name (message or call someone), clicking or scrolling on screen", json!({"target": {"type": "STRING", "description": "The full goal in the user's words"}})),
            tool("open_app", "Open a Windows application", json!({"target": {"type": "STRING", "enum": APPS}})),
            tool("open_website", "Open a website or search", json!({"target": {"type": "STRING", "description": "Full https URL"}, "adult": {"type": "BOOLEAN", "description": "true if 18+"}})),
            tool("type_text", "Type a message into the focused box (Facebook, Gmail, WhatsApp, any app). Does not send.", json!({"target": {"type": "STRING", "description": "Only the text to type"}})),
            tool("click_button", "Click a button in the open app: send, voice or video call, answer, decline, end call, record voice message.", json!({"target": {"type": "STRING", "description": "Likely English button labels separated by |, e.g. Voice call|Audio call|Start voice call"}})),
            tool("create_file", "Create a .txt file and open it", json!({"target": string, "folder": folder.clone()})),
            tool("delete_file", "Move a file to the Recycle Bin", json!({"target": {"type": "STRING", "description": "File name with extension"}, "folder": folder}))
        ]}]
    })).await?;

    let mut reply = Reply { text: String::new(), action: None, approval: false };
    for p in &parts {
        if let Some(t) = p["text"].as_str() { reply.text.push_str(t); }
        if let (None, Some(name)) = (&reply.action, p["functionCall"]["name"].as_str()) {
            let args = &p["functionCall"]["args"];
            let s = |k: &str| args[k].as_str().unwrap_or("").to_string();
            let action = Action { kind: name.to_string(), target: s("target"), folder: s("folder"), adult: args["adult"].as_bool().unwrap_or(false) };
            reply.approval = needs_approval(&action);
            reply.action = Some(action);
        }
    }
    Ok(reply)
}
