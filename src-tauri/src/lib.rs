pub mod audio;
pub mod autorun;
pub mod claude;
pub mod clip;
pub mod config;
pub mod convert;
pub mod github;
pub mod i18n;
pub mod media;
pub mod module;
pub mod net;
pub mod peek;
pub mod permission;
pub mod server;
pub mod shelf;
pub mod sys;
pub mod translate;
pub mod usage;
pub mod update;
pub mod weather;
pub mod winapi;

use claude::{LimitAlert, Limits, PeekReason, SessionStatus, Sessions};
use config::{Config, MaxMode};
use media::MediaState;
use peek::PeekQueue;
use permission::{Choice, Pending};
use serde::{Deserialize, Serialize};
use std::sync::mpsc::{channel, Sender};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, State as TState, WebviewWindow};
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
    audio: audio::AudioState,
    sys: sys::SysState,
    net: net::NetState,
    clips: Vec<String>,
    shelf: Vec<shelf::Item>,
    left: Vec<String>,
    right: Vec<String>,
    cards: Vec<String>,
    lang: i18n::Lang,
    translator: bool,
    monitor_off: bool,
    shelf_actions: bool,
    clock: config::Clock,
    update: Option<update::UpdateUi>,
    asks: Vec<permission::Ask>,
    mods: Vec<module::View>,
    modules: Vec<config::ModuleEntry>,
}

#[derive(Clone, Deserialize)]
struct Hit {
    id: String,
    rect: Rect,
}

struct Shared {
    cfg: Mutex<Config>,
    wake: Mutex<Vec<Sender<()>>>,
    usage_wake: Mutex<Option<Sender<()>>>,
    ui: Mutex<UiState>,
    sessions: Mutex<Sessions>,
    alert: Mutex<LimitAlert>,
    peeks: Mutex<PeekQueue>,
    asks: Mutex<Pending<server::Responder>>,
    mods: Mutex<module::Mods>,
    hit: Mutex<Vec<Hit>>,
    audio: Mutex<Option<Sender<audio::Cmd>>>,
    tray: Mutex<Option<[MenuItem<tauri::Wry>; 2]>>,
    menu: Mutex<Option<Menu<tauri::Wry>>>,
    update_item: Mutex<Option<MenuItem<tauri::Wry>>>,
    update_seen: Mutex<Option<String>>,
}

#[derive(Clone, Serialize)]
struct Peek {
    card: String,
    seconds: u64,
}

fn now() -> i64 {
    chrono::Utc::now().timestamp()
}

fn emit_state(app: &AppHandle) {
    let sh = app.state::<Shared>();
    let mut ui = sh.ui.lock().unwrap();
    ui.sessions = sh.sessions.lock().unwrap().list();
    ui.asks = sh.asks.lock().unwrap().list();
    ui.mods = sh.mods.lock().unwrap().views();
    ui.modules = sh.cfg.lock().unwrap().modules.clone();
    let _ = app.emit("state", ui.clone());
}

fn emit_patch<T: Serialize + Clone>(app: &AppHandle, key: &str, value: T, store: impl FnOnce(&mut UiState, T)) {
    store(&mut app.state::<Shared>().ui.lock().unwrap(), value.clone());
    let _ = app.emit("patch", serde_json::json!({ key: value }));
}

/// Releases waiting hooks with no decision: Claude Code keeps its own dialog.
fn release(rs: Vec<server::Responder>) {
    for r in rs {
        r.reply("");
    }
}

#[tauri::command]
fn answer_permission(id: u64, choice: Choice, app: AppHandle) {
    let sh = app.state::<Shared>();
    let Some((ask, r)) = sh.asks.lock().unwrap().take(id) else { return };
    r.reply(&permission::decision(choice, &ask, i18n::lang()));
    sh.sessions.lock().unwrap().answered(&ask.session, choice != Choice::Deny);
    emit_state(&app);
}

