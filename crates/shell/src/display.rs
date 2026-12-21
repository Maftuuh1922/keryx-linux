use super::query;
use std::process::{Command, Stdio};

const SCHEMA: &str = "org.gnome.desktop.interface";
const KEY: &str = "text-scaling-factor";
const FOCUSED: &[&str] = &["niri", "msg", "focused-output"];
const LIGHT: &[&str] = &["brightnessctl", "-c", "backlight", "-m", "info"];
const TEXT: &[&str] = &["gsettings", "get", SCHEMA, KEY];

fn valid_name(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphanumeric())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.:".contains(&b))
}

fn connector(output: &str) -> Option<&str> {
    let header = output.lines().next()?.strip_prefix("Output \"")?;
    let (_, name) = header.strip_suffix(')')?.rsplit_once("\" (")?;
    valid_name(name).then_some(name)
}

fn backlight(data: &str) -> Option<(&str, u32, u32)> {
    let mut fields = data.split(',');
    let name = fields.next()?;
    if !valid_name(name) || fields.next()? != "backlight" {
        return None;
    }
    let current = fields.next()?.parse().ok()?;
    let max = fields.nth(1)?.parse().ok()?;
    (max > 0 && current <= max).then_some((name, current, max))
}

fn factor(s: &str) -> Option<f64> {
    s.parse().ok().filter(|x| (0.1..=10.0).contains(x))
}

fn resolution(mode: &str) -> Option<String> {
    let (w, h) = mode.split_whitespace().next()?.split_once('x')?;
    let (w, h) = (w.parse::<u32>().ok()?, h.parse::<u32>().ok()?);
    (w > 0 && h > 0).then(|| format!("{w} × {h}"))
}

fn summary(light: &str, output: &str, text: &str) -> String {
    let field = |key: &str| {
        output
            .lines()
            .find_map(|line| line.trim().strip_prefix(key))
    };
    let percent = |x: Option<f64>| {
        x.map(|value| format!("{:.0}%", value * 100.0))
            .unwrap_or_else(|| "tidak tersedia".into())
    };
    let brightness = percent(backlight(light).map(|(_, v, m)| v as f64 / m as f64));
    let mode = field("Current mode: ")
        .and_then(resolution)
        .unwrap_or_else(|| "tidak tersedia".into());
    let scale = percent(field("Scale: ").and_then(factor));
    let size = percent(factor(text));
    format!("Kecerahan: {brightness}\nResolusi: {mode}\nSkala layar: {scale}\nUkuran teks: {size}")
}

pub fn info() -> String {
    summary(&query(LIGHT), &query(FOCUSED), &query(TEXT))
}

fn level(current: u32, max: u32, up: bool) -> Option<u32> {
    let step = max.div_ceil(10);
    if up {
        return (current < max).then(|| current.saturating_add(step).min(max));
    }
    // Keep at least 5% even on panels with very few discrete levels.
    let floor = max.div_ceil(20);
    (current > floor).then(|| current.saturating_sub(step).max(floor))
}

fn text_target(raw: &str, up: bool) -> Option<String> {
    let current = factor(raw)?;
    let next = (current + if up { 0.1 } else { -0.1 }).clamp(0.75, 2.0);
    (if up { next > current } else { next < current }).then(|| format!("{next:.2}"))
}

fn apply(program: &str, args: &[&str]) -> Result<(), String> {
    let out = Command::new("/usr/bin/timeout")
        .args(["3", program])
        .args(args)
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("Gagal menjalankan {program}: {e}"))?;
    match out.status.code() {
        Some(124) => Err(format!("Waktu tunggu {program} habis")),
        Some(127) => Err(format!("{program} tidak ditemukan")),
        // Niri exits successfully even if a disconnected output defers the change.
        Some(0) if program == "niri" && !out.stdout.is_empty() => {
            Err("Layar terputus; perubahan skala ditunda".into())
        }
        Some(0) => Ok(()),
        _ => Err(format!("Gagal mengubah pengaturan melalui {program}")),
    }
}

pub fn change(op: usize) -> Result<(), String> {
    if std::env::var_os("KERYX_STATUS_READONLY").is_some() {
        return Err("Mode hanya baca".into());
    }
    match op {
        0 | 1 => {
            let data = query(LIGHT);
            let (name, current, max) = backlight(&data).ok_or("Kecerahan layar tidak tersedia")?;
            let value = level(current, max, op == 1).ok_or("Batas kecerahan tercapai")?;
            apply(
                "brightnessctl",
                &["-c", "backlight", "-d", name, "set", &value.to_string()],
            )
        }
        2 | 3 => {
            let value = text_target(&query(TEXT), op == 3)
                .ok_or("Ukuran teks tidak tersedia atau sudah mencapai batas")?;
            apply("gsettings", &["set", SCHEMA, KEY, &value])?;
            if factor(&query(TEXT)) != factor(&value) {
                return Err("Perubahan ukuran teks tidak tersimpan".into());
            }
            Ok(())
        }
        4 | 5 => {
            let data = query(FOCUSED);
            let name = connector(&data).ok_or("Layar aktif tidak ditemukan")?;
            apply(
                "niri",
                &[
                    "msg",
                    "output",
                    name,
                    "scale",
                    if op == 4 { "1" } else { "2" },
                ],
            )
        }
        _ => Err("Perintah layar tidak dikenal".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const OUTPUT: &str = "Output \"Panel (ABC) 123\" (eDP-1)\n  Current mode: 1920x1080 @ 60.000 Hz\n  Logical size: 1536x864\n  Scale: 1.25";
    #[test]
    fn focused_display() {
        assert_eq!(connector(OUTPUT), Some("eDP-1"));
        assert_eq!(
            summary("intel_backlight,backlight,60,30%,200", OUTPUT, "1.1"),
            "Kecerahan: 30%\nResolusi: 1920 × 1080\nSkala layar: 125%\nUkuran teks: 110%"
        );
    }
    #[test]
    fn invalid_data() {
        for name in ["--help", "*", "DP-1;bad", ""] {
            assert_eq!(connector(&OUTPUT.replace("eDP-1", name)), None);
        }
        assert_eq!(
            summary("kbd,leds,1,100%,1", "", "NaN")
                .matches("tidak tersedia")
                .count(),
            4
        );
    }
    #[test]
    fn brightness_limits() {
        assert_eq!(level(12, 200, false), Some(10));
        assert_eq!(level(1, 3, false), None);
        assert_eq!(level(195, 200, true), Some(200));
        assert_eq!(level(0, 200, true), Some(20));
        assert!(backlight("*,backlight,1,50%,2").is_none());
        assert!(backlight("panel,backlight,2,200%,1").is_none());
    }
    #[test]
    fn text_limits() {
        assert_eq!(text_target("1.0", false).as_deref(), Some("0.90"));
        assert_eq!(text_target("1.95", true).as_deref(), Some("2.00"));
        for raw in ["0.75", "0", "NaN", "inf", ""] {
            assert!(text_target(raw, false).is_none());
        }
    }
}
