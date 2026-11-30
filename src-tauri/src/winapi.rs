use serde::Deserialize;

/// Capsule bounds inside the window, in CSS pixels.
#[derive(Debug, Clone, Copy, Default, PartialEq, Deserialize)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// Is the cursor (physical px) inside `rect` (CSS px) of a window at `win` (physical px)?
pub fn hit(rect: Rect, scale: f64, win: (i32, i32), cursor: (i32, i32)) -> bool {
    let x = (cursor.0 - win.0) as f64 / scale;
    let y = (cursor.1 - win.1) as f64 / scale;
    x >= rect.x && x < rect.x + rect.w && y >= rect.y && y < rect.y + rect.h
}

/// `SHQueryUserNotificationState` values that mean "something is fullscreen".
pub fn is_fullscreen_state(v: i32) -> bool {
    matches!(v, 2..=4)
}

use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::UI::Shell::SHQueryUserNotificationState;
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW,
};

/// The window never takes focus and stays out of Alt+Tab.
pub fn make_noactivate(hwnd: *mut std::ffi::c_void) {
    let hwnd = HWND(hwnd);
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style | (WS_EX_NOACTIVATE.0 | WS_EX_TOOLWINDOW.0) as isize);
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
        // CSS x 190..370 -> physical 237.5..462.5
        assert!(hit(R, 1.25, (0, 0), (240, 20)));
        assert!(!hit(R, 1.25, (0, 0), (235, 20)));
        assert!(!hit(R, 1.25, (0, 0), (240, 43)));
    }

    #[test]
    fn fullscreen_states() {
        assert!(!is_fullscreen_state(1)); // QUNS_NOT_PRESENT
        assert!(is_fullscreen_state(2)); // QUNS_BUSY
        assert!(is_fullscreen_state(3)); // QUNS_RUNNING_D3D_FULL_SCREEN
        assert!(is_fullscreen_state(4)); // QUNS_PRESENTATION_MODE
        assert!(!is_fullscreen_state(5)); // QUNS_ACCEPTS_NOTIFICATIONS
    }
}