#[tauri::command]
fn module_click(id: String, button: String, app: AppHandle) {
    if app.state::<Shared>().mods.lock().unwrap().click(&id, &button, now()) {
        emit_state(&app);
    }
}

/// Copies the card lists after the module registry changed them.
fn sync_cards(sh: &Shared, cfg: &Config) {
    let mut ui = sh.ui.lock().unwrap();
    ui.left = cfg.left.clone();
    ui.right = cfg.right.clone();
    ui.cards = cfg.cards.clone();
}

#[tauri::command]
fn set_module_quiet(id: String, quiet: bool, app: AppHandle) -> Result<(), String> {
    let sh = app.state::<Shared>();
    let cfg = {
        let mut cfg = sh.cfg.lock().unwrap();
        if !cfg.set_quiet(&id, quiet) {
            return Ok(());
        }
        cfg.clone()
    };
    config::save(&config::default_path(), &cfg)
}

#[tauri::command]
fn forget_module(id: String, app: AppHandle) -> Result<(), String> {
    let sh = app.state::<Shared>();
    let cfg = {
        let mut cfg = sh.cfg.lock().unwrap();
        if !cfg.forget(&id) {
            return Ok(());
        }
        cfg.clone()
    };
    config::save(&config::default_path(), &cfg)?;
    sh.mods.lock().unwrap().forget(&id);
    sync_cards(&sh, &cfg);
    emit_state(&app);
    Ok(())
}

fn clicks_json(sh: &Shared, id: &str) -> String {
    serde_json::json!({ "clicks": sh.mods.lock().unwrap().take_clicks(id) }).to_string()
}

/// Answers a module request. A new card or a hidden one changes what the island shows.
fn module_msg(app: &AppHandle, id: &str, ask: server::ModReq, r: server::Responder) {
    let sh = app.state::<Shared>();
    let known = sh.cfg.lock().unwrap().modules.iter().any(|m| m.id == id);
    match ask {
        server::ModReq::Post(body) => {
            let card = match module::parse(&body) {
                Ok(c) => c,
                Err(e) => return r.status(400, &e),
            };
            let (reg, cfg) = {
                let mut cfg = sh.cfg.lock().unwrap();
                (cfg.register(id, &card.title), cfg.clone())
            };
            match reg {
                config::Reg::Full => return r.status(429, "too many modules (32)"),
                config::Reg::Changed => {
                    if let Err(e) = config::save(&config::default_path(), &cfg) {
                        eprintln!("shura: config not saved: {e}");
                    }
                    sync_cards(&sh, &cfg);
                }
                config::Reg::Same => {}
            }
            if sh.mods.lock().unwrap().set(id, card, now()) && cfg.shows(&format!("mod:{id}")) && cfg.peeks(id) {
                push_peek(app, PeekReason::Module(id.into()));
            }
            r.status(200, &clicks_json(&sh, id));
        }
        _ if !known => return r.status(404, "unknown module"),
        server::ModReq::Clicks => return r.status(200, &clicks_json(&sh, id)),
        server::ModReq::Delete => {
            sh.mods.lock().unwrap().hide(id);
            r.status(204, "");
        }
    }
    emit_state(app);
}

fn push_peek(app: &AppHandle, r: PeekReason) {
    app.state::<Shared>().peeks.lock().unwrap().push(r);
}

fn card_for(r: &PeekReason) -> String {
    match r {
        PeekReason::SessionDone(_) | PeekReason::SessionPermission(_) => "sessions".into(),
        PeekReason::Limit => "limits".into(),
        PeekReason::Track => "music".into(),
        PeekReason::Heat => "system".into(),
        PeekReason::Update => "update".into(),
        PeekReason::Module(id) => format!("mod:{id}"),
    }
}

