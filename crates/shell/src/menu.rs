use super::*;
use std::ffi::CStr;

#[repr(C)]
struct List {
    data: P,
    next: *mut List,
    prev: *mut List,
}
extern "C" {
    fn gtk_label_set_ellipsize(w: P, mode: i32);
    fn gtk_image_new_from_gicon(icon: P, size: i32) -> P;
    fn gtk_image_new_from_icon_name(name: *const c_char, size: i32) -> P;
    fn gtk_image_set_pixel_size(image: P, size: i32);
    fn g_app_info_get_icon(info: P) -> P;
    fn gtk_widget_grab_focus(w: P);
    fn gtk_widget_get_parent(w: P) -> P;
    fn gtk_flow_box_new() -> P;
    fn gtk_flow_box_set_selection_mode(w: P, m: i32);
    fn gtk_flow_box_set_min_children_per_line(w: P, n: u32);
    fn gtk_flow_box_set_max_children_per_line(w: P, n: u32);
    fn gtk_flow_box_set_homogeneous(w: P, on: i32);
    fn gtk_entry_set_placeholder_text(w: P, t: *const c_char);
    fn g_app_info_get_all() -> *mut List;
    fn g_list_free(list: *mut List);
    fn g_app_info_should_show(info: P) -> i32;
    fn g_app_info_get_display_name(info: P) -> *const c_char;
    fn g_app_info_launch(info: P, files: P, context: P, error: P) -> i32;
    fn gtk_search_entry_new() -> P;
    fn gtk_entry_get_text(entry: P) -> *const c_char;
    fn gtk_widget_set_visible(widget: P, visible: i32);
    fn gtk_button_clicked(button: P);
    fn gtk_label_set_text(label: P, text: *const c_char);
}
fn matches_query(name: &str, query: &str) -> bool {
    name.to_lowercase().contains(&query.trim().to_lowercase())
}
struct Row {
    name: String,
    button: P,
    target: P,
    action: &'static str,
    info: P,
    status: P,
    id: bool,
}
impl Drop for Row {
    fn drop(&mut self) {
        if !self.info.is_null() {
            unsafe { g_object_unref(self.info) }
        }
    }
}
unsafe extern "C" fn launch(_: P, data: P) {
    let row = &*data.cast::<Row>();
    let ok = match row.action {
        "" => g_app_info_launch(row.info, NIL, NIL, NIL) != 0,
        "terminal" => Command::new("alacritty").spawn().is_ok(),
        "files" => Command::new("thunar").spawn().is_ok(),
        "browser" => Command::new("firefox").spawn().is_ok(),
        "fetch" => Command::new("alacritty")
            .args(["-e", "keryx-fetch", "--watch"])
            .spawn()
            .is_ok(),
        op => env::current_exe().is_ok_and(|exe| Command::new(exe).arg(op).spawn().is_ok()),
    };
    if ok {
        gtk_main_quit()
    } else {
        gtk_label_set_text(
            row.status,
            c(l(
                row.id,
                "Gagal membuka aplikasi.",
                "Could not open application.",
            ))
            .as_ptr(),
        );
    }
}
unsafe extern "C" fn filter(entry: P, data: P) {
    let rows = &*data.cast::<Vec<Row>>();
    let query = CStr::from_ptr(gtk_entry_get_text(entry)).to_string_lossy();
    if let Some(row) = rows.first() {
        let found = rows.iter().any(|r| matches_query(&r.name, &query));
        gtk_label_set_text(
            row.status,
            c(if found {
                "Enter  buka     ·     Esc  tutup"
            } else {
                "Tidak ada hasil"
            })
            .as_ptr(),
        );
    }
    for row in rows {
        gtk_widget_set_visible(row.target, matches_query(&row.name, &query) as i32);
    }
}
unsafe extern "C" fn activate(entry: P, data: P) {
    let rows = &*data.cast::<Vec<Row>>();
    let query = CStr::from_ptr(gtk_entry_get_text(entry)).to_string_lossy();
    {
        if let Some(row) = rows.iter().find(|r| matches_query(&r.name, &query)) {
            gtk_button_clicked(row.button)
        }
    }
}
// Own all GAppInfo references until after the window and its callbacks are gone.
// GIO handles desktop entries; search text never becomes a command.
pub(super) unsafe fn show(win: P, id: bool, preview: bool) {
    let keys = env::args().any(|s| s == "--keys");
    let grid = !keys && !env::args().any(|s| s == "--go");
    gtk_window_set_decorated(win, 0);
    gtk_window_set_default_size(
        win,
        if grid { 620 } else { 362 },
        if grid { 474 } else { 570 },
    );
    gtk_window_set_title(win, c("Keryx · Launcher").as_ptr());
    class(win, "launcher");
    let b = gtk_box_new(1, 7);
    gtk_container_set_border_width(b, 15);
    gtk_container_add(win, b);
    label(
        b,
        if grid {
            "K E R Y X    /    APLIKASI"
        } else if keys {
            "K E R Y X    /    PINTASAN"
        } else {
            "K E R Y X    /    MENU"
        },
        "eyebrow",
    );
    let entry = gtk_search_entry_new();
    gtk_entry_set_placeholder_text(
        entry,
        c(if grid {
            l(id, "Cari aplikasi…", "Find apps…")
        } else {
            "Ke mana…"
        })
        .as_ptr(),
    );
    pack(b, entry);
    let status = gtk_label_new(
        c(if preview {
            "Preview"
        } else {
            "Enter  buka     ·     Esc  tutup"
        })
        .as_ptr(),
    );
    class(status, "hint");
    let sc = gtk_scrolled_window_new(NIL, NIL);
    gtk_scrolled_window_set_policy(sc, 2, 1);
    gtk_box_pack_start(b, sc, 1, 1, 0);
    pack(b, status);
    let items = if grid {
        let w = gtk_flow_box_new();
        gtk_flow_box_set_selection_mode(w, 0);
        gtk_flow_box_set_min_children_per_line(w, 3);
        gtk_flow_box_set_max_children_per_line(w, 5);
        gtk_flow_box_set_homogeneous(w, 1);
        w
    } else {
        gtk_box_new(1, 3)
    };
    gtk_container_add(sc, items);
    let mut rows = Vec::new();
    if grid {
        let first = g_app_info_get_all();
        let mut cur = first;
        while !cur.is_null() {
            let info = (*cur).data;
            cur = (*cur).next;
            if g_app_info_should_show(info) == 0 {
                g_object_unref(info);
                continue;
            }
            let name = CStr::from_ptr(g_app_info_get_display_name(info))
                .to_string_lossy()
                .into_owned();
            let icon = g_app_info_get_icon(info);
            let button = gtk_button_new_with_label(c("").as_ptr());
            gtk_widget_destroy(gtk_bin_get_child(button));
            let col = gtk_box_new(1, 6);
            gtk_container_add(button, col);
            let img = if icon.is_null() {
                gtk_image_new_from_icon_name(c("application-x-executable").as_ptr(), 6)
            } else {
                gtk_image_new_from_gicon(icon, 6)
            };
            gtk_image_set_pixel_size(img, 38);
            pack(col, img);
            let caption = gtk_label_new(c(&name).as_ptr());
            gtk_label_set_max_width_chars(caption, 11);
            gtk_label_set_ellipsize(caption, 3);
            pack(col, caption);
            gtk_widget_set_tooltip_text(button, c(&name).as_ptr());
            class(button, "tile");
            rows.push(Row {
                name,
                button,
                info,
                status,
                id,
                target: NIL,
                action: "",
            });
        }
        g_list_free(first);
        rows.sort_by_key(|r| r.name.to_lowercase());
        for row in &mut rows {
            gtk_container_add(items, row.button);
            row.target = gtk_widget_get_parent(row.button);
        }
    } else {
        for &(name, icon, action, key) in quick() {
            let button = gtk_button_new_with_label(c("").as_ptr());
            gtk_widget_destroy(gtk_bin_get_child(button));
            let line = gtk_box_new(0, 12);
            gtk_container_add(button, line);
            let img = gtk_image_new_from_icon_name(c(icon).as_ptr(), 1);
            gtk_image_set_pixel_size(img, 18);
            pack(line, img);
            let cap = gtk_label_new(c(name).as_ptr());
            gtk_label_set_xalign(cap, 0.);
            gtk_box_pack_start(line, cap, 1, 1, 0);
            let hint = gtk_label_new(c(if keys { key } else { "›" }).as_ptr());
            class(hint, "hint");
            pack(line, hint);
            pack(items, button);
            rows.push(Row {
                name: format!("{name} {key}"),
                button,
                info: NIL,
                status,
                id,
                target: button,
                action,
            });
        }
    }
    let rows = Box::new(rows);
    for row in rows.iter() {
        if preview {
            gtk_widget_set_sensitive(row.button, 0)
        } else {
            g_signal_connect_data(
                row.button,
                c("clicked").as_ptr(),
                launch as P,
                (row as *const Row) as P,
                NIL,
                0,
            );
        }
    }
    let data = (&*rows as *const Vec<Row>) as P;
    g_signal_connect_data(entry, c("changed").as_ptr(), filter as P, data, NIL, 0);
    if !preview {
        g_signal_connect_data(entry, c("activate").as_ptr(), activate as P, data, NIL, 0);
    }
    g_signal_connect_data(entry, c("stop-search").as_ptr(), quit as P, NIL, NIL, 0);
    gtk_widget_show_all(win);
    gtk_widget_grab_focus(entry);
    gtk_main();
}

