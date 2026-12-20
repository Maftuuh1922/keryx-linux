# Keryx Control Center

**A small, native desktop settings window for Keryx.** The interface starts in Indonesian and can switch to English. Keyboard users can Tab/Shift-Tab between controls and activate a choice with Space. The scrollable layout fits short displays.

### Launch

```sh
cargo build --offline --release
target/release/keryx-shell --settings
```

Rust code, no third-party Cargo crates. The UI links to the system GTK 3, GDK, GObject, GIO and GdkPixbuf ELF libraries; install Arch's `gtk3` and `librsvg` packages for the full rendering path. This is not a replacement for GTK, the compositor, the Linux kernel or the system panel.

| Command | What it does |
|---|---|
| `keryx-shell --menu` / `--settings` | Open the same native window, including a compact app/device launcher. |
| `keryx-shell --welcome` | Show welcome until the user chooses “Mengerti” or “Got it.” |
| `keryx-shell --preview` | Isolated visual preview: no saved configuration, private history reads, wallpaper commands or external app launches. |
| `keryx-shell --check` | List detected optional tools without opening a window or contacting services. |
| `keryx-shell --css` | Print the default GTK stylesheet without needing a display. |

### Controls that work today

- **Appearance:** solid, translucent (where the compositor permits), or compact-radius Lite. High contrast and text labels are available for every mode. Changes style this window, not every third-party application. No compositor blur or refraction is simulated.
- **Wallpaper:** Akropolis, Talaria and Nox each have an explicitly paired accent. To change the actual wallpaper, install PNGs under `/usr/share/keryx/wallpapers/{akropolis,talaria,nox}.png`, install `awww`, and run its daemon in the graphical session. The app reports if only the palette changed. It does not sample arbitrary images.
- **Applications:** terminal (Alacritty or foot), files (Thunar, Nautilus or PCManFM), network connections, volume and btop. Buttons never request administrator rights. If a tool is absent the window reports it, not a fake reading.
- **Notifications:** the last five entries, plus an explicit Do Not Disturb toggle from the Keryx notification service. Notification text is not rendered as markup. No notifications are fetched at startup.
- **Preferences:** written only after a choice, atomically with mode 0600, in `$XDG_CONFIG_HOME/keryx/appearance.conf` (normally `~/.config/keryx/appearance.conf`).

External apps are discovered in fixed system directories and executed as argv, not shell strings. D-Bus calls only contact the current user's existing notification service with a short timeout. No download, login, GPU service or permission escalation is needed to open the controls.

### Verification

`cargo test --offline` exercises preferences, invalid values and atomically replacing the file. The GUI was additionally launched in a disposable virtual X display, and real button clicks changed language, finish, contrast and the chosen palette in a temporary profile. This checks the application, not a complete boot into a Wayland ISO. Generic system tools, live wallpaper rendering, and machine-specific GPU/audio/network behavior still depend on the target session.
