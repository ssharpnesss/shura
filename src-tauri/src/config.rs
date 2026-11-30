use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub city: String,
    pub github_login: Option<String>,
    pub port: u16,
    pub limit_threshold: f64,
    pub peek_seconds: u64,
    /// Fullscreen apps the capsule stays visible over (process names).
    pub show_over: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            city: "Moscow".into(),
            github_login: None,
            port: 47821,
            limit_threshold: 80.0,
            peek_seconds: 4,
            show_over: ["Code.exe", "Cursor.exe", "WindowsTerminal.exe"].map(String::from).to_vec(),
        }
    }
}

pub fn dir() -> PathBuf {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("shura")
}

pub fn default_path() -> PathBuf {
    dir().join("config.json")
}

/// Reads the config. A missing file is created with defaults; a broken one is left alone.
pub fn load_or_create(path: &Path) -> Config {
    match std::fs::read_to_string(path) {
        Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
        Err(_) => {
            let c = Config::default();
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::write(path, serde_json::to_string_pretty(&c).unwrap());
            c
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("shura-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir.join("config.json")
    }

    #[test]
    fn missing_file_creates_defaults() {
        let p = tmp("missing");
        let c = load_or_create(&p);
        assert_eq!(c, Config::default());
        assert_eq!(c.port, 47821);
        assert_eq!(c.limit_threshold, 80.0);
        assert_eq!(c.peek_seconds, 4);
        assert!(c.show_over.contains(&"Code.exe".to_string()));
        assert!(p.exists());
    }

    #[test]
    fn partial_json_fills_defaults() {
        let p = tmp("partial");
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, r#"{"city":"Kazan"}"#).unwrap();
        let c = load_or_create(&p);
        assert_eq!(c.city, "Kazan");
        assert_eq!(c.port, 47821);
    }

    #[test]
    fn broken_json_returns_defaults_without_overwrite() {
        let p = tmp("broken");
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, "{oops").unwrap();
        let c = load_or_create(&p);
        assert_eq!(c, Config::default());
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "{oops");
    }
}