#[tauri::command]
fn get_state(sh: TState<Shared>) -> UiState {
    let mut ui = sh.ui.lock().unwrap().clone();
    ui.sessions = sh.sessions.lock().unwrap().list();
    ui.asks = sh.asks.lock().unwrap().list();
    ui.mods = sh.mods.lock().unwrap().views();
    ui.modules = sh.cfg.lock().unwrap().modules.clone();
    ui
}

#[tauri::command]
fn set_hit_rects(rects: Vec<Hit>, sh: TState<Shared>) {
    *sh.hit.lock().unwrap() = rects;
}

fn audio_send(sh: &Shared, cmd: audio::Cmd) {
    if let Some(tx) = sh.audio.lock().unwrap().as_ref() {
        let _ = tx.send(cmd);
    }
}

#[tauri::command]
fn set_volume(value: f32, sh: TState<Shared>) {
    audio_send(&sh, audio::Cmd::Volume(value));
}

#[tauri::command]
fn toggle_mute(sh: TState<Shared>) {
    audio_send(&sh, audio::Cmd::Mute);
}

#[tauri::command]
fn toggle_mic(sh: TState<Shared>) {
    audio_send(&sh, audio::Cmd::Mic);
}

#[tauri::command]
fn set_output(id: String, sh: TState<Shared>) {
    audio_send(&sh, audio::Cmd::Output(id));
}

#[tauri::command]
fn clip_copy(index: usize, sh: TState<Shared>) -> Result<(), String> {
    let text = sh.ui.lock().unwrap().clips.get(index).cloned().ok_or(i18n::tr("Нет такой записи", "No such entry"))?;
    clip::copy(&text)
}

#[tauri::command]
async fn translate_clip(index: usize, app: AppHandle) -> Result<String, String> {
    let text = app.state::<Shared>().ui.lock().unwrap().clips.get(index).cloned().ok_or(i18n::tr("Нет такой записи", "No such entry"))?;
    tauri::async_runtime::spawn_blocking(move || translate::translate(&text, i18n::lang())).await.map_err(|e| e.to_string())?
}

#[tauri::command]
fn monitor_off() {
    winapi::monitor_off();
}

#[tauri::command]
fn copy_text(text: String) -> Result<(), String> {
    clip::copy(&text)
}

fn set_shelf(app: &AppHandle, items: Vec<shelf::Item>) {
    shelf::save(&shelf::path(), &items);
    emit_patch(app, "shelf", items, |u, v| u.shelf = v);
}

#[tauri::command]
fn shelf_add(paths: Vec<String>, app: AppHandle) {
    let mut items = app.state::<Shared>().ui.lock().unwrap().shelf.clone();
    shelf::add(&mut items, &paths);
    set_shelf(&app, items);
}

#[tauri::command]
fn shelf_remove(path: Option<String>, app: AppHandle) {
    let mut items = app.state::<Shared>().ui.lock().unwrap().shelf.clone();
    items.retain(|i| path.as_ref().is_some_and(|p| p != &i.path));
    set_shelf(&app, items);
}

#[tauri::command]
fn shelf_drag(path: String, app: AppHandle) -> Result<(), String> {
    let win = app.get_webview_window("island").ok_or(i18n::tr("нет окна", "no window"))?;
    let hwnd = win.hwnd().map_err(|e| e.to_string())?.0 as isize;
    app.run_on_main_thread(move || {
        if let Err(e) = shelf::drag_out(hwnd as *mut std::ffi::c_void, &path) {
            eprintln!("shura: перетаскивание: {e}");
        }
    })
    .map_err(|e| e.to_string())
}

