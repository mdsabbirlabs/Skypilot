#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod agent;
mod extra;
mod gemini;
mod tools;
#[cfg(test)]
mod tests;

fn entry() -> Result<keyring::Entry, String> {
    keyring::Entry::new("SkyPilot", "gemini").map_err(|e| e.to_string())
}

#[tauri::command]
fn save_key(key: String) -> Result<(), String> {
    entry()?.set_password(key.trim()).map_err(|e| e.to_string())
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![save_key, gemini::ask_gemini, gemini::transcribe, tools::run_action,
            extra::capture, extra::analyze, extra::log_task, extra::list_tasks, extra::clear_tasks, agent::agent_step, agent::agent_act, agent::show])
        .run(tauri::generate_context!())
        .expect("SkyPilot failed to start");
}
