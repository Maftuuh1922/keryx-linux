use super::query;
use std::collections::HashSet;

fn panel(lines: Vec<String>) -> String {
    lines
        .into_iter()
        .take(10)
        .map(|line| {
            let mut chars = line.chars().filter(|c| {
                !c.is_control()
                    && !matches!(
                        c,
                        '<' | '>' | '&' | '\u{2028}' | '\u{2029}' | '\u{202a}'..='\u{202e}'
                    )
            });
            let mut short: String = chars.by_ref().take(49).collect();
            if chars.next().is_some() {
                short.push('…');
            }
            short
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn wifi() -> String {
    let radio = query(&["nmcli", "radio", "wifi"]);
    let saved = query(&[
        "nmcli",
        "-t",
        "-e",
        "no",
        "-f",
        "TYPE,NAME",
        "connection",
        "show",
    ]);
    let devices = query(&[
        "nmcli",
        "-t",
        "-e",
        "no",
        "-f",
        "TYPE,STATE,DEVICE",
        "device",
        "status",
    ]);
    let mut adapters = devices
        .lines()
        .filter_map(|s| s.strip_prefix("wifi:")?.split_once(':'));
    let connected = adapters
        .clone()
        .find(|(state, _)| state.starts_with("connected"));
    let dev = connected
        .or_else(|| adapters.next())
        .map_or("", |(_, dev)| dev);
    let aps = if radio == "enabled" && !dev.is_empty() {
        // Keep SSID last: raw names may contain colons. Never trigger a scan.
        query(&[
            "nmcli",
            "-t",
            "-e",
            "no",
            "-f",
            "IN-USE,SIGNAL,FREQ,SECURITY,SSID",
            "device",
            "wifi",
            "list",
            "ifname",
            dev,
            "--rescan",
            "no",
        ])
    } else {
        String::new()
    };
    let (ip, link) = if connected.is_some() {
        (query(&["nmcli", "-t", "-e", "no", "-f", "GENERAL.CONNECTION,IP4.ADDRESS,IP4.GATEWAY,IP4.DNS,IP6.ADDRESS,IP6.GATEWAY,IP6.DNS", "device", "show", dev]), query(&["iw", "dev", dev, "link"]))
    } else {
        Default::default()
    };
    wifi_text(&radio, dev, &saved, &aps, &ip, &link)
}

fn wifi_text(radio: &str, dev: &str, saved: &str, aps: &str, ip: &str, link: &str) -> String {
    let profiles: Vec<_> = saved
        .lines()
        .filter_map(|s| {
            s.strip_prefix("802-11-wireless:")
                .or_else(|| s.strip_prefix("wifi:"))
        })
        .collect();
    let mut lines = vec![match radio {
        "disabled" => "Wi-Fi mati".into(),
        "enabled" if dev.is_empty() => "Wi-Fi aktif · adaptor tidak tersedia".into(),
        "enabled" => format!("Wi-Fi aktif · {dev}"),
        _ => return "Status Wi-Fi tidak tersedia".into(),
    }];
    let mut seen = HashSet::new();
    let mut visible = Vec::new();
    let mut active = None;
    for row in aps.lines() {
        let fields: Vec<_> = row.splitn(5, ':').collect();
        if let [used, signal, freq, security, name] = fields[..] {
            if !name.is_empty() && seen.insert(name) {
                visible.push(name);
            }
            if used == "*" {
                active = Some(name);
                lines.push(format!(
                    "Terhubung · {}",
                    if name.is_empty() {
                        "SSID tersembunyi"
                    } else {
                        name
                    }
                ));
                let security = if security.is_empty() {
                    "Terbuka"
                } else {
                    security
                };
                lines.push(format!("Sinyal {signal}% · {freq} · {security}"));
            }
        }
    }
    let field = |key: &str| {
        ip.lines()
            .filter_map(|s| s.split_once(':'))
            .find_map(|(k, v)| {
                (k.split('[').next() == Some(key) && !v.is_empty() && v != "--").then_some(v)
            })
    };
    if active.is_none() && radio == "enabled" && !dev.is_empty() {
        lines.push(match field("GENERAL.CONNECTION") {
            Some(profile) => format!("Profil aktif · {profile}"),
            None => "Belum terhubung".into(),
        });
    }
    let mut rates = Vec::new();
    for (key, label) in [("rx bitrate:", "RX"), ("tx bitrate:", "TX")] {
        if let Some(rate) = link.lines().find_map(|s| s.trim().strip_prefix(key)) {
            rates.push(format!(
                "{label} {}",
                rate.split_whitespace()
                    .take(2)
                    .collect::<Vec<_>>()
                    .join(" ")
            ));
        }
    }
    if !rates.is_empty() {
        lines.push(rates.join(" · "));
    }
    for (label, v4, v6) in [
        ("IP", "IP4.ADDRESS", "IP6.ADDRESS"),
        ("Gerbang", "IP4.GATEWAY", "IP6.GATEWAY"),
        ("DNS", "IP4.DNS", "IP6.DNS"),
    ] {
        if let Some(value) = field(v4).or_else(|| field(v6)) {
            lines.push(format!("{label} · {value}"));
        }
    }
    let mut counts = format!("{} profil tersimpan", profiles.len());
    if radio == "enabled" && !dev.is_empty() {
        counts.push_str(&format!(" · {} terlihat (cache)", visible.len()));
    }
    lines.push(counts);
    visible.retain(|s| Some(*s) != active);
    for (label, names) in [("Profil", profiles), ("Terlihat", visible)] {
        if !names.is_empty() {
            lines.push(format!("{label} · {}", names.join(", ")));
        }
    }
    panel(lines)
}

#[derive(Default, Clone, PartialEq)]
pub(super) struct Link {
    pub id: String,
    pub name: String,
    pub dbm: Option<i16>,
    pub charge: Option<u8>,
    pub symbol: &'static str,
}
fn rssi(info: &str) -> Option<i16> {
    let raw = info
        .lines()
        .find_map(|s| s.trim().strip_prefix("RSSI:"))?
        .trim();
    let n = raw
        .split_once('(')
        .and_then(|(_, tail)| tail.split_once(')').map(|p| p.0))
        .or_else(|| raw.split_whitespace().next())?;
    n.parse().ok().filter(|x| (-127..=20).contains(x))
}
pub(super) fn bluetooth(link: &mut Link) -> String {
    let show = query(&["bluetoothctl", "show"]);
    if powered(&show).is_none() {
        return "Status Bluetooth tidak tersedia".into();
    }
    let connected = query(&["bluetoothctl", "devices", "Connected"]);
    let with_power = devices(&connected)
        .into_iter()
        .enumerate()
        .map(|(i, (addr, name))| {
            let valid = addr.len() == 17
                && addr.split(':').count() == 6
                && addr
                    .split(':')
                    .all(|v| v.len() == 2 && v.bytes().all(|b| b.is_ascii_hexdigit()));
            let charge = if valid && i < 3 {
                let info = query(&["bluetoothctl", "info", addr]);
                let battery = device_charge(&info);
                if i == 0 {
                    let symbol = match info.lines().find_map(|l| l.trim().strip_prefix("Icon: ")) {
                        Some("audio-headset" | "audio-headphones") => "headset",
                        Some("audio-card" | "audio-speakers") => "audio",
                        Some("input-keyboard") => "keyboard",
                        Some("computer") => "screen",
                        _ => "bt",
                    };
                    *link = Link {
                        id: addr.into(),
                        name: panel(vec![name.into()]),
                        dbm: rssi(&info),
                        charge: battery,
                        symbol,
                    };
                }
                battery
            } else {
                None
            };
            format!(
                "Device {addr} {name}{}",
                charge.map(|v| format!(" · {v}%")).unwrap_or_default()
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    bt_text(
        &show,
        &query(&["bluetoothctl", "devices", "Paired"]),
        &with_power,
        &query(&["bluetoothctl", "devices"]),
    )
}

#[test]
fn bluez_signed_rssi() {
    assert_eq!(rssi("RSSI: 0xffffffc9 (-55)"), Some(-55));
    assert_eq!(rssi(" RSSI: -71 dBm"), Some(-71));
    assert_eq!(rssi("Battery Percentage: 0x64 (100)"), None);
    assert_eq!(rssi("RSSI: 127"), None);
    assert_eq!(rssi("RSSI: -128"), None);
}
fn device_charge(info: &str) -> Option<u8> {
    let line = info
        .lines()
        .find_map(|s| s.trim().strip_prefix("Battery Percentage: "))?;
    line.rsplit_once('(')?
        .1
        .strip_suffix(')')?
        .parse::<u8>()
        .ok()
        .filter(|v| *v <= 100)
}
#[test]
fn bluez_charge() {
    assert_eq!(device_charge(" Battery Percentage: 0x1e (30)"), Some(30));
    assert_eq!(device_charge("Battery Percentage: 0xff (255)"), None);
}
fn powered(show: &str) -> Option<&'static str> {
    show.lines().find_map(|line| match line.trim() {
        "Powered: yes" => Some("aktif"),
        "Powered: no" => Some("mati"),
        _ => None,
    })
}

fn devices(list: &str) -> Vec<(&str, &str)> {
    list.lines()
        .filter_map(|s| s.strip_prefix("Device ")?.split_once(' '))
        .collect()
}

fn bt_text(show: &str, paired: &str, connected: &str, known: &str) -> String {
    let Some(state) = powered(show) else {
        return "Status Bluetooth tidak tersedia".into();
    };
    let paired = devices(paired);
    let connected = devices(connected);
    let mut lines = vec![
        format!("Bluetooth {state}"),
        format!(
            "{} terhubung · {} dipasangkan",
            connected.len(),
            paired.len()
        ),
    ];
    for line in show.lines().map(str::trim) {
        match line {
            "Discoverable: yes" => lines.push("Dapat ditemukan: ya".into()),
            "Discoverable: no" => lines.push("Dapat ditemukan: tidak".into()),
            _ => (),
        }
    }
    // BlueZ's device cache is not evidence of current proximity.
    let mut seen = HashSet::new();
    for (label, group) in [
        ("Terhubung", connected),
        ("Dipasangkan", paired),
        ("Cache", devices(known)),
    ] {
        for (address, name) in group {
            if seen.insert(address) {
                lines.push(format!("{label} · {name}"));
            }
        }
    }
    panel(lines)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_plain_text() {
        let output = panel(vec!["<b>&\t🚲".repeat(60); 12]);
        assert_eq!(output.lines().count(), 10);
        assert!(output
            .lines()
            .all(|s| s.chars().count() == 50 && s.ends_with('…')));
        assert!(!output.contains(['<', '>', '&', '\t']));
    }
    #[test]
    fn missing_and_disabled_radios() {
        assert!(wifi_text("", "", "", "", "", "").contains("tidak tersedia"));
        assert!(wifi_text("disabled", "", "wifi:Kantor", "", "", "").contains("Kantor"));
        assert!(bt_text("No default controller available", "", "", "").contains("tidak tersedia"));
        assert!(bt_text("Powered: no", "", "", "").contains("mati"));
    }
    #[test]
    fn connected_wifi() {
        let text = wifi_text(
            "enabled",
            "wlan0",
            "802-11-wireless:Rumah\nethernet:LAN",
            ":35:2412 MHz:WPA2:Tamu\n*:80:5180 MHz:WPA3:A:B\n:65:2412 MHz:WPA2:Tamu",
            "IP4.ADDRESS[1]:192.0.2.4/24\nIP4.GATEWAY:192.0.2.1\nIP4.DNS[1]:192.0.2.2",
            "rx bitrate: 86.7 MBit/s MCS 8\ntx bitrate: 72.2 MBit/s",
        );
        for part in [
            "A:B",
            "80%",
            "5180 MHz",
            "WPA3",
            "1 profil tersimpan",
            "2 terlihat",
            "Tamu",
            "192.0.2.4/24",
            "192.0.2.1",
            "192.0.2.2",
            "86.7",
            "72.2",
        ] {
            assert!(text.contains(part), "{part}: {text}");
        }
        assert!(text.lines().count() <= 10);
    }
    #[test]
    fn bluetooth_groups() {
        let text = bt_text(
            "Powered: yes\nDiscoverable: no",
            "Device A Headset\nDevice B Papan",
            "Device A Headset\nDevice C Tamu",
            "Device A Headset\nDevice B Papan\nDevice C Tamu\nDevice D <Speaker>",
        );
        assert!(text.contains("2 terhubung"));
        assert!(text.contains("2 dipasangkan"));
        assert!(text.contains("Papan") && text.contains("Tamu") && text.contains("Speaker"));
        assert_eq!(text.matches("Headset").count(), 1);
        assert!(!text.contains('<'));
    }
}
