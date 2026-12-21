"""Allowlisted Keryx desktop provisioning for Archinstall 4.5."""
import os
from pathlib import Path
import shutil

from archinstall.default_profiles.profile import DisplayServerType, Profile, ProfileType


PROFILE_NAME = "Keryx Linux"
PACKAGES = [
    "greetd",
    "greetd-tuigreet",
    "xdg-desktop-portal-gtk", "xdg-desktop-portal-gnome", "swayidle",
    "xorg-xwayland",
    "xkeyboard-config",
    "wl-clipboard",
    "grim",
    "slurp",
    "mesa",
    "thunar",
    "gvfs",
    "file-roller",
    "mousepad",
    "ristretto",
    "firefox",
    "firefox-i18n-id",
    "networkmanager",
    "bluez",
    "bluez-utils",
    "blueman",
    "power-profiles-daemon",
    "libnm",
    "nm-connection-editor",

    "network-manager-applet",
    "pipewire-audio",
    "pipewire-pulse",
    "wireplumber",
    "pavucontrol",
    "gtk3",
    "python-gobject",
    "glib2",
    "gsettings-desktop-schemas",
    "libnotify",
    "xdg-utils",
    "gtk-layer-shell",
    "at-spi2-core",
    "speech-dispatcher",
    "espeak-ng",
    "orca",
    "adwaita-icon-theme",
    "librsvg",
    "ttf-dejavu",
    "noto-fonts",
    "niri",
    "alacritty",
    "ironbar",
    "playerctl",
    "curl",
    "jq",
    "awww",
    "polkit-gnome",
    "xwayland-satellite",
    "brightnessctl", "iw", "upower", "gtklock",
    "btop"
]
THEME_DIRS = ["etc/skel/.config", "usr/share/keryx/wallpapers", "usr/share/keryx/icons", "usr/share/keryx/previews", "usr/share/keryx/lock"]
SHELL_HELPERS = ["session", "shell", "metrics", "notify", "wallpaper", "welcome", "fetch", "lock", "idle"]


def _target(installation) -> Path:
    # Fixed mountpoint, independently confirmed by Archinstall. Do not touch a host filesystem.
    target = Path(installation.target).resolve(strict=True)
    if target != Path("/mnt") or not target.is_mount():
        raise RuntimeError("Keryx profile requires the Archinstall target mounted at /mnt.")
    return target


def _beneath(target: Path, relative_path: str) -> Path:
    result = target / relative_path
    if not result.resolve().is_relative_to(target):
        raise RuntimeError(f"Unsafe installed destination: {relative_path}")
    return result


def _copy_item(relative_path: str, target: Path) -> None:
    source = Path("/") / relative_path
    destination = _beneath(target, relative_path)
    if source.is_symlink():
        raise RuntimeError(f"Unexpected link in bundled Keryx desktop files: {relative_path}")
    if source.is_dir():
        destination.mkdir(parents=True, exist_ok=True)
        for child in source.iterdir():
            _copy_item(child.relative_to("/").as_posix(), target)
    else:
        destination.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, destination, follow_symlinks=False)


class KeryxProfile(Profile):
    def __init__(self) -> None:
        super().__init__(
            PROFILE_NAME, ProfileType.Custom,
            packages=PACKAGES, display_server=DisplayServerType.Wayland,
        )

    def install(self, install_session) -> None:
        install_session.add_additional_packages(self.packages)

    def post_install(self, install_session) -> None:
        target = _target(install_session)
        for rel in THEME_DIRS:
            _copy_item(rel, target)
        for helper in SHELL_HELPERS:
            _copy_item(f"usr/local/bin/keryx-{helper}", target)
        for app in ["welcome", "settings", "terminal", "tasks"]:
            _copy_item(f"usr/share/applications/keryx-{app}.desktop", target)

        # Installed system uses credentials chosen in Archinstall, never live autologin.
        # No live polkit permissions, initramfs hooks, root lock, installer launcher or keyring are copied.
        greeter = _beneath(target, "etc/greetd/config.toml")
        greeter.write_text(
            '[terminal]\nvt = 1\n\n[default_session]\nuser = "greeter"\n'
            'command = "/usr/bin/tuigreet --time --greeting \'Keryx Linux\' '
            '--cmd /usr/local/bin/keryx-session"\n',
            encoding="utf-8",
        )
        os_release = _beneath(target, "etc") / "os-release"
        os_release.unlink(missing_ok=True)
        os_release.write_text(
            'NAME="Keryx Linux"\nPRETTY_NAME="Keryx Linux"\nID=keryx\nID_LIKE=arch\n',
            encoding="utf-8",
        )
        install_session.enable_service(["greetd", "NetworkManager", "bluetooth", "power-profiles-daemon"])
        install_session.arch_chroot("/usr/bin/systemctl set-default graphical.target")

    def provision(self, install_session, users) -> None:
        target = _target(install_session)
        users_by_name = {user.username for user in users}
        for line in (target / "etc/passwd").read_text().splitlines():
            fields = line.split(":")
            if len(fields) != 7 or fields[0] not in users_by_name:
                continue
            uid, gid = int(fields[2]), int(fields[3])
            if not (1000 <= uid < 60000) or fields[5] != f"/home/{fields[0]}":
                continue
            home = target / fields[5].lstrip("/")
            if not home.resolve().is_relative_to(target) or not home.is_dir():
                continue
            config = home / ".config"
            if config.exists() or config.is_symlink():
                # No merge of a pre-existing user's config, including via a reused /home.
                continue
            shutil.copytree(target / "etc/skel/.config", config)
            for path in [config, *config.rglob("*")]:
                os.chown(path, uid, gid, follow_symlinks=False)