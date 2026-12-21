use super::*;
extern "C" {
    fn gtk_app_chooser_button_new(t: *const c_char) -> P;
    fn gtk_app_chooser_button_set_show_default_item(b: P, show: i32);
    fn gtk_app_chooser_get_app_info(w: P) -> P;
    fn g_app_info_set_as_default_for_type(info: P, t: *const c_char, err: P) -> i32;
    fn g_app_info_get_default_for_type(t: *const c_char, must_handle_uris: i32) -> P;
    fn g_app_info_equal(a: P, b: P) -> i32;
}
struct Setting {
    chooser: P,
    category: &'static str,
    status: P,
    command: &'static [&'static str],
}
unsafe extern "C" fn release(p: P, _: P) {
    drop(Box::from_raw(p.cast::<Setting>()));
}
unsafe extern "C" fn apply(_: P, p: P) {
    let item = &*p.cast::<Setting>();
    let message = if item.command.is_empty() {
        let app = gtk_app_chooser_get_app_info(item.chooser);
        if app.is_null() {
            "Pilih aplikasi terlebih dahulu."
        } else {
            let mime = c(item.category);
            let changed = g_app_info_set_as_default_for_type(app, mime.as_ptr(), NIL) != 0;
            let actual = g_app_info_get_default_for_type(mime.as_ptr(), 0);
            let verified = changed && !actual.is_null() && g_app_info_equal(app, actual) != 0;
            if !actual.is_null() {
                g_object_unref(actual);
            }
            g_object_unref(app);
            if verified {
                "Pilihan tersimpan."
            } else {
                "Pilihan belum terverifikasi."
            }
        }
    } else {
        let program = if item.command[0] == "self" {
            env::current_exe().ok()
        } else {
            exe(item.command[0])
        };
        if let Some(mut child) =
            program.and_then(|path| Command::new(path).args(&item.command[1..]).spawn().ok())
        {
            std::thread::spawn(move || {
                let _ = child.wait();
            });
            "Kontrol dipanggil."
        } else {
            "Kontrol tidak tersedia di sesi ini."
        }
    };
    gtk_label_set_text(item.status, c(message).as_ptr());
}
unsafe fn control(row: P, name: &str, item: Setting, preview: bool) {
    let b = gtk_button_new_with_label(c(name).as_ptr());
    if !item.command.is_empty() {
        let mark = match name {
            "Wi-Fi" => "network",
            "LAN" => "lan",
            "Bluetooth" => "bt",
            "Layar" => "screen",
            "Baterai & daya" => "cell",
            "Kunci layar" => "lock",
            "Volume & mikrofon" => "audio",
            "Tampilan & sudut" => "sliders",
            "Wallpaper & aksen" => "sun",
            "Monitor btop" => "activity",
            "Berkas" => "folder",
            "Pintasan" | "Papan ketik layar" => "keyboard",
            "Notifikasi" => "bell",
            _ => "scale",
        };
        status::etch::attach(b, mark, "#edc68b");
        class(b, "prefcard");
    }
    let available =
        item.command.is_empty() || item.command[0] == "self" || exe(item.command[0]).is_some();
    gtk_widget_set_sensitive(b, (!preview && available) as i32);
    if !available {
        gtk_widget_set_tooltip_text(b, c("Paket tidak tersedia").as_ptr());
    }
    g_signal_connect_data(
        b,
        c("clicked").as_ptr(),
        apply as P,
        Box::into_raw(Box::new(item)).cast(),
        release as P,
        0,
    );
    gtk_box_pack_start(row, b, 1, 1, 0);
}
pub unsafe fn setup(defaults: P, settings: P, preview: bool) {
    let feedback = gtk_label_new(
        c("Pilih aplikasi lalu tekan Terapkan pada jenis yang ingin diubah.").as_ptr(),
    );
    pack(defaults, feedback);
    for (title, category) in [
        ("Web HTTPS", "x-scheme-handler/https"),
        ("Web HTTP", "x-scheme-handler/http"),
        ("Berkas", "inode/directory"),
        ("PDF", "application/pdf"),
        ("Teks", "text/plain"),
        ("Gambar PNG", "image/png"),
        ("Audio MP3", "audio/mpeg"),
        ("Video MP4", "video/mp4"),
    ] {
        let row = gtk_box_new(0, 8);
        pack(defaults, row);
        let label = gtk_label_new(c(title).as_ptr());
        gtk_widget_set_size_request(label, 124, -1);
        gtk_label_set_xalign(label, 0.);
        pack(row, label);
        let chooser = gtk_app_chooser_button_new(c(category).as_ptr());
        gtk_app_chooser_button_set_show_default_item(chooser, 1);
        gtk_widget_set_size_request(chooser, 360, -1);
        pack(row, chooser);
        control(
            row,
            "Terapkan",
            Setting {
                chooser,
                category,
                status: feedback,
                command: &[],
            },
            preview,
        );
    }
    let status = gtk_label_new(c("Kontrol yang belum terpasang dinonaktifkan.").as_ptr());
    let groups: &[(&str, &[(&str, &'static [&'static str])])] = &[
        (
            "Personalisasi",
            &[
                ("Tampilan & sudut", &["self", "--appearance"]),
                ("Wallpaper & aksen", &["self", "--settings"]),
                ("Layar", &["self", "--display"]),
            ],
        ),
        (
            "Koneksi",
            &[
                ("Wi-Fi", &["self", "--wifi"]),
                ("LAN", &["self", "--lan"]),
                ("Bluetooth", &["self", "--bluetooth"]),
            ],
        ),
        (
            "Energi & keamanan",
            &[
                ("Baterai & daya", &["self", "--battery"]),
                ("Kunci layar", &["keryx-lock"]),
            ],
        ),
        (
            "Suara & akses",
            &[
                ("Volume & mikrofon", &["self", "--volume"]),
                ("Notifikasi", &["self", "--history"]),
                ("Papan ketik layar", &["squeekboard"]),
            ],
        ),
        (
            "Sistem",
            &[
                ("Monitor btop", &["alacritty", "-e", "btop"]),
                (
                    "Pintasan",
                    &["niri", "msg", "action", "show-hotkey-overlay"],
                ),
                ("Berkas", &["thunar"]),
            ],
        ),
    ];
    for (heading, items) in groups {
        label(settings, heading, "count");
        let row = gtk_box_new(0, 6);
        gtk_box_set_homogeneous(row, 1);
        pack(settings, row);
        for (name, cmd) in *items {
            control(
                row,
                name,
                Setting {
                    chooser: NIL,
                    category: "",
                    status,
                    command: cmd,
                },
                preview,
            );
        }
    }
    pack(settings, status);
}
