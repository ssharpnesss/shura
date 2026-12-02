use serde::Serialize;

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct NetState {
    pub vpn: Option<String>,
    pub proxy: Option<String>,
    pub down: u64,
    pub up: u64,
    pub online: bool,
}

pub struct Iface {
    pub name: String,
    pub desc: String,
    pub kind: u32,
    pub up: bool,
    pub hardware: bool,
    pub rx: u64,
    pub tx: u64,
}

const VPN_WORDS: [&str; 12] =
    ["vpn", "tun", "tap", "wireguard", "wintun", "xray", "sing-box", "openvpn", "nekoray", "amnezia", "outline", "v2ray"];
const NOT_VPN: [&str; 5] = ["hyper-v", "vmware", "virtualbox", "loopback", "bluetooth"];

pub fn is_vpn(i: &Iface) -> bool {
    if !i.up || i.hardware || i.kind == 24 {
        return false;
    }
    let text = format!("{} {}", i.name, i.desc).to_lowercase();
    if NOT_VPN.iter().any(|w| text.contains(w)) {
        return false;
    }
    matches!(i.kind, 23 | 53 | 131) || VPN_WORDS.iter().any(|w| text.contains(w))
}

pub fn totals(list: &[Iface]) -> (u64, u64) {
    list.iter().filter(|i| i.up && i.hardware).fold((0, 0), |(r, t), i| (r + i.rx, t + i.tx))
}

fn wide(s: &[u16]) -> String {
    let end = s.iter().position(|&c| c == 0).unwrap_or(s.len());
    String::from_utf16_lossy(&s[..end])
}

fn interfaces() -> Vec<Iface> {
    use windows::Win32::NetworkManagement::IpHelper::{FreeMibTable, GetIfTable2, MIB_IF_TABLE2};
    let mut out = vec![];
    unsafe {
        let mut t: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
        if GetIfTable2(&mut t).is_err() || t.is_null() {
            return out;
        }
        let rows = std::slice::from_raw_parts((*t).Table.as_ptr(), (*t).NumEntries as usize);
        for r in rows {
            if r.InterfaceAndOperStatusFlags._bitfield & 0b10 != 0 {
                continue;
            }
            out.push(Iface {
                name: wide(&r.Alias),
                desc: wide(&r.Description),
                kind: r.Type,
                up: r.OperStatus.0 == 1,
                hardware: r.InterfaceAndOperStatusFlags._bitfield & 1 != 0,
                rx: r.InOctets,
                tx: r.OutOctets,
            });
        }
        FreeMibTable(t as *const _);
    }
    out
}

fn proxy() -> Option<String> {
    use winreg::enums::HKEY_CURRENT_USER;
    let k = winreg::RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Internet Settings")
        .ok()?;
    let on: u32 = k.get_value("ProxyEnable").unwrap_or(0);
    let server: String = k.get_value("ProxyServer").unwrap_or_default();
    (on == 1 && !server.is_empty()).then_some(server)
}

#[derive(Default)]
pub struct Meter {
    last: Option<(u64, u64, std::time::Instant)>,
}

impl Meter {
    pub fn read(&mut self) -> NetState {
        let list = interfaces();
        let (rx, tx) = totals(&list);
        let now = std::time::Instant::now();
        let (down, up) = match self.last {
            Some((r0, t0, at)) => {
                let secs = now.duration_since(at).as_secs_f64().max(0.001);
                ((rx.saturating_sub(r0) as f64 / secs) as u64, (tx.saturating_sub(t0) as f64 / secs) as u64)
            }
            None => (0, 0),
        };
        self.last = Some((rx, tx, now));
        NetState {
            vpn: list.iter().find(|i| is_vpn(i)).map(|i| i.name.clone()),
            proxy: proxy(),
            down,
            up,
            online: list.iter().any(|i| i.up && i.hardware),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn iface(name: &str, desc: &str, kind: u32, hardware: bool) -> Iface {
        Iface { name: name.into(), desc: desc.into(), kind, up: true, hardware, rx: 10, tx: 5 }
    }

    #[test]
    fn xray_tun_is_vpn() {
        assert!(is_vpn(&iface("need_vpn_tun", "Xray Tunnel", 53, false)));
        assert!(is_vpn(&iface("wg0", "WireGuard Tunnel", 1, false)));
    }

    #[test]
    fn physical_and_vm_adapters_are_not_vpn() {
        assert!(!is_vpn(&iface("Ethernet", "Realtek PCIe GbE Family Controller", 6, true)));
        assert!(!is_vpn(&iface("vEthernet (WSL)", "Hyper-V Virtual Ethernet Adapter", 6, false)));
        assert!(!is_vpn(&iface("Loopback", "Software Loopback Interface 1", 24, false)));
        let mut down = iface("tun", "Xray Tunnel", 53, false);
        down.up = false;
        assert!(!is_vpn(&down));
    }

    #[test]
    fn traffic_counts_only_physical() {
        let list = vec![iface("Ethernet", "Realtek", 6, true), iface("tun", "Xray Tunnel", 53, false)];
        assert_eq!(totals(&list), (10, 5));
    }
}
