mod notify;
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
    Intro,
    Matte,
    Glass,
    Lite,
    Contrast,
    Art(Art),
    Network,
    Audio,
    Monitor,
    Terminal,
    Files,
    History,
    Dnd,
}
struct App {
    win: P,
    view: P,
    css: P,
    p: Pref,
    path: Option<PathBuf>,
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
        Act::Network => "M3 16a12 12 0 0 1 18-8 M7 18a8 8 0 0 1 13-5 M11 20a4 4 0 0 1 8-2",
        Act::Audio => "M3 9h4l5-4v14l-5-4H3z M16 9q4 3 0 6 M18 5q7 7 0 14",
        Act::Monitor => "M3 17V6h18v11H3z M7 12h2l2-3 3 6 2-3h2 M9 21h6",
        Act::Terminal => "M3 5h18v14H3z M6 9l3 3-3 3 M12 15h5",
        Act::Files => "M3 7h6l2 2h10l-2 10H3z M4 7V5h6l2 2h7",
        Act::History => "M5 17h14l-2-3v-3a5 5 0 0 0-10 0v3z M10 20q2 2 4 0",
        Act::Dnd => "M18 17a8 8 0 0 1-11-11 8 8 0 1 0 11 11",
        _ => return NIL,
    };
    let image=format!("<svg xmlns='http://www.w3.org/2000/svg' width='17' height='17' viewBox='0 0 24 24'><path d='{path}' fill='none' stroke='{tint}' stroke-linecap='round' stroke-linejoin='round' stroke-width='1.6'/></svg>");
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
        Act::Monitor => {
            let term = exe("alacritty").or_else(|| exe("foot"))?;
            let args = if exe("btop").is_some() {
                vec!["-e", "/usr/bin/btop"]
            } else {
                return None;
            };
            if !Path::new(args[1]).is_file() {
                return None;
            }
            return Some((term, args));
        }
        _ => return None,
    };
    choices
        .iter()
        .find_map(|(n, args)| exe(n).map(|p| (p, args.to_vec())))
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
            Act::Intro => self.p.welcomed = true,
            Act::Matte => self.p.finish = Finish::Matte,
            Act::Glass => self.p.finish = Finish::Glass,
            Act::Lite => self.p.finish = Finish::Lite,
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
            Act::History => {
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
            Act::Dnd => {
                self.note = if self.preview {
                    l(
                        id,
                        "Pratinjau: notifikasi tidak diubah.",
                        "Preview: notifications are unchanged.",
                    )
                } else {
                    match notify::dnd().and_then(|b| notify::set_dnd(!b).map(|_| !b)) {
                        Ok(true) => l(id, "Jangan ganggu aktif.", "Do not disturb is on."),
                        Ok(false) => l(id, "Jangan ganggu nonaktif.", "Do not disturb is off."),
                        Err(_) => unavailable,
                    }
                }
                .into();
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
        let b = gtk_button_new_with_label(c(text).as_ptr());
        let icon = glyph(
            act,
            if self.p.contrast {
                "#ffe596"
            } else {
                self.p.art.gold()
            },
        );
        if !icon.is_null() {
            gtk_button_set_image(b, icon);
            gtk_button_set_always_show_image(b, 1)
        }
        if let Act::Art(a) = act {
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
            gtk_widget_set_tooltip_text(
                b,
                c(l(self.p.id, "Sedang dipilih", "Currently selected")).as_ptr(),
            );
        }
        gtk_box_pack_start(row, b, 1, 1, 0)
    }
    unsafe fn row(&mut self, parent: P, opts: &[(&str, Act, bool)]) {
        let r = gtk_box_new(0, 6);
        for (t, a, sel) in opts {
            self.button(r, t, *a, *sel)
        }
        pack(parent, r)
    }
    unsafe fn draw(&mut self) {
        if !self.view.is_null() {
            gtk_widget_destroy(self.view);
        }
        let css = c(&self.p.css());
        gtk_css_provider_load_from_data(self.css, css.as_ptr(), -1, NIL);
        let sc = gtk_scrolled_window_new(NIL, NIL);
        gtk_scrolled_window_set_policy(sc, 2, 1);
        gtk_container_add(self.win, sc);
        self.view = sc;
        let b = gtk_box_new(1, 7);
        gtk_container_set_border_width(b, 20);
        gtk_container_add(sc, b);
        let i = self.p.id;
        label(b, "K E R Y X     /     02", "eyebrow");
        label(b, l(i, "Pusat Kendali", "Control Center"), "title");
        if !self.p.welcomed {
            label(b,l(i,"Baru di sini? Mulai dengan memilih tampilan. Pengaturan ini tidak mengubah file pribadi.","New here? Start with a look you like. These controls won’t change your personal files."),"muted");
            self.row(
                b,
                &[
                    (l(i, "Mengerti", "Got it"), Act::Intro, false),
                    (l(i, "Use English", "Bahasa Indonesia"), Act::Lang, false),
                ],
            );
        } else {
            self.row(
                b,
                &[(l(i, "Use English", "Bahasa Indonesia"), Act::Lang, false)],
            );
        }
        label(b, l(i, "Tampilan", "Appearance"), "section");
        label(b,l(i,"Tampilan jendela ini. Mode transparan memerlukan dukungan compositor; tanpa efek blur.","Styles this window. Transparency requires compositor support; no simulated blur."),"muted");
        self.row(
            b,
            &[
                (
                    l(i, "Padat", "Solid"),
                    Act::Matte,
                    self.p.finish == Finish::Matte,
                ),
                (
                    l(i, "Transparan", "Transparent"),
                    Act::Glass,
                    self.p.finish == Finish::Glass,
                ),
                (
                    l(i, "Ringan", "Lite"),
                    Act::Lite,
                    self.p.finish == Finish::Lite,
                ),
            ],
        );
        self.row(
            b,
            &[(
                if self.p.contrast {
                    l(i, "Kontras tinggi: aktif", "High contrast: on")
                } else {
                    l(i, "Kontras tinggi: nonaktif", "High contrast: off")
                },
                Act::Contrast,
                false,
            )],
        );
        label(
            b,
            l(i, "Wallpaper & warna aksen", "Wallpaper & accent"),
            "section",
        );
        self.row(
            b,
            &[
                ("Akropolis", Act::Art(Art::Akropolis), false),
                ("Talaria", Act::Art(Art::Talaria), false),
                ("Nox", Act::Art(Art::Nox), false),
            ],
        );
        label(b, l(i, "Aplikasi & perangkat", "Apps & devices"), "section");
        self.row(
            b,
            &[
                (l(i, "Jaringan", "Network"), Act::Network, false),
                (l(i, "Suara", "Audio"), Act::Audio, false),
                (
                    l(i, "Monitor sistem", "System monitor"),
                    Act::Monitor,
                    false,
                ),
            ],
        );
        self.row(
            b,
            &[
                ("Terminal", Act::Terminal, false),
                (l(i, "Berkas", "Files"), Act::Files, false),
            ],
        );
        label(b, l(i, "Notifikasi", "Notifications"), "section");
        self.row(
            b,
            &[
                (
                    l(i, "Riwayat terbaru", "Recent alerts"),
                    Act::History,
                    false,
                ),
                (
                    l(i, "Ubah Jangan Ganggu", "Toggle do not disturb"),
                    Act::Dnd,
                    false,
                ),
            ],
        );
        if !self.note.is_empty() {
            label(b, &self.note, "muted")
        }
        gtk_widget_show_all(self.win);
    }
}
fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    let preview = args.iter().any(|s| s == "--preview");
    let welcome = args.iter().any(|s| s == "--welcome");
    if args.iter().any(|s| {
        !matches!(
            s.as_str(),
            "--preview" | "--welcome" | "--settings" | "--menu" | "--help" | "--check" | "--css"
        )
    }) {
        eprintln!("Unknown argument. Try --help.");
        std::process::exit(2)
    }
    if args.iter().any(|s| s == "--help") {
        println!("keryx-shell [--settings|--menu|--welcome] [--preview]\n--preview  isolated UI; no disk writes, external launches or notification reads\n--check    read-only diagnostic without a display\n--css      print default theme stylesheet");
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
        let mut app = Box::new(App {
            win,
            view: NIL,
            css,
            p,
            path,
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
        app.draw();
        gtk_main();
        g_object_unref(css);
    }
}
