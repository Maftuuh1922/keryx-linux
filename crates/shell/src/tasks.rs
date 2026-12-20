//! Local process monitor. CPU shares are fractions of the whole machine.
use super::*;
use keryx_metrics::{CpuTimes, Memory};
use std::{
    collections::{HashMap, VecDeque},
    ffi::CStr,
    os::fd::{AsRawFd, FromRawFd, OwnedFd},
    os::unix::fs::MetadataExt,
};
extern "C" {
    fn gtk_label_set_yalign(w: P, align: f32);
    fn gtk_search_entry_new() -> P;
    fn gtk_entry_get_text(e: P) -> *const c_char;
    fn gtk_entry_set_placeholder_text(e: P, t: *const c_char);
    fn gtk_button_set_label(b: P, t: *const c_char);
    fn gtk_widget_set_visible(w: P, on: i32);
    fn gtk_style_context_remove_class(ctx: P, n: *const c_char);
    fn gtk_window_set_role(w: P, r: *const c_char);
    fn getuid() -> u32;
    fn getpagesize() -> i32;
    fn pidfd_open(pid: i32, flags: u32) -> i32;
    fn pidfd_send_signal(fd: i32, sig: i32, info: P, flags: u32) -> i32;
}
#[derive(Clone, Default)]
struct Process {
    pid: i32,
    user_app: bool,
    name: String,
    ticks: u64,
    start: u64,
    pages: u64,
    usage: Option<f64>,
    state: String,
}
fn parse(s: &str) -> Option<Process> {
    let (pid, rest) = s.split_once(" (")?;
    let (name, fields) = rest.rsplit_once(") ")?;
    let f: Vec<_> = fields.split_whitespace().take(22).collect();
    let number = |i: usize| f.get(i)?.parse::<u64>().ok();
    Some(Process {
        pid: pid.parse().ok()?,
        user_app: false,
        name: name.chars().filter(|c| !c.is_control()).collect(),
        ticks: number(11)?.checked_add(number(12)?)?,
        start: number(19)?,
        pages: number(21)?,
        usage: None,
        state: match *f.first()? {
            "R" => "Berjalan",
            "S" | "I" => "Menunggu",
            "D" => "I/O",
            "Z" => "Zombi",
            "T" => "Berhenti",
            _ => "Lainnya",
        }
        .into(),
    })
}
fn eligible(pid: i32, original: u64, current: u64, uid: u32, me: u32) -> bool {
    pid > 1 && pid != std::process::id() as i32 && original == current && uid == me && me != 0
}
fn owned(pid: i32, start: u64) -> bool {
    let path = format!("/proc/{pid}");
    let Ok(meta) = fs::metadata(&path) else {
        return false;
    };
    fs::read_to_string(format!("{path}/stat"))
        .ok()
        .and_then(|s| parse(&s))
        .is_some_and(|p| {
            eligible(pid, start, p.start, meta.uid(), unsafe { getuid() })
                && !matches!(
                    p.name.as_str(),
                    "niri"
                        | "systemd"
                        | "keryx-shell"
                        | "keryx-notify"
                        | "dbus-broker"
                        | "dbus-daemon"
                        | "ironbar"
                )
        })
}
fn terminate(pid: i32, start: u64) -> bool {
    unsafe {
        let fd = pidfd_open(pid, 0);
        if fd < 0 {
            return false;
        }
        let handle = OwnedFd::from_raw_fd(fd);
        owned(pid, start) && pidfd_send_signal(handle.as_raw_fd(), 15, NIL, 0) == 0
    }
}
extern "C" {
    fn gtk_drawing_area_new() -> P;
    fn gtk_widget_get_allocated_width(w: P) -> i32;
    fn gtk_widget_queue_draw(w: P);
    fn cairo_arc(cr: P, x: f64, y: f64, r: f64, start: f64, end: f64);
    fn cairo_move_to(cr: P, x: f64, y: f64);
    fn cairo_line_to(cr: P, x: f64, y: f64);
    fn cairo_set_source_rgba(cr: P, r: f64, g: f64, b: f64, a: f64);
    fn cairo_stroke(cr: P);
    fn cairo_set_line_width(cr: P, w: f64);
    fn cairo_fill(cr: P);
}
unsafe fn columns(row: P, values: [&str; 5]) -> [P; 5] {
    let mut out = [NIL; 5];
    for (i, s) in values.iter().enumerate() {
        let w = gtk_label_new(c(s).as_ptr());
        gtk_widget_set_size_request(w, [196, 120, 78, 122, 88][i], -1);
        gtk_label_set_xalign(w, if i < 2 { 0. } else { 1. });
        gtk_box_pack_start(row, w, 1, 1, 0);
        out[i] = w;
    }
    out
}
unsafe extern "C" fn chart(widget: P, cr: P, data: P) -> i32 {
    let m = &*data.cast::<Monitor>();
    let i = usize::from(widget == m.graphs[1]);
    let width = gtk_widget_get_allocated_width(widget) as f64;
    let (r, g, b) = if i == 0 {
        (1., 0.74, 0.40)
    } else {
        (0.48, 0.89, 0.82)
    };
    cairo_set_source_rgba(cr, r, g, b, 0.16);
    cairo_set_line_width(cr, 1.);
    for y in [3., 26., 49.] {
        cairo_move_to(cr, 0., y);
        cairo_line_to(cr, width, y);
    }
    cairo_stroke(cr);
    let q = &m.samples[i];
    if q.is_empty() {
        return 0;
    }
    let cols = (width / 5.).floor() as usize;
    for x in 0..cols {
        let v = q[(x * q.len() / cols).min(q.len() - 1)] as f64;
        for y in 0..10 {
            let lit = v > y as f64 * 10.;
            let radius = if lit { 1.85 - 0.065 * y as f64 } else { 0.72 };
            cairo_set_source_rgba(cr, r, g, b, if lit { 0.98 } else { 0.20 });
            cairo_arc(
                cr,
                x as f64 * 5. + 2.,
                48. - y as f64 * 5.,
                radius,
                0.,
                std::f64::consts::TAU,
            );
            cairo_fill(cr);
        }
    }
    0
}
const SECTIONS: [&str; 10] = [
    "Aplikasi",
    "Performa",
    "Riwayat aplikasi",
    "Aplikasi startup",
    "Pengguna",
    "Detail",
    "Layanan",
    "Proses",
    "Aplikasi default",
    "Pengaturan",
];
fn meter(value: u8, width: usize) -> String {
    let n = (value.min(100) as usize * width + 50) / 100;
    format!("{}{}", "█".repeat(n), "░".repeat(width - n))
}
fn startup() -> Vec<String> {
    let mut folders = vec![PathBuf::from("/etc/xdg/autostart")];
    if let Some(path) = location().and_then(|p| Some(p.parent()?.parent()?.join("autostart"))) {
        folders.push(path);
    }
    let mut data = std::collections::BTreeMap::new();
    for folder in folders {
        if let Ok(files) = fs::read_dir(folder) {
            for file in files.flatten() {
                let path = file.path();
                if path.extension().and_then(|s| s.to_str()) != Some("desktop") {
                    continue;
                }
                if let Ok(s) = fs::read_to_string(&path) {
                    let name = s
                        .lines()
                        .find_map(|l| l.strip_prefix("Name="))
                        .unwrap_or("—");
                    let disabled = s
                        .lines()
                        .any(|l| matches!(l, "Hidden=true" | "X-GNOME-Autostart-enabled=false"));
                    data.insert(
                        file.file_name(),
                        format!(
                            "{:<38}  {}",
                            name.chars().take(36).collect::<String>(),
                            if disabled { "Nonaktif" } else { "Terdaftar" }
                        ),
                    );
                }
            }
        }
    }
    data.into_values().collect()
}
fn services() -> Vec<String> {
    Command::new("/usr/bin/systemctl")
        .args([
            "list-units",
            "--type=service",
            "--no-pager",
            "--plain",
            "--no-legend",
        ])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|out| {
            String::from_utf8_lossy(&out.stdout)
                .lines()
                .filter_map(|l| {
                    let mut parts = l.split_whitespace();
                    let name = parts.next()?;
                    let status = parts.nth(2)?;
                    Some(format!("{name:<44} {status}"))
                })
                .collect()
        })
        .unwrap_or_default()
}

