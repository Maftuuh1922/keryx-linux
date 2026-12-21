mod island;
mod lyrics;
mod menu;
mod notify;
mod preferences;
mod status;
mod tasks;
use keryx_shell::{location, save, Art, Finish, Pref};
use std::{
    env,
    ffi::{c_void, CString},
    fs,
    os::raw::c_char,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    ptr,
};
type P = *mut c_void;
const NIL: P = ptr::null_mut();
extern "C" {
    fn gtk_init_check(argc: P, argv: P) -> i32;
    fn gtk_main();
    fn gtk_widget_get_toplevel(w: P) -> P;
    fn gtk_window_resize(w: P, x: i32, y: i32);
    fn gtk_window_set_decorated(win: P, on: i32);
    fn gtk_widget_set_halign(w: P, align: i32);
    fn gtk_widget_set_size_request(w: P, width: i32, height: i32);
    fn gtk_button_set_image_position(w: P, pos: i32);
    fn gtk_bin_get_child(w: P) -> P;
    fn gtk_box_set_homogeneous(w: P, on: i32);
    fn gtk_label_set_text(w: P, text: *const c_char);
    fn g_date_time_new_now_local() -> P;
    fn g_date_time_format(dt: P, fmt: *const c_char) -> *mut c_char;
    fn g_date_time_get_month(dt: P) -> i32;
    fn g_date_time_get_year(dt: P) -> i32;
    fn g_date_time_get_day_of_month(dt: P) -> i32;
    fn g_date_time_unref(dt: P);
    fn g_free(ptr: P);
    fn g_timeout_add_seconds(
        interval: u32,
        callback: unsafe extern "C" fn(P) -> i32,
        data: P,
    ) -> u32;
    fn g_source_remove(id: u32) -> i32;
    fn gtk_main_quit();
    fn gtk_window_new(t: i32) -> P;
    fn gtk_window_set_title(w: P, s: *const c_char);
    fn gtk_window_set_default_size(w: P, x: i32, y: i32);
    fn gtk_window_set_position(w: P, pos: i32);
    fn gtk_box_new(orient: i32, spacing: i32) -> P;
    fn gtk_container_set_border_width(v: P, w: u32);
    fn gtk_box_pack_start(b: P, c: P, e: i32, f: i32, p: u32);
    fn gtk_container_add(b: P, c: P);
    fn gtk_scrolled_window_new(h: P, v: P) -> P;
    fn gtk_scrolled_window_set_policy(w: P, h: i32, v: i32);
    fn gtk_label_new(s: *const c_char) -> P;
    fn gtk_label_set_xalign(w: P, x: f32);
    fn gtk_label_set_line_wrap(w: P, x: i32);
    fn gtk_label_set_max_width_chars(w: P, x: i32);
    fn gtk_button_new_with_label(s: *const c_char) -> P;
    fn gtk_image_new_from_pixbuf(p: P) -> P;
    fn gtk_button_set_image(b: P, w: P);
    fn gtk_button_set_always_show_image(b: P, on: i32);
    fn gdk_pixbuf_loader_new_with_type(t: *const c_char, err: P) -> P;
    fn gdk_pixbuf_loader_write(l: P, d: *const u8, n: usize, err: P) -> i32;
    fn gdk_pixbuf_loader_close(l: P, err: P) -> i32;
    fn gdk_pixbuf_loader_get_pixbuf(l: P) -> P;
    fn gtk_widget_get_style_context(w: P) -> P;
    fn gtk_style_context_add_class(c: P, s: *const c_char);
    fn gtk_css_provider_new() -> P;
    fn gtk_css_provider_load_from_data(p: P, d: *const c_char, n: isize, err: P) -> i32;
    fn gtk_style_context_add_provider_for_screen(s: P, p: P, priority: u32);
    fn gdk_screen_get_default() -> P;
    fn gdk_screen_get_rgba_visual(s: P) -> P;
    fn gtk_widget_set_visual(w: P, v: P);
    fn gtk_widget_show_all(w: P);
    fn gtk_widget_destroy(w: P);
    fn gtk_widget_set_sensitive(w: P, yes: i32);
    fn gtk_widget_set_tooltip_text(w: P, s: *const c_char);
    fn g_signal_connect_data(
        instance: P,
        s: *const c_char,
        callback: P,
        data: P,
        destroy: P,
        flags: i32,
    ) -> usize;
    fn g_object_unref(o: P);
}
fn c(s: &str) -> CString {
    CString::new(s.replace('\0', "")).unwrap()
}
fn exe(n: &str) -> Option<PathBuf> {
    ["/usr/bin", "/usr/local/bin"]
        .iter()
        .map(|d| Path::new(d).join(n))
        .find(|p| {
            fs::metadata(p).is_ok_and(|m| {
                m.is_file()
                    && std::os::unix::fs::PermissionsExt::mode(&m.permissions()) & 0o111 != 0
            })
        })
}
#[derive(Clone, Copy, Debug)]
enum Act {
    Lang,
    Home,
    Style,
    Paper,
    Music,
    Close,
    Surface(Finish),
    Radius(u8),
    RamPercent(bool),
    LyricsOnline,
    Alpha(u8),
    BlurApps,
    Contrast,
    Art(Art),
    Preferences,
    Panel(u8),
    Network,
    Audio,
    Monitor,
    Terminal,
    Files,
    History,
}
struct App {
    win: P,
    view: P,
    css: P,
    p: Pref,
    path: Option<PathBuf>,
    tab: Act,
    timer: u32,
    media: island::Media,
    lyrics: lyrics::Panel,
    expanded: bool,
    note: String,
    preview: bool,
}
#[derive(Clone, Copy)]
struct Hook {
    app: *mut App,
    act: Act,
}
unsafe extern "C" fn drop_hook(data: P, _: P) {
    drop(Box::from_raw(data as *mut Hook))
}
unsafe extern "C" fn clicked(_: P, data: P) {
    let h = *(data as *const Hook);
    if matches!(h.act, Act::Close) {
        (*h.app).collapse();
        return;
    }
    let app = &mut *h.app;
    app.apply(h.act);
    app.draw()
}
unsafe extern "C" fn quit(_: P, _: P) {
    gtk_main_quit()
}
fn l<'a>(id: bool, a: &'a str, b: &'a str) -> &'a str {
    if id {
        a
    } else {
        b
    }
}
unsafe fn glyph(act: Act, tint: &str) -> P {
    let path = match act {
        Act::Preferences => "M3 7h4m4 0h10M3 17h10m4 0h4M7 4h4v6H7zM13 14h4v6h-4z",
        Act::Contrast => "M12 2a10 10 0 1 0 .1 0 M12 2v20M15 6v12m3-9v6",
        Act::Lang => "M12 2a10 10 0 1 0 .1 0M2 12h20M12 2q-9 10 0 20M12 2q9 10 0 20",
        Act::Home => "M3 4h7v7H3z M14 4h7v4h-7z M3 15h7v5H3z M14 12h7v8h-7z",
        Act::Style=>"M3 6h4m4 0h10M3 18h10m4 0h4M3 12h11m4 0h3 M7 4h4v4H7z M14 10h4v4h-4z M13 16h4v4h-4z",
        Act::Close=>"M6 6l12 12M6 18L18 6",
        Act::Music=>"M9 17V6l11-3v12M9 9l11-3M9 17a3 3 0 1 1-6 0 3 3 0 1 1 6 0M20 15a3 3 0 1 1-6 0 3 3 0 1 1 6 0",
        Act::Paper => "M3 5h18v14H3z M4 16l5-6 4 4 2-2 5 5 M16 8h1v1h-1z",
        Act::Panel(1) => "M6 6l12 11-6 5V2l6 5L6 18",
        Act::Panel(3) => "M2 6h17v12H2z M22 10v4 M6 10v4m4-4v4m4-4v4",
        Act::Panel(5) => "M2 4h20v13H2z M12 17v4 M7 21h10",
        Act::Panel(4) => "M3 5h18v11h-6v4H9v-4H3z M8 6v3m4-3v3m4-3v3",
        Act::Network => "M2 8Q12 0 22 8 M5 12Q12 6 19 12 M8 16Q12 12 16 16 M12 19v1",
        Act::Audio => "M3 9h4l5-4v14l-5-4H3z M16 9q4 3 0 6 M18 5q7 7 0 14",
        Act::Monitor => "M3 17V6h18v11H3z M7 12h2l2-3 3 6 2-3h2 M9 21h6",
        Act::Terminal => "M3 5h18v14H3z M6 9l3 3-3 3 M12 15h5",
        Act::Files => "M3 7h6l2 2h10l-2 10H3z M4 7V5h6l2 2h7",
        Act::History => "M5 17h14l-2-3v-3a5 5 0 0 0-10 0v3z M10 20q2 2 4 0",
        _ => return NIL,
    };
    let size = if matches!(
        act,
        Act::Panel(_) | Act::Audio | Act::Network | Act::Monitor | Act::Terminal
    ) {
        26
    } else {
        22
    };
    let image=format!("<svg xmlns='http://www.w3.org/2000/svg' width='{size}' height='{size}' viewBox='0 0 24 24'><path d='{path}' fill='none' stroke='{tint}' stroke-linecap='round' stroke-linejoin='round' stroke-width='1.6'/></svg>");
    svg_image(&image)
}
unsafe fn svg_image(image: &str) -> P {
    let l = gdk_pixbuf_loader_new_with_type(c("svg").as_ptr(), NIL);
    if l.is_null() {
        return NIL;
    }
    let ok = gdk_pixbuf_loader_write(l, image.as_ptr(), image.len(), NIL) != 0;
    let done = gdk_pixbuf_loader_close(l, NIL) != 0;
    let w = if ok && done && !gdk_pixbuf_loader_get_pixbuf(l).is_null() {
        gtk_image_new_from_pixbuf(gdk_pixbuf_loader_get_pixbuf(l))
    } else {
        NIL
    };
    g_object_unref(l);
    w
}
unsafe fn class(w: P, n: &str) {
    gtk_style_context_add_class(gtk_widget_get_style_context(w), c(n).as_ptr())
}
unsafe fn pack(b: P, k: P) {
    gtk_box_pack_start(b, k, 0, 0, 0)
}
unsafe fn label(b: P, t: &str, cl: &str) {
    let w = gtk_label_new(c(t).as_ptr());
    gtk_label_set_xalign(w, 0.);
    gtk_label_set_line_wrap(w, 1);
    gtk_label_set_max_width_chars(w, 62);
    class(w, cl);
    pack(b, w)
}
fn cmd(a: Act) -> Option<(PathBuf, Vec<&'static str>)> {
    let choices: &[(&str, &[&str])] = match a {
        Act::Network => &[("nm-connection-editor", &[])],
        Act::Audio => &[("pavucontrol", &[]), ("pwvucontrol", &[])],
        Act::Terminal => &[("alacritty", &[]), ("foot", &[])],
        Act::Files => &[("thunar", &[]), ("nautilus", &[]), ("pcmanfm", &[])],
        Act::Preferences => return Some((env::current_exe().ok()?, vec!["--preferences"])),
        Act::Monitor => return Some((env::current_exe().ok()?, vec!["--tasks"])),
        _ => return None,
    };
    choices
        .iter()
        .find_map(|(n, args)| exe(n).map(|p| (p, args.to_vec())))
}
unsafe extern "C" fn clock(label: P) -> i32 {
    let dt = g_date_time_new_now_local();
    if dt.is_null() {
        return 1;
    }
    let text = g_date_time_format(dt, c("%H:%M").as_ptr());
    if !text.is_null() {
        gtk_label_set_text(label, text);
        g_free(text.cast());
    }
    g_date_time_unref(dt);
    1
}
impl App {
    fn apply(&mut self, a: Act) {
        let id = self.p.id;
        let unavailable = l(
            id,
            "Fitur tidak tersedia di sesi ini.",
            "This tool isn’t available in this session.",
        );
        let mut record = true;
        match a {
            Act::Lang => self.p.id = !id,
            Act::Surface(mode) => self.p.finish = mode,
            Act::LyricsOnline => self.p.lyrics_online = !self.p.lyrics_online,
            Act::RamPercent(on) => self.p.ram_percent = on,
            Act::Radius(radius) => self.p.radius = radius,
            Act::Alpha(a) => self.p.alpha = a.clamp(0, 100),
            Act::BlurApps => self.p.blur_apps = !self.p.blur_apps,
            Act::Contrast => self.p.contrast = !self.p.contrast,
            Act::Art(art) => {
                self.p.art = art;
                let path = art.path();
                self.note = if self.preview {
                    l(
                        id,
                        "Pratinjau saja: wallpaper desktop tidak diubah.",
                        "Preview only: desktop wallpaper was not changed.",
                    )
                    .into()
                } else if !path.is_file() || exe("awww").is_none() {
                    l(id,"Palet dipilih. Wallpaper belum diterapkan: gambar atau aplikasi wallpaper tidak tersedia.","Palette selected. Wallpaper not applied: artwork or wallpaper tool is missing.").into()
                } else {
                    let run = Command::new(exe("awww").unwrap())
                        .arg("img")
                        .arg(path)
                        .args(["--transition-type", "none"])
                        .stdin(Stdio::null())
                        .stderr(Stdio::null())
                        .status()
                        .is_ok_and(|s| s.success());
                    if run {
                        l(id, "Wallpaper diterapkan.", "Wallpaper applied.")
                    } else {
                        l(
                            id,
                            "Palet dipilih, tetapi layanan wallpaper belum siap.",
                            "Palette selected, but the wallpaper service isn’t ready.",
                        )
                    }
                    .into()
                };
            }
            Act::Home | Act::Style | Act::Paper | Act::Music => {
                self.tab = a;
                self.note.clear();
                return;
            }
            Act::Panel(_) | Act::Network | Act::Audio => {
                let page = match a {
                    Act::Panel(n) => n,
                    Act::Audio => 2,
                    _ => 0,
                };
                self.note = if self.preview {
                    l(
                        id,
                        "Pratinjau · kontrol perangkat terkunci.",
                        "Preview · device controls locked.",
                    )
                } else if island::request(4 + page) {
                    ""
                } else {
                    l(
                        id,
                        "Bilah Keryx tidak berjalan.",
                        "Keryx panel is not running.",
                    )
                }
                .into();
                record = false;
            }
            Act::Close => return,
            Act::History => {
                self.tab = Act::History;
                self.note = if self.preview {
                    l(
                        id,
                        "Pratinjau: riwayat pribadi tidak dibaca.",
                        "Preview: personal notification history is not read.",
                    )
                    .into()
                } else {
                    match notify::history() {
                        Ok(v) if v.is_empty() => {
                            l(id, "Belum ada notifikasi.", "No notifications yet.").into()
                        }
                        Ok(v) => v.join("\n"),
                        Err(_) => l(
                            id,
                            "Pusat notifikasi Keryx tidak tersedia.",
                            "The Keryx notification service isn’t available.",
                        )
                        .into(),
                    }
                };
                record = false;
            }
            _ => {
                self.note = if self.preview {
                    l(
                        id,
                        "Pratinjau: aplikasi eksternal tidak dibuka.",
                        "Preview: external applications are not launched.",
                    )
                } else if let Some((p, args)) = cmd(a) {
                    match Command::new(p).args(args).stdin(Stdio::null()).spawn() {
                        Ok(mut child) => {
                            std::thread::spawn(move || {
                                let _ = child.wait();
                            });
                            l(id, "Aplikasi dibuka.", "Application started.")
                        }
                        Err(_) => unavailable,
                    }
                } else {
                    unavailable
                }
                .into();
                record = false;
            }
        }
        if record {
            if !matches!(a, Act::Art(_)) {
                self.note = if self.preview {
                    l(
                        self.p.id,
                        "Pratinjau: perubahan hanya untuk jendela ini.",
                        "Preview: changes apply only to this window.",
                    )
                } else {
                    l(
                        self.p.id,
                        "Pilihan diterapkan ke Pusat Kendali.",
                        "Changes applied to Control Center.",
                    )
                }
                .into();
            }
            if !self.preview && !self.path.as_ref().is_some_and(|f| save(f, &self.p).is_ok()) {
                self.note.push_str(l(
                    self.p.id,
                    " Tidak tersimpan ke disk.",
                    " Could not save preferences to disk.",
                ));
            }
        }
    }
    unsafe fn button(&mut self, row: P, text: &str, act: Act, active: bool) {
        let icon_only = matches!(
            act,
            Act::Home | Act::Style | Act::Paper | Act::Music | Act::Close
        );
        let b = gtk_button_new_with_label(c(if icon_only { "" } else { text }).as_ptr());
        if icon_only {
            gtk_widget_set_tooltip_text(b, c(text).as_ptr());
            class(b, "rail-icon");
        }
        let icon = glyph(
            act,
            if active {
                "#251c13"
            } else if self.p.contrast {
                "#ffe596"
            } else {
                self.p.art.gold()
            },
        );
        if !icon.is_null() {
            gtk_button_set_image(b, icon);
            gtk_button_set_always_show_image(b, 1)
        }
        if matches!(
            act,
            Act::Panel(_) | Act::Audio | Act::Network | Act::Monitor | Act::Terminal
        ) {
            gtk_button_set_image_position(b, 2);
        }
        if let Act::Art(a) = act {
            class(b, a.slug());
            gtk_widget_set_halign(gtk_bin_get_child(b), 1);
            if a == self.p.art {
                class(b, "selected")
            }
        }
        let hook = Box::new(Hook { app: self, act });
        g_signal_connect_data(
            b,
            c("clicked").as_ptr(),
            clicked as *const () as P,
            Box::into_raw(hook).cast(),
            drop_hook as *const () as P,
            0,
        );
        if active {
            gtk_widget_set_sensitive(b, 0);
        }
        if icon_only {
            gtk_widget_set_size_request(b, 44, 44);
            pack(row, b);
        } else {
            gtk_box_pack_start(row, b, 1, 1, 0)
        }
    }
    unsafe fn row(&mut self, parent: P, opts: &[(&str, Act, bool)]) {
        let r = gtk_box_new(0, 6);
        for (t, a, sel) in opts {
            self.button(r, t, *a, *sel)
        }
        pack(parent, r)
    }
    unsafe fn collapse(&mut self) {
        if self.timer != 0 {
            g_source_remove(self.timer);
            self.timer = 0;
        }
        if !self.view.is_null() {
            gtk_widget_destroy(self.view);
            self.view = NIL;
        }
        self.expanded = false;
        island::theme(self.css, &self.p, false);
        gtk_window_resize(gtk_widget_get_toplevel(self.win), 1, 1);
    }
    unsafe fn draw(&mut self) {
        self.collapse();
        self.expanded = true;
        island::theme(self.css, &self.p, true);
        let frame = gtk_box_new(0, 14);
        self.view = frame;
        pack(self.win, frame);
        gtk_container_set_border_width(frame, 12);
        let nav = gtk_box_new(1, 5);
        class(nav, "rail");
        pack(frame, nav);
        let i = self.p.id;
        for (name, act) in [
            (l(i, "Ringkasan", "Overview"), Act::Home),
            (l(i, "Tampilan", "Appearance"), Act::Style),
            ("Wallpaper", Act::Paper),
            (l(i, "Musik", "Music"), Act::Music),
            (l(i, "Tutup", "Close"), Act::Close),
        ] {
            self.button(
                nav,
                name,
                act,
                std::mem::discriminant(&self.tab) == std::mem::discriminant(&act),
            );
        }
        let b = gtk_box_new(1, 9);
        gtk_widget_set_size_request(b, 560, -1);
        gtk_box_pack_start(frame, b, 1, 1, 0);
        let section = match self.tab {
            Act::Home => l(i, "Ringkasan", "Overview"),
            Act::Music => l(i, "Musik", "Music"),
            Act::Paper => "Wallpaper",
            _ => l(i, "Tampilan", "Appearance"),
        };
        label(b, section, "title");
        match self.tab {
            Act::Home => {
                let middle = gtk_box_new(0, 12);
                pack(b, middle);
                let scene = gtk_box_new(1, 0);
                class(scene, "scene");
                gtk_container_set_border_width(scene, 0);
                gtk_widget_set_size_request(scene, 370, 190);
                gtk_box_pack_start(middle, scene, 1, 1, 0);
                let inside = gtk_box_new(1, 0);
                gtk_container_set_border_width(inside, 22);
                pack(scene, inside);
                label(inside, "KERYX", "eyebrow");
                let time = gtk_label_new(NIL.cast());
                class(time, "time");
                gtk_label_set_xalign(time, 0.);
                pack(inside, time);
                clock(time);
                self.timer = g_timeout_add_seconds(5, clock, time);
                let dt = g_date_time_new_now_local();
                if !dt.is_null() {
                    let month = g_date_time_get_month(dt) as usize;
                    let names = if i {
                        [
                            "Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt",
                            "Nov", "Des",
                        ]
                    } else {
                        [
                            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct",
                            "Nov", "Dec",
                        ]
                    };
                    label(
                        inside,
                        &format!(
                            "{} {} {}",
                            g_date_time_get_day_of_month(dt),
                            names[month - 1],
                            g_date_time_get_year(dt)
                        ),
                        "day",
                    );
                    g_date_time_unref(dt);
                }
                let quick = gtk_box_new(1, 9);
                class(quick, "quick");
                gtk_box_set_homogeneous(quick, 1);
                gtk_box_pack_start(middle, quick, 1, 1, 0);
                for pair in [
                    [
                        ("Wi-Fi", Act::Network),
                        ("Bluetooth", Act::Panel(1)),
                        ("Audio", Act::Audio),
                    ],
                    [
                        (l(i, "Baterai", "Battery"), Act::Panel(3)),
                        ("LAN", Act::Panel(4)),
                        (l(i, "Layar", "Display"), Act::Panel(5)),
                    ],
                ] {
                    let row = gtk_box_new(0, 9);
                    gtk_box_set_homogeneous(row, 1);
                    gtk_box_pack_start(quick, row, 1, 1, 0);
                    for (name, act) in pair {
                        self.button(row, name, act, false);
                    }
                }
            }
            Act::Style => {
                let scene = gtk_box_new(1, 0);
                class(scene, "scene");
                gtk_widget_set_size_request(scene, -1, 122);
                pack(b, scene);
                let sample = gtk_box_new(1, 3);
                gtk_container_set_border_width(sample, 15);
                pack(scene, sample);
                let pane = gtk_box_new(1, 4);
                class(pane, "sample");
                gtk_widget_set_halign(pane, 1);
                pack(sample, pane);
                label(pane, "KERYX", "eyebrow");
                label(pane, &format!("{} px", self.p.radius), "day");
                let grid = gtk_box_new(1, 6);
                pack(b, grid);
                for group in [
                    [
                        (l(i, "Solid", "Solid"), Finish::Matte),
                        (l(i, "Transparan", "Transparent"), Finish::Glass),
                        ("Glass", Finish::Frost),
                    ],
                    [
                        ("Blur", Finish::Blur),
                        ("Liquid Glass", Finish::Liquid),
                        (l(i, "Hemat", "Lite"), Finish::Lite),
                    ],
                ] {
                    let row = gtk_box_new(0, 6);
                    gtk_box_set_homogeneous(row, 1);
                    pack(grid, row);
                    for (name, mode) in group {
                        self.button(row, name, Act::Surface(mode), self.p.finish == mode);
                    }
                }
                let hint = if self.p.contrast {
                    l(
                        i,
                        "Kontras tinggi memakai latar solid.",
                        "High contrast forces a solid background.",
                    )
                } else {
                    match self.p.finish {
                        Finish::Lite => l(
                            i,
                            "Tanpa gambar pratinjau. Animasi niri dimatikan di profil Keryx.",
                            "No thumbnails. Keryx disables niri animations.",
                        ),
                        Finish::Liquid | Finish::Blur
                            if self.preview
                                || env::var_os("NIRI_SOCKET").is_none()
                                || !self
                                    .path
                                    .as_ref()
                                    .and_then(|f| f.parent()?.parent())
                                    .is_some_and(|d| {
                                        fs::read_to_string(d.join("niri/keryx.kdl"))
                                            .is_ok_and(|s| s.contains("blur true"))
                                    }) =>
                        {
                            l(
                                i,
                                "Blur tidak terkonfirmasi. Hanya efek transparansi lokal.",
                                "Blur unconfirmed. Local transparency only.",
                            )
                        }
                        Finish::Liquid => l(
                            i,
                            "Pantulan tepi dengan permintaan blur niri, tanpa pembiasan optik.",
                            "Edge highlights with niri blur requested. No optical refraction.",
                        ),
                        Finish::Blur => l(
                            i,
                            "Blur wallpaper diminta dari niri. Hasil bergantung pada GPU.",
                            "Wallpaper blur requested from niri. GPU support required.",
                        ),
                        Finish::Frost => l(
                            i,
                            "Kaca bergradasi dengan garis cahaya, tanpa blur.",
                            "Tinted glass with highlights, no blur.",
                        ),
                        Finish::Glass => l(
                            i,
                            "Latar tembus pandang, tanpa blur.",
                            "Translucent background without blur.",
                        ),
                        _ => l(
                            i,
                            "Latar pekat tanpa efek transparansi.",
                            "Opaque background without transparency.",
                        ),
                    }
                };
                label(b, hint, "muted");
                label(
                    b,
                    l(
                        i,
                        "Sudut panel dan jendela niri",
                        "Panel and niri window corners",
                    ),
                    "section",
                );
                let row = gtk_box_new(0, 6);
                gtk_box_set_homogeneous(row, 1);
                pack(b, row);
                for (name, r) in [
                    (l(i, "Siku  ·  0 px", "Square  ·  0 px"), 0),
                    (l(i, "Halus  ·  10 px", "Soft  ·  10 px"), 10),
                    (l(i, "Bulat  ·  22 px", "Round  ·  22 px"), 22),
                ] {
                    self.button(row, name, Act::Radius(r), self.p.radius == r);
                }
                label(b, l(i, "Lanjutan", "Advanced"), "section");
                let adv = gtk_box_new(1, 5);
                pack(b, adv);
                let trans = gtk_box_new(0, 6);
                pack(adv, trans);
                let minus = gtk_button_new_with_label(c("−10%").as_ptr());
                let plus = gtk_button_new_with_label(c("+10%").as_ptr());
                gtk_widget_set_sensitive(minus, (self.p.alpha > 0) as i32);
                gtk_widget_set_sensitive(plus, (self.p.alpha < 100) as i32);
                g_signal_connect_data(
                    minus,
                    c("clicked").as_ptr(),
                    clicked as P,
                    Box::into_raw(Box::new(Hook {
                        app: self as *mut App,
                        act: Act::Alpha(self.p.alpha.saturating_sub(10)),
                    })) as P,
                    drop_hook as P,
                    0,
                );
                g_signal_connect_data(
                    plus,
                    c("clicked").as_ptr(),
                    clicked as P,
                    Box::into_raw(Box::new(Hook {
                        app: self as *mut App,
                        act: Act::Alpha((self.p.alpha + 10).min(100)),
                    })) as P,
                    drop_hook as P,
                    0,
                );
                pack(trans, minus);
                let aval = gtk_label_new(c(&format!("{}%", self.p.alpha)).as_ptr());
                gtk_label_set_xalign(aval, 0.5);
                gtk_box_pack_start(trans, aval, 1, 1, 0);
                pack(trans, plus);
                self.button(
                    adv,
                    l(
                        i,
                        "Blur jendela aplikasi & terminal",
                        "Blur app & terminal windows",
                    ),
                    Act::BlurApps,
                    self.p.blur_apps,
                );
                let note = gtk_label_new(c(l(i, "Transparansi memengaruhi semua jendela Keryx. Blur terminal butuh kompositor & GPU; hasil bergantung perangkat.", "Transparency affects all Keryx windows. Terminal blur needs a compositor & GPU; results depend on hardware.")).as_ptr());
                class(note, "muted");
                gtk_label_set_line_wrap(note, 1);
                gtk_label_set_xalign(note, 0.);
                pack(adv, note);
                let memory = gtk_box_new(0, 6);
                pack(b, memory);
                label(memory, l(i, "Memori", "Memory"), "section");
                self.button(
                    memory,
                    l(i, "Ikon saja", "Icon only"),
                    Act::RamPercent(false),
                    !self.p.ram_percent,
                );
                self.button(
                    memory,
                    l(i, "Ikon + %", "Icon + %"),
                    Act::RamPercent(true),
                    self.p.ram_percent,
                );
            }
            Act::Paper => {
                let scene = gtk_box_new(1, 0);
                class(scene, "scene");
                gtk_widget_set_size_request(scene, -1, 174);
                pack(b, scene);
                let gallery = gtk_box_new(0, 6);
                class(gallery, "gallery");
                gtk_box_set_homogeneous(gallery, 1);
                pack(b, gallery);
                for (name, art) in [
                    ("Akropolis", Art::Akropolis),
                    ("Talaria", Art::Talaria),
                    ("Nox", Art::Nox),
                ] {
                    self.button(gallery, name, Act::Art(art), false);
                }
            }
            Act::Music => {
                self.media.render(b, i);
                if !self.media.text.is_empty() && !self.preview {
                    self.lyrics.mount(
                        b,
                        &self.media.text,
                        self.media.song.as_deref(),
                        self.p.lyrics_online,
                    );
                    let line = gtk_box_new(0, 4);
                    class(line, "lyrics-choice");
                    pack(b, line);
                    self.button(
                        line,
                        if self.p.lyrics_online {
                            "Matikan pencarian otomatis LRCLIB"
                        } else {
                            "Izinkan pencarian otomatis · kirim judul & artis ke LRCLIB"
                        },
                        Act::LyricsOnline,
                        false,
                    );
                }
            }
            _ => {}
        }
        if matches!(self.tab, Act::Home) {
            self.row(
                b,
                &[
                    ("Terminal", Act::Terminal, false),
                    (l(i, "Kinerja", "Resources"), Act::Monitor, false),
                    (
                        l(i, "Semua pengaturan", "All settings"),
                        Act::Preferences,
                        false,
                    ),
                ],
            );
            self.row(
                b,
                &[
                    (l(i, "Berkas", "Files"), Act::Files, false),
                    (
                        l(i, "Kontras tinggi", "High contrast"),
                        Act::Contrast,
                        false,
                    ),
                    (l(i, "English", "Indonesia"), Act::Lang, false),
                ],
            );
        }
        if !self.note.is_empty() {
            label(b, &self.note, "muted");
        }
        gtk_widget_show_all(frame);
        gtk_window_resize(gtk_widget_get_toplevel(self.win), 1, 1);
    }
}
fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    let preview = args.iter().any(|s| s == "--preview");
    let welcome = args.iter().any(|s| s == "--welcome");
    if args.iter().any(|s| {
        !matches!(
            s.as_str(),
            "--wifi"
                | "--bluetooth"
                | "--volume"
                | "--battery"
                | "--display"
                | "--lan"
                | "--preferences"
                | "--tasks"
                | "--appearance"
                | "--history"
                | "--island"
                | "--preview"
                | "--welcome"
                | "--settings"
                | "--go"
                | "--keys"
                | "--menu"
                | "--help"
                | "--check"
                | "--css"
        )
    }) {
        eprintln!("Unknown argument. Try --help.");
        std::process::exit(2)
    }
    if args.iter().any(|s| s == "--help") {
        println!("keryx-shell [--wifi|--bluetooth|--volume|--battery|--lan|--display|--preferences|--tasks|--appearance|--island|--history|--settings|--go|--keys|--menu|--welcome] [--preview]\n--preview  isolated UI; no disk writes, external launches or notification reads\n--check    read-only diagnostic without a display\n--css      print default theme stylesheet");
        return;
    }
    if args.iter().any(|s| s == "--css") {
        println!("{}", Pref::default().css());
        return;
    }
    if args.iter().any(|s| s == "--check") {
        for a in [
            Act::Network,
            Act::Audio,
            Act::Monitor,
            Act::Terminal,
            Act::Files,
        ] {
            println!(
                "{a:?}: {}",
                cmd(a)
                    .map(|(p, _)| p.display().to_string())
                    .unwrap_or_else(|| "unavailable".into())
            )
        }
        return;
    }
    let path = if preview { None } else { location() };
    let p = path
        .as_ref()
        .and_then(|f| fs::read_to_string(f).ok())
        .map(|s| Pref::parse(&s))
        .unwrap_or_default();
    if let Some(i) = [
        "--wifi",
        "--bluetooth",
        "--volume",
        "--battery",
        "--lan",
        "--display",
    ]
    .iter()
    .position(|arg| args.iter().any(|v| v == arg))
    {
        if !preview && !island::request(4 + i as u8) {
            eprintln!("Keryx: bilah status tidak berjalan");
            std::process::exit(1);
        }
        return;
    }
    if !preview
        && !args.iter().any(|s| {
            matches!(
                s.as_str(),
                "--island" | "--go" | "--keys" | "--menu" | "--tasks" | "--preferences"
            )
        })
    {
        let op = if args.iter().any(|s| s == "--appearance") {
            2
        } else if args.iter().any(|s| s == "--history") {
            1
        } else {
            0
        };
        if island::request(op) {
            return;
        }
    }
    if welcome && p.welcomed {
        return;
    }
    unsafe {
        if gtk_init_check(NIL, NIL) == 0 {
            eprintln!("Keryx: no graphical display. Use --check for an offline diagnostic.");
            std::process::exit(1)
        }
        let win = gtk_window_new(0);
        let screen = gdk_screen_get_default();
        let visual = gdk_screen_get_rgba_visual(screen);
        if !visual.is_null() {
            gtk_widget_set_visual(win, visual)
        }
        class(win, "keryx");
        gtk_window_set_default_size(win, 490, 650);
        gtk_window_set_position(win, 1);
        gtk_window_set_title(win, c("Keryx · Control Center").as_ptr());
        let css = gtk_css_provider_new();
        gtk_style_context_add_provider_for_screen(screen, css, 710);
        if args.iter().any(|s| s == "--tasks" || s == "--preferences") {
            tasks::show(win, css, preview);
            return;
        }
        let app = Box::new(App {
            win,
            view: NIL,
            css,
            p,
            path,
            timer: 0,
            media: Default::default(),
            lyrics: Default::default(),
            expanded: false,
            tab: if args.iter().any(|s| s == "--appearance") {
                Act::Style
            } else if args.iter().any(|s| s == "--history") {
                Act::History
            } else {
                Act::Home
            },
            note: String::new(),
            preview,
        });
        g_signal_connect_data(
            win,
            c("destroy").as_ptr(),
            quit as *const () as P,
            NIL,
            NIL,
            0,
        );
        if args
            .iter()
            .any(|s| matches!(s.as_str(), "--go" | "--keys" | "--menu"))
        {
            gtk_css_provider_load_from_data(
                css,
                c(&(app.p.css() + include_str!("launcher.css"))).as_ptr(),
                -1,
                NIL,
            );
            menu::show(win, app.p.id, preview);
            g_object_unref(css);
            return;
        }
        let startup = !args.iter().any(|s| s == "--island");
        island::run(win, css, app, startup);
    }
}
