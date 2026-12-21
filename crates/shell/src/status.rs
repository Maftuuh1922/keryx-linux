use super::*;
#[path = "display.rs"]
mod display;
#[path = "radios.rs"]
mod radios;
pub fn battery(v: &str, status: &str) -> Option<(u8, bool)> {
    let v = v.trim().parse::<u8>().ok()?;
    (v <= 100).then_some((v, status.trim() == "Charging"))
}
pub fn wifi(raw: &str) -> Option<u8> {
    raw.lines()
        .find_map(|l| l.strip_prefix("*:")?.parse().ok())
        .filter(|x| *x <= 100)
}
pub fn palette(a: Art) -> (&'static str, &'static str) {
    match a {
        Art::Akropolis => ("#1b1713", a.gold()),
        Art::Nox => ("#191722", a.gold()),
        Art::Talaria => ("#142127", a.gold()),
    }
}

/// Advanced battery detail derived from sysfs. Pure so it is unit-testable.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BatteryDetail {
    pub health_pct: Option<u8>,
    pub cycles: Option<u32>,
    pub wh: Option<f32>,
    pub time_min: Option<u32>,
}
fn num(s: &str) -> Option<f64> {
    s.trim().parse::<f64>().ok().filter(|v| v.is_finite())
}
pub fn battery_detail(
    capacity: &str,
    status: &str,
    energy_full: &str,
    design: &str,
    energy_now: &str,
    voltage: &str,
    current: &str,
    cycles: &str,
) -> Option<(u8, bool, BatteryDetail)> {
    let (level, charging) = battery(capacity, status)?;
    let f = num(energy_full);
    let d = num(design);
    let health = match (f, d) {
        (Some(f), Some(d)) if f > 0.0 && d > 0.0 => {
            Some((((f * 100.0) / d).round() as i64).clamp(0, 100) as u8)
        }
        _ => None,
    };
    let cyc = num(cycles).map(|c| c as u32).filter(|c| *c < 100_000);
    let now = num(energy_now);
    let wh = now
        .map(|e| (e / 1_000_000.0) as f32)
        .filter(|w| *w >= 0.0 && *w < 500.0);
    let v = num(voltage).map(|x| x / 1_000_000.0).filter(|x| *x > 0.0);
    let amp = num(current)
        .map(|x| (x / 1_000_000.0).abs())
        .filter(|x| *x > 0.0);
    let time_min = match (now, f, v, amp) {
        (Some(now), Some(full), Some(v), Some(a)) if full > now => {
            let power_w = v * a;
            if power_w > 0.0 {
                let remaining_wh = if charging {
                    (full - now) / 1_000_000.0
                } else {
                    now / 1_000_000.0
                };
                let mins = (remaining_wh / power_w * 60.0).round();
                if mins >= 1.0 && mins < 60.0 * 48.0 {
                    Some(mins as u32)
                } else {
                    None
                }
            } else {
                None
            }
        }
        _ => None,
    };
    Some((
        level,
        charging,
        BatteryDetail {
            health_pct: health,
            cycles: cyc,
            wh,
            time_min,
        },
    ))
}

