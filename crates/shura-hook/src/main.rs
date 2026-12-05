use serde_json::Value;
use shura_hook::{ask, forward, is_connected, needs_upgrade, merge_settings, read_lang, read_port, remove_settings, restore_due, statusline_line};
use std::io::Read;
use std::path::PathBuf;
use std::time::SystemTime;

fn stdin() -> String {
    let mut s = String::new();
    let _ = std::io::stdin().read_to_string(&mut s);
    s
}

fn settings_path() -> Result<PathBuf, String> {
    let home = std::env::var_os("USERPROFILE").ok_or("USERPROFILE is not set")?;
    Ok(PathBuf::from(home).join(".claude").join("settings.json"))
}

fn marker_path() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join("shura").join("hooks-removed"))
}

/// None: no settings file. Err: file exists but is not JSON.
fn read_settings(path: &PathBuf) -> Result<Option<(String, Value)>, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => {
            let v = serde_json::from_str(&text).map_err(|e| format!("{} is not valid JSON: {e}", path.display()))?;
            Ok(Some((text, v)))
        }
        Err(_) => Ok(None),
    }
}

fn write_settings(path: &PathBuf, old_text: Option<&str>, v: &Value) -> Result<(), String> {
    if let Some(text) = old_text {
        std::fs::write(path.with_extension("json.bak"), text).map_err(|e| e.to_string())?;
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(path, serde_json::to_string_pretty(v).unwrap()).map_err(|e| e.to_string())
}

fn install() -> Result<&'static str, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let path = settings_path()?;
    let existing = read_settings(&path)?;
    let old_text = existing.as_ref().map(|(t, _)| t.as_str());
    let v = existing.as_ref().map(|(_, v)| v.clone()).unwrap_or_else(|| serde_json::json!({}));
    let merged = merge_settings(v, &exe.display().to_string());
    write_settings(&path, old_text, &merged)?;
    let foreign = merged["statusLine"]["command"].as_str().is_some_and(|c| !shura_hook::is_ours(c));
    Ok(if foreign { "ok foreign-statusline" } else { "ok" })
}

fn uninstall(mark: bool) -> Result<&'static str, String> {
    let path = settings_path()?;
    let Some((text, v)) = read_settings(&path)? else { return Ok("ok nothing") };
    let (cleaned, removed) = remove_settings(v);
    if !removed {
        return Ok("ok nothing");
    }
    write_settings(&path, Some(&text), &cleaned)?;
    if mark {
        if let Some(m) = marker_path() {
            if let Some(dir) = m.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(m, "");
        }
    }
    Ok("ok")
}

fn status() -> &'static str {
    let connected = settings_path()
        .ok()
        .and_then(|p| read_settings(&p).ok().flatten())
        .is_some_and(|(_, v)| is_connected(&v));
    if connected { "connected" } else { "disconnected" }
}

fn restore() -> Result<&'static str, String> {
    let Some(m) = marker_path() else { return Ok("ok nothing") };
    let age = std::fs::metadata(&m)
        .and_then(|md| md.modified())
        .ok()
        .and_then(|t| SystemTime::now().duration_since(t).ok());
    let due = restore_due(age);
    let _ = std::fs::remove_file(&m);
    if due {
        install().map(|_| "ok")
    } else {
        Ok("ok nothing")
    }
}

fn upgrade() -> Result<&'static str, String> {
    let path = settings_path()?;
    match read_settings(&path)? {
        Some((_, v)) if needs_upgrade(&v) => install().map(|_| "ok"),
        _ => Ok("ok nothing"),
    }
}

fn finish(r: Result<&str, String>) {
    match r {
        Ok(out) => println!("{out}"),
        Err(e) => {
            eprintln!("error {e}");
            std::process::exit(1);
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("statusline") => {
            let body = stdin();
            forward(read_port(), "/statusline", &body);
            println!("{}", statusline_line(&body, read_lang()));
        }
        Some("hook") => {
            let body = stdin();
            let event = serde_json::from_str::<Value>(&body).ok().and_then(|v| v["hook_event_name"].as_str().map(String::from));
            if event.as_deref() == Some("PermissionRequest") {
                print!("{}", ask(read_port(), &body));
            } else {
                forward(read_port(), "/hook", &body);
            }
        }
        Some("install") => finish(install()),
        Some("uninstall") => finish(uninstall(args.iter().any(|a| a == "--mark"))),
        Some("restore") => finish(restore()),
        Some("upgrade") => finish(upgrade()),
        Some("status") => println!("{}", status()),
        _ => eprintln!("usage: shura-hook statusline | hook | install | uninstall [--mark] | restore | upgrade | status"),
    }
}
