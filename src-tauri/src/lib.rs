pub mod claude;
pub mod config;
pub mod github;
pub mod media;
pub mod peek;
pub mod server;
pub mod usage;
pub mod weather;
pub mod winapi;

use claude::{LimitAlert, Limits, PeekReason, SessionStatus, Sessions};
use config::Config;
use media::MediaState;
use peek::PeekQueue;
use serde::Serialize;
use std::sync::mpsc::{channel, Sender};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, State as TState, WebviewWindow};
use weather::{Polled, Weather};
use winapi::Rect;

#[derive(Clone, Serialize, Default)]
struct UiState {
    weather: Polled<Weather>,
    github: Polled<github::Calendar>,
    media: MediaState,
    limits: Option<Limits>,
    limits_error: Option<String>,
    sessions: Vec<claude::Session>,
    threshold: f64,
}

struct Shared {
    cfg: Mutex<Config>,
    /// Wakes the weather and GitHub pollers after settings change.
    wake: Mutex<Vec<Sender<()>>>,
    /// Wakes the Claude limits poller (after each answer).
    usage_wake: Mutex<Option<Sender<()>>>,
    ui: Mutex<UiState>,
    sessions: Mutex<Sessions>,
    alert: Mutex<LimitAlert>,
    peeks: Mutex<PeekQueue>,
    hit: Mutex<Rect>,
}

#[derive(Clone, Serialize)]
struct Peek {
    card: &'static str,
    seconds: u64,
}

fn now() -> i64 {
    chrono::Utc::now().timestamp()
}

fn emit_state(app: &AppHandle) {
    let sh = app.state::<Shared>();
    let mut ui = sh.ui.lock().unwrap();
    ui.sessions = sh.sessions.lock().unwrap().list();
    let _ = app.emit("state", ui.clone());
}

fn push_peek(app: &AppHandle, r: PeekReason) {
    app.state::<Shared>().peeks.lock().unwrap().push(r);
}

fn card_for(r: &PeekReason) -> &'static str {
    match r {
        PeekReason::SessionDone(_) | PeekReason::SessionPermission(_) => "sessions",
        PeekReason::Limit => "limits",
        PeekReason::Track => "music",
    }
}

#[tauri::command]
fn get_state(sh: TState<Shared>) -> UiState {
    let mut ui = sh.ui.lock().unwrap().clone();
    ui.sessions = sh.sessions.lock().unwrap().list();
    ui
}

#[tauri::command]
fn set_hit_rect(rect: Rect, sh: TState<Shared>) {
    *sh.hit.lock().unwrap() = rect;
}

#[tauri::command]
fn media_control(cmd: String) {
    std::thread::spawn(move || media::control(&cmd));
}

#[tauri::command]
fn get_config(sh: TState<Shared>) -> Config {
    sh.cfg.lock().unwrap().clone()
}

/// Validates and saves settings, then applies them without a restart (except the port).
#[tauri::command]
async fn save_config(cfg: Config, app: AppHandle) -> Result<(), String> {
    cfg.validate()?;
    let city = cfg.city.clone();
    tauri::async_runtime::spawn_blocking(move || weather::find_city(&city))
        .await
        .map_err(|e| e.to_string())??;
    config::save(&config::default_path(), &cfg)?;
    let sh = app.state::<Shared>();
    sh.alert.lock().unwrap().threshold = cfg.limit_threshold;
    sh.ui.lock().unwrap().threshold = cfg.limit_threshold;
    *sh.cfg.lock().unwrap() = cfg;
    for w in sh.wake.lock().unwrap().iter() {
        let _ = w.send(());
    }
    emit_state(&app);
    Ok(())
}

