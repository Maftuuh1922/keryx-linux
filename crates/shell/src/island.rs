//! One Wayland layer surface. Never interpret a notification or track as a command.
use super::*;
use std::{
    ffi::CStr,
    sync::mpsc,
    time::{Duration, Instant},
};
extern "C" {
    fn gtk_widget_set_valign(widget: P, align: i32);
    fn gtk_layer_is_supported() -> i32;
    fn gtk_layer_init_for_window(w: P);
    fn gtk_layer_set_layer(w: P, layer: i32);
    fn gtk_layer_set_anchor(w: P, edge: i32, on: i32);
    fn gtk_layer_set_exclusive_zone(w: P, n: i32);
    fn gtk_layer_set_margin(w: P, edge: i32, n: i32);
    fn gtk_layer_set_namespace(w: P, name: *const c_char);
    fn gtk_window_set_resizable(w: P, on: i32);
    fn gtk_box_set_center_widget(b: P, w: P);
    fn gtk_label_set_ellipsize(w: P, mode: i32);
    fn gtk_revealer_new() -> P;
    fn gtk_revealer_get_reveal_child(w: P) -> i32;
    fn gtk_revealer_get_child_revealed(w: P) -> i32;
    fn gtk_revealer_set_reveal_child(w: P, on: i32);
    fn gtk_revealer_set_transition_type(w: P, kind: i32);
    fn gtk_revealer_set_transition_duration(w: P, ms: u32);
    fn gtk_widget_set_visible(w: P, on: i32);
    fn g_bus_get_sync(bus: i32, cancel: P, err: P) -> P;
    fn g_dbus_connection_signal_subscribe(
        bus: P,
        sender: *const c_char,
        iface: *const c_char,
        member: *const c_char,
        path: *const c_char,
        arg0: *const c_char,
        flags: i32,
        callback: unsafe extern "C" fn(P, P, P, P, P, P, P),
        data: P,
        free: P,
    ) -> u32;
    fn g_timeout_add(ms: u32, cb: unsafe extern "C" fn(P) -> i32, data: P) -> u32;
}
fn track(line: &str) -> Option<(bool, String)> {
    let mut fields = line.trim().splitn(3, '|');
    let playing = match fields.next()? {
        "Playing" => true,
        "Paused" => false,
        _ => return None,
    };
    let artist = fields.next()?.trim();
    let title = fields.next()?.trim();
    let text = [title, artist]
        .into_iter()
        .filter(|v| !v.is_empty())
        .collect::<Vec<_>>()
        .join(" · ");
    Some((
        playing,
        if text.is_empty() {
            "Media".into()
        } else {
            text.split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .chars()
                .take(120)
                .collect()
        },
    ))
}
use std::os::unix::net::UnixDatagram;
fn socket_path() -> Option<PathBuf> {
    let dir = PathBuf::from(env::var_os("XDG_RUNTIME_DIR")?);
    let display = env::var("WAYLAND_DISPLAY").ok()?;
    if !dir.is_absolute() || display.contains('/') {
        return None;
    }
    Some(dir.join(format!("keryx-{display}.sock")))
}
pub fn request(op: u8) -> bool {
    socket_path().is_some_and(|p| {
        UnixDatagram::unbound()
            .and_then(|s| s.send_to(&[op], p))
            .is_ok()
    })
}
fn local_uri(uri: &str) -> Option<PathBuf> {
    let src = uri.strip_prefix("file://")?;
    if !src.starts_with('/') {
        return None;
    }
    let mut bytes = src.bytes();
    let mut v = Vec::new();
    while let Some(b) = bytes.next() {
        v.push(if b == b'%' {
            ((bytes.next()? as char).to_digit(16)? * 16 + (bytes.next()? as char).to_digit(16)?)
                as u8
        } else {
            b
        })
    }
    let path = PathBuf::from(String::from_utf8(v).ok()?);
    if path
        .components()
        .any(|p| p == std::path::Component::ParentDir)
    {
        None
    } else {
        Some(path)
    }
}
#[derive(Default, Clone, PartialEq)]
pub struct Media {
    playing: bool,
    pub text: String,
    pub song: Option<PathBuf>,
    art: Option<PathBuf>,
}
fn metadata(line: &str) -> Option<Media> {
    let mut parts = line.trim_end().splitn(3, '\t');
    let image = local_uri(parts.next()?);
    let song = local_uri(parts.next()?);
    let (playing, text) = track(parts.next()?)?;
    let art = image
        .into_iter()
        .chain(
            song.as_ref()
                .and_then(|p| Some(p.parent()?.join("cover.jpg"))),
        )
        .find(|p| fs::symlink_metadata(p).is_ok_and(|m| m.is_file() && m.len() < 8_000_000));
    Some(Media {
        playing,
        text,
        art,
        song,
    })
}
extern "C" {
    fn gdk_pixbuf_new_from_file_at_scale(
        path: *const c_char,
        w: i32,
        h: i32,
        aspect: i32,
        err: P,
    ) -> P;
    fn gtk_image_set_from_pixbuf(widget: P, data: P);
    fn gtk_image_new() -> P;

}
impl Media {
    unsafe fn picture(&self, widget: P, size: i32) {
        let mut pix = NIL;
        if let Some(p) = &self.art {
            if let Ok(mut f) = fs::File::open(p) {
                use std::io::Read;
                let mut sig = [0; 8];
                if f.read_exact(&mut sig).is_ok()
                    && (sig.starts_with(&[255, 216, 255]) || sig.starts_with(b"\x89PNG"))
                {
                    pix = gdk_pixbuf_new_from_file_at_scale(
                        c(&p.to_string_lossy()).as_ptr(),
                        size,
                        size,
                        0,
                        NIL,
                    );
                }
            }
        }
        if !pix.is_null() {
            pix = lyrics::circle(pix);
        }
        gtk_image_set_from_pixbuf(widget, pix);
        if !pix.is_null() {
            g_object_unref(pix);
        }
    }
    pub unsafe fn render(&self, b: P, i: bool) {
        if self.text.is_empty() {
            label(b, l(i, "Belum ada pemutaran", "No playback"), "muted");
            return;
        }
        let row = gtk_box_new(0, 22);
        pack(b, row);
        let sleeve = gtk_box_new(1, 0);
        class(sleeve, if self.playing { "pulse" } else { "still" });
        pack(row, sleeve);
        let pic = gtk_image_new();
        self.picture(pic, 148);
        gtk_widget_set_size_request(pic, 148, 148);
        pack(sleeve, pic);
        let meta = gtk_box_new(1, 10);
        gtk_box_pack_start(row, meta, 1, 1, 0);
        let (song, artist) = self.text.split_once(" · ").unwrap_or((&self.text, ""));
        label(
            meta,
            if self.playing {
                l(i, "Sedang diputar", "Now playing")
            } else {
                l(i, "Dijeda", "Paused")
            },
            "eyebrow",
        );
        label(meta, &song.chars().take(25).collect::<String>(), "title");
        label(meta, &artist.chars().take(35).collect::<String>(), "muted");
        let controls = gtk_box_new(0, 6);
        pack(meta, controls);
        for (n, tip, action) in [
            ("│◀", "Sebelumnya", 0usize),
            (if self.playing { "Ⅱ" } else { "▶" }, "Putar / jeda", 1),
            ("▶│", "Berikutnya", 2),
        ] {
            let btn = button(controls, n, tip);
            g_signal_connect_data(
                btn,
                c("clicked").as_ptr(),
                transport as P,
                action as P,
                NIL,
                0,
            );
        }
    }
}
unsafe extern "C" fn transport(_: P, op: P) {
    let n = op as usize;
    if n < 3 {
        std::thread::spawn(move || {
            let _ = Command::new("playerctl")
                .arg(["previous", "play-pause", "next"][n])
                .status();
        });
    }
}
pub unsafe fn theme(css: P, p: &Pref, expanded: bool) {
    let mut style = if expanded {
        p.css().replace("window.keryx", ".island")
    } else {
        String::new()
    };
    style.push_str(&include_str!("island.css").replace("@tint", p.art.gold()));
    if !expanded {
        style.push_str(".island {background:#121110;}");
    }
    if p.finish == Finish::Lite {
        style.push_str(".pulse {animation:none;}");
    }
    gtk_css_provider_load_from_data(
        css,
        c(&style.replace("@curve", &format!("{}px", p.radius))).as_ptr(),
        -1,
        NIL,
    );
}

