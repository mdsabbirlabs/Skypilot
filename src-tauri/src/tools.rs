use serde::{Deserialize, Serialize};
use std::{os::windows::process::CommandExt, path::PathBuf, process::Command};

pub const APPS: [&str; 5] = ["vscode", "notepad", "calculator", "explorer", "whatsapp"];
const ADULT: [&str; 8] = ["porn", "xvideos", "xnxx", "xhamster", "redtube", "onlyfans", "xxx", "hentai"];
const DANGER: [&str; 5] = ["delete", "remove", "unsend", "ডিলিট", "মুছ"];

#[derive(Serialize, Deserialize)]
pub struct Action { pub kind: String, pub target: String, pub folder: String, pub adult: bool }

pub fn needs_approval(a: &Action) -> bool {
    let t = a.target.to_lowercase();
    match a.kind.as_str() {
        "delete_file" => true,
        "click_button" => DANGER.iter().any(|w| t.contains(w)),
        "open_website" => a.adult || ADULT.iter().any(|w| t.contains(w)),
        _ => false,
    }
}

fn script(mode: &str, arg: &str) -> Result<(), String> {
    let path = std::env::temp_dir().join("skypilot.ps1");
    std::fs::write(&path, include_str!("sky.ps1")).map_err(|e| e.to_string())?;
    let status = Command::new("powershell")
        .args(["-NoProfile", "-STA", "-ExecutionPolicy", "Bypass", "-File"])
        .arg(&path)
        .env("SKY_MODE", mode)
        .env("SKY_ARG", arg)
        .creation_flags(0x08000000)
        .status()
        .map_err(|e| e.to_string())?;
    if status.success() { Ok(()) } else { Err("Button বা window খুঁজে পাইনি।".into()) }
}

fn file_path(folder: &str, name: &str) -> Result<PathBuf, String> {
    if name.contains(['/', '\\', ':']) || name.contains("..") {
        return Err("শুধু file-এর নাম দিন।".into());
    }
    let dir = match folder {
        "Desktop" => dirs::desktop_dir(),
        "Documents" => dirs::document_dir(),
        "Downloads" => dirs::download_dir(),
        _ => None,
    };
    Ok(dir.ok_or("এই folder-এ অনুমতি নেই।")?.join(name))
}

#[tauri::command]
pub async fn run_action(window: tauri::Window, action: Action, approved: bool) -> Result<String, String> {
    if needs_approval(&action) && !approved {
        return Err("এই কাজের জন্য permission লাগবে।".into());
    }
    let t = action.target.as_str();
    let err = |e: std::io::Error| e.to_string();
    match action.kind.as_str() {
        "open_app" => {
            let (program, args): (&str, &[&str]) = match t {
                "vscode" => ("cmd", &["/C", "code"]),
                "notepad" => ("notepad.exe", &[]),
                "calculator" => ("calc.exe", &[]),
                "explorer" => ("explorer.exe", &[]),
                "whatsapp" => ("explorer.exe", &["whatsapp:"]),
                _ => return Err(format!("Unknown app: {t}")),
            };
            Command::new(program).args(args).spawn().map_err(err)?;
        }
        "open_website" => {
            if !t.starts_with("https://") { return Err("শুধু https link খোলা যাবে।".into()); }
            Command::new("rundll32.exe").args(["url.dll,FileProtocolHandler", t]).spawn().map_err(err)?;
        }
        "type_text" | "click_button" => {
            // SkyPilot সরে গেলে আগের window সামনে আসে
            window.minimize().map_err(|e| e.to_string())?;
            script(if action.kind == "type_text" { "type" } else { "click" }, t)?;
            return Ok("হয়ে গেছে।".into());
        }
        "calc" => {
            if !t.chars().all(|c| c.is_ascii_digit() || "+-*/.".contains(c)) {
                return Err("শুধু হিসাব type করা যাবে।".into());
            }
            script("calc", t)?;
            return Ok("Calculator-এ type করেছি।".into());
        }
        "create_file" => {
            let name = format!("{}.txt", t.trim_end_matches(".txt").trim_end_matches(".text"));
            let path = file_path(&action.folder, &name)?;
            if !path.exists() { std::fs::File::create_new(&path).map_err(err)?; }
            Command::new("notepad.exe").arg(&path).spawn().map_err(err)?;
            return Ok(format!("{name} খোলা হচ্ছে।"));
        }
        "delete_file" => {
            let path = file_path(&action.folder, t)?;
            if !path.is_file() { return Err(format!("{t} পাওয়া যায়নি।")); }
            trash::delete(path).map_err(|e| e.to_string())?;
            return Ok(format!("{t} Recycle Bin-এ পাঠানো হয়েছে।"));
        }
        _ => return Err("Unknown action".into()),
    }
    Ok(format!("{t} খোলা হচ্ছে।"))
}