/// Runs `shura-hook install` from next to the app.
#[tauri::command]
async fn install_claude() -> Result<String, String> {
    use std::os::windows::process::CommandExt;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let hook = exe.with_file_name("shura-hook.exe");
    let out = std::process::Command::new(&hook)
        .arg("install")
        .creation_flags(0x0800_0000)
        .output()
        .map_err(|e| format!("Не нашёл {}: {e}", hook.display()))?;
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if out.status.success() {
        Ok(text)
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

#[tauri::command]
fn get_autostart(app: AppHandle) -> bool {
    use tauri_plugin_autostart::ManagerExt;
    app.autolaunch().is_enabled().unwrap_or(false)
}

#[tauri::command]
fn set_autostart(on: bool, app: AppHandle) -> Result<(), String> {
    use tauri_plugin_autostart::ManagerExt;
    let al = app.autolaunch();
    if on { al.enable() } else { al.disable() }.map_err(|e| e.to_string())
}

#[tauri::command]
fn show_settings(app: AppHandle) {
    open_settings(&app);
}

fn open_settings(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("settings") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

/// Claude Code statusLine payloads and hook events.
fn spawn_claude(app: AppHandle, port: u16) {
    let (tx, rx) = channel();
    if let Err(e) = server::spawn(port, tx) {
        eprintln!("shura: порт {port} занят ({e}), данные Claude Code не придут");
        return;
    }
    std::thread::spawn(move || {
        for msg in rx {
            let sh = app.state::<Shared>();
            match msg {
                server::ClaudeMsg::Statusline(body) => {
                    let _ = std::fs::write(config::dir().join("last-statusline.json"), &body);
                    let Some(l) = claude::parse_statusline(&body) else { continue };
                    // The statusLine may carry no windows (e.g. API key users): keep what we have.
                    if l.five_hour.is_none() && l.seven_day.is_none() {
                        continue;
                    }
                    apply_limits(&app, l);
                }
                server::ClaudeMsg::Hook(body) => {
                    if let Some(r) = sh.sessions.lock().unwrap().apply(&body, now()) {
                        if matches!(r, PeekReason::SessionDone(_)) {
                            if let Some(w) = sh.usage_wake.lock().unwrap().as_ref() {
                                let _ = w.send(());
                            }
                        }
                        push_peek(&app, r);
                    }
                }
            }
            emit_state(&app);
        }
    });
}

/// New limits from any source: alert on crossing the threshold, then store.
fn apply_limits(app: &AppHandle, l: Limits) {
    let sh = app.state::<Shared>();
    if sh.alert.lock().unwrap().check(&l) {
        push_peek(app, PeekReason::Limit);
    }
    let mut ui = sh.ui.lock().unwrap();
    ui.limits = Some(l);
    ui.limits_error = None;
}

/// Runs `tick` now, then again after `ok_wait`/`err_wait`, or right away when woken.
fn spawn_poller(
    app: &AppHandle,
    ok_wait: u64,
    err_wait: u64,
    tick: impl Fn(&AppHandle) -> bool + Send + 'static,
) -> Sender<()> {
    let (tx, rx) = channel();
    app.state::<Shared>().wake.lock().unwrap().push(tx.clone());
    let a = app.clone();
    std::thread::spawn(move || loop {
        let ok = tick(&a);
        emit_state(&a);
        let _ = rx.recv_timeout(Duration::from_secs(if ok { ok_wait } else { err_wait }));
    });
    tx
}

fn spawn_pollers(app: &AppHandle) {
    spawn_poller(app, 15 * 60, 60, |a| {
        let city = a.state::<Shared>().cfg.lock().unwrap().city.clone();
        let r = weather::fetch(&city);
        let ok = r.is_ok();
        a.state::<Shared>().ui.lock().unwrap().weather.update(r);
        ok
    });
    spawn_poller(app, 30 * 60, 120, |a| {
        let login = a.state::<Shared>().cfg.lock().unwrap().github_login.clone();
        let r = github::fetch(login.as_deref().filter(|l| !l.trim().is_empty()));
        let ok = r.is_ok();
        a.state::<Shared>().ui.lock().unwrap().github.update(r);
        ok
    });
    let usage = spawn_poller(app, 120, 300, |a| match usage::fetch() {
        Ok(l) => {
            apply_limits(a, l);
            true
        }
        Err(e) => {
            a.state::<Shared>().ui.lock().unwrap().limits_error = Some(e);
            false
        }
    });
    *app.state::<Shared>().usage_wake.lock().unwrap() = Some(usage);
    let a = app.clone();
    media::spawn(move |m, changed| {
        if changed {
            push_peek(&a, PeekReason::Track);
        }
        a.state::<Shared>().ui.lock().unwrap().media = m;
        emit_state(&a);
    });
}

/// Cursor hit-testing (50 ms), fullscreen hiding and peeks (1 s), session pruning (60 s).
fn spawn_window_loop(app: AppHandle, win: WebviewWindow) {
    std::thread::spawn(move || {
        let mut hovered = false;
        let mut fullscreen = false;
        let mut peek_until = Instant::now();
        let mut tick: u64 = 0;
        let _ = win.set_ignore_cursor_events(true);
        loop {
            std::thread::sleep(Duration::from_millis(50));
            tick += 1;
            let sh = app.state::<Shared>();

            if !fullscreen {
                if let (Some(c), Ok(pos), Ok(scale)) = (winapi::cursor_pos(), win.outer_position(), win.scale_factor()) {
                    let inside = winapi::hit(*sh.hit.lock().unwrap(), scale, (pos.x, pos.y), c);
                    if inside != hovered {
                        hovered = inside;
                        let _ = win.set_ignore_cursor_events(!inside);
                        let _ = app.emit("hover", inside);
                    }
                }
            }

            if tick % 20 == 0 {
                let fs = winapi::should_hide(
                    winapi::is_fullscreen_foreground(),
                    winapi::foreground_exe().as_deref(),
                    &sh.cfg.lock().unwrap().show_over,
                );
                if fs != fullscreen {
                    fullscreen = fs;
                    if let Ok(h) = win.hwnd() {
                        winapi::set_visible(h.0, !fs);
                    }
                }
                if Instant::now() >= peek_until {
                    let sessions = sh.sessions.lock().unwrap();
                    let valid = |r: &PeekReason| match r {
                        PeekReason::SessionDone(id) => sessions.get(id).is_some_and(|s| s.status == SessionStatus::WaitingUser),
                        PeekReason::SessionPermission(id) => sessions.get(id).is_some_and(|s| s.status == SessionStatus::WaitingPermission),
                        PeekReason::Limit | PeekReason::Track => true,
                    };
                    let next = sh.peeks.lock().unwrap().pop_ready(fullscreen, valid);
                    drop(sessions);
                    if let Some(r) = next {
                        let peek_len = Duration::from_secs(sh.cfg.lock().unwrap().peek_seconds);
                        peek_until = Instant::now() + peek_len;
                        let _ = app.emit("peek", Peek { card: card_for(&r), seconds: peek_len.as_secs() });
                    }
                }
            }

            if tick % 1200 == 0 {
                sh.sessions.lock().unwrap().prune(now());
                emit_state(&app);
            }
        }
    });
}

fn place(win: &WebviewWindow) -> tauri::Result<()> {
    if let Some(mon) = win.primary_monitor()? {
        let size = win.outer_size()?;
        let x = mon.position().x + (mon.size().width as i32 - size.width as i32) / 2;
        win.set_position(PhysicalPosition::new(x, mon.position().y))?;
    }
    Ok(())
}

pub fn run() {
    let cfg = config::load_or_create(&config::default_path());
    let threshold = cfg.limit_threshold;
    let port = cfg.port;
    tauri::Builder::default()
        // Must be first: a second launch just exits.
        .plugin(tauri_plugin_single_instance::init(|_, _, _| {}))
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, None))
        .manage(Shared {
            alert: Mutex::new(LimitAlert::new(threshold)),
            ui: Mutex::new(UiState { threshold, ..Default::default() }),
            sessions: Mutex::new(Sessions::default()),
            peeks: Mutex::new(PeekQueue::default()),
            hit: Mutex::new(Rect::default()),
            cfg: Mutex::new(cfg),
            wake: Mutex::new(vec![]),
            usage_wake: Mutex::new(None),
        })
        .invoke_handler(tauri::generate_handler![
            get_state,
            set_hit_rect,
            media_control,
            get_config,
            save_config,
            install_claude,
            get_autostart,
            set_autostart,
            show_settings
        ])
        .setup(move |app| {
            let win = app.get_webview_window("island").expect("island window");
            place(&win)?;
            if let Ok(hwnd) = win.hwnd() {
                winapi::make_noactivate(hwnd.0);
            }

            let settings = MenuItem::with_id(app, "settings", "Настройки", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Выход", true, None::<&str>)?;
            TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("shura")
                .menu(&Menu::with_items(app, &[&settings, &quit])?)
                .on_menu_event(|app, e| match e.id().as_ref() {
                    "settings" => open_settings(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .build(app)?;

            #[cfg(not(debug_assertions))]
            {
                use tauri_plugin_autostart::ManagerExt;
                let al = app.autolaunch();
                if !al.is_enabled().unwrap_or(true) {
                    let _ = al.enable();
                }
            }

            let handle = app.handle().clone();
            spawn_claude(handle.clone(), port);
            spawn_pollers(&handle);
            spawn_window_loop(handle, win);
            Ok(())
        })
        .on_window_event(|w, e| {
            // Closing settings only hides them.
            if let tauri::WindowEvent::CloseRequested { api, .. } = e {
                if w.label() == "settings" {
                    api.prevent_close();
                    let _ = w.hide();
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running shura");
}