struct Island {
    tray: Option<Box<status::Tray>>,
    app: Box<App>,
    socket: Option<UnixDatagram>,
    pic: P,
    open: bool,
    until: Option<Instant>,
    reveal: P,
    messages: P,
    music: P,
    title: P,
    play: P,
    bell: P,
    dnd: P,
    dirty: bool,
    scan: bool,
    pending: Option<mpsc::Receiver<Option<Media>>>,
}
impl Island {
    unsafe fn toggle(&mut self, op: u8) {
        if let Some(t) = self.tray.as_mut() {
            t.close();
        }
        self.until = None;
        if op == 1 {
            self.app.collapse();
            self.open = !self.open;
        } else {
            self.open = false;
            let tab = match op {
                2 => Act::Style,
                3 => Act::Music,
                _ => Act::Home,
            };
            if self.app.expanded
                && std::mem::discriminant(&self.app.tab) == std::mem::discriminant(&tab)
            {
                self.app.collapse();
            } else {
                self.app.apply(tab);
                self.app.draw();
            }
        }
        self.dirty = true;
        self.update();
    }
    unsafe fn update(&mut self) {
        if self.dirty {
            self.dirty = false;
            let list = notify::history();
            let quiet = notify::dnd();
            if quiet != Ok(false) {
                self.until = None;
            }
            gtk_label_set_text(
                self.bell,
                c(&list
                    .as_ref()
                    .map(|v| {
                        if v.is_empty() {
                            String::new()
                        } else {
                            v.len().to_string()
                        }
                    })
                    .unwrap_or_default())
                .as_ptr(),
            );
            gtk_label_set_text(
                self.dnd,
                c(match quiet {
                    Ok(true) => "Jangan Ganggu: aktif",
                    Ok(false) => "Jangan Ganggu: mati",
                    Err(_) => "Layanan tidak aktif",
                })
                .as_ptr(),
            );
            gtk_label_set_text(
                self.messages,
                c(&match list {
                    Ok(v) if v.is_empty() => "Belum ada notifikasi".into(),
                    Ok(v) => v
                        .iter()
                        .take(if self.open { 4 } else { 1 })
                        .map(|s| s.chars().take(48).collect::<String>())
                        .collect::<Vec<_>>()
                        .join("\n"),
                    Err(_) => "Riwayat tidak tersedia".into(),
                })
                .as_ptr(),
            );
        }
        let active = (self.open || self.until.is_some()) as i32;
        let lite = matches!(self.app.p.finish, Finish::Lite);
        gtk_revealer_set_transition_duration(
            self.reveal,
            if lite {
                0
            } else if active == 1 {
                210
            } else {
                170
            },
        );
        if active == 1 {
            gtk_widget_set_visible(self.reveal, 1);
        }
        gtk_revealer_set_reveal_child(self.reveal, active);
        if active == 0 && (lite || gtk_revealer_get_child_revealed(self.reveal) == 0) {
            finish_reveal(self.reveal, NIL, NIL);
        }
        gtk_window_resize(gtk_widget_get_toplevel(self.reveal), 1, 1);
    }
}
unsafe extern "C" fn finish_reveal(reveal: P, _: P, _: P) {
    if gtk_revealer_get_reveal_child(reveal) == 0 && gtk_revealer_get_child_revealed(reveal) == 0 {
        // Only release the panel's width once the exit animation has settled.
        gtk_widget_set_visible(reveal, 0);
        gtk_window_resize(gtk_widget_get_toplevel(reveal), 1, 1);
    }
}
unsafe extern "C" fn event(_: P, _: P, path: P, _: P, member: P, _: P, data: P) {
    let state = &mut *data.cast::<Island>();
    if CStr::from_ptr(path.cast()).to_bytes() == b"/org/keryxlinux/Notifications" {
        state.dirty = true;
        if CStr::from_ptr(member.cast()).to_bytes() == b"Alert" && !state.open {
            state.until = Some(Instant::now() + Duration::from_secs(4));
        }
    } else {
        state.scan = true;
    }
}
unsafe extern "C" fn tick(data: P) -> i32 {
    let state = &mut *data.cast::<Island>();
    if state.app.expanded && matches!(state.app.tab, Act::Music) && !state.app.media.text.is_empty()
    {
        state.app.lyrics.tick(state.app.media.playing);
    }
    if let Some(t) = state.tray.as_mut() {
        t.tick(state.app.p.art);
    }
    let mut buf = [0; 2];
    if state
        .socket
        .as_ref()
        .is_some_and(|s| s.recv(&mut buf).ok() == Some(1))
        && buf[0] <= 9
    {
        if buf[0] < 4 {
            state.toggle(buf[0]);
        } else if let Some(t) = state.tray.as_mut() {
            state.app.collapse();
            state.open = false;
            state.dirty = true;
            t.open((buf[0] - 4) as usize);
        }
    }
    if state.until.is_some_and(|t| Instant::now() >= t) {
        state.until = None;
        state.dirty = true;
    }
    if state.dirty {
        state.update();
    }
    if let Some(rx) = &state.pending {
        if let Ok(info) = rx.try_recv() {
            state.pending = None;
            gtk_widget_set_visible(state.music, info.is_some() as i32);
            let media = info.unwrap_or_default();
            if media != state.app.media {
                media.picture(state.pic, 24);
                gtk_widget_set_visible(state.pic, media.art.is_some() as i32);
                state.app.media = media;
                if state.app.expanded && matches!(state.app.tab, Act::Music) {
                    state.app.draw();
                }
            }
            let playing = state.app.media.playing;
            let title = &state.app.media.text;
            {
                gtk_label_set_text(state.title, c(&title).as_ptr());
                gtk_label_set_text(state.play, c(if playing { "Ⅱ" } else { "▶" }).as_ptr());
            }
        }
    }
    if state.scan && state.pending.is_none() {
        state.scan = false;
        let (tx, rx) = mpsc::channel();
        state.pending = Some(rx);
        std::thread::spawn(move || {
            let result = Command::new("playerctl")
                .args([
                    "metadata",
                    "--format",
                    "{{mpris:artUrl}}\t{{xesam:url}}\t{{status}}|{{artist}}|{{title}}",
                ])
                .output()
                .ok()
                .filter(|o| o.status.success())
                .and_then(|o| metadata(&String::from_utf8_lossy(&o.stdout)));
            let _ = tx.send(result);
        });
    }
    1
}
unsafe extern "C" fn click(_: P, data: P) {
    let (ptr, op) = *data.cast::<(P, u8)>();
    let state = &mut *ptr.cast::<Island>();
    match op {
        0 => return state.toggle(1),
        6 => return state.toggle(0),
        7 => return state.toggle(3),
        1 => {
            if let Ok(old) = notify::dnd() {
                let _ = notify::set_dnd(!old);
            }
        }
        2 => {
            let _ = notify::clear_history();
        }
        3..=5 => {
            std::thread::spawn(move || {
                let _ = Command::new("playerctl")
                    .arg(["previous", "play-pause", "next"][(op - 3) as usize])
                    .status();
            });
            state.scan = true;
            return;
        }
        _ => return,
    }
    state.dirty = true;
    state.update();
}
unsafe fn button(row: P, name: &str, tip: &str) -> P {
    let b = gtk_button_new_with_label(c(name).as_ptr());
    gtk_widget_set_tooltip_text(b, c(tip).as_ptr());
    pack(row, b);
    b
}
pub(super) unsafe fn run(win: P, css: P, mut app: Box<App>, startup: bool) {
    if gtk_layer_is_supported() == 0 {
        eprintln!("Keryx: Wayland layer shell required");
        std::process::exit(1);
    }
    gtk_layer_init_for_window(win);
    gtk_layer_set_namespace(win, c("keryx-island").as_ptr());
    gtk_layer_set_layer(win, 3);
    gtk_layer_set_anchor(win, 2, 1);
    gtk_layer_set_margin(win, 2, 6);
    gtk_layer_set_exclusive_zone(win, -1);
    gtk_window_set_resizable(win, 1);
    gtk_window_set_default_size(win, 1, 1);
    theme(css, &app.p, false);
    let base = gtk_box_new(1, 0);
    class(base, "island");
    gtk_container_add(win, base);
    let head = gtk_box_new(0, 4);
    pack(base, head);
    class(head, "head");
    let row = gtk_box_new(0, 3);
    gtk_box_set_center_widget(head, row);
    let time = button(row, "", "Pusat Kendali");
    let now = gtk_bin_get_child(time);
    clock(now);
    g_timeout_add_seconds(5, clock, now);
    let bell = button(row, "", "Riwayat notifikasi");
    let count = gtk_bin_get_child(bell);
    let icon = glyph(Act::History, "#f3c17f");
    if !icon.is_null() {
        gtk_button_set_image(bell, icon);
        gtk_button_set_always_show_image(bell, 1);
    }
    let music = gtk_box_new(0, 1);
    pack(row, music);
    let pic = gtk_image_new();
    class(pic, "mini-cover");
    gtk_widget_set_valign(pic, 3); // GTK_ALIGN_CENTER
    pack(music, pic);
    let title = gtk_label_new(NIL.cast());
    gtk_label_set_max_width_chars(title, 20);
    gtk_label_set_ellipsize(title, 3);
    class(title, "song");
    let song = button(music, "", "Musik");
    gtk_widget_destroy(gtk_bin_get_child(song));
    gtk_container_add(song, title);
    let prev = button(music, "◀│", "Sebelumnya");
    let play = button(music, "▶", "Putar / jeda");
    let next = button(music, "│▶", "Berikutnya");
    let reveal = gtk_revealer_new();
    gtk_revealer_set_transition_type(reveal, 5); // GTK_REVEALER_TRANSITION_TYPE_SLIDE_DOWN
    g_signal_connect_data(
        reveal,
        c("notify::child-revealed").as_ptr(),
        finish_reveal as P,
        NIL,
        NIL,
        0,
    );
    pack(base, reveal);
    let content = gtk_box_new(1, 10);
    gtk_container_add(reveal, content);
    gtk_container_set_border_width(content, 12);
    let messages = gtk_label_new(NIL.cast());
    gtk_label_set_line_wrap(messages, 1);
    gtk_label_set_max_width_chars(messages, 44);
    gtk_label_set_xalign(messages, 0.);
    let inbox = gtk_box_new(0, 12);
    class(inbox, "inbox");
    pack(content, inbox);
    let mark = status::etch::stamp("bell", app.p.art.gold(), 22);
    if !mark.is_null() {
        pack(inbox, mark);
    }
    pack(inbox, messages);
    let actions = gtk_box_new(0, 8);
    class(actions, "actions");
    pack(content, actions);
    let quiet = button(actions, "Jangan Ganggu", "Ubah Jangan Ganggu");
    let clear = button(actions, "Bersihkan", "Bersihkan riwayat");
    status::etch::attach(clear, "minus", app.p.art.gold());
    // Process-lifetime pointers for this standalone GTK event loop.
    let socket = if app.preview {
        None
    } else {
        socket_path().and_then(|p| {
            if p.exists() {
                if UnixDatagram::unbound().ok()?.connect(&p).is_ok() {
                    std::process::exit(0);
                }
                if fs::symlink_metadata(&p)
                    .ok()
                    .is_some_and(|m| std::os::unix::fs::FileTypeExt::is_socket(&m.file_type()))
                {
                    let _ = fs::remove_file(&p);
                }
            }
            let s = UnixDatagram::bind(p).ok()?;
            s.set_nonblocking(true).ok()?;
            Some(s)
        })
    };
    app.win = base;
    let state = Box::into_raw(Box::new(Island {
        tray: if app.preview || startup {
            None
        } else {
            Some(status::Tray::new(app.p.art))
        },
        app,
        socket,
        pic,
        open: false,
        until: None,
        reveal,
        messages,
        music,
        title,
        play: gtk_bin_get_child(play),
        bell: count,
        dnd: gtk_bin_get_child(quiet),
        dirty: true,
        scan: true,
        pending: None,
    }))
    .cast();
    for (widget, op) in [
        (time, 6u8),
        (song, 7),
        (bell, 0),
        (quiet, 1),
        (clear, 2),
        (prev, 3),
        (play, 4),
        (next, 5),
    ] {
        let hook = Box::into_raw(Box::new((state, op))).cast();
        g_signal_connect_data(widget, c("clicked").as_ptr(), click as P, hook, NIL, 0);
    }
    let bus = g_bus_get_sync(2, NIL, NIL);
    if bus.is_null() {
        std::process::exit(1);
    }
    g_dbus_connection_signal_subscribe(
        bus,
        c("org.freedesktop.Notifications").as_ptr(),
        c("org.keryxlinux.Notifications").as_ptr(),
        ptr::null(),
        c("/org/keryxlinux/Notifications").as_ptr(),
        ptr::null(),
        0,
        event,
        state,
        NIL,
    );
    g_dbus_connection_signal_subscribe(
        bus,
        ptr::null(),
        c("org.freedesktop.DBus.Properties").as_ptr(),
        c("PropertiesChanged").as_ptr(),
        c("/org/mpris/MediaPlayer2").as_ptr(),
        c("org.mpris.MediaPlayer2.Player").as_ptr(),
        0,
        event,
        state,
        NIL,
    );
    g_dbus_connection_signal_subscribe(
        bus,
        c("org.freedesktop.DBus").as_ptr(),
        c("org.freedesktop.DBus").as_ptr(),
        c("NameOwnerChanged").as_ptr(),
        ptr::null(),
        c("org.mpris.MediaPlayer2").as_ptr(),
        1 << 1,
        event,
        state,
        NIL,
    );
    gtk_widget_show_all(win);
    gtk_widget_set_visible(reveal, 0);
    gtk_widget_set_visible(prev, 0);
    gtk_widget_set_visible(next, 0);
    gtk_widget_set_visible(music, 0);
    let island = &mut *state.cast::<Island>();
    if startup {
        if matches!(island.app.tab, Act::History) {
            island.toggle(1);
        } else {
            island.app.draw();
        }
    }
    if !island.app.preview {
        g_timeout_add(200, tick, state);
    }
    gtk_main();
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn art_sources() {
        assert!(local_uri("https://example.com/cover.jpg").is_none());
        assert!(local_uri("file://remote/cover.jpg").is_none());
        assert_eq!(
            local_uri("file:///music/Album%20Art.jpg").unwrap(),
            PathBuf::from("/music/Album Art.jpg")
        );
        assert!(local_uri("file:///music/../secret").is_none());
    }
    #[test]
    fn compact_media() {
        assert_eq!(
            track("Playing|Artemis|Lyra"),
            Some((true, "Lyra · Artemis".into()))
        );
        assert_eq!(track("Stopped|Artemis|Lyra"), None);
        assert_eq!(track("Paused||Lyra"), Some((false, "Lyra".into())));
    }
}