#[tauri::command]
async fn shelf_action(path: String, action: String, app: AppHandle) -> Result<(), String> {
    let owner = app.get_webview_window("island").ok_or(i18n::tr("нет окна", "no window"))?.hwnd().map_err(|e| e.to_string())?.0 as isize;
    let res = tauri::async_runtime::spawn_blocking(move || -> Result<Option<(String, String)>, String> {
        if action == "move" {
            let Some(dir) = convert::pick_folder(owner) else { return Ok(None) };
            Ok(Some((path.clone(), convert::move_to(&path, &dir)?)))
        } else {
            Ok(Some((String::new(), convert::run(&path, &action)?)))
        }
    })
    .await
    .map_err(|e| e.to_string())??;
    let Some((old, new)) = res else { return Ok(()) };
    let mut items = app.state::<Shared>().ui.lock().unwrap().shelf.clone();
    if old.is_empty() {
        shelf::add(&mut items, &[new]);
    } else {
        shelf::replace(&mut items, &old, &new);
    }
    set_shelf(&app, items);
    Ok(())
}

#[tauri::command]
fn media_control(cmd: String) {
    std::thread::spawn(move || media::control(&cmd));
}

#[tauri::command]
fn get_config(sh: TState<Shared>) -> Config {
    sh.cfg.lock().unwrap().clone()
}

#[tauri::command]
async fn save_config(mut cfg: Config, app: AppHandle) -> Result<(), String> {
    {
        let sh = app.state::<Shared>();
        let cur = sh.cfg.lock().unwrap();
        let mut check = cfg.clone();
        config::keep_modules(&mut check, &cur);
        check.validate()?;
        cfg.place = cur.place.clone();
    }
    if cfg.coords().is_none() {
        let city = cfg.city.clone();
        // No network: save anyway, the weather poller looks the city up later.
        if let Ok(found) = tauri::async_runtime::spawn_blocking(move || weather::find_city(&city))
            .await
            .map_err(|e| e.to_string())?
        {
            let (lat, lon) = found.ok_or_else(|| weather::not_found(&cfg.city))?;
            cfg.place = Some(config::Place { city: cfg.city.trim().into(), lat, lon });
        }
    }
    let sh = app.state::<Shared>();
    {
        // Under the lock, so a module registering during the city lookup is not lost.
        let mut cur = sh.cfg.lock().unwrap();
        config::keep_modules(&mut cfg, &cur);
        config::save(&config::default_path(), &cfg)?;
        *cur = cfg.clone();
    }
    sh.alert.lock().unwrap().threshold = cfg.limit_threshold;
    {
        let mut ui = sh.ui.lock().unwrap();
        ui.threshold = cfg.limit_threshold;
        ui.left = cfg.left.clone();
        ui.right = cfg.right.clone();
        ui.cards = cfg.cards.clone();
        ui.translator = cfg.translator;
        ui.monitor_off = cfg.monitor_off;
        ui.shelf_actions = cfg.shelf_actions;
        ui.clock = cfg.clock.clone();
    }
    if !cfg.permission_buttons {
        release(sh.asks.lock().unwrap().drain());
    }
    apply_lang(&app, &cfg);
    for w in sh.wake.lock().unwrap().iter() {
        let _ = w.send(());
    }
    emit_state(&app);
    Ok(())
}

fn apply_lang(app: &AppHandle, cfg: &Config) {
    let l = i18n::resolve(&cfg.lang, i18n::system_is_ru());
    i18n::set(l);
    let _ = i18n::write_file(&config::dir(), l);
    let sh = app.state::<Shared>();
    sh.ui.lock().unwrap().lang = l;
    sh.sessions.lock().unwrap().lang = l;
    if let Some(w) = app.get_webview_window("settings") {
        let _ = w.set_title(i18n::tr("shura — настройки", "shura — settings"));
    }
    let tray = sh.tray.lock().unwrap();
    if let Some([settings, quit]) = tray.as_ref() {
        let _ = settings.set_text(i18n::tr("Настройки", "Settings"));
        let _ = quit.set_text(i18n::tr("Выход", "Quit"));
    }
    drop(tray);
    let version = sh.ui.lock().unwrap().update.as_ref().map(|u| u.version.clone());
    let item = sh.update_item.lock().unwrap().clone();
    if let (Some(item), Some(v)) = (item, version) {
        let _ = item.set_text(update::tray_text(&v));
    }
}

