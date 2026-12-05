//! Starts every program in `%APPDATA%\shura\modules` when shura starts.

use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation, SetInformationJobObject,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub fn dir() -> PathBuf {
    crate::config::dir().join("modules")
}

/// How to start one module file: program and arguments. `None` for files that are not programs.
pub fn command(file: &Path) -> Option<(String, Vec<String>)> {
    let path = file.to_string_lossy().into_owned();
    let ext = file.extension()?.to_string_lossy().to_ascii_lowercase();
    match ext.as_str() {
        "py" | "pyw" => Some(("pythonw".into(), vec![path])),
        "exe" => Some((path, vec![])),
        "cmd" | "bat" => Some(("cmd".into(), vec!["/c".into(), path])),
        "ps1" => Some((
            "powershell".into(),
            ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"].map(String::from).into_iter().chain([path]).collect(),
        )),
        _ => None,
    }
}

/// A job that kills its processes when shura exits, even after a crash: Windows closes the handle.
fn job() -> Option<HANDLE> {
    unsafe {
        let job = CreateJobObjectW(None, None).ok()?;
        let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let size = std::mem::size_of_val(&info) as u32;
        SetInformationJobObject(job, JobObjectExtendedLimitInformation, &info as *const _ as _, size).ok()?;
        Some(job)
    }
}

/// Starts each module with no window; its output goes to `<file>.log` next to it.
pub fn start() {
    let dir = dir();
    let _ = std::fs::create_dir_all(&dir);
    let Ok(entries) = std::fs::read_dir(&dir) else { return };
    let job = job();
    for file in entries.flatten().map(|e| e.path()).filter(|p| p.is_file()) {
        let Some((program, args)) = command(&file) else { continue };
        let log = std::fs::File::create(file.with_extension("log"));
        let mut cmd = Command::new(&program);
        cmd.args(&args).current_dir(&dir).env("PYTHONUNBUFFERED", "1").stdin(Stdio::null()).creation_flags(CREATE_NO_WINDOW);
        if let Ok(log) = log {
            cmd.stderr(log.try_clone().map_or(Stdio::null(), Stdio::from)).stdout(log);
        }
        match cmd.spawn() {
            Ok(child) => {
                if let Some(job) = job {
                    let _ = unsafe { AssignProcessToJobObject(job, HANDLE(child.as_raw_handle())) };
                }
            }
            Err(e) => eprintln!("module {}: {e}", file.display()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cmd(name: &str) -> Option<(String, Vec<String>)> {
        command(&PathBuf::from(r"C:\m").join(name))
    }

    #[test]
    fn python_runs_without_console() {
        assert_eq!(cmd("ping.py"), Some(("pythonw".into(), vec![r"C:\m\ping.py".into()])));
        assert_eq!(cmd("a.PYW"), Some(("pythonw".into(), vec![r"C:\m\a.PYW".into()])));
    }

    #[test]
    fn exe_scripts_and_powershell() {
        assert_eq!(cmd("lamp.exe"), Some((r"C:\m\lamp.exe".into(), vec![])));
        assert_eq!(cmd("x.cmd"), Some(("cmd".into(), vec!["/c".into(), r"C:\m\x.cmd".into()])));
        assert_eq!(cmd("x.bat").unwrap().0, "cmd");
        let ps = cmd("x.ps1").unwrap();
        assert_eq!(ps.0, "powershell");
        assert_eq!(ps.1.last().unwrap(), r"C:\m\x.ps1");
    }

    #[test]
    fn other_files_are_skipped() {
        for f in ["ping.log", "ping.json", "README.md", "noext"] {
            assert_eq!(cmd(f), None, "{f}");
        }
    }
}
