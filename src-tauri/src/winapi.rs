use serde::Deserialize;

#[derive(Debug, Clone, Copy, Default, PartialEq, Deserialize)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

pub fn hit(rect: Rect, scale: f64, win: (i32, i32), cursor: (i32, i32)) -> bool {
    let x = (cursor.0 - win.0) as f64 / scale;
    let y = (cursor.1 - win.1) as f64 / scale;
    x >= rect.x && x < rect.x + rect.w && y >= rect.y && y < rect.y + rect.h
}

pub fn is_fullscreen_state(v: i32) -> bool {
    matches!(v, 2..=4)
}

pub fn should_hide(fullscreen: bool, exe: Option<&str>, show_over: &[String]) -> bool {
    fullscreen && !exe.is_some_and(|e| show_over.iter().any(|a| a.eq_ignore_ascii_case(e)))
}

pub fn over_maximized(zoomed: bool, exe: Option<&str>, apps: &[String]) -> bool {
    zoomed && exe.is_some_and(|e| apps.iter().any(|a| a.eq_ignore_ascii_case(e)))
}

pub fn monitor_off() {
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, HWND_BROADCAST, SC_MONITORPOWER, WM_SYSCOMMAND};
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_millis(500));
        unsafe {
            let _ = PostMessageW(Some(HWND_BROADCAST), WM_SYSCOMMAND, WPARAM(SC_MONITORPOWER as usize), LPARAM(2));
        }
    });
}

pub fn foreground_zoomed() -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, IsZoomed};
    unsafe { IsZoomed(GetForegroundWindow()).as_bool() }
}

pub fn foreground_exe() -> Option<String> {
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
    unsafe {
        let mut pid = 0u32;
        GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut pid));
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 512];
        let mut len = buf.len() as u32;
        let r = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, windows::core::PWSTR(buf.as_mut_ptr()), &mut len);
        let _ = windows::Win32::Foundation::CloseHandle(h);
        r.ok()?;
        let path = String::from_utf16_lossy(&buf[..len as usize]);
        path.rsplit('\\').next().map(String::from)
    }
}

use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::UI::Shell::SHQueryUserNotificationState;
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW,
};

pub fn make_noactivate(hwnd: *mut std::ffi::c_void) {
    let hwnd = HWND(hwnd);
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style | (WS_EX_NOACTIVATE.0 | WS_EX_TOOLWINDOW.0) as isize);
    }
}

pub fn set_visible(hwnd: *mut std::ffi::c_void, visible: bool) {
    use windows::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE, SW_SHOWNOACTIVATE};
    unsafe {
        let _ = ShowWindow(HWND(hwnd), if visible { SW_SHOWNOACTIVATE } else { SW_HIDE });
    }
}

pub fn is_fullscreen_foreground() -> bool {
    unsafe { SHQueryUserNotificationState() }.is_ok_and(|s| is_fullscreen_state(s.0))
}

pub fn cursor_pos() -> Option<(i32, i32)> {
    let mut p = POINT::default();
    unsafe { GetCursorPos(&mut p) }.ok()?;
    Some((p.x, p.y))
}

#[cfg(test)]
mod tests {
    use super::*;

    const R: Rect = Rect { x: 190.0, y: 0.0, w: 180.0, h: 34.0 };

    #[test]
    fn inside_at_scale_1() {
        assert!(hit(R, 1.0, (680, 0), (680 + 200, 10)));
    }

    #[test]
    fn outside_next_to_capsule() {
        assert!(!hit(R, 1.0, (680, 0), (680 + 185, 10)));
        assert!(!hit(R, 1.0, (680, 0), (680 + 200, 40)));
    }

    #[test]
    fn scale_125() {
        assert!(hit(R, 1.25, (0, 0), (240, 20)));
        assert!(!hit(R, 1.25, (0, 0), (235, 20)));
        assert!(!hit(R, 1.25, (0, 0), (240, 43)));
    }

    #[test]
    fn maximized_browser_only() {
        let apps = vec!["chrome.exe".to_string()];
        assert!(over_maximized(true, Some("Chrome.EXE"), &apps));
        assert!(!over_maximized(false, Some("chrome.exe"), &apps));
        assert!(!over_maximized(true, Some("Code.exe"), &apps));
        assert!(!over_maximized(true, None, &apps));
    }

    #[test]
    fn hide_for_fullscreen_game() {
        let allow = vec!["Code.exe".to_string()];
        assert!(should_hide(true, Some("game.exe"), &allow));
        assert!(should_hide(true, None, &allow));
    }

    #[test]
    fn keep_over_allowed_fullscreen_app() {
        let allow = vec!["Code.exe".to_string()];
        assert!(!should_hide(true, Some("code.EXE"), &allow));
        assert!(!should_hide(false, Some("game.exe"), &allow));
    }

    #[test]
    fn fullscreen_states() {
        assert!(!is_fullscreen_state(1));
        assert!(is_fullscreen_state(2));
        assert!(is_fullscreen_state(3));
        assert!(is_fullscreen_state(4));
        assert!(!is_fullscreen_state(5));
    }
}