/// Checks GitHub Releases at start and every 6 hours; release builds only.
fn spawn_updater(app: AppHandle) {
    if cfg!(debug_assertions) {
        return;
    }
    std::thread::spawn(move || loop {
        use tauri_plugin_updater::UpdaterExt;
        let checked = app
            .updater_builder()
            .timeout(update::CHECK_TIMEOUT)
            .build()
            .and_then(|u| tauri::async_runtime::block_on(u.check()));
        let ok = checked.is_ok();
        if let Ok(Some(u)) = checked {
            offer_update(&app, u.version);
        }
        std::thread::sleep(update::next_check(ok));
    });
}

fn offer_update(app: &AppHandle, version: String) {
    let sh = app.state::<Shared>();
    let cur = sh.ui.lock().unwrap().update.clone();
    if cur.as_ref().map(|u| u.version.as_str()) != Some(version.as_str()) {
        let ui = update::UpdateUi { version: version.clone(), ..Default::default() };
        emit_patch(app, "update", Some(ui), |s, v| s.update = v);
    }
    if update::first_sight(&mut sh.update_seen.lock().unwrap(), &version) {
        push_peek(app, PeekReason::Update);
    }
    // Menu calls wait for the main thread, so no lock is held across them.
    let existing = sh.update_item.lock().unwrap().clone();
    if let Some(i) = existing {
        let _ = i.set_text(update::tray_text(&version));
        return;
    }
    let menu = sh.menu.lock().unwrap().clone();
    let Some(menu) = menu else { return };
    if let Ok(i) = MenuItem::with_id(app, "update", update::tray_text(&version), true, None::<&str>) {
        if menu.insert(&i, 0).is_ok() {
            *sh.update_item.lock().unwrap() = Some(i);
        }
    }
}

fn drop_update(app: &AppHandle) {
    let sh = app.state::<Shared>();
    emit_patch(app, "update", None, |s, v| s.update = v);
    let item = sh.update_item.lock().unwrap().take();
    let menu = sh.menu.lock().unwrap().clone();
    if let (Some(i), Some(menu)) = (item, menu) {
        let _ = menu.remove(&i);
    }
}

async fn do_install(app: AppHandle) {
    use tauri_plugin_updater::UpdaterExt;
    let snapshot = {
        let sh = app.state::<Shared>();
        let mut ui = sh.ui.lock().unwrap();
        if !update::begin(&mut ui.update) {
            return;
        }
        ui.update.clone()
    };
    let show = update::needs_peek(&snapshot);
    emit_patch(&app, "update", snapshot, |s, v| s.update = v);
    if show {
        push_peek(&app, PeekReason::Update);
    }
    let result = match app.updater_builder().timeout(update::DOWNLOAD_TIMEOUT).build() {
        Ok(u) => match u.check().await {
            Ok(Some(found)) => found.download_and_install(|_, _| {}, || {}).await.map(|_| true),
            Ok(None) => Ok(false),
            Err(e) => Err(e),
        },
        Err(e) => Err(e),
    };
    match result {
        Ok(true) => {}
        Ok(false) => drop_update(&app),
        Err(e) => {
            let failed = {
                let sh = app.state::<Shared>();
                let mut ui = sh.ui.lock().unwrap();
                if let Some(u) = ui.update.as_mut() {
                    u.busy = false;
                    u.error = Some(format!("{} {e}", i18n::tr("Не удалось обновить:", "Update failed:")));
                }
                ui.update.clone()
            };
            let show = update::needs_peek(&failed);
            emit_patch(&app, "update", failed, |s, v| s.update = v);
            if show {
                push_peek(&app, PeekReason::Update);
            }
        }
    }
}

#[tauri::command]
async fn install_update(app: AppHandle) {
    do_install(app).await;
}

#[tauri::command]
fn resolve_lang(setting: String) -> i18n::Lang {
    i18n::resolve(&setting, i18n::system_is_ru())
}

