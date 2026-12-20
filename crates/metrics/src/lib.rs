use std::{fs, num::NonZeroU64, path::Path};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CpuTimes {
    pub total: u64,
    pub idle: u64,
}

impl CpuTimes {
    pub fn parse(proc_stat: &str) -> Option<Self> {
        let row = proc_stat.lines().find(|line| line.starts_with("cpu "))?;
        // guest/guest_nice are already included in user/nice. Do not count them twice.
        let values = row.split_whitespace().skip(1).take(8)
            .map(str::parse::<u64>).collect::<Result<Vec<_>, _>>().ok()?;
        if values.len() < 4 { return None; }
        let total = values.iter().try_fold(0_u64, |sum, value| sum.checked_add(*value))?;
        let idle = values[3].checked_add(*values.get(4).unwrap_or(&0))?;
        Some(Self { total, idle })
    }
    pub fn busy_percent(&self, later: &Self) -> Option<u8> {
        let elapsed = NonZeroU64::new(later.total.checked_sub(self.total)?)?.get();
        let idle = later.idle.checked_sub(self.idle)?;
        let busy = elapsed.checked_sub(idle)?;
        Some(((100_u128 * busy as u128 + elapsed as u128 / 2) / elapsed as u128) as u8)
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Memory {
    pub total_kib: u64,
    pub available_kib: u64,
}

impl Memory {
    pub fn parse(proc_meminfo: &str) -> Option<Self> {
        let read = |key: &str| proc_meminfo.lines()
            .find_map(|line| line.strip_prefix(key))
            .and_then(|line| line.split_whitespace().next())
            .and_then(|num| num.parse::<u64>().ok());
        let this = Self { total_kib: read("MemTotal:")?, available_kib: read("MemAvailable:")? };
        if this.total_kib == 0 || this.available_kib > this.total_kib { return None; }
        Some(this)
    }
    pub fn used_percent(&self) -> u8 {
        ((((self.total_kib - self.available_kib) as u128) * 100 + self.total_kib as u128 / 2) / self.total_kib as u128) as u8
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LinkState { Offline, Ethernet, Wifi, Multiple }
impl LinkState {
    pub fn label(self) -> &'static str {
        match self {
            Self::Offline => "offline",
            Self::Ethernet => "ethernet",
            Self::Wifi => "wifi",
            Self::Multiple => "ethernet+wifi",
        }
    }
}
/// Reports carrier, not Internet connectivity. Excludes loopback and virtual tunnels.
pub fn network_link(sys_class_net: &Path) -> Option<LinkState> {
    let mut wifi = false;
    let mut lan = false;
    for entry in fs::read_dir(sys_class_net).ok()?.flatten() {
        let name = entry.file_name();
        if name == "lo" { continue; }
        let p = entry.path();
        let on = fs::read_to_string(p.join("carrier")).is_ok_and(|x| x.trim() == "1");
        if !on { continue; }
        if p.join("wireless").is_dir() || p.join("phy80211").exists() { wifi = true; }
        else if p.join("device").exists() && fs::read_to_string(p.join("type")).is_ok_and(|x| x.trim() == "1") { lan = true; }
    }
    Some(match (wifi, lan) {
        (true, true) => LinkState::Multiple,
        (true, false) => LinkState::Wifi,
        (false, true) => LinkState::Ethernet,
        (false, false) => LinkState::Offline,
    })
}

#[cfg(test)]
mod test {
    use super::*;
    #[test] fn cpu_counters_do_not_double_count_guest() {
        let x = CpuTimes::parse("cpu  40  20  20  100  0  0  0  0  12  7\n").unwrap();
        let y = CpuTimes::parse("cpu  70  20  20  170  0  0  0  0  12  7\n").unwrap();
        assert_eq!(x.total,180);
        assert_eq!(x.busy_percent(&y),Some(30));
        assert_eq!(y.busy_percent(&x),None);
        assert_eq!(x.busy_percent(&x),None);
    }
    #[test] fn invalid_inputs_do_not_become_fake_percentages() {
        assert!(CpuTimes::parse("cpu bad 10 20 30").is_none());
        assert!(Memory::parse("MemTotal: 100 kB\nMemAvailable: 101 kB").is_none());
        assert!(Memory::parse("MemFree: 100 kB").is_none());
        assert_eq!(Memory::parse("MemTotal: 100 kB\nMemAvailable: 23 kB\n").unwrap().used_percent(),77);
    }
    #[test] fn link_ignores_loopback_and_non_device() {
        let tmp = std::env::temp_dir().join(format!("keryx-metrics-{}",std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(tmp.join("lo")).unwrap();
        fs::write(tmp.join("lo/carrier"),"1").unwrap();
        fs::create_dir_all(tmp.join("vpn0")).unwrap();
        fs::write(tmp.join("vpn0/carrier"),"1").unwrap();
        assert_eq!(network_link(&tmp),Some(LinkState::Offline));
        fs::create_dir_all(tmp.join("eth0/device")).unwrap();
        fs::write(tmp.join("eth0/carrier"),"1").unwrap();
        fs::write(tmp.join("eth0/type"),"1").unwrap();
        assert_eq!(network_link(&tmp),Some(LinkState::Ethernet));
        fs::create_dir_all(tmp.join("wlan0/wireless")).unwrap();
        fs::write(tmp.join("wlan0/carrier"),"1").unwrap();
        assert_eq!(network_link(&tmp),Some(LinkState::Multiple));
        fs::remove_dir_all(&tmp).unwrap();
    }
}