#[cfg(test)]
mod tests {
    #[test]
    fn matching() {
        assert!(super::matches_query("Keryx Terminal", " TERM "));
        assert!(!super::matches_query("Keryx Terminal", "firefox"));
        assert!(super::matches_query("Keryx Terminal", ""));
    }
}
#[test]
fn routes() {
    assert!(quick().iter().any(|x| x.2 == "--menu"));
    assert!(quick().iter().any(|x| x.2 == "--keys"));
}
fn quick() -> &'static [(&'static str, &'static str, &'static str, &'static str)] {
    &[
        (
            "Aplikasi",
            "view-app-grid-symbolic",
            "--menu",
            "Super Space",
        ),
        (
            "Terminal",
            "utilities-terminal-symbolic",
            "terminal",
            "Super Enter",
        ),
        ("Berkas", "folder-symbolic", "files", "Super E"),
        (
            "Firefox",
            "web-browser-symbolic",
            "browser",
            "Super Shift B",
        ),
        (
            "Tampilan",
            "preferences-desktop-wallpaper-symbolic",
            "--appearance",
            "Super Shift A",
        ),
        (
            "Pengaturan",
            "preferences-system-symbolic",
            "--settings",
            "Super I",
        ),
        (
            "Pengelola Tugas",
            "utilities-system-monitor-symbolic",
            "--tasks",
            "Ctrl Shift Esc",
        ),
        ("Info sistem", "computer-symbolic", "fetch", "Super Shift T"),
        (
            "Notifikasi",
            "preferences-system-notifications-symbolic",
            "--history",
            "Super Shift N",
        ),
        ("Pintasan", "input-keyboard-symbolic", "--keys", "Super K"),
    ]
}