/// Runs `shura-hook` from next to `shura.exe`; stdout on success, stderr on failure.
fn run_hook(args: &[&str]) -> Result<String, String> {
    use std::os::windows::process::CommandExt;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let hook = exe.with_file_name("shura-hook.exe");
    let out = std::process::Command::new(&hook)
        .args(args)
        .creation_flags(0x0800_0000)
        .output()
        .map_err(|_| i18n::tr("Не нашёл shura-hook.exe", "shura-hook.exe not found").to_string())?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let detail = err.strip_prefix("error ").unwrap_or(&err);
        Err(format!("{}: {detail}", i18n::tr("Ошибка", "Error")))
    }
}

#[tauri::command]
async fn install_claude() -> Result<String, String> {
    let out = run_hook(&["install"])?;
    let mut text = i18n::tr("Подключено. Перезапусти сессии Claude Code.", "Connected. Restart your Claude Code sessions.").to_string();
    if out == "ok foreign-statusline" {
        text += i18n::tr(" statusLine уже занят, лимиты не появятся.", " statusLine is taken, limits won't show.");
    }
    Ok(text)
}

#[tauri::command]
async fn uninstall_claude() -> Result<String, String> {
    let out = run_hook(&["uninstall"])?;
    Ok(if out == "ok nothing" { i18n::tr("Уже отключено.", "Already disconnected.") } else { i18n::tr("Отключено.", "Disconnected.") }.into())
}

#[tauri::command]
async fn claude_status() -> bool {
    run_hook(&["status"]).is_ok_and(|s| s == "connected")
}

#[tauri::command]
fn get_autostart(app: AppHandle) -> bool {
    use tauri_plugin_autostart::ManagerExt;
    app.autolaunch().is_enabled().unwrap_or(false)
}

