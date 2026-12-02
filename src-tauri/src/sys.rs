use serde::Serialize;

pub const HOT_GPU: u32 = 85;

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct SysState {
    pub cpu: f32,
    pub ram_used: u64,
    pub ram_total: u64,
    pub gpu: Option<Gpu>,
    pub battery: Option<Battery>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Gpu {
    pub name: String,
    pub load: u32,
    pub temp: u32,
    pub vram_used: u64,
    pub vram_total: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Battery {
    pub percent: u8,
    pub charging: bool,
}

pub struct Probe {
    sys: Option<sysinfo::System>,
    nvml: Option<nvml_wrapper::Nvml>,
}

impl Probe {
    pub fn new() -> Self {
        Self { sys: sysinfo::System::new().ok(), nvml: nvml_wrapper::Nvml::init().ok() }
    }

    pub fn read(&mut self) -> SysState {
        let mut s = SysState::default();
        if let Some(sys) = self.sys.as_mut() {
            sys.refresh_cpu_usage();
            sys.refresh_memory();
            s.cpu = sys.global_cpu_usage().round();
            s.ram_used = sys.used_memory();
            s.ram_total = sys.total_memory();
        }
        SysState {
            gpu: self.nvml.as_ref().and_then(gpu),
            battery: battery(),
            ..s
        }
    }
}

fn gpu(nvml: &nvml_wrapper::Nvml) -> Option<Gpu> {
    use nvml_wrapper::enum_wrappers::device::TemperatureSensor;
    let d = nvml.device_by_index(0).ok()?;
    let mem = d.memory_info().ok();
    Some(Gpu {
        name: d.name().unwrap_or_default().replace("NVIDIA ", ""),
        load: d.utilization_rates().map(|u| u.gpu).unwrap_or(0),
        temp: d.temperature(TemperatureSensor::Gpu).unwrap_or(0),
        vram_used: mem.as_ref().map(|m| m.used).unwrap_or(0),
        vram_total: mem.map(|m| m.total).unwrap_or(0),
    })
}

fn battery() -> Option<Battery> {
    use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    let mut s = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut s) }.ok()?;
    parse_battery(s.BatteryFlag, s.BatteryLifePercent, s.ACLineStatus)
}

pub fn parse_battery(flag: u8, percent: u8, ac: u8) -> Option<Battery> {
    if flag & 128 != 0 || flag == 255 || percent > 100 {
        return None;
    }
    Some(Battery { percent, charging: ac == 1 })
}

#[derive(Default)]
pub struct HeatAlert {
    hot: bool,
}

impl HeatAlert {
    pub fn check(&mut self, s: &SysState) -> bool {
        let t = s.gpu.as_ref().map(|g| g.temp).unwrap_or(0);
        let was = self.hot;
        self.hot = if was { t + 5 >= HOT_GPU } else { t >= HOT_GPU };
        self.hot && !was
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_battery_on_desktop() {
        assert_eq!(parse_battery(128, 255, 1), None);
        assert_eq!(parse_battery(255, 255, 255), None);
        assert_eq!(parse_battery(8, 64, 1), Some(Battery { percent: 64, charging: true }));
    }

    fn at(temp: u32) -> SysState {
        SysState { gpu: Some(Gpu { temp, ..Default::default() }), ..Default::default() }
    }

    #[test]
    fn heat_alert_fires_once_with_hysteresis() {
        let mut a = HeatAlert::default();
        assert!(!a.check(&at(70)));
        assert!(a.check(&at(86)));
        assert!(!a.check(&at(88)));
        assert!(!a.check(&at(82)));
        assert!(!a.check(&at(86)));
        assert!(!a.check(&at(79)));
        assert!(a.check(&at(85)));
    }
}
