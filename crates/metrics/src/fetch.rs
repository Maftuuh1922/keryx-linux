use super::Memory;
use std::{
    env, fs,
    io::{self, IsTerminal},
    process::Command,
};

const TEMPLE: [&str; 17] = [
    "              ◆",
    "           ░▄███▄░",
    "        ░▄██▀   ▀██▄░",
    "     ░▄██▀   ◇ ◇   ▀██▄░",
    "  ░▄██▀   ░▒▓████▓▒░   ▀██▄░",
    " ▐████████████████████████████▌",
    "   ▀███▀  ▀███▀  ▀███▀  ▀███▀",
    "    █▓     █▓     █▓     █▓",
    "    █▓     █▓     █▓     █▓",
    "    █▒     █▒     █▒     █▒",
    "    █▒     █▒     █▒     █▒",
    "    █░     █░     █░     █░",
    "   ▄███▄  ▄███▄  ▄███▄  ▄███▄",
    "  ▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀",
    " ▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀",
    "          K E R Y X",
    "       ·  :  +  :  ·",
];
fn file(p: &str) -> String {
    fs::read_to_string(p).unwrap_or_default().trim().to_string()
}
fn command(path: &str, args: &[&str]) -> String {
    Command::new(path)
        .args(args)
        .env("LC_ALL", "C")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}
fn fit(s: &str, n: usize) -> String {
    let s: String = s
        .chars()
        .filter(|c| c.is_ascii_graphic() || *c == ' ')
        .collect();
    if s.len() <= n {
        return s;
    }
    if n < 5 {
        return s[..n].into();
    }
    let cut = (n - 3) * 2 / 3;
    format!("{}...{}", &s[..cut], &s[s.len() - (n - cut - 3)..])
}
pub fn show() {
    let width = env::var("COLUMNS")
        .ok()
        .and_then(|n| n.parse::<usize>().ok())
        .unwrap_or(80)
        .clamp(1, 122);
    let side = width >= 72;
    let compact = (47..72).contains(&width);
    let mini = [
        "",
        "",
        "       ◆",
        "     ▄███▄",
        "   ▄█▀ ░ ▀█▄",
        " ▄█▀ ░███░ ▀█▄",
        "▀█████████████▀",
        "  █░ █░ █░ █░",
        "  █░ █░ █░ █░",
        "  █░ █░ █░ █░",
        "  █░ █░ █░ █░",
        " ▄█▄██▄██▄██▄",
        "▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀",
        "   K E R Y X",
        "",
        "",
        "",
    ];
    let color = io::stdout().is_terminal() && env::var_os("NO_COLOR").is_none();
    let paint = |code: &str| {
        if color {
            format!("\x1b[{code}m")
        } else {
            String::new()
        }
    };
    let reset = paint("0");
    let gold = paint("1;33");
    let sea = paint("1;36");
    let rose = paint("1;31");
    let cpu = file("/proc/cpuinfo")
        .lines()
        .find(|l| l.starts_with("model name"))
        .and_then(|l| l.split_once(':'))
        .map(|(_, v)| {
            v.trim()
                .replace("(R)", "")
                .replace("(TM)", "")
                .replace(" CPU", "")
        })
        .unwrap_or_default();
    let gpu = command("/usr/bin/lspci", &["-D"])
        .lines()
        .find(|s| s.contains("VGA compatible controller:") || s.contains("3D controller:"))
        .and_then(|s| s.split_once(": "))
        .map(|(_, v)| {
            if let Some((_, chip)) = v.split_once('[') {
                return chip.split(']').next().unwrap_or(chip).to_owned();
            }
            v.split(" (rev")
                .next()
                .unwrap_or(v)
                .replace("Corporation ", "")
        })
        .unwrap_or_default();
    let ram = Memory::parse(&file("/proc/meminfo"))
        .map(|m| {
            format!(
                "{:.1} / {:.1} GiB",
                (m.total_kib - m.available_kib) as f64 / 1048576.,
                m.total_kib as f64 / 1048576.
            )
        })
        .unwrap_or_default();
    let disk = command("/usr/bin/df", &["-h", "--output=used,size", "/"])
        .lines()
        .nth(1)
        .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" / "))
        .unwrap_or_default();
    let os = file("/etc/os-release")
        .lines()
        .find_map(|l| l.strip_prefix("PRETTY_NAME="))
        .unwrap_or("")
        .trim_matches('"')
        .to_owned();
    let uptime = file("/proc/uptime")
        .split('.')
        .next()
        .and_then(|v| v.parse::<u64>().ok())
        .map(|t| format!("{}j {:02}m", t / 3600, t / 60 % 60))
        .unwrap_or_default();
    let desktop = if env::var_os("NIRI_SOCKET").is_some() {
        "niri".into()
    } else {
        env::var("XDG_CURRENT_DESKTOP").unwrap_or_default()
    };
    let rows = [
        ("KERYX", String::new()),
        ("", String::new()),
        ("Perangkat", String::new()),
        ("Model", file("/sys/class/dmi/id/product_name")),
        ("CPU", cpu),
        ("GPU", gpu),
        ("RAM", ram),
        ("Disk /", disk),
        ("", String::new()),
        ("Sistem", String::new()),
        ("OS", os),
        ("Kernel", file("/proc/sys/kernel/osrelease")),
        ("Arch", env::consts::ARCH.into()),
        ("", String::new()),
        ("Sesi", String::new()),
        ("Desktop", desktop),
        ("Aktif", uptime),
    ];
    let space = width.saturating_sub(if side {
        35
    } else if compact {
        19
    } else {
        2
    });
    println!();
    for (i, (key, val)) in rows.iter().enumerate() {
        let tone = match i {
            0..=8 => &gold,
            9..=13 => &sea,
            _ => &rose,
        };
        let left = if side {
            format!(" {gold}{:<31}{reset}  ", TEMPLE[i])
        } else {
            if compact {
                format!(" {gold}{:<15}{reset}  ", mini[i])
            } else {
                " ".into()
            }
        };
        let right = if key.is_empty() {
            String::new()
        } else if matches!(i, 0 | 2 | 9 | 14) {
            format!(
                "{tone}{}{reset}",
                fit(
                    &format!(
                        "{key}  {}",
                        "-".repeat(space.min(46).saturating_sub(key.len() + 2))
                    ),
                    space
                )
            )
        } else if space >= 10 {
            format!(
                "{tone}{key:<8}{reset} {}",
                fit(if val.is_empty() { "-" } else { val }, space - 9)
            )
        } else {
            fit(key, space)
        };
        println!("{left}{right}");
    }
    println!();
}