#[tauri::command]
fn set_autostart(on: bool, app: AppHandle) -> Result<(), String> {
    if cfg!(debug_assertions) {
        return Ok(());
    }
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
                    if l.five_hour.is_none() && l.seven_day.is_none() {
                        continue;
                    }
                    apply_limits(&app, l);
                }
                server::ClaudeMsg::Permission(body, r) => {
                    let ask = permission::parse(&body, now()).filter(|_| sh.cfg.lock().unwrap().permission_buttons);
                    let Some(ask) = ask else {
                        r.reply("");
                        continue;
                    };
                    let (_, older) = sh.asks.lock().unwrap().add(ask, r);
                    release(older);
                    let peek = sh.sessions.lock().unwrap().apply(&body, now());
                    if let Some(p) = peek {
                        push_peek(&app, p);
                    }
                }
                server::ClaudeMsg::Module(id, ask, r) => {
                    module_msg(&app, &id, ask, r);
                    continue;
                }
                server::ClaudeMsg::Hook(body) => {
                    let event: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
                    let pending = {
                        let mut asks = sh.asks.lock().unwrap();
                        release(asks.close_for(&event));
                        event["session_id"].as_str().is_some_and(|id| asks.has_session(id))
                    };
                    let peek = {
                        let mut ss = sh.sessions.lock().unwrap();
                        let r = ss.apply(&body, now());
                        ss.refresh_due();
                        r
                    };
                    // The ~6 s reminder about a dialog whose buttons are already shown.
                    let peek = peek.filter(|_| !(pending && event["hook_event_name"] == "Notification"));
                    if let Some(r) = peek {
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

fn apply_limits(app: &AppHandle, l: Limits) {
    let sh = app.state::<Shared>();
    if sh.alert.lock().unwrap().check(&l) {
        push_peek(app, PeekReason::Limit);
    }
    let mut ui = sh.ui.lock().unwrap();
    ui.limits = Some(l);
    ui.limits_error = None;
}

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
        let sh = a.state::<Shared>();
        let (city, coords) = {
            let cfg = sh.cfg.lock().unwrap();
            (cfg.city.clone(), cfg.coords())
        };
        let coords = match coords {
            Some(c) => Ok(c),
            None => weather::find_city(&city)
                .and_then(|f| f.ok_or_else(|| weather::not_found(&city)))
                .inspect(|&(lat, lon)| {
                    let mut cfg = sh.cfg.lock().unwrap();
                    if cfg.city == city {
                        cfg.place = Some(config::Place { city: city.trim().into(), lat, lon });
                        let _ = config::save(&config::default_path(), &cfg);
                    }
                }),
        };
        let r = coords.and_then(|(lat, lon)| weather::fetch(lat, lon));
        let ok = r.is_ok();
        sh.ui.lock().unwrap().weather.update(r);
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
    let tx = audio::spawn(move |s| emit_patch(&a, "audio", s, |u, v| u.audio = v));
    *app.state::<Shared>().audio.lock().unwrap() = Some(tx);
    let a = app.clone();
    std::thread::spawn(move || {
        let mut probe = sys::Probe::new();
        let mut meter = net::Meter::default();
        let mut heat = sys::HeatAlert::default();
        loop {
            let s = probe.read();
            if heat.check(&s) {
                push_peek(&a, PeekReason::Heat);
            }
            emit_patch(&a, "sys", s, |u, v| u.sys = v);
            emit_patch(&a, "net", meter.read(), |u, v| u.net = v);
            std::thread::sleep(Duration::from_secs(1));
        }
    });
    let a = app.clone();
    clip::spawn(move |t| {
        let mut list = a.state::<Shared>().ui.lock().unwrap().clips.clone();
        if clip::push(&mut list, t) {
            emit_patch(&a, "clips", list, |u, v| u.clips = v);
        }
    });
    let a = app.clone();
    media::spawn(move |m, changed| {
        if changed {
            push_peek(&a, PeekReason::Track);
        }
        a.state::<Shared>().ui.lock().unwrap().media = m;
        emit_state(&a);
    });
}

fn spawn_window_loop(app: AppHandle, win: WebviewWindow) {
    std::thread::spawn(move || {
        let mut hovered: Option<String> = None;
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
                    let inside = sh
                        .hit
                        .lock()
                        .unwrap()
                        .iter()
                        .find(|h| winapi::hit(h.rect, scale, (pos.x, pos.y), c))
                        .map(|h| h.id.clone());
                    if inside != hovered {
                        let _ = win.set_ignore_cursor_events(inside.is_none());
                        let _ = app.emit("hover", inside.clone());
                        hovered = inside;
                    }
                }
            }

            if tick % 20 == 0 {
                let (hide_fs, show_over, mode, apps) = {
                    let c = sh.cfg.lock().unwrap();
                    (c.hide_in_fullscreen, c.show_over.clone(), c.maximized_mode, c.maximized_apps.clone())
                };
                let exe = winapi::foreground_exe();
                let fs_now = winapi::is_fullscreen_foreground();
                let maxed = !fs_now && winapi::over_maximized(winapi::foreground_zoomed(), exe.as_deref(), &apps);
                let fs = (hide_fs && winapi::should_hide(fs_now, exe.as_deref(), &show_over))
                    || (maxed && mode == MaxMode::Hide);
                let _ = app.emit("thin", maxed && mode == MaxMode::Thin);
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
                        PeekReason::Limit
                        | PeekReason::Track
                        | PeekReason::Heat
                        | PeekReason::Update
                        | PeekReason::Module(_) => true,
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
                release(sh.asks.lock().unwrap().prune(now()));
                emit_state(&app);
            }
        }
    });
}

const WIN_H: f64 = 260.0;

fn place(win: &WebviewWindow) -> tauri::Result<()> {
    if let Some(mon) = win.primary_monitor()? {
        let h = (WIN_H * mon.scale_factor()).round() as u32;
        win.set_size(PhysicalSize::new(mon.size().width, h))?;
        win.set_position(PhysicalPosition::new(mon.position().x, mon.position().y))?;
    }
    Ok(())
}

