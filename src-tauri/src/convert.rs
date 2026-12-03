use crate::i18n::tr;
use std::path::{Path, PathBuf};

const NO_WINDOW: u32 = 0x0800_0000;

pub fn free_name(dir: &Path, stem: &str, ext: &str) -> PathBuf {
    let name = |n: &str| if ext.is_empty() { n.to_string() } else { format!("{n}.{ext}") };
    let mut p = dir.join(name(stem));
    let mut i = 1;
    while p.exists() {
        p = dir.join(name(&format!("{stem} ({i})")));
        i += 1;
    }
    p
}

pub fn out_ext(action: &str) -> Option<&'static str> {
    Some(match action {
        "shrink" | "jpg" => "jpg",
        "png" => "png",
        "webp" => "webp",
        "mp4" => "mp4",
        "gif" => "gif",
        "mp3" => "mp3",
        _ => return None,
    })
}

pub fn ffmpeg_args(action: &str, input: &Path, output: &Path) -> Option<Vec<String>> {
    out_ext(action)?;
    let extra: &[&str] = match action {
        "shrink" => &["-vf", "scale='min(1920,iw)':'min(1920,ih)':force_original_aspect_ratio=decrease", "-q:v", "3", "-frames:v", "1", "-update", "1"],
        "png" | "jpg" => &["-frames:v", "1", "-update", "1"],
        "mp4" => &["-vf", "scale=trunc(iw/2)*2:trunc(ih/2)*2", "-pix_fmt", "yuv420p"],
        "gif" => &["-vf", "fps=12,scale=480:-1:flags=lanczos"],
        "mp3" => &["-vn", "-q:a", "2"],
        _ => &[],
    };
    let mut v: Vec<String> = ["-hide_banner", "-loglevel", "error", "-i"].iter().map(|s| s.to_string()).collect();
    v.push(input.to_string_lossy().into());
    v.extend(extra.iter().map(|s| s.to_string()));
    v.push("-y".into());
    v.push(output.to_string_lossy().into());
    Some(v)
}

fn spawn_error(e: std::io::Error) -> String {
    if e.kind() == std::io::ErrorKind::NotFound {
        tr("Нужен ffmpeg: winget install Gyan.FFmpeg", "ffmpeg is needed: winget install Gyan.FFmpeg").into()
    } else {
        e.to_string()
    }
}

fn split(p: &Path) -> (PathBuf, String) {
    let dir = p.parent().map(Path::to_path_buf).unwrap_or_default();
    let stem = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    (dir, stem)
}

pub fn run(input: &str, action: &str) -> Result<String, String> {
    use std::os::windows::process::CommandExt;
    let input = Path::new(input);
    let ext = out_ext(action).ok_or(tr("Неизвестное действие", "Unknown action"))?;
    let (dir, stem) = split(input);
    let output = free_name(&dir, &stem, ext);
    let args = ffmpeg_args(action, input, &output).ok_or(tr("Неизвестное действие", "Unknown action"))?;
    let out = std::process::Command::new("ffmpeg").args(args).creation_flags(NO_WINDOW).output().map_err(spawn_error)?;
    if !out.status.success() {
        let _ = std::fs::remove_file(&output);
        let err = String::from_utf8_lossy(&out.stderr);
        let line = err.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or(tr("ffmpeg завершился с ошибкой", "ffmpeg failed"));
        return Err(line.trim().to_string());
    }
    Ok(output.to_string_lossy().into())
}

pub fn move_to(src: &str, dir: &Path) -> Result<String, String> {
    let src = Path::new(src);
    let ext = if src.is_dir() { String::new() } else { src.extension().map(|e| e.to_string_lossy().to_string()).unwrap_or_default() };
    let stem = if ext.is_empty() { src.file_name() } else { src.file_stem() }.map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let dst = free_name(dir, &stem, &ext);
    if std::fs::rename(src, &dst).is_err() {
        if src.is_dir() {
            return Err(tr("Папку на другой диск переместить не получилось", "Couldn't move the folder to another drive").into());
        }
        std::fs::copy(src, &dst).map_err(|e| e.to_string())?;
        std::fs::remove_file(src).map_err(|e| e.to_string())?;
    }
    Ok(dst.to_string_lossy().into())
}