/// Render an ASCII sparkline from battery levels (0-100). Pure/testable.
pub fn sparkline(vals: &[u8], width: usize) -> String {
    const B: [char; 8] = [
        '\u{2581}', '\u{2582}', '\u{2583}', '\u{2584}', '\u{2585}', '\u{2586}', '\u{2587}',
        '\u{2588}',
    ];
    if vals.is_empty() || width == 0 {
        return String::new();
    }
    let start = vals.len().saturating_sub(width);
    vals[start..]
        .iter()
        .map(|&v| B[((v as u32 * 8) / 100).min(7) as usize])
        .collect()
}
fn history_path() -> Option<std::path::PathBuf> {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".config")))
        .map(|p| p.join("keryx").join("battery-history"))
}
fn load_history() -> Vec<u8> {
    history_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|s| {
            let mut v: Vec<u8> = s.lines().filter_map(|l| l.trim().parse().ok()).collect();
            if v.len() > 48 {
                v.split_off(v.len() - 48)
            } else {
                v
            }
        })
        .unwrap_or_default()
}
fn save_history(h: &[u8]) {
    if let Some(p) = history_path() {
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let body: Vec<String> = h.iter().map(|v| v.to_string()).collect();
        let _ = std::fs::write(p, body.join("\n"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn correctly_scaled() {
        assert_eq!(battery("100", "Full"), Some((100, false)));
        assert_eq!(battery("43", "Charging"), Some((43, true)));
        assert_eq!(battery("101", "Full"), None);
        assert_eq!(wifi(":10\n*:72\n:85"), Some(72));
        assert_eq!(wifi(":99"), None);
    }
    #[test]
    fn wallpaper_palette() {
        assert_ne!(palette(Art::Akropolis), palette(Art::Nox));
        assert_ne!(palette(Art::Talaria), palette(Art::Akropolis));
    }
}
#[test]
fn audio_levels() {
    assert_eq!(volume("Volume: 0.40"), Some((40, false)));
    assert_eq!(volume("Volume: 0.99 [MUTED]"), Some((99, true)));
    assert_eq!(volume(""), None);
    assert_eq!(volume("Volume: NaN"), None);
}
#[test]
fn icon_states() {
    assert_ne!(
        icon(3, &Snapshot::default(), "#fff"),
        icon(
            3,
            &Snapshot {
                bat: Some((60, true)),
                ..Default::default()
            },
            "#fff"
        )
    );
}
use std::{
    sync::mpsc,
    time::{Duration, Instant},
};
fn volume(s: &str) -> Option<(u16, bool)> {
    let n = s
        .strip_prefix("Volume: ")?
        .split_whitespace()
        .next()?
        .parse::<f32>()
        .ok()?;
    (n.is_finite() && n >= 0.).then_some(((n * 100.).round() as u16, s.contains("[MUTED]")))
}
#[derive(Default, PartialEq, Clone)]
struct Snapshot {
    bat: Option<(u8, bool)>,
    bat_detail: Option<BatteryDetail>,
    audio: Option<(u16, bool)>,
    signal: Option<u8>,
    radio: Option<bool>,
    bt: Option<bool>,
    profile: String,
    profiles: String,
    lan: bool,
    extra: Option<(usize, String)>,
    charge_log: Vec<(u64, u8)>,
    link: radios::Link,
    battery_state: String,
    watts: Option<f64>,
    full: Option<f64>,
}
fn query(args: &[&str]) -> String {
    Command::new("/usr/bin/timeout")
        .arg("3")
        .args(args)
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}
fn charge_samples(raw: &str) -> Vec<(u64, u8)> {
    let mut a = raw.split_whitespace();
    if a.next() != Some("a(udu)") {
        return vec![];
    }
    let count = a
        .next()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(0)
        .min(512);
    let mut result = Vec::new();
    for _ in 0..count {
        let (Some(t), Some(v), Some(mode)) = (a.next(), a.next(), a.next()) else {
            break;
        };
        if mode == "0" {
            continue;
        }
        if let (Ok(t), Some(v)) = (t.parse::<u64>(), num(v)) {
            if (0.0..=100.0).contains(&v) && t > 0 {
                result.push((t, v.round() as u8))
            }
        }
    }
    result.sort_unstable();
    result.dedup_by_key(|x| x.0);
    result
}
#[test]
fn real_samples_only() {
    assert_eq!(
        charge_samples("a(udu) 5 99 20 2 22 90 2 66 0 0 75 101 1 87 NaN 1"),
        vec![(22, 90), (99, 20)]
    );
}
fn sample(page: Option<usize>) -> Snapshot {
    let mut charge_log = vec![];
    let mut battery_state = String::new();
    let mut watts = None;
    let mut full = None;
    let bat_full = fs::read_dir("/sys/class/power_supply")
        .into_iter()
        .flatten()
        .flatten()
        .find_map(|entry| {
            let read = |k: &str| fs::read_to_string(entry.path().join(k)).unwrap_or_default();
            if read("type").trim() != "Battery" || read("present").trim() == "0" {
                return None;
            }
            battery_state = read("status").trim().into();
            if page == Some(3) {
                let name = entry.file_name().to_string_lossy().into_owned();
                if name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') {
                    charge_log = charge_samples(&query(&[
                        "busctl",
                        "--system",
                        "call",
                        "org.freedesktop.UPower",
                        &format!("/org/freedesktop/UPower/devices/battery_{name}"),
                        "org.freedesktop.UPower.Device",
                        "GetHistory",
                        "suu",
                        "charge",
                        "86400",
                        "256",
                    ]));
                }
            }
            let volts = num(&read("voltage_now"))
                .filter(|v| *v > 0.)
                .map(|v| v / 1e6);
            let energy = |suffix: &str| {
                num(&read(&format!("energy_{suffix}")))
                    .or_else(|| Some(num(&read(&format!("charge_{suffix}")))? * volts?))
            };
            let en = energy("now").map(|n| n.to_string()).unwrap_or_default();
            full = energy("full").map(|n| n / 1e6);
            watts = num(&read("power_now"))
                .map(|v| v.abs() / 1e6)
                .or_else(|| Some(volts? * num(&read("current_now"))?.abs() / 1e6));
            let current = watts
                .zip(volts)
                .map(|(w, v)| (w * 1e6 / v).to_string())
                .unwrap_or_default();
            battery_detail(
                &read("capacity"),
                &read("status"),
                &energy("full").map(|v| v.to_string()).unwrap_or_default(),
                &energy("full_design")
                    .map(|v| v.to_string())
                    .unwrap_or_default(),
                &en,
                &read("voltage_now"),
                &current,
                &read("cycle_count"),
            )
        });
    let bat = bat_full.as_ref().map(|(l, c, _)| (*l, *c));
    let bat_detail = bat_full.map(|(_, _, d)| d);
    let radio = match query(&["nmcli", "radio", "wifi"]).as_str() {
        "enabled" => Some(true),
        "disabled" => Some(false),
        _ => None,
    };
    let signal = if radio == Some(true) {
        wifi(&query(&[
            "nmcli",
            "-t",
            "-f",
            "IN-USE,SIGNAL",
            "device",
            "wifi",
            "list",
            "--rescan",
            "no",
        ]))
    } else {
        None
    };
    let lan = query(&["nmcli", "-t", "-f", "TYPE,STATE", "dev", "status"])
        .lines()
        .any(|s| s == "ethernet:connected");
    let audio = volume(&query(&["wpctl", "get-volume", "@DEFAULT_AUDIO_SINK@"]));
    let bt = query(&["bluetoothctl", "show"])
        .lines()
        .find_map(|s| match s.trim() {
            "Powered: yes" => Some(true),
            "Powered: no" => Some(false),
            _ => None,
        });
    let profile = query(&["powerprofilesctl", "get"]);
    let profiles = if profile.is_empty() {
        String::new()
    } else {
        query(&["powerprofilesctl", "list"])
    };
    let mut link = radios::Link::default();
    Snapshot {
        bat,
        bat_detail,
        audio,
        bt,
        signal,
        radio,
        profile,
        profiles,
        lan,
        watts,
        charge_log,
        battery_state,
        full,
        extra: page.map(|i| {
            (
                i,
                match i {
                    0 => radios::wifi(),
                    1 => radios::bluetooth(&mut link),
                    5 => display::info(),
                    4 => query(&["nmcli", "-t", "-f", "DEVICE,TYPE,STATE", "device", "status"])
                        .lines()
                        .filter(|s| s.contains(":ethernet:"))
                        .take(3)
                        .collect::<Vec<_>>()
                        .join("\n"),
                    _ => String::new(),
                },
            )
        }),
        link,
    }
}
fn icon(i: usize, s: &Snapshot, ink: &str) -> String {
    let mut d = String::new();
    let mut width = 24;
    match i {
        0 => {
            let level = s.signal.unwrap_or(0);
            for (floor, path) in [
                (60, "M2 8 Q12 -0.4 22 8"),
                (30, "M5.4 12 Q12 6.4 18.6 12"),
                (1, "M8.6 16 Q12 13 15.4 16"),
            ] {
                let opacity = if level >= floor { "1" } else { "0.34" };
                d += &format!("<path opacity='{opacity}' stroke-width='2.65' d='{path}'/>");
            }
            d += "<circle cx='12' cy='19.5' r='1' fill='currentColor'/>";
            if s.signal.is_none() {
                d += "<path d='M3 3L21 21'/>";
            }
        }
        1 => {
            d += "<path d='M6 6l12 11-6 5V2l6 5L6 18'/>";
            if s.bt != Some(true) {
                d += "<path d='M3 3L21 21'/>";
            }
        }
        2 => {
            d += "<path fill='currentColor' d='M2 9h4l5-4v14l-5-4H2z'/>";
            match s.audio {
                Some((v, false)) if v > 0 => {
                    d += "<path d='M15 9q3 3 0 6'/>";
                    if v >= 34 {
                        d += "<path d='M18 6q6 6 0 12'/>";
                    }
                }
                _ => d += "<path d='M16 9l6 6m0-6l-6 6'/>",
            }
        }
        3 => {
            width = 34;
            let (v, charge) = s.bat.unwrap_or_default();
            let fill = if v <= 15 && !charge {
                "#ff826c"
            } else if charge {
                "#85dfad"
            } else {
                ink
            };
            d+=&format!("<rect x='1.5' y='4.5' width='27' height='15' rx='4' stroke-opacity='.75'/><path d='M32 10v4'/><rect x='4' y='7' width='{}' height='10' rx='2' stroke='none' fill='{fill}'/>",22.*v as f32/100.);
            if charge {
                d+="<path d='M17 2l-7 11h5l-2 9 8-12h-6z' fill='#171917' stroke='#85dfad' stroke-width='1'/>";
            }
        }
        5 => d += "<rect x='2' y='4' width='20' height='13' rx='2'/><path d='M12 17v4M7 21h10'/>",
        _ => d += "<path d='M3 5h18v11h-6v4H9v-4H3z M8 6v3m4-3v3m4-3v3'/>",
    }
    format!("<svg xmlns='http://www.w3.org/2000/svg' width='{width}' height='24' viewBox='0 0 {width} 24' color='{ink}' stroke='{ink}' stroke-width='1.85' stroke-linejoin='round' stroke-linecap='round' fill='none'>{d}</svg>")
}
extern "C" {
    fn gtk_style_context_remove_class(ctx: P, name: *const c_char);
    fn gtk_event_box_new() -> P;
    fn gtk_widget_set_name(w: P, n: *const c_char);
    fn gtk_progress_bar_new() -> P;
    fn gtk_progress_bar_set_fraction(bar: P, f: f64);
    fn gtk_layer_init_for_window(w: P);
    fn gtk_layer_set_namespace(w: P, name: *const c_char);
    fn gtk_layer_set_layer(w: P, n: i32);
    fn gtk_layer_set_anchor(w: P, n: i32, on: i32);
    fn gtk_layer_set_margin(w: P, n: i32, v: i32);
    fn gtk_layer_set_exclusive_zone(w: P, v: i32);
    fn gtk_widget_set_visible(w: P, on: i32);
    fn gtk_widget_get_mapped(w: P) -> i32;
    fn gtk_widget_is_sensitive(w: P) -> i32;
    fn gtk_widget_get_parent(w: P) -> P;
    fn gtk_widget_set_halign(w: P, align: i32);
    fn gtk_label_set_text(w: P, t: *const c_char);
}
const NAMES: [&str; 6] = [
    "Wi-Fi",
    "Bluetooth",
    "Volume",
    "Baterai",
    "Ethernet",
    "Layar",
];
const OPS: &[(&str, &[&str])] = &[
    ("Pilih jaringan", &["alacritty", "-e", "nmtui-connect"]),
    ("Koneksi & DNS", &["nm-connection-editor"]),
    ("Kelola perangkat", &["blueman-manager"]),
    ("Aktifkan", &["bluetoothctl", "power", "on"]),
    ("Matikan", &["bluetoothctl", "power", "off"]),
    (
        "− 5%",
        &["wpctl", "set-volume", "@DEFAULT_AUDIO_SINK@", "5%-"],
    ),
    (
        "Bisukan",
        &["wpctl", "set-mute", "@DEFAULT_AUDIO_SINK@", "toggle"],
    ),
    (
        "+ 5%",
        &[
            "wpctl",
            "set-volume",
            "@DEFAULT_AUDIO_SINK@",
            "5%+",
            "-l",
            "1.0",
        ],
    ),
    ("Mixer", &["pavucontrol"]),
    ("Hemat", &["powerprofilesctl", "set", "power-saver"]),
    ("Seimbang", &["powerprofilesctl", "set", "balanced"]),
    ("Performa", &["powerprofilesctl", "set", "performance"]),
    ("Wi-Fi aktif", &["nmcli", "radio", "wifi", "on"]),
    ("Wi-Fi mati", &["nmcli", "radio", "wifi", "off"]),
    ("Redupkan", &["brightnessctl"]),
    ("Terangkan", &["brightnessctl"]),
    ("Teks −", &["gsettings"]),
    ("Teks +", &["gsettings"]),
    ("Skala 1×", &["niri"]),
    ("Skala 2×", &["niri"]),
];
fn on_page(page: Option<usize>, j: usize) -> bool {
    match page {
        Some(0) => matches!(j, 0 | 1 | 12 | 13),
        Some(1) => matches!(j, 2..=4),
        Some(2) => matches!(j, 5..=8),
        Some(3) => matches!(j, 9..=11),
        Some(4) => j == 1,
        Some(5) => matches!(j, 14..=19),
        _ => false,
    }
}
fn allowed(page: Option<usize>, j: usize, readonly: bool, confirmed: bool) -> bool {
    !readonly && on_page(page, j) && (!matches!(j, 4 | 13) || confirmed)
}
#[test]
fn dot_chart_is_honest() {
    let empty = dot_chart(&[], "#fff");
    assert!(!empty.contains("class='sample'"));
    let full = dot_chart(&[0, 50, 100], "#fff");
    assert_eq!(full.matches("class='sample'").count(), 3);
    assert_eq!(
        dot_chart(&[40; 64], "#fff")
            .matches("class='sample'")
            .count(),
        32
    );
}
#[path = "etch.rs"]
pub(crate) mod etch;
#[cfg(test)]
use etch::dot_chart;
pub struct Tray {
    confirm: P,
    pending: Option<usize>,
    readonly: bool,
    win: P,
    panel: P,
    heading: P,
    detail: P,
    meter: P,
    number: P,
    facts: P,
    badge: P,
    bt_history: Vec<i16>,
    wifi_history: Vec<u8>,
    volume_history: Vec<u8>,
    msg: P,
    history: Vec<u8>,
    buttons: Vec<P>,
    actions: Vec<P>,
    page: Option<usize>,
    state: Snapshot,
    rx: Option<mpsc::Receiver<(Snapshot, bool)>>,
    last: Instant,
    css: P,
    art: Option<Art>,
}
unsafe extern "C" fn press(w: P, p: P) {
    let t = &mut *p.cast::<Tray>();
    if let Some(i) = t.buttons.iter().position(|b| *b == w) {
        t.open(i);
        return;
    }
    if t.readonly && (w == t.confirm || t.actions.contains(&w)) {
        return;
    }
    let confirmed = w == t.confirm;
    if let Some(i) = if confirmed {
        t.pending
    } else {
        t.actions.iter().position(|b| *b == w)
    } {
        if !on_page(t.page, i)
            || gtk_widget_get_mapped(w) == 0
            || gtk_widget_is_sensitive(w) == 0
            || gtk_widget_is_sensitive(t.actions[i]) == 0
        {
            return;
        }
        if !allowed(t.page, i, t.readonly, confirmed) {
            t.pending = Some(i);
            set(
                t.msg,
                if i == 13 {
                    "Koneksi Wi-Fi akan terputus."
                } else {
                    "Perangkat Bluetooth akan terputus."
                },
            );
            gtk_widget_set_visible(t.confirm, 1);
            return;
        }
        t.pending = None;
        gtk_widget_set_visible(t.confirm, 0);
        if t.rx.is_some() {
            return;
        }
        let args = OPS[i].1;
        if matches!(i, 0 | 1 | 2 | 8) {
            if let Ok(mut child) = Command::new(args[0]).args(&args[1..]).spawn() {
                std::thread::spawn(move || {
                    let _ = child.wait();
                });
                t.close();
            } else {
                set(t.msg, "Aplikasi tidak tersedia");
            }
        } else {
            set(t.msg, "Memeriksa perubahan…");
            t.scan(Some(i));
        }
    } else {
        t.close();
    }
}
unsafe fn set(w: P, text: &str) {
    gtk_label_set_text(w, c(text).as_ptr());
    gtk_widget_set_visible(w, (!text.is_empty()) as i32);
}
impl Tray {
    pub(super) unsafe fn close(&mut self) {
        self.pending = None;
        gtk_widget_set_visible(self.confirm, 0);
        self.page = None;
        gtk_widget_set_visible(self.panel, 0);
        gtk_window_resize(self.win, 1, 1);
    }
    pub unsafe fn open(&mut self, i: usize) {
        if self.page == Some(i) {
            self.close();
            return;
        }
        self.pending = None;
        gtk_widget_set_visible(self.confirm, 0);
        if i >= NAMES.len() {
            return;
        }
        self.page = Some(i);
        if self.rx.is_none() {
            self.scan(None);
        }
        set(self.msg, "");
        self.draw();
        gtk_widget_set_visible(self.panel, 1);
        gtk_window_resize(self.win, 1, 1);
    }
    fn scan(&mut self, op: Option<usize>) {
        if self.readonly && op.is_some() {
            return;
        }
        self.last = Instant::now();
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        let page = self.page;
        std::thread::spawn(move || {
            let ok = op.is_none_or(|i| {
                if (14..=19).contains(&i) {
                    return display::change(i - 14).is_ok();
                }
                Command::new("/usr/bin/timeout")
                    .arg("6")
                    .args(OPS[i].1)
                    .stdin(Stdio::null())
                    .status()
                    .is_ok_and(|s| s.success())
            });
            let data = sample(page);
            let ok = ok
                && op.is_none_or(|i| match i {
                    9..=11 => data.profile == OPS[i].1[2],
                    3 | 4 => data.bt == Some(i == 3),
                    12 | 13 => data.radio == Some(i == 12),
                    14..=19 => true,
                    _ => data.audio.is_some(),
                });
            let _ = tx.send((data, ok));
        });
    }
    pub unsafe fn tick(&mut self, a: Art) {
        let changed = self.art != Some(a);
        if changed {
            self.art = Some(a);
            let (bg, accent) = palette(a);
            let css = include_str!("status.css")
                .replace("@ground", bg)
                .replace("@accent", accent);
            gtk_css_provider_load_from_data(self.css, c(&css).as_ptr(), -1, NIL);
        }
        if let Some(Ok((state, ok))) = self.rx.as_ref().map(|r| r.try_recv()) {
            self.rx = None;
            if let Some((lvl, _)) = state.bat {
                self.history.push(lvl);
                if self.history.len() > 48 {
                    self.history.remove(0);
                }
                if !self.readonly {
                    save_history(&self.history);
                }
            }
            let stale = state.extra.as_ref().map(|e| e.0) != self.page;
            for (hist, v) in [
                (&mut self.wifi_history, state.signal),
                (
                    &mut self.volume_history,
                    state.audio.map(|(v, _)| v.min(100) as u8),
                ),
            ] {
                if let Some(v) = v {
                    hist.push(v);
                    if hist.len() > 32 {
                        hist.remove(0);
                    }
                } else {
                    hist.clear();
                }
            }
            if self.state.link.id != state.link.id || state.link.dbm.is_none() {
                self.bt_history.clear();
            }
            if let Some(dbm) = state.link.dbm {
                self.bt_history.push(dbm);
                if self.bt_history.len() > 32 {
                    self.bt_history.remove(0);
                }
            }
            self.state = state;
            if stale && self.page.is_some() {
                self.scan(None);
            }
            self.draw();
            if self.pending.is_none() {
                set(
                    self.msg,
                    if ok {
                        ""
                    } else {
                        "Perubahan gagal atau belum terbaca"
                    },
                );
            }
        } else if changed {
            self.draw();
        }
        if self.rx.is_none()
            && self.last.elapsed() > Duration::from_secs(if self.page.is_some() { 4 } else { 15 })
        {
            self.scan(None);
        }
    }
    unsafe fn draw(&self) {
        let s = &self.state;
        let ink = self.art.unwrap_or(Art::Akropolis).gold();
        let descriptions = [
            s.signal
                .map(|x| format!("Terhubung · sinyal {x}%"))
                .unwrap_or_else(|| {
                    match s.radio {
                        Some(true) => "Tidak terhubung",
                        Some(false) => "Radio nonaktif",
                        None => "Status tidak tersedia",
                    }
                    .into()
                }),
            match s.bt {
                Some(true) => "Aktif",
                Some(false) => "Nonaktif",
                None => "Adaptor tidak terdeteksi",
            }
            .into(),
            s.audio
                .map(|(v, m)| format!("{} · {v}%", if m { "Dibisukan" } else { "Keluaran utama" }))
                .unwrap_or("Keluaran audio tidak terdeteksi".into()),
            {
                let base = s
                    .bat
                    .map(|(v, ch)| format!("{v}%{}", if ch { " · Mengisi" } else { "" }))
                    .unwrap_or("Tanpa baterai".into());
                let prof = match s.profile.as_str() {
                    "balanced" => "Seimbang",
                    "power-saver" => "Hemat",
                    "performance" => "Performa",
                    _ => "Profil tidak tersedia",
                };
                let mut parts = vec![format!("{base}  ·  {prof}")];
                if let Some(d) = &s.bat_detail {
                    if let Some(h) = d.health_pct {
                        parts.push(format!("Kesehatan {h}%"));
                    }
                    if let Some(c) = d.cycles {
                        parts.push(format!("{c} siklus"));
                    }
                    if let Some(w) = d.wh {
                        parts.push(format!("{w:.1} Wh"));
                    }
                    if let Some(t) = d.time_min {
                        let (hh, mm) = (t / 60, t % 60);
                        parts.push(if hh > 0 {
                            format!("~{hh}j {mm}m")
                        } else {
                            format!("~{mm}m")
                        });
                    }
                }
                if let Some(w) = s.full {
                    parts.push(format!("Kapasitas {w:.1} Wh"));
                }
                if let Some(w) = s.watts {
                    parts.push(format!("Daya {w:.1} W"));
                }
                parts
                    .chunks(2)
                    .map(|v| v.join("   ·   "))
                    .collect::<Vec<_>>()
                    .join("\n")
            },
            if s.lan {
                "LAN terhubung"
            } else {
                "LAN tidak terhubung"
            }
            .into(),
            "Kecerahan  ·  Ukuran teks  ·  Skala".into(),
        ];
        for (i, &w) in self.buttons.iter().enumerate() {
            let img = svg_image(&icon(i, s, ink));
            if !img.is_null() {
                gtk_button_set_image(w, img);
                gtk_widget_show_all(img);
            }
            gtk_widget_set_visible(
                w,
                match i {
                    3 => s.bat.is_some(),
                    4 => s.lan,
                    _ => true,
                } as i32,
            );
            gtk_widget_set_name(w, c(&format!("kx-tray-{i}")).as_ptr());
            gtk_widget_set_tooltip_text(
                w,
                c(&format!("{} · {}", NAMES[i], descriptions[i])).as_ptr(),
            );
        }
        let Some(i) = self.page else { return };
        set(self.heading, NAMES[i]);

        let extra = s
            .extra
            .as_ref()
            .filter(|e| e.0 == i)
            .map(|e| e.1.as_str())
            .unwrap_or(if matches!(i, 0 | 1 | 4 | 5) {
                "Membaca perangkat…"
            } else {
                ""
            });
        let old = gtk_bin_get_child(self.badge);
        if !old.is_null() {
            gtk_widget_destroy(old)
        }
        let logo = svg_image(&icon(i, s, ink));
        if !logo.is_null() {
            gtk_container_add(self.badge, logo);
            gtk_widget_show_all(self.badge);
        }
        self.facts(i, ink, extra, &descriptions[i]);
        for (j, &w) in self.actions.iter().enumerate() {
            if on_page(self.page, j) {
                etch::attach(
                    w,
                    [
                        "network", "sliders", "bt", "toggle", "toggle", "minus", "audio", "plus",
                        "sliders", "leaf", "speed", "power", "toggle", "toggle", "sun", "sun",
                        "text", "text", "scale", "scale",
                    ][j],
                    ink,
                );
            }
        }

        let val = match i {
            0 => s.signal,
            2 => s.audio.map(|(v, _)| v.min(100) as u8),
            3 => s.bat.map(|v| v.0),
            5 => extra.lines().find_map(|l| {
                l.strip_prefix("Kecerahan: ")?
                    .strip_suffix('%')?
                    .parse::<u8>()
                    .ok()
            }),
            _ => None,
        };
        gtk_widget_set_visible(self.meter, val.is_some() as i32);
        if let Some(v) = val {
            gtk_progress_bar_set_fraction(self.meter, v as f64 / 100.);
        }
        for (j, &w) in self.actions.iter().enumerate() {
            let show = on_page(self.page, j)
                && match j {
                    3 => s.bt == Some(false),
                    4 => s.bt == Some(true),
                    _ => true,
                };
            gtk_widget_set_visible(w, show as i32);
            let parent = gtk_widget_get_parent(w);
            gtk_widget_set_visible(
                parent,
                self.actions
                    .iter()
                    .enumerate()
                    .any(|(idx, &a)| gtk_widget_get_parent(a) == parent && on_page(self.page, idx))
                    as i32,
            );
            if (9..=11).contains(&j) && s.profile == OPS[j].1[2] {
                class(w, "activeprofile");
            } else {
                gtk_style_context_remove_class(
                    gtk_widget_get_style_context(w),
                    c("activeprofile").as_ptr(),
                );
            }
            let available = match j {
                9..=11 => {
                    s.profiles.contains(&format!("{}:", OPS[j].1[2])) && s.profile != OPS[j].1[2]
                }
                3 | 4 => s.bt == Some(j == 4),
                5..=7 => s.audio.is_some(),
                12 | 13 => s.radio == Some(j == 13),
                _ => true,
            };
            gtk_widget_set_sensitive(w, (available && exe(OPS[j].1[0]).is_some()) as i32);
        }
    }
    pub unsafe fn new(a: Art) -> Box<Self> {
        let win = gtk_window_new(0);
        gtk_window_set_decorated(win, 0);
        class(win, "statuswin");
        let screen = gdk_screen_get_default();
        let visual = gdk_screen_get_rgba_visual(screen);
        if !visual.is_null() {
            gtk_widget_set_visual(win, visual);
        }
        gtk_layer_init_for_window(win);
        gtk_layer_set_namespace(win, c("keryx-status").as_ptr());
        gtk_layer_set_layer(win, 3);
        gtk_layer_set_exclusive_zone(win, -1);
        for (edge, gap) in [(1, 10), (2, 6)] {
            gtk_layer_set_anchor(win, edge, 1);
            gtk_layer_set_margin(win, edge, gap);
        }
        let css = gtk_css_provider_new();
        gtk_style_context_add_provider_for_screen(screen, css, 720);
        let root = gtk_box_new(1, 7);
        gtk_container_add(win, root);
        let row = gtk_box_new(0, 1);
        class(row, "tray");
        gtk_widget_set_halign(row, 2);
        pack(root, row);
        let mut buttons = vec![];
        for _ in NAMES {
            let b = gtk_button_new_with_label(c("").as_ptr());
            gtk_button_set_always_show_image(b, 1);
            pack(row, b);
            buttons.push(b);
        }
        let panel = gtk_box_new(1, 8);
        class(panel, "controls");
        pack(root, panel);
        let top = gtk_box_new(0, 12);
        pack(panel, top);
        let badge = gtk_event_box_new();
        class(badge, "badge");
        pack(top, badge);
        let stack = gtk_box_new(1, 1);
        gtk_box_pack_start(top, stack, 1, 1, 0);
        let heading = gtk_label_new(c("").as_ptr());
        class(heading, "heading");
        gtk_label_set_xalign(heading, 0.);
        pack(stack, heading);
        let number = gtk_label_new(c("").as_ptr());
        class(number, "number");
        pack(top, number);
        let x = gtk_button_new_with_label(c("×").as_ptr());
        pack(top, x);
        let detail = gtk_label_new(c("").as_ptr());
        gtk_label_set_xalign(detail, 0.);
        gtk_label_set_max_width_chars(detail, 25);
        class(detail, "caption");
        pack(stack, detail);
        let meter = gtk_progress_bar_new();
        pack(panel, meter);
        let facts = gtk_event_box_new();
        pack(panel, facts);
        let mut actions = vec![];
        let mut line = NIL;
        for (i, (name, _)) in OPS.iter().enumerate() {
            if matches!(i, 0 | 2 | 5 | 9 | 12 | 14 | 16 | 18) {
                line = gtk_box_new(0, 6);
                gtk_box_set_homogeneous(line, 1);
                pack(panel, line);
            }
            let b = gtk_button_new_with_label(c(name).as_ptr());
            gtk_button_set_image_position(b, 2);
            class(b, "actioncard");
            gtk_box_pack_start(line, b, 1, 1, 0);
            actions.push(b);
        }
        let msg = gtk_label_new(c("").as_ptr());
        pack(panel, msg);
        let confirm = gtk_button_new_with_label(c("Konfirmasi pemutusan").as_ptr());
        pack(panel, confirm);
        let mut t = Box::new(Self {
            confirm,
            pending: None,
            readonly: env::var_os("KERYX_STATUS_READONLY").is_some()
                || env::var_os("KX_TEST_CLICK").is_some(),
            win,
            panel,
            heading,
            detail,
            number,
            facts,
            badge,
            meter,
            bt_history: vec![],
            wifi_history: vec![],
            volume_history: vec![],
            msg,
            history: load_history(),
            buttons,
            actions,
            page: None,
            state: Snapshot::default(),
            rx: None,
            last: Instant::now(),
            css,
            art: None,
        });
        let ptr = (&mut *t as *mut Tray).cast();
        for &w in t
            .buttons
            .iter()
            .chain(t.actions.iter())
            .chain([&x, &confirm])
        {
            g_signal_connect_data(w, c("clicked").as_ptr(), press as P, ptr, NIL, 0);
        }
        gtk_widget_show_all(win);
        t.close();
        t.tick(a);
        t.scan(None);
        t
    }
}
#[test]
fn all_device_routes() {
    for (page, ops) in [
        (0, vec![0, 1, 12, 13]),
        (1, vec![2, 3, 4]),
        (2, vec![5, 6, 7, 8]),
        (3, vec![9, 10, 11]),
        (4, vec![1]),
        (5, vec![14, 15, 16, 17, 18, 19]),
    ] {
        assert_eq!(
            (0..OPS.len())
                .filter(|&op| on_page(Some(page), op))
                .collect::<Vec<_>>(),
            ops
        );
    }
}
#[test]
fn guard_controls() {
    assert!(!allowed(None, 13, false, false));
    assert!(!allowed(Some(1), 13, false, true));
    assert!(!allowed(Some(0), 13, false, false));
    assert!(!allowed(Some(0), 13, true, true));
    assert!(!allowed(Some(1), 4, false, false));
    assert!(allowed(Some(0), 13, false, true));
    assert!(allowed(Some(2), 6, false, false));
    for i in 0..NAMES.len() {
        for j in 0..OPS.len() {
            assert!(!allowed(Some(i), j, true, true));
        }
    }
}

#[test]
fn battery_detail_health_and_cycles() {
    let (level, charging, d) = battery_detail(
        "43", "Charging", "45000000", "50000000", "20000000", "15000000", "-3000000", "320",
    )
    .unwrap();
    assert_eq!(level, 43);
    assert!(charging);
    assert_eq!(d.health_pct, Some(90));
    assert_eq!(d.cycles, Some(320));
    assert!((d.wh.unwrap() - 20.0).abs() < 0.01);
}

#[test]
fn battery_detail_missing_is_inert() {
    let (_, _, d) = battery_detail("100", "Full", "", "", "55000000", "15000000", "0", "").unwrap();
    assert_eq!(d.health_pct, None);
    assert_eq!(d.cycles, None);
    assert!(d.time_min.is_none());
    assert!((d.wh.unwrap() - 55.0).abs() < 0.01);
}

#[test]
fn battery_detail_time_estimate() {
    let (_, _, d) = battery_detail(
        "50",
        "Discharging",
        "60000000",
        "60000000",
        "30000000",
        "15000000",
        "-800000",
        "100",
    )
    .unwrap();
    assert_eq!(d.time_min, Some(150));
}

#[test]
fn battery_detail_rejects_bad_input() {
    assert!(battery_detail("abc", "Full", "", "", "", "", "", "").is_none());
    assert!(battery_detail("101", "Full", "", "", "", "", "", "").is_none());
}

#[test]
fn sparkline_renders_levels() {
    assert_eq!(sparkline(&[], 8), "");
    assert_eq!(sparkline(&[100], 8), "\u{2588}");
    assert_eq!(sparkline(&[0], 8), "\u{2581}");
    assert_eq!(sparkline(&[0, 100], 8), "\u{2581}\u{2588}");
    assert_eq!(
        sparkline(&[0, 25, 50, 75, 100], 3),
        "\u{2585}\u{2587}\u{2588}"
    );
}