const N: usize = 9;
struct Monitor {
    defaults: P,
    settings: P,
    cores: Vec<(CpuTimes, Option<u8>)>,
    section: usize,
    nav: Vec<P>,
    heading: P,
    table: P,
    info: P,
    info_text: P,
    meters: [P; 2],
    history: HashMap<String, (u64, u64)>,
    extra: Vec<String>,
    processes: Vec<Process>,
    cpu: Option<CpuTimes>,
    stats: [P; 2],
    graphs: [P; 2],
    samples: [VecDeque<u8>; 2],
    search: P,
    rows: Vec<P>,
    cells: Vec<[P; 5]>,
    mapping: Vec<(i32, u64)>,
    sort: usize,
    page: usize,
    page_label: P,
    summary: P,
    selected: Option<(i32, u64)>,
    confirm: bool,
    stop: P,
    cancel: P,
    preview: bool,
    paused: bool,
    pause: P,
    headers: Vec<P>,
    message: String,
    back: P,
    next: P,
}
impl Monitor {
    unsafe fn sample(&mut self) {
        let cpus = fs::read_to_string("/proc/stat").unwrap_or_default();
        self.cores = cpus
            .lines()
            .skip(1)
            .take_while(|l| l.starts_with("cpu"))
            .filter_map(|line| CpuTimes::parse(&format!("cpu {}", line.split_once(' ')?.1)))
            .enumerate()
            .map(|(i, t)| {
                let load = self.cores.get(i).and_then(|(p, _)| p.busy_percent(&t));
                (t, load)
            })
            .collect();
        let now = fs::read_to_string("/proc/stat")
            .ok()
            .and_then(|s| CpuTimes::parse(&s));
        let pair = self.cpu.as_ref().zip(now.as_ref());
        let cpu = pair.and_then(|(a, b)| a.busy_percent(b));
        let delta = pair
            .and_then(|(a, b)| b.total.checked_sub(a.total))
            .filter(|v| *v > 0);
        self.cpu = now;
        let mem = fs::read_to_string("/proc/meminfo")
            .ok()
            .and_then(|s| Memory::parse(&s));
        for (i, value) in [cpu, mem.as_ref().map(Memory::used_percent)]
            .into_iter()
            .enumerate()
        {
            let q = &mut self.samples[i];
            if let Some(v) = value {
                if q.len() >= 32 {
                    q.pop_front();
                }
                q.push_back(v);
            }
            let pct = value.map(|v| format!("{v}%")).unwrap_or_else(|| "…".into());
            let detail = if i == 0 {
                format!("CPU     {pct}")
            } else {
                mem.as_ref()
                    .map(|m| {
                        format!(
                            "RAM    {pct}     {:.1} / {:.1} GiB",
                            (m.total_kib - m.available_kib) as f64 / 1048576.,
                            m.total_kib as f64 / 1048576.
                        )
                    })
                    .unwrap_or_else(|| "RAM    —".into())
            };
            gtk_label_set_text(self.stats[i], c(&detail).as_ptr());
            let blocks = value
                .map(|v| meter(v, 32))
                .unwrap_or_else(|| "·".repeat(32));
            gtk_label_set_text(self.meters[i], c(&blocks).as_ptr());
            gtk_widget_queue_draw(self.graphs[i]);
        }
        let prior: HashMap<_, _> = self
            .processes
            .drain(..)
            .map(|p| ((p.pid, p.start), p.ticks))
            .collect();
        if let Ok(dir) = fs::read_dir("/proc") {
            for entry in dir.flatten() {
                if entry.file_name().to_string_lossy().parse::<i32>().is_err() {
                    continue;
                }
                if let Some(mut p) = fs::read_to_string(entry.path().join("stat"))
                    .ok()
                    .and_then(|s| parse(&s))
                {
                    p.user_app = entry.metadata().is_ok_and(|md| md.uid() == getuid())
                        && entry.path().join("exe").read_link().is_ok();
                    p.usage = prior.get(&(p.pid, p.start)).zip(delta).and_then(|(t, d)| {
                        p.ticks
                            .checked_sub(*t)
                            .map(|n| (100. * n as f64 / d as f64).min(100.))
                    });
                    if let Some(old) = prior.get(&(p.pid, p.start)) {
                        let e = self.history.entry(p.name.clone()).or_default();
                        e.0 = e.0.saturating_add(p.ticks.saturating_sub(*old));
                        e.1 = e.1.max(p.pages);
                    }
                    self.processes.push(p);
                }
            }
        }
        self.render();
    }
    unsafe fn render(&mut self) {
        let q = CStr::from_ptr(gtk_entry_get_text(self.search))
            .to_string_lossy()
            .trim()
            .to_lowercase();
        let table = matches!(self.section, 0 | 5 | 7);
        gtk_widget_set_visible(self.defaults, (self.section == 8) as i32);
        gtk_widget_set_visible(self.settings, (self.section == 9) as i32);
        gtk_widget_set_visible(self.search, (self.section < 8) as i32);
        gtk_widget_set_visible(self.table, table as i32);
        gtk_widget_set_visible(self.info, (!table && self.section < 8) as i32);
        if self.section >= 8 {
            return;
        }
        if !table {
            let mut lines = Vec::new();
            let title = match self.section {
                1 => {
                    for (i, q) in self.samples.iter().enumerate() {
                        let name = if i == 0 { "CPU" } else { "RAM" };
                        if let Some(v) = q.back() {
                            lines.push(format!("{name}   {}  {v:>3}%", meter(*v, 44)));
                            lines.push(format!(
                                "      Min {}%   Maks {}%    {} sampel",
                                q.iter().min().unwrap(),
                                q.iter().max().unwrap(),
                                q.len()
                            ));
                        }
                    }
                    for (idx, (_, load)) in self.cores.iter().enumerate() {
                        if let Some(v) = load {
                            lines.push(format!("CPU {idx:02}  {}  {v:>3}%", meter(*v, 39)));
                        }
                    }
                    lines.push(format!("\nProses aktif: {}", self.processes.len()));
                    lines.push(format!(
                        "CPU logis: {}",
                        std::thread::available_parallelism()
                            .map(|n| n.get())
                            .unwrap_or(1)
                    ));
                    "Sampel selama jendela terbuka"
                }
                2 => {
                    let mut history: Vec<_> = self.history.iter().collect();
                    history.sort_by_key(|(_, v)| std::cmp::Reverse(v.0));
                    for (name, (ticks, rss)) in history {
                        lines.push(format!(
                            "{name:<25} {ticks:>12}   {:>10.1} MiB",
                            *rss as f64 * getpagesize() as f64 / 1048576.
                        ));
                    }
                    "Nama                       CPU (tick)     Puncak RSS per proses"
                }
                3 => {
                    lines = self.extra.clone();
                    "Autostart XDG  ·  Hanya baca"
                }
                4 => {
                    let mut users = std::collections::BTreeMap::new();
                    for p in &self.processes {
                        if let Ok(meta) = fs::metadata(format!("/proc/{}", p.pid)) {
                            let entry = users.entry(meta.uid()).or_insert((0, 0.));
                            entry.0 += 1;
                            entry.1 += p.usage.unwrap_or(0.);
                        }
                    }
                    for (uid, (num, cpu)) in users {
                        lines.push(format!("UID {uid:<10} {num:>5} proses    {cpu:>6.1}% CPU"));
                    }
                    "Pemilik proses"
                }
                _ => {
                    lines = self.extra.clone();
                    "Layanan systemd  ·  Hanya baca"
                }
            };
            lines.retain(|s| s.to_lowercase().contains(&q));
            if lines.is_empty() {
                lines.push("Tidak ada data yang cocok.".into());
            }
            gtk_label_set_text(
                self.info_text,
                c(&format!("{title}\n\n{}", lines.join("\n\n"))).as_ptr(),
            );
            return;
        }
        let mut list: Vec<_> = self
            .processes
            .iter()
            .filter(|p| self.section != 0 || p.user_app)
            .filter(|p| p.name.to_lowercase().contains(&q) || p.pid.to_string().contains(&q))
            .collect();
        list.sort_by(|a, b| {
            match self.sort {
                0 => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                1 => b
                    .usage
                    .partial_cmp(&a.usage)
                    .unwrap_or(std::cmp::Ordering::Equal),
                2 => b.pages.cmp(&a.pages),
                _ => a.pid.cmp(&b.pid),
            }
            .then(a.pid.cmp(&b.pid))
        });
        let pages = list.len().div_ceil(N).max(1);
        self.page = self.page.min(pages - 1);
        gtk_label_set_text(
            self.page_label,
            c(&format!(
                "{} proses     {} / {}",
                list.len(),
                self.page + 1,
                pages
            ))
            .as_ptr(),
        );
        gtk_widget_set_sensitive(self.back, (self.page > 0) as i32);
        gtk_widget_set_sensitive(self.next, (self.page + 1 < pages) as i32);
        for (i, h) in self.headers.iter().enumerate() {
            let text = ["Nama", "CPU", "Memori", "PID"][i];
            gtk_button_set_label(
                *h,
                c(&format!(
                    "{}{}",
                    text,
                    if i == self.sort {
                        if i == 0 || i == 3 {
                            "  ↑"
                        } else {
                            "  ↓"
                        }
                    } else {
                        ""
                    }
                ))
                .as_ptr(),
            );
        }
        self.mapping.clear();
        let page = getpagesize() as f64 / 1048576.;
        for (i, &row) in self.rows.iter().enumerate() {
            let Some(p) = list.get(i + self.page * N) else {
                gtk_widget_set_visible(row, 0);
                continue;
            };
            gtk_widget_set_visible(row, 1);
            let id = (p.pid, p.start);
            self.mapping.push(id);
            let selected = Some(id) == self.selected;
            if selected {
                class(row, "picked")
            } else {
                gtk_style_context_remove_class(
                    gtk_widget_get_style_context(row),
                    c("picked").as_ptr(),
                );
            }
            let cpu = p
                .usage
                .map(|v| format!("{v:.1}%"))
                .unwrap_or_else(|| "—".into());
            let name: String = p.name.chars().take(19).collect();
            for (cell, val) in self.cells[i].iter().zip([
                name,
                p.state.clone(),
                cpu,
                format!("{:.1} MiB", p.pages as f64 * page),
                p.pid.to_string(),
            ]) {
                gtk_label_set_text(*cell, c(&val).as_ptr());
            }
        }
        let chosen = self
            .selected
            .and_then(|id| self.processes.iter().find(|p| (p.pid, p.start) == id));
        let allowed = chosen.is_some_and(|p| !self.preview && owned(p.pid, p.start));
        let status = if !self.message.is_empty() {
            self.message.clone()
        } else if let Some(p) = chosen {
            format!(
                "{}  ·  PID {}  {}",
                p.name,
                p.pid,
                if self.confirm {
                    "— Tutup? Data yang belum disimpan bisa hilang."
                } else if !allowed {
                    "·  Hanya baca"
                } else {
                    ""
                }
            )
        } else {
            "Pilih proses untuk melihat tindakan".into()
        };
        gtk_label_set_text(self.summary, c(&status).as_ptr());
        gtk_widget_set_sensitive(self.stop, allowed as i32);
        gtk_button_set_label(
            self.stop,
            c(if self.confirm {
                "Ya, tutup"
            } else {
                "Akhiri tugas"
            })
            .as_ptr(),
        );
        gtk_widget_set_visible(self.cancel, self.confirm as i32);
    }
}
unsafe extern "C" fn refresh(data: P) -> i32 {
    let m = &mut *data.cast::<Monitor>();
    if !m.paused && !m.confirm {
        m.sample();
    }
    1
}
unsafe extern "C" fn handle(_: P, data: P) {
    let (ptr, n) = *data.cast::<(P, usize)>();
    let m = &mut *ptr.cast::<Monitor>();
    m.message.clear();
    match n {
        0..=3 => {
            m.sort = n;
            m.page = 0;
        }
        4 => {
            m.page = 0;
            m.selected = None;
        }
        5 => m.page = m.page.saturating_sub(1),
        6 => m.page += 1,
        7 => {
            m.paused = !m.paused;
            gtk_button_set_label(
                m.pause,
                c(if m.paused { "Lanjutkan" } else { "Jeda" }).as_ptr(),
            );
        }
        8 => {
            if let Some((pid, start)) = m.selected {
                if !m.preview && owned(pid, start) {
                    if !m.confirm {
                        m.confirm = true;
                        m.render();
                        return;
                    }
                    m.message = if terminate(pid, start) {
                        "Permintaan tutup dikirim."
                    } else {
                        "Proses berubah atau akses ditolak."
                    }
                    .into();
                    m.selected = None;
                }
            }
        }
        9 => {}
        19..=28 => {
            m.section = n - 19;
            m.page = 0;
            m.selected = None;
            m.sort = if m.section == 5 { 3 } else { 2 };
            m.extra = match m.section {
                3 => startup(),
                6 => services(),
                _ => vec![],
            };
            gtk_label_set_text(m.heading, c(SECTIONS[m.section]).as_ptr());
            for (j, b) in m.nav.iter().enumerate() {
                if j == m.section {
                    class(*b, "picked")
                } else {
                    gtk_style_context_remove_class(
                        gtk_widget_get_style_context(*b),
                        c("picked").as_ptr(),
                    );
                }
            }
        }
        10..=18 => m.selected = m.mapping.get(n - 10).copied(),
        _ => return,
    }
    m.confirm = false;
    m.render();
}
unsafe extern "C" fn free(data: P, _: P) {
    drop(Box::from_raw(data.cast::<(P, usize)>()));
}
unsafe fn btn(row: P, name: &str) -> P {
    let b = gtk_button_new_with_label(c(name).as_ptr());
    pack(row, b);
    b
}
unsafe fn text(row: P, s: &str, style: &str) -> P {
    let w = gtk_label_new(c(s).as_ptr());
    class(w, style);
    gtk_label_set_xalign(w, 0.);
    pack(row, w);
    w
}
unsafe fn nav_icon(index: usize) -> P {
    let path = [
        "M3 3h7v7H3z M14 3h7v7h-7z M3 14h7v7H3z M14 14h7v7h-7z",
        "M3 4h18v16H3z M4 13h4l2-5 4 9 2-5h4",
        "M3 10a9 9 0 1 1 2 8 M3 4v6h6 M12 7v5l4 2",
        "M12 3v9 M7 5a9 9 0 1 0 10 0",
        "M13 8a4 4 0 1 1-8 0 4 4 0 1 1 8 0 M2 20a7 6 0 0 1 14 0 M16 5a3 3 0 0 1 0 6 M18 14q4 1 4 6",
        "M4 4h16v16H4z M4 9h16 M10 9v11 M4 14h16",
        "M12 3l9 5-9 5-9-5z M3 12l9 5 9-5 M3 16l9 5 9-5",
        "M3 5h2 M9 5h12 M3 12h2 M9 12h12 M3 19h2 M9 19h12",
        "M20 10V4H4v16h8 M4 8h16 M13 12l8 3-3 1 3 4-2 1-3-4-2 3z",
        "M3 6h4m4 0h10M3 18h10m4 0h4M3 12h11m4 0h3 M7 4h4v4H7z M14 10h4v4h-4z M13 16h4v4h-4z",
    ][index];
    svg_image(&format!("<svg xmlns='http://www.w3.org/2000/svg' width='20' height='20' viewBox='0 0 24 24'><path d='{path}' stroke='#f1c586' stroke-width='1.8' stroke-linejoin='round' stroke-linecap='round' fill='none'/></svg>"))
}
pub unsafe fn show(win: P, css: P, preview: bool) {
    gtk_window_set_decorated(win, 0);
    gtk_window_set_title(win, c("Pengelola Tugas · Keryx").as_ptr());
    gtk_window_set_role(win, c("keryx-tasks").as_ptr());
    gtk_window_set_default_size(win, 1030, 654);
    gtk_css_provider_load_from_data(css, c(include_str!("tasks.css")).as_ptr(), -1, NIL);
    let scroll = gtk_scrolled_window_new(NIL, NIL);
    gtk_container_add(win, scroll);
    let layout = gtk_box_new(0, 0);
    gtk_container_add(scroll, layout);
    let rail = gtk_box_new(1, 3);
    class(rail, "rail");
    pack(layout, rail);
    text(rail, "  K E R Y X", "brand");
    let mut nav = vec![];
    for (j, name) in SECTIONS.iter().enumerate() {
        let w = btn(rail, "");
        class(w, "navitem");
        if j == 0 {
            class(w, "picked");
        }
        gtk_widget_set_tooltip_text(w, c(name).as_ptr());
        gtk_widget_destroy(gtk_bin_get_child(w));
        let line = gtk_box_new(0, 11);
        gtk_container_add(w, line);
        let mark = nav_icon(j);
        gtk_widget_set_size_request(mark, 22, 22);
        pack(line, mark);
        let caption = gtk_label_new(c(name).as_ptr());
        gtk_label_set_xalign(caption, 0.);
        gtk_box_pack_start(line, caption, 1, 1, 0);
        nav.push(w);
    }
    let spacer = gtk_box_new(1, 0);
    gtk_box_pack_start(rail, spacer, 1, 1, 0);
    text(rail,"       ▄\n    ▄██▀██▄\n ▄██▀ ░░░ ▀██▄\n ▀███████████▀\n  █░ █░ █░ █░\n ▄█▄██▄██▄██▄\n▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀","temple");
    let root = gtk_box_new(1, 6);
    gtk_container_set_border_width(root, 16);
    gtk_box_pack_start(layout, root, 1, 1, 0);
    let top = gtk_box_new(0, 12);
    pack(root, top);
    let heading = text(top, SECTIONS[0], "title");
    let search = gtk_search_entry_new();
    gtk_entry_set_placeholder_text(search, c("Cari proses atau PID").as_ptr());
    gtk_box_pack_start(top, search, 1, 1, 0);
    let pause = btn(top, "Jeda");
    let close = btn(top, "×");
    g_signal_connect_data(close, c("clicked").as_ptr(), quit as P, NIL, NIL, 0);
    let cards = gtk_box_new(0, 10);
    gtk_box_set_homogeneous(cards, 1);
    pack(root, cards);
    let mut meters = [NIL; 2];
    let mut stats = [NIL; 2];
    let mut graphs = [NIL; 2];
    for i in 0..2 {
        let card = gtk_box_new(1, 6);
        class(card, if i == 0 { "cpu" } else { "ram" });
        gtk_box_pack_start(cards, card, 1, 1, 0);
        stats[i] = text(card, "", "value");
        meters[i] = text(card, "", "meter");
        graphs[i] = gtk_drawing_area_new();
        gtk_widget_set_size_request(graphs[i], -1, 52);
        pack(card, graphs[i]);
    }
    let info = gtk_scrolled_window_new(NIL, NIL);
    gtk_box_pack_start(root, info, 1, 1, 0);
    let info_text = gtk_label_new(NIL.cast());
    class(info_text, "info");
    gtk_label_set_xalign(info_text, 0.);
    gtk_label_set_yalign(info_text, 0.);
    gtk_container_add(info, info_text);
    let parent = root;
    let table = gtk_box_new(1, 6);
    gtk_box_pack_start(root, table, 1, 1, 0);
    let root = table;
    let bar = gtk_box_new(0, 6);
    pack(root, bar);
    let page_label = text(bar, "", "count");
    let back = btn(bar, "‹");
    let next = btn(bar, "›");
    let fill = gtk_label_new(NIL.cast());
    gtk_box_pack_start(bar, fill, 1, 1, 0);
    text(bar, "Urutkan", "small");
    let headers: Vec<P> = (0..4).map(|_| btn(bar, "")).collect();
    let header = gtk_box_new(0, 4);
    class(header, "colhead");
    pack(root, header);
    columns(header, ["Nama proses", "Status", "CPU", "Memori", "PID"]);
    let mut cells = Vec::new();
    let rows: Vec<P> = (0..N)
        .map(|_| {
            let w = btn(root, "");
            class(w, "process");
            gtk_widget_destroy(gtk_bin_get_child(w));
            let line = gtk_box_new(0, 4);
            gtk_container_add(w, line);
            cells.push(columns(line, [""; 5]));
            w
        })
        .collect();
    let bottom = gtk_box_new(0, 7);
    pack(root, bottom);
    let summary = gtk_label_new(NIL.cast());
    gtk_label_set_xalign(summary, 0.);
    gtk_label_set_line_wrap(summary, 1);
    gtk_box_pack_start(bottom, summary, 1, 1, 0);
    let cancel = btn(bottom, "Batal");
    let stop = btn(bottom, "Akhiri tugas");
    class(stop, "end");
    let defaults = gtk_box_new(1, 7);
    pack(parent, defaults);
    let settings = gtk_box_new(1, 6);
    pack(parent, settings);
    preferences::setup(defaults, settings, preview);
    let mut m = Box::new(Monitor {
        defaults,
        settings,
        cores: vec![],
        section: 0,
        nav,
        heading,
        table,
        info,
        info_text,
        meters,
        history: HashMap::new(),
        extra: vec![],
        processes: vec![],
        cpu: None,
        stats,
        graphs,
        samples: Default::default(),
        search,
        rows,
        cells,
        mapping: vec![],
        sort: 2,
        page: 0,
        page_label,
        summary,
        selected: None,
        confirm: false,
        stop,
        cancel,
        preview,
        paused: false,
        pause,
        headers,
        message: String::new(),
        back,
        next,
    });
    let data = (&mut *m as *mut Monitor).cast::<c_void>();
    for graph in graphs {
        g_signal_connect_data(graph, c("draw").as_ptr(), chart as P, data, NIL, 0);
    }
    for (n, w) in m
        .headers
        .iter()
        .copied()
        .chain([search, back, next, pause, stop, cancel])
        .chain(m.rows.iter().copied())
        .chain(m.nav.iter().copied())
        .enumerate()
    {
        let hook = Box::into_raw(Box::new((data, n)));
        g_signal_connect_data(
            w,
            c(if n == 4 { "changed" } else { "clicked" }).as_ptr(),
            handle as P,
            hook.cast(),
            free as P,
            0,
        );
    }
    g_signal_connect_data(win, c("destroy").as_ptr(), quit as P, NIL, NIL, 0);
    gtk_widget_show_all(win);
    if env::args().any(|v| v == "--preferences") {
        let pair = (data, 28usize);
        handle(NIL, (&pair as *const (P, usize)) as P);
    }
    m.sample();
    let timer = g_timeout_add_seconds(2, refresh, data);
    gtk_main();
    g_source_remove(timer);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pages() {
        assert_eq!(SECTIONS[0], "Aplikasi");
        assert!(SECTIONS.contains(&"Performa"));
        assert!(SECTIONS.contains(&"Aplikasi default"));
    }
    #[test]
    fn block_meter() {
        assert_eq!(meter(0, 4), "░░░░");
        assert_eq!(meter(50, 4), "██░░");
        assert_eq!(meter(100, 4), "████");
    }
    #[test]
    fn parses_names_with_parentheses() {
        let row =
            parse("42 (a ) test) S 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21").unwrap();
        assert_eq!(
            (row.pid, row.name.as_str(), row.ticks, row.start, row.pages),
            (42, "a ) test", 23, 19, 21)
        );
        assert!(parse("bad").is_none());
    }
    #[test]
    fn pid_reuse_rejected() {
        assert!(!eligible(42, 100, 101, 1000, 1000));
        assert!(!eligible(42, 100, 100, 0, 1000));
        assert!(eligible(42, 100, 100, 1000, 1000));
    }
}