pub fn run() {
    let first_run = !config::default_path().exists();
    let cfg = config::load_or_create(&config::default_path());
    let threshold = cfg.limit_threshold;
    let port = cfg.port;
    let (left, right, cards) = (cfg.left.clone(), cfg.right.clone(), cfg.cards.clone());
    let (tr_on, mon_on, acts_on) = (cfg.translator, cfg.monitor_off, cfg.shelf_actions);
    let clock = cfg.clock.clone();
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|_, _, _| {}))
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, None))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(Shared {
            alert: Mutex::new(LimitAlert::new(threshold)),
            ui: Mutex::new(UiState {
                threshold,
                left,
                right,
                cards,
                translator: tr_on,
                monitor_off: mon_on,
                shelf_actions: acts_on,
                clock,
                shelf: shelf::load(&shelf::path()),
                ..Default::default()
            }),
            sessions: Mutex::new(Sessions::default()),
            peeks: Mutex::new(PeekQueue::default()),
            asks: Mutex::new(Pending::default()),
            mods: Mutex::new(module::Mods::default()),
            hit: Mutex::new(vec![]),
            audio: Mutex::new(None),
            tray: Mutex::new(None),
            menu: Mutex::new(None),
            update_item: Mutex::new(None),
            update_seen: Mutex::new(None),
            cfg: Mutex::new(cfg),
            wake: Mutex::new(vec![]),
            usage_wake: Mutex::new(None),
        })
        .invoke_handler(tauri::generate_handler![
            get_state,
            set_hit_rects,
            set_volume,
            toggle_mute,
            toggle_mic,
            set_output,
            clip_copy,
            shelf_add,
            shelf_remove,
            shelf_drag,
            shelf_action,
            translate_clip,
            copy_text,
            monitor_off,
            media_control,
            get_config,
            save_config,
            install_claude,
            uninstall_claude,
            claude_status,
            resolve_lang,
            install_update,
            get_autostart,
            set_autostart,
            show_settings,
            answer_permission,
            module_click,
            forget_module,
            set_module_quiet
        ])
        .setup(move |app| {
            // Connected by an older shura: add the PermissionRequest hook.
            std::thread::spawn(|| {
                let _ = run_hook(&["upgrade"]);
            });
            let win = app.get_webview_window("island").expect("island window");
            place(&win)?;
            if let Ok(hwnd) = win.hwnd() {
                winapi::make_noactivate(hwnd.0);
            }

            let settings = MenuItem::with_id(app, "settings", "Настройки", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Выход", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&settings, &quit])?;
            TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("shura")
                .menu(&menu)
                .on_menu_event(|app, e| match e.id().as_ref() {
                    "settings" => open_settings(app),
                    "quit" => app.exit(0),
                    "update" => {
                        tauri::async_runtime::spawn(do_install(app.clone()));
                    }
                    _ => {}
                })
                .build(app)?;
            {
                let sh = app.state::<Shared>();
                *sh.tray.lock().unwrap() = Some([settings, quit]);
                *sh.menu.lock().unwrap() = Some(menu);
                let cfg = sh.cfg.lock().unwrap().clone();
                apply_lang(app.handle(), &cfg);
            }

            if first_run && !cfg!(debug_assertions) {
                use tauri_plugin_autostart::ManagerExt;
                let _ = app.autolaunch().enable();
            }

            let handle = app.handle().clone();
            spawn_claude(handle.clone(), port);
            std::thread::spawn(autorun::start);
            spawn_pollers(&handle);
            spawn_updater(handle.clone());
            spawn_window_loop(handle, win);
            Ok(())
        })
        .on_window_event(|w, e| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = e {
                api.prevent_close();
                if w.label() == "settings" {
                    let _ = w.hide();
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running shura");
}
