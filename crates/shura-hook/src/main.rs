// Called by Claude Code (statusLine and hooks). Forwards stdin to the shura app.

use shura_hook::{forward, merge_settings, read_port, statusline_line};
use std::io::Read;
use std::path::PathBuf;

fn stdin() -> String {
    let mut s = String::new();
    let _ = std::io::stdin().read_to_string(&mut s);
    s
}

fn install() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let home = std::env::var_os("USERPROFILE").ok_or("USERPROFILE не задан")?;
    let path = PathBuf::from(home).join(".claude").join("settings.json");
    let existing = match std::fs::read_to_string(&path) {
        Ok(text) => {
            std::fs::write(path.with_extension("json.bak"), &text).map_err(|e| e.to_string())?;
            serde_json::from_str(&text).map_err(|e| format!("{} не читается как JSON: {e}", path.display()))?
        }
        Err(_) => serde_json::json!({}),
    };
    let merged = merge_settings(existing, &exe.display().to_string());
    if let Some(cmd) = merged["statusLine"]["command"].as_str() {
        if !shura_hook::is_ours(cmd) {
            println!("statusLine уже занят ({cmd}), оставил как есть. Лимиты Claude в shura не появятся.");
        }
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(&path, serde_json::to_string_pretty(&merged).unwrap()).map_err(|e| e.to_string())?;
    println!("Готово: {}", path.display());
    Ok(())
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("statusline") => {
            let body = stdin();
            forward(read_port(), "/statusline", &body);
            println!("{}", statusline_line(&body));
        }
        Some("hook") => forward(read_port(), "/hook", &stdin()),
        Some("install") => {
            if let Err(e) = install() {
                eprintln!("Ошибка: {e}");
                std::process::exit(1);
            }
        }
        _ => eprintln!("usage: shura-hook statusline | hook | install"),
    }
}
