use serde::Serialize;
use std::ffi::c_void;
use std::time::Duration;
use windows::core::{Interface, GUID, HRESULT, PCWSTR, PWSTR};
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{
    eCapture, eCommunications, eConsole, eMultimedia, eRender, EDataFlow, ERole, IMMDevice, IMMDeviceEnumerator,
    MMDeviceEnumerator, DEVICE_STATE_ACTIVE,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_ALL, COINIT_MULTITHREADED, STGM_READ,
};

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Device {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct AudioState {
    pub volume: f32,
    pub muted: bool,
    pub output: String,
    pub outputs: Vec<Device>,
    pub mic: bool,
    pub mic_muted: bool,
    pub mic_users: Vec<String>,
}

pub enum Cmd {
    Volume(f32),
    Mute,
    Mic,
    Output(String),
}

const POLICY_CLSID: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);
const POLICY_IID: GUID = GUID::from_u128(0xf8679f50_850a_41cf_9c72_430f290290c8);

fn enumerator() -> windows::core::Result<IMMDeviceEnumerator> {
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
}

fn endpoint(en: &IMMDeviceEnumerator, flow: EDataFlow) -> Option<(IMMDevice, IAudioEndpointVolume)> {
    unsafe {
        let dev = en.GetDefaultAudioEndpoint(flow, eConsole).ok()?;
        let vol = dev.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None).ok()?;
        Some((dev, vol))
    }
}

fn take(p: PWSTR) -> String {
    unsafe {
        let s = p.to_string().unwrap_or_default();
        CoTaskMemFree(Some(p.0 as *const c_void));
        s
    }
}

fn device_id(dev: &IMMDevice) -> String {
    unsafe { dev.GetId().map(take).unwrap_or_default() }
}

fn device_name(dev: &IMMDevice) -> String {
    unsafe {
        dev.OpenPropertyStore(STGM_READ)
            .and_then(|s| s.GetValue(&PKEY_Device_FriendlyName))
            .map(|v| v.to_string())
            .unwrap_or_default()
    }
}

fn outputs(en: &IMMDeviceEnumerator) -> Vec<Device> {
    let mut out = vec![];
    unsafe {
        let Ok(list) = en.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE) else { return out };
        for i in 0..list.GetCount().unwrap_or(0) {
            if let Ok(d) = list.Item(i) {
                out.push(Device { id: device_id(&d), name: short_name(&device_name(&d)) });
            }
        }
    }
    out
}

pub fn short_name(full: &str) -> String {
    match full.split_once(" (") {
        Some((a, _)) if !a.trim().is_empty() => a.trim().to_string(),
        _ => full.to_string(),
    }
}

fn set_default(id: &str) -> windows::core::Result<()> {
    type SetDefault = unsafe extern "system" fn(*mut c_void, PCWSTR, ERole) -> HRESULT;
    unsafe {
        let unk: windows::core::IUnknown = CoCreateInstance(&POLICY_CLSID, None, CLSCTX_ALL)?;
        let mut p: *mut c_void = std::ptr::null_mut();
        unk.query(&POLICY_IID, &mut p).ok()?;
        let vtbl = *(p as *const *const usize);
        let f: SetDefault = std::mem::transmute(*vtbl.add(13));
        let release: unsafe extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(*vtbl.add(2));
        let wide: Vec<u16> = id.encode_utf16().chain(Some(0)).collect();
        let mut r = Ok(());
        for role in [eConsole, eMultimedia, eCommunications] {
            let hr = f(p, PCWSTR(wide.as_ptr()), role);
            if hr.is_err() {
                r = Err(hr.into());
            }
        }
        release(p);
        r
    }
}

pub fn app_from_key(key: &str) -> String {
    let file = key.rsplit('#').next().unwrap_or(key);
    if let Some(stem) = file.strip_suffix(".exe").or_else(|| file.strip_suffix(".EXE")) {
        return stem.to_string();
    }
    let pkg = file.split('_').next().unwrap_or(file);
    pkg.rsplit('.').next().unwrap_or(pkg).to_string()
}

