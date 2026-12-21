//! Printable marks for Keryx. Nothing supplied by a device enters SVG markup.
use super::*;
use std::fmt::Write;
pub(super) fn dot_chart(samples: &[u8], ink: &str) -> String {
    let mut s =
        format!("<svg xmlns='http://www.w3.org/2000/svg' width='352' height='68' fill='{ink}'>");
    for x in 0..32 {
        let left = x * 11 + 5;
        let v = samples
            .len()
            .checked_sub(32 - x)
            .map(|i| samples[i].min(100) as usize);
        for y in 0..10 {
            let high = v.is_some_and(|n| n > y * 10);
            let radius = if high { 2.9 - y as f32 * 0.11 } else { 1.05 };
            let opacity = if !high {
                0.15
            } else if x == 31 {
                1.0
            } else {
                0.52 + y as f32 * 0.045
            };
            let _ = write!(
                s,
                "<circle cx='{left}' cy='{}' r='{radius}' opacity='{opacity}'/>",
                63 - y * 6
            );
        }
        if let Some(n) = v {
            let _ = write!(
                s,
                "<rect class='sample' x='{}' y='{}' width='8' height='2.5' rx='1' />",
                left - 4,
                63 - (n * 60 / 100)
            );
        }
    }
    s + "</svg>"
}
fn mark(which: &str) -> &'static str {
    match which {
        "folder" => "M2 6h8l2 3h10l-2 11H3z M3 6V4h7l2 2h8v3",
        "keyboard" => "M2 5h20v14H2z M5 9h1m3 0h1m3 0h1m3 0h1M5 12h1m3 0h1m3 0h1m3 0h1M8 15h8",
        "bell" => "M5 17h14l-2-3v-3a5 5 0 0 0-10 0v3z M10 20q2 2 4 0",
        "health" => "M12 21L3 12C-2 5 7 0 12 7C17 0 26 5 21 12Z M4 12h5l2-3 2 6 2-3h5",
        "power" => "M14 2L4 14h7l-1 8 10-12h-7Z",
        "clock" => "M12 3a9 9 0 1 0 .1 0M12 7v5l4 2",
        "cell" => "M2 6h17v12H2zM22 10v4M6 10v4m4-4v4m4-4v4",
        "sun" => {
            "M12 7a5 5 0 1 0 .1 0 M12 1v2m0 18v2M1 12h2m18 0h2M4 4l2 2m12 12 2 2M4 20l2-2M18 6l2-2"
        }
        "screen" => "M2 4h20v13H2zM12 17v4M7 21h10",
        "text" => "M3 8V5h12v3M9 5v15M6 20h6M15 12h7M18 12v8",
        "scale" => "M4 10V4h6M14 4h6v6M20 14v6h-6M10 20H4v-6M9 15l6-6",
        "network" => "M2 8Q12 0 22 8M5 12Q12 6 19 12M8 16Q12 12 16 16M12 19v1",
        "bt" => "M6 6l12 11-6 5V2l6 5L6 18",
        "audio" => "M3 9h4l5-4v14l-5-4H3zM16 9q4 3 0 6M18 5q7 7 0 14",
        "leaf" => "M3 21L16 8M6 17C1 7 10 6 21 3C20 14 17 21 6 17Z",
        "speed" => "M3 18A10 10 0 1 1 21 18H3M12 15l5-7",
        "minus" => "M4 12h16",
        "plus" => "M4 12h16M12 4v16",
        "toggle" => "M12 2v9M6 5a9 9 0 1 0 12 0",
        "sliders" => "M3 7h4m4 0h10M3 17h10m4 0h4M7 4h4v6H7zM13 14h4v6h-4z",
        "activity" => "M2 12h5l3-8 4 16 3-8h5",
        "lock" => "M5 10h14v11H5zM8 10V7a4 4 0 0 1 8 0v3M12 14v3",
        "headset" => "M3 16V11a9 9 0 0 1 18 0v5M3 13h4v7H3zM17 13h4v7h-4z",
        _ => "M3 5h18v11h-6v4H9v-4H3zM8 6v3m4-3v3m4-3v3",
    }
}
pub(crate) unsafe fn stamp(which: &str, ink: &str, size: u8) -> P {
    svg_image(&format!("<svg xmlns='http://www.w3.org/2000/svg' width='{size}' height='{size}' viewBox='0 0 24 24'><path stroke='{ink}' stroke-width='1.8' stroke-linejoin='round' stroke-linecap='round' fill='none' d='{}'/></svg>",mark(which)))
}
pub(crate) unsafe fn attach(b: P, which: &str, ink: &str) {
    let img = stamp(which, ink, 18);
    if !img.is_null() {
        gtk_button_set_image(b, img);
        gtk_button_set_always_show_image(b, 1);
        gtk_widget_show_all(img);
    }
}
unsafe fn txt(row: P, s: &str, kind: &str) -> P {
    let w = gtk_label_new(c(s).as_ptr());
    gtk_label_set_xalign(w, 0.);
    class(w, kind);
    pack(row, w);
    w
}
unsafe fn image(b: P, w: P) {
    if !w.is_null() {
        pack(b, w)
    }
}
unsafe fn tile(row: P, k: &str, label: &str, v: &str, ink: &str) {
    let b = gtk_box_new(0, 10);
    class(b, "fact");
    gtk_box_pack_start(row, b, 1, 1, 0);
    image(b, stamp(k, ink, 21));
    let col = gtk_box_new(1, 1);
    pack(b, col);
    txt(col, label, "caption");
    let w = txt(col, v, "reading");
    gtk_label_set_max_width_chars(w, 17);
    gtk_label_set_ellipsize(w, 3);
    gtk_widget_set_tooltip_text(w, c(v).as_ptr());
}
unsafe fn pair(b: P, ink: &str, left: (&str, &str, &str), right: (&str, &str, &str)) {
    let row = gtk_box_new(0, 7);
    gtk_box_set_homogeneous(row, 1);
    pack(b, row);
    for (k, t, v) in [left, right] {
        tile(row, k, t, v, ink)
    }
}
unsafe fn list(b: P, k: &str, t: &str, ink: &str) {
    let row = gtk_box_new(0, 10);
    class(row, "device");
    pack(b, row);
    image(row, stamp(k, ink, 18));
    let w = txt(row, t, "device-name");
    gtk_label_set_max_width_chars(w, 40);
    gtk_label_set_ellipsize(w, 3);
    gtk_widget_set_tooltip_text(w, c(t).as_ptr());
}
extern "C" {
    fn gtk_widget_set_has_tooltip(w: P, on: i32);
    fn gtk_tooltip_set_text(w: P, text: *const c_char);
    fn gtk_widget_get_allocated_width(w: P) -> i32;
    fn g_date_time_new_from_unix_local(seconds: i64) -> P;
}
unsafe extern "C" fn drop_tips(data: P, _: P) {
    drop(Box::from_raw(data.cast::<Vec<String>>()));
}
unsafe extern "C" fn hover(w: P, x: i32, _y: i32, keyboard: i32, tooltip: P, data: P) -> i32 {
    let tips = &*data.cast::<Vec<String>>();
    let left = (gtk_widget_get_allocated_width(w) - 352) / 2;
    let col = if keyboard != 0 {
        31
    } else {
        (x - left).div_euclid(11)
    };
    if !(0..32).contains(&col) {
        return 0;
    }
    let Some(index) = tips.len().checked_sub(32 - col as usize) else {
        return 0;
    };
    gtk_tooltip_set_text(tooltip, c(&tips[index]).as_ptr());
    1
}
fn radio_levels(samples: &[i16]) -> Vec<u8> {
    samples
        .iter()
        .map(|&n| ((n.clamp(-100, -30) + 100) * 100 / 70) as u8)
        .collect()
}
#[test]
fn signal_scale() {
    assert_eq!(
        radio_levels(&[-115, -100, -65, -30, -15]),
        vec![0, 0, 50, 100, 100]
    );
    assert!(radio_levels(&[]).is_empty());
}
unsafe fn signal_plot(b: P, samples: &[i16], ink: &str) {
    let section = gtk_box_new(1, 6);
    class(section, "signalplot");
    pack(b, section);
    let heading = gtk_box_new(0, 8);
    pack(section, heading);
    image(heading, stamp("activity", ink, 18));
    txt(heading, "Kekuatan sinyal", "plotname");
    let value = samples
        .last()
        .map(|v| format!("{v} dBm"))
        .unwrap_or("— dBm".into());
    let db = gtk_label_new(c(&value).as_ptr());
    class(db, "dbm");
    gtk_box_pack_end(heading, db, 0, 0, 0);
    let levels = radio_levels(samples);
    let mut svg = dot_chart(&levels, ink);
    if samples.is_empty() {
        svg=svg.replace("</svg>",&format!("<rect x='107' y='18' width='138' height='32' rx='8' fill='#24211f'/><text x='176' y='39' text-anchor='middle' font-family='DejaVu Sans Mono' font-size='12' fill='{ink}'>RSSI belum ada</text></svg>"));
    }
    let plot = gtk_event_box_new();
    let chart = svg_image(&svg);
    if !chart.is_null() {
        gtk_container_add(plot, chart);
    }
    pack(section, plot);
    if !samples.is_empty() {
        let tips: Vec<_> = samples
            .iter()
            .enumerate()
            .map(|(idx, n)| format!("Sampel {}   {n} dBm", idx + 1))
            .collect();
        gtk_widget_set_has_tooltip(plot, 1);
        g_signal_connect_data(
            plot,
            c("query-tooltip").as_ptr(),
            hover as P,
            Box::into_raw(Box::new(tips)).cast(),
            drop_tips as P,
            0,
        );
    }
    let axis = gtk_box_new(0, 6);
    pack(section, axis);
    txt(axis, "−100", "caption");
    let ascii = gtk_label_new(
        c(&if levels.is_empty() {
            "·  ·  ·  ·  ·  ·  ·  ·  ·  ·".into()
        } else {
            sparkline(&levels, 32)
        })
        .as_ptr(),
    );
    class(ascii, "ascii");
    gtk_box_pack_start(axis, ascii, 1, 1, 0);
    txt(axis, "−30 dBm", "caption");
    if levels.is_empty() {
        txt(
            section,
            "BlueZ belum melaporkan sinyal perangkat ini.",
            "caption",
        );
    } else {
        txt(
            section,
            "Sampel terbaru di kanan. Makin tinggi, makin kuat.",
            "caption",
        );
    }
}
unsafe fn chart(b: P, name: &str, s: &[u8], ink: &str) {
    timeline(b, name, s, ink, &[])
}
unsafe fn timeline(b: P, name: &str, s: &[u8], ink: &str, times: &[(u64, u8)]) {
    if s.is_empty() {
        return;
    }
    let row = gtk_box_new(0, 6);
    pack(b, row);
    image(row, stamp("activity", ink, 16));
    txt(row, name, "caption");
    let w = gtk_label_new(c(&format!("{} sampel", s.len().min(32))).as_ptr());
    class(w, "caption");
    gtk_box_pack_end(row, w, 0, 0, 0);
    let plot = gtk_event_box_new();
    let dots = svg_image(&dot_chart(s, ink));
    if !dots.is_null() {
        gtk_container_add(plot, dots);
    }
    pack(b, plot);
    let tips: Vec<_> = s
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let mut title = if i + 1 == s.len() {
                "Sekarang".to_string()
            } else {
                format!("Sampel {}", i + 1)
            };
            if let Some(&(ts, _)) = times.get(i) {
                let dt = g_date_time_new_from_unix_local(ts as i64);
                if !dt.is_null() {
                    let ptr = g_date_time_format(dt, c("%H:%M").as_ptr());
                    if !ptr.is_null() {
                        title = std::ffi::CStr::from_ptr(ptr).to_string_lossy().into_owned();
                        g_free(ptr.cast());
                    }
                    g_date_time_unref(dt);
                }
            }
            format!("{title}    {v}%")
        })
        .collect();
    gtk_widget_set_has_tooltip(plot, 1);
    g_signal_connect_data(
        plot,
        c("query-tooltip").as_ptr(),
        hover as P,
        Box::into_raw(Box::new(tips)).cast(),
        drop_tips as P,
        0,
    );
    let row = gtk_box_new(0, 8);
    pack(b, row);
    let ascii = sparkline(s, 32);
    let first = s[s.len().saturating_sub(32)];
    txt(row, &format!("{first}%  {ascii}"), "ascii");
    let now = gtk_label_new(c("sekarang").as_ptr());
    class(now, "caption");
    gtk_box_pack_end(row, now, 0, 0, 0);
}
extern "C" {
    fn gtk_box_pack_end(b: P, c: P, e: i32, f: i32, p: u32);
    fn gtk_label_set_ellipsize(w: P, m: i32);
}
impl Tray {
    pub(super) unsafe fn facts(&self, i: usize, ink: &str, extra: &str, desc: &str) {
        let old = gtk_bin_get_child(self.facts);
        if !old.is_null() {
            gtk_widget_destroy(old)
        }
        let b = gtk_box_new(1, 7);
        gtk_container_add(self.facts, b);
        let s = &self.state;
        let field = |prefix: &str| {
            extra
                .lines()
                .find_map(|l| l.strip_prefix(prefix))
                .unwrap_or("—")
        };
        let pct = |v: Option<u8>| v.map(|v| format!("{v}%")).unwrap_or("—".into());
        let main = match i {
            0 => pct(s.signal),
            1 => if s.bt == Some(true) {
                "Aktif"
            } else if s.bt == Some(false) {
                "Mati"
            } else {
                "—"
            }
            .into(),
            2 => s.audio.map(|(v, _)| format!("{v}%")).unwrap_or("—".into()),
            3 => pct(s.bat.map(|b| b.0)),
            4 => if s.lan { "Aktif" } else { "—" }.into(),
            _ => field("Kecerahan: ").replace("tidak tersedia", "—"),
        };
        set(self.number, &main);
        let cap = match i {
            0 if field("Terhubung · ") != "—" => field("Terhubung · "),
            3 => match s.battery_state.as_str() {
                "Discharging" => "Menggunakan baterai",
                "Charging" => "Mengisi daya",
                "Full" => "Terisi penuh",
                "Not charging" => "Tidak mengisi",
                _ => "Daya sistem",
            },
            5 => "Kecerahan layar",
            1 => extra.lines().nth(1).unwrap_or(desc),
            _ => desc,
        };
        set(self.detail, cap);
        match i {
            3 => {
                let d = s.bat_detail.clone().unwrap_or_default();
                let power = s.watts.map(|v| format!("{v:.1} W")).unwrap_or("—".into());
                let full = s.full.map(|v| format!("{v:.1} Wh")).unwrap_or("—".into());
                let time = d
                    .time_min
                    .map(|t| format!("{} menit", t))
                    .unwrap_or("—".into());
                if s.bat.is_some() {
                    pair(
                        b,
                        ink,
                        ("cell", "Kapasitas", &full),
                        ("health", "Kesehatan", &pct(d.health_pct)),
                    );
                    pair(
                        b,
                        ink,
                        (
                            "clock",
                            if s.bat.is_some_and(|v| v.1) {
                                "Hingga penuh"
                            } else {
                                "Sisa waktu"
                            },
                            &time,
                        ),
                        ("power", "Daya", &power),
                    );
                    let mut levels: Vec<u8> =
                        s.charge_log.iter().rev().take(31).map(|e| e.1).collect();
                    levels.reverse();
                    if levels.is_empty() {
                        chart(b, "Riwayat baterai", &self.history, ink);
                    } else {
                        let mins = std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap_or_default()
                            .as_secs()
                            .saturating_sub(s.charge_log[s.charge_log.len() - levels.len()].0)
                            / 60;
                        levels.push(s.bat.unwrap().0);
                        timeline(
                            b,
                            &format!("Baterai · {mins} menit terakhir"),
                            &levels,
                            ink,
                            &s.charge_log[s.charge_log.len().saturating_sub(31)..],
                        );
                    }
                    let mut note = vec![];
                    if let Some(w) = d.wh {
                        note.push(format!("{w:.1} Wh tersisa"))
                    }
                    if let Some(c) = d.cycles {
                        note.push(format!("{c} siklus"))
                    }
                    if !note.is_empty() {
                        list(b, "cell", &note.join("  ·  "), ink);
                    }
                } else {
                    list(b, "power", "Tanpa baterai", ink)
                }
                let profile = match s.profile.as_str() {
                    "balanced" => "Seimbang",
                    "power-saver" => "Hemat",
                    "performance" => "Performa",
                    _ => "tidak tersedia",
                };
                let row = gtk_box_new(0, 8);
                pack(b, row);
                image(row, stamp("speed", ink, 17));
                txt(row, &format!("Profil daya  /  {profile}"), "caption");
            }
            5 => {
                pair(
                    b,
                    ink,
                    ("screen", "Resolusi", field("Resolusi: ")),
                    ("scale", "Skala layar", field("Skala layar: ")),
                );
                pair(
                    b,
                    ink,
                    ("sun", "Kecerahan", field("Kecerahan: ")),
                    ("text", "Ukuran teks", field("Ukuran teks: ")),
                );
            }
            0 => {
                if s.signal.is_some() {
                    chart(b, "Kekuatan sinyal", &self.wifi_history, ink);
                    pair(
                        b,
                        ink,
                        (
                            "network",
                            "Alamat IP",
                            field("IP · ").split('/').next().unwrap_or("—"),
                        ),
                        ("lan", "Gerbang", field("Gerbang · ")),
                    );
                }
                for line in extra.lines() {
                    if line.starts_with("Sinyal ")
                        || line.starts_with("Terhubung ·")
                        || line.starts_with("IP ·")
                        || line.starts_with("Gerbang ·")
                        || line.starts_with("Wi-Fi aktif ·")
                    {
                        continue;
                    }
                    list(
                        b,
                        if line.starts_with("Profil") {
                            "lock"
                        } else if line.starts_with("RX") {
                            "activity"
                        } else if line.starts_with("DNS") {
                            "lan"
                        } else {
                            "network"
                        },
                        line,
                        ink,
                    )
                }
            }
            1 => {
                if !s.link.id.is_empty() {
                    let band = gtk_box_new(0, 12);
                    class(band, "linkcard");
                    pack(b, band);
                    image(band, stamp(s.link.symbol, ink, 30));
                    let col = gtk_box_new(1, 2);
                    pack(band, col);
                    let name = txt(col, &s.link.name, "reading");
                    gtk_label_set_max_width_chars(name, 21);
                    gtk_label_set_ellipsize(name, 3);
                    txt(col, "Terhubung", "online");
                    if let Some(v) = s.link.charge {
                        let cell = gtk_box_new(0, 6);
                        gtk_box_pack_end(band, cell, 0, 0, 0);
                        image(cell, stamp("cell", ink, 18));
                        txt(cell, &format!("{v}%"), "reading");
                    }
                    signal_plot(b, &self.bt_history, ink);
                } else if s.bt == Some(true) {
                    list(b, "bt", "Belum ada perangkat terhubung", ink);
                }
                let mut first = true;
                for line in extra
                    .lines()
                    .skip(if extra.lines().count() > 1 { 2 } else { 0 })
                    .take(6)
                {
                    if line.starts_with("Terhubung ·") && first && !s.link.id.is_empty() {
                        first = false;
                        continue;
                    }
                    let caption = match line {
                        "Dapat ditemukan: tidak" => "Tersembunyi dari perangkat baru",
                        "Dapat ditemukan: ya" => "Terlihat oleh perangkat baru",
                        _ => line,
                    };
                    list(
                        b,
                        if line.starts_with("Dapat") {
                            "lock"
                        } else {
                            "bt"
                        },
                        caption,
                        ink,
                    )
                }
            }
            2 => {
                if s.audio.is_some() {
                    chart(b, "Level volume", &self.volume_history, ink)
                } else {
                    list(b, "headset", "Periksa perangkat di mixer audio", ink)
                }
            }
            _ => {
                for line in extra.lines() {
                    list(
                        b,
                        "lan",
                        &line
                            .replace(":ethernet:unavailable", " · Kabel tidak terdeteksi")
                            .replace(":ethernet:connected", " · Terhubung")
                            .replace(":ethernet:disconnected", " · Terputus"),
                        ink,
                    )
                }
            }
        }
        gtk_widget_show_all(self.facts);
    }
}
