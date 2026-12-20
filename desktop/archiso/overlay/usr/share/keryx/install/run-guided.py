"""Restricted Archinstall 4.5 UI adapter. Upstream owns every disk write."""
import importlib.metadata
import importlib.util
from pathlib import Path
import subprocess
import sys


def command(*args: str) -> str:
    return subprocess.run(args, capture_output=True, check=True, text=True, timeout=10).stdout.strip()


def boot_device_paths() -> set[Path]:
    source = command("/usr/bin/findmnt", "--noheadings", "--raw", "--output", "SOURCE", "--mountpoint", "/run/archiso/bootmnt")
    path = Path(source.split("[", 1)[0]).resolve()
    if not path.is_block_device():
        raise RuntimeError("The installer could not safely identify the live boot device.")
    ancestors = command("/usr/bin/lsblk", "--inverse", "--raw", "--noheadings", "--paths", "--output", "NAME,TYPE", str(path))
    rows = [line.split() for line in ancestors.splitlines()]
    if any(len(row) != 2 for row in rows) or not any(row[1] in {"disk", "rom"} for row in rows):
        # Loop-backed / Ventoy boot without a reliably identified physical parent.
        raise RuntimeError("Installer unavailable: could not identify the drive backing the live ISO. Use a directly written USB or a VM optical drive.")
    return {path, *(Path(name).resolve() for name, _ in rows if name.startswith("/dev/"))}


def main() -> int:
    if len(sys.argv) != 1:
        raise RuntimeError("The installer adapter accepts no arguments.")
    version = importlib.metadata.version("archinstall")
    if version != "4.5" and not version.startswith("4.5."):
        raise RuntimeError(f"Installer disabled: unverified Archinstall version {version}.")
    protected_disks = boot_device_paths()
    if Path("/mnt").is_mount():
        raise RuntimeError("Installer disabled while /mnt is already mounted. Reboot into a fresh live session.")

    from archinstall.lib.general.general_menu import PostInstallationAction
    from archinstall.lib.global_menu import GlobalMenu
    from archinstall.lib.menu.abstract_menu import SpecialMenuKey
    from archinstall.lib.models.bootloader import Bootloader
    from archinstall.lib.models.device import DiskLayoutType
    from archinstall.lib.models.network import NetworkConfiguration, NicType
    from archinstall.lib.models.profile import ProfileConfiguration
    from archinstall.main import main as archinstall_main
    from archinstall.scripts import guided

    spec = importlib.util.spec_from_file_location("keryx_archinstall_profile", "/usr/share/keryx/install/profile.py")
    if spec is None or spec.loader is None:
        raise RuntimeError("The Keryx profile could not be loaded.")
    selected_profile = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(selected_profile)
    profile = ProfileConfiguration(selected_profile.KeryxProfile())

    class KeryxMenu(GlobalMenu):
        def _get_menu_options(self):
            held = {
                "mirror_config", "pacman_config", "packages", "app_config",
                "profile_config", "network_config", SpecialMenuKey.SAVE.value,
            }
            menu = super()._get_menu_options()
            for item in menu:
                if item.key in held:
                    item.action = None
                    item.enabled = False
                    item.read_only = True
            return menu

        def _missing_configs(self):
            issues = super()._missing_configs()
            auth = self._item_group.find_by_key("auth_config").value
            if auth is None or not auth.has_regular_user():
                issues.append("Create an account to log in to the installed desktop.")
            disk = self._item_group.find_by_key("disk_config").value
            if disk is not None:
                if disk.config_type == DiskLayoutType.Pre_mount or disk.mountpoint is not None:
                    issues.append("Pre-mounted installs are disabled in this edition.")
                if len(disk.device_modifications) != 1:
                    issues.append("Choose exactly one installation drive.")
                for target in disk.device_modifications:
                    if Path(target.device_path).resolve() in protected_disks:
                        issues.append("The live boot drive cannot be an installation target.")
            bootloader = self._item_group.find_by_key("bootloader_config").value
            if bootloader is None or bootloader.bootloader == Bootloader.NO_BOOTLOADER:
                issues.append("Choose a bootloader for the installed system.")
            return issues

    original_show_menu = guided.show_menu

    def show_keryx_menu(handler, mirrors) -> None:
        handler.config.profile_config = profile
        handler.config.network_config = NetworkConfiguration(NicType.NM)
        handler.config.hostname = "keryx"
        original_show_menu(handler, mirrors)

    async def exit_after_install(_elapsed_time=None):
        # Do not expose Archinstall's interactive root chroot shell through this launcher.
        return PostInstallationAction.EXIT

    guided.GlobalMenu = KeryxMenu
    guided.show_menu = show_keryx_menu
    guided.select_post_installation = exit_after_install
    # Fixed built-in interactive mode. No --silent, disk JSON, passwords or config URL.
    sys.argv = ["archinstall", "--script", "guided", "--skip-wifi-check", "--skip-version-check"]
    result = archinstall_main()
    print("\nInstaller closed. Read the final result before rebooting or removing the USB.")
    try:
        input("Press Enter to close this window. ")
    except (EOFError, KeyboardInterrupt):
        pass
    return result


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (RuntimeError, importlib.metadata.PackageNotFoundError, OSError, subprocess.SubprocessError) as exc:
        print(f"Keryx installer: {exc}", file=sys.stderr)
        try:
            input("Press Enter to close this window. ")
        except (EOFError, KeyboardInterrupt):
            pass
        sys.exit(1)