pub fn mic_users() -> Vec<String> {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;
    let root = RegKey::predef(HKEY_CURRENT_USER);
    let Ok(base) = root.open_subkey(r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\microphone")
    else {
        return vec![];
    };
    let mut keys: Vec<(String, RegKey)> = vec![];
    for name in base.enum_keys().flatten() {
        let Ok(k) = base.open_subkey(&name) else { continue };
        if name == "NonPackaged" {
            for sub in k.enum_keys().flatten() {
                if let Ok(s) = k.open_subkey(&sub) {
                    keys.push((sub, s));
                }
            }
        } else {
            keys.push((name, k));
        }
    }
    let mut users: Vec<String> = keys
        .into_iter()
        .filter(|(_, k)| {
            let start: u64 = k.get_value("LastUsedTimeStart").unwrap_or(0);
            let stop: u64 = k.get_value("LastUsedTimeStop").unwrap_or(1);
            start > 0 && stop == 0
        })
        .map(|(n, _)| app_from_key(&n))
        .collect();
    users.sort();
    users.dedup();
    users
}

pub fn spawn(on_change: impl Fn(AudioState) + Send + 'static) -> std::sync::mpsc::Sender<Cmd> {
    let (tx, rx) = std::sync::mpsc::channel::<Cmd>();
    std::thread::spawn(move || {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        let Ok(en) = enumerator() else { return };
        let mut last = AudioState::default();
        let mut tick: u64 = 0;
        let mut devices = vec![];
        let mut users = vec![];
        loop {
            while let Ok(cmd) = rx.try_recv() {
                apply(&en, cmd);
            }
            if tick % 10 == 0 {
                devices = outputs(&en);
            }
            if tick % 5 == 0 {
                users = mic_users();
            }
            tick += 1;
            let mut s = AudioState { outputs: devices.clone(), mic_users: users.clone(), ..Default::default() };
            if let Some((dev, vol)) = endpoint(&en, eRender) {
                unsafe {
                    s.volume = vol.GetMasterVolumeLevelScalar().unwrap_or(0.0);
                    s.muted = vol.GetMute().map(|b| b.as_bool()).unwrap_or(false);
                }
                s.output = device_id(&dev);
            }
            if let Some((_, vol)) = endpoint(&en, eCapture) {
                s.mic = true;
                s.mic_muted = unsafe { vol.GetMute() }.map(|b| b.as_bool()).unwrap_or(false);
            }
            s.volume = (s.volume * 100.0).round() / 100.0;
            if s != last {
                last = s.clone();
                on_change(s);
            }
            let _ = rx.recv_timeout(Duration::from_millis(200)).map(|c| apply(&en, c));
        }
    });
    tx
}

fn apply(en: &IMMDeviceEnumerator, cmd: Cmd) {
    unsafe {
        match cmd {
            Cmd::Volume(v) => {
                if let Some((_, vol)) = endpoint(en, eRender) {
                    let _ = vol.SetMasterVolumeLevelScalar(v.clamp(0.0, 1.0), std::ptr::null());
                    if v > 0.0 {
                        let _ = vol.SetMute(false, std::ptr::null());
                    }
                }
            }
            Cmd::Mute => {
                if let Some((_, vol)) = endpoint(en, eRender) {
                    let m = vol.GetMute().map(|b| b.as_bool()).unwrap_or(false);
                    let _ = vol.SetMute(!m, std::ptr::null());
                }
            }
            Cmd::Mic => {
                if let Some((_, vol)) = endpoint(en, eCapture) {
                    let m = vol.GetMute().map(|b| b.as_bool()).unwrap_or(false);
                    let _ = vol.SetMute(!m, std::ptr::null());
                }
            }
            Cmd::Output(id) => {
                if let Err(e) = set_default(&id) {
                    eprintln!("shura: не переключил устройство: {e}");
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_names_from_consent_keys() {
        assert_eq!(app_from_key(r"C:#Users#me#AppData#Local#Discord#app-1.0.9259#Discord.exe"), "Discord");
        assert_eq!(app_from_key("Microsoft.WindowsCamera_8wekyb3d8bbwe"), "WindowsCamera");
        assert_eq!(app_from_key("C:#Program Files#X#TOOL.EXE"), "TOOL");
    }

    #[test]
    fn device_short_names() {
        assert_eq!(short_name("Динамики (Realtek(R) Audio)"), "Динамики");
        assert_eq!(short_name("Headphones"), "Headphones");
        assert_eq!(short_name(" (weird)"), " (weird)");
    }
}
