use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const KEEP: usize = 12;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub path: String,
    pub name: String,
    pub dir: bool,
}

pub fn path() -> PathBuf {
    crate::config::dir().join("shelf.json")
}

pub fn load(p: &Path) -> Vec<Item> {
    let items: Vec<Item> = std::fs::read_to_string(p).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    items.into_iter().filter(|i| Path::new(&i.path).exists()).collect()
}

pub fn save(p: &Path, items: &[Item]) {
    let _ = std::fs::write(p, serde_json::to_string(items).unwrap_or_default());
}

pub fn add(items: &mut Vec<Item>, paths: &[String]) {
    for p in paths {
        let path = Path::new(p);
        if items.iter().any(|i| i.path.eq_ignore_ascii_case(p)) {
            continue;
        }
        let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| p.clone());
        items.push(Item { path: p.clone(), name, dir: path.is_dir() });
    }
    let extra = items.len().saturating_sub(KEEP);
    items.drain(..extra);
}

pub fn replace(items: &mut [Item], old: &str, new: &str) {
    let path = Path::new(new);
    for i in items.iter_mut().filter(|i| i.path.eq_ignore_ascii_case(old)) {
        i.path = new.to_string();
        i.name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| new.to_string());
    }
}

pub fn drag_out(hwnd: *mut std::ffi::c_void, file: &str) -> windows::core::Result<()> {
    use windows::core::HSTRING;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::Com::IDataObject;
    use windows::Win32::System::Ole::{DROPEFFECT_COPY, DROPEFFECT_LINK};
    use windows::Win32::UI::Shell::{BHID_DataObject, IShellItem, SHCreateItemFromParsingName, SHDoDragDrop};
    unsafe {
        let item: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(file), None::<&windows::Win32::System::Com::IBindCtx>)?;
        let data: IDataObject = item.BindToHandler(None::<&windows::Win32::System::Com::IBindCtx>, &BHID_DataObject)?;
        SHDoDragDrop(Some(HWND(hwnd)), &data, None::<&windows::Win32::System::Ole::IDropSource>, DROPEFFECT_COPY | DROPEFFECT_LINK)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_dedups_and_keeps_newest() {
        let mut items = vec![];
        add(&mut items, &["C:\\a\\x.txt".into(), "C:\\A\\X.TXT".into()]);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].name, "x.txt");
        let many: Vec<String> = (0..20).map(|i| format!("C:\\f{i}.txt")).collect();
        add(&mut items, &many);
        assert_eq!(items.len(), KEEP);
        assert_eq!(items.last().unwrap().name, "f19.txt");
    }

    #[test]
    fn replace_updates_path_and_name() {
        let mut items = vec![];
        add(&mut items, &["C:\\a\\x.txt".into(), "C:\\a\\y.txt".into()]);
        replace(&mut items, "C:\\a\\x.txt", "D:\\b\\x (1).txt");
        assert_eq!(items[0].path, "D:\\b\\x (1).txt");
        assert_eq!(items[0].name, "x (1).txt");
        assert_eq!(items[1].path, "C:\\a\\y.txt");
    }

    #[test]
    fn load_drops_missing_files() {
        let dir = std::env::temp_dir().join(format!("shura-shelf-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let real = dir.join("real.txt");
        std::fs::write(&real, "x").unwrap();
        let p = dir.join("shelf.json");
        let mut items = vec![];
        add(&mut items, &[real.to_string_lossy().to_string(), dir.join("gone.txt").to_string_lossy().to_string()]);
        save(&p, &items);
        let back = load(&p);
        assert_eq!(back.len(), 1);
        assert_eq!(back[0].name, "real.txt");
    }
}