pub fn pick_folder(owner: isize) -> Option<PathBuf> {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED};
    use windows::Win32::UI::Shell::{FileOpenDialog, IFileOpenDialog, FOS_PICKFOLDERS, SIGDN_FILESYSPATH};
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let dlg: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        dlg.SetOptions(dlg.GetOptions().ok()? | FOS_PICKFOLDERS).ok()?;
        dlg.Show(Some(HWND(owner as *mut std::ffi::c_void))).ok()?;
        let raw = dlg.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let path = raw.to_string().ok();
        CoTaskMemFree(Some(raw.0 as *const std::ffi::c_void));
        path.map(PathBuf::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Error, ErrorKind};

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("shura-convert-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn free_name_skips_taken() {
        let d = tmp("free");
        std::fs::write(d.join("a.jpg"), "").unwrap();
        std::fs::write(d.join("a (1).jpg"), "").unwrap();
        assert_eq!(free_name(&d, "a", "jpg"), d.join("a (2).jpg"));
        assert_eq!(free_name(&d, "b", "jpg"), d.join("b.jpg"));
        assert_eq!(free_name(&d, "dir", ""), d.join("dir"));
    }

    #[test]
    fn args_per_action() {
        let (i, o) = (Path::new("C:\\in.png"), Path::new("C:\\out.jpg"));
        let head = ["-hide_banner", "-loglevel", "error", "-i", "C:\\in.png"];
        for a in ["shrink", "png", "jpg", "webp", "mp4", "gif", "mp3"] {
            let v = ffmpeg_args(a, i, o).unwrap();
            assert_eq!(&v[..5], head, "{a}");
            assert_eq!(&v[v.len() - 2..], ["-y", "C:\\out.jpg"], "{a}");
        }
        let s = ffmpeg_args("shrink", i, o).unwrap();
        for x in ["-vf", "scale='min(1920,iw)':'min(1920,ih)':force_original_aspect_ratio=decrease", "-q:v", "3"] {
            assert!(s.iter().any(|a| a == x), "{x}");
        }
        assert!(ffmpeg_args("gif", i, o).unwrap().iter().any(|a| a == "fps=12,scale=480:-1:flags=lanczos"));
        for a in ["shrink", "png", "jpg"] {
            let v = ffmpeg_args(a, i, o).unwrap();
            assert!(v.windows(2).any(|w| w == ["-frames:v", "1"]), "{a}");
            assert!(v.windows(2).any(|w| w == ["-update", "1"]), "{a}");
        }
        let v = ffmpeg_args("mp4", i, o).unwrap();
        assert!(v.windows(2).any(|w| w == ["-vf", "scale=trunc(iw/2)*2:trunc(ih/2)*2"]));
        assert!(v.windows(2).any(|w| w == ["-pix_fmt", "yuv420p"]));
        let m = ffmpeg_args("mp3", i, o).unwrap();
        for x in ["-vn", "-q:a", "2"] {
            assert!(m.iter().any(|a| a == x), "{x}");
        }
        assert_eq!(ffmpeg_args("zip", i, o), None);
    }

    #[test]
    fn out_ext_per_action() {
        assert_eq!(out_ext("shrink"), Some("jpg"));
        assert_eq!(out_ext("webp"), Some("webp"));
        assert_eq!(out_ext("move"), None);
    }

    #[test]
    fn spawn_error_not_found() {
        assert_eq!(spawn_error(Error::from(ErrorKind::NotFound)), "Нужен ffmpeg: winget install Gyan.FFmpeg");
    }

    #[test]
    fn move_never_overwrites() {
        let d = tmp("move");
        let (src, dst) = (d.join("src"), d.join("dst"));
        std::fs::create_dir_all(&src).unwrap();
        std::fs::create_dir_all(&dst).unwrap();
        std::fs::write(src.join("x.txt"), "new").unwrap();
        std::fs::write(dst.join("x.txt"), "old").unwrap();
        let out = move_to(&src.join("x.txt").to_string_lossy(), &dst).unwrap();
        assert_eq!(PathBuf::from(&out), dst.join("x (1).txt"));
        assert_eq!(std::fs::read_to_string(dst.join("x.txt")).unwrap(), "old");
        assert_eq!(std::fs::read_to_string(&out).unwrap(), "new");
        assert!(!src.join("x.txt").exists());
    }
}
