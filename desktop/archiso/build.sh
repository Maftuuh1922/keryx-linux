#!/usr/bin/env bash
# Reproduce the Keryx Archiso profile from the official releng template.
# This workflow produces files only. It never chooses or writes a block device.
set -Eeuo pipefail
src=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)
releng=${KERYX_RELENG:-/usr/share/archiso/configs/releng}

die() { printf 'Keryx: %s\n' "$*" >&2; exit 1; }

prepare() {
    local profile=$1 etc systems f
    [[ -f $releng/profiledef.sh && -f $releng/packages.x86_64 ]] ||
        die "Official Archiso releng profile missing: $releng"
    [[ ! -e $profile && ! -L $profile ]] || die "Destination already exists: $profile"
    mkdir -p -- "$(dirname -- "$profile")"
    cp -a -- "$releng" "$profile"
    chmod u+rwx -- "$profile"
    grep -Ev '^[[:space:]]*(#|$)' "$src/packages.x86_64" >"$profile/packages.x86_64"
    [[ -d $src/overlay/etc/skel ]] || die "Missing desktop overlay."
    [[ -x $src/overlay/usr/local/bin/keryx-welcome || -f $src/overlay/usr/local/bin/keryx-welcome ]] ||
        die "Missing Keryx welcome app."
    for bin in keryx-shell keryx-notify keryx-metrics; do
        [[ -x $src/overlay/usr/local/bin/$bin ]] || die "Missing compiled Rust binary $bin. See Rust migration guide."
    done
    cp -a -- "$src/overlay/." "$profile/airootfs/"
    cat >>"$profile/profiledef.sh" <<'PROFILE'
# Keryx Linux: separate branding, original Arch package sources.
iso_name="keryx-linux-rust"
iso_label="KERYX_RUST"
iso_publisher="Keryx Linux contributors (independent Arch-based project)"
iso_application="Keryx Linux - Rust Desktop"
unset 'file_permissions[/root/.automated_script.sh]' 'file_permissions[/usr/local/bin/choose-mirror]' 'file_permissions[/usr/local/bin/Installation_guide]'
PROFILE
    # mkarchiso deliberately discards source file modes on overlay copies.
    while IFS= read -r -d '' f; do
        printf 'file_permissions[%q]="0:0:755"\n' "${f#"$profile/airootfs"}" >>"$profile/profiledef.sh"
    done < <(find "$profile/airootfs/usr/local/bin" -maxdepth 1 -type f -name 'keryx-*' -print0)
    while IFS= read -r -d '' f; do
        printf 'file_permissions[%q]="0:0:755"\n' "${f#"$profile/airootfs"}" >>"$profile/profiledef.sh"
    done < <(find "$profile/airootfs/usr/share/keryx/installer-ui/bin" -maxdepth 1 -type f -print0)


    # An optional faster compression mode trades ISO size for build speed.
    if [[ ${KERYX_FAST_BUILD:-0} == 1 ]]; then
        printf '%s\n' 'airootfs_image_tool_options=(-comp zstd -Xcompression-level 12 -b 1M)' >>"$profile/profiledef.sh"
    fi
    # Customize only displayed text. Keep Arch releng loader paths and parameters.
    while IFS= read -r -d '' f; do
        sed -i 's/Arch Linux install medium/Keryx Linux/g; s/Arch Linux archiso/Keryx Linux/g; s/Arch Linux live/Keryx Linux/g' "$f"
    done < <(find "$profile/syslinux" "$profile/efiboot" "$profile/grub" -type f -name '*.cfg' -print0; find "$profile/efiboot" -type f -name '*.conf' -print0)

    sed -i -e 's/^MENU TITLE Arch Linux$/MENU TITLE Keryx Linux/' \
      -e '/^MENU BACKGROUND splash\.png$/d' "$profile/syslinux/archiso_head.cfg"
    rm -f -- "$profile/syslinux/splash.png"
    if [[ -f "$src/extra/boot/keryx-syslinux.png" ]]; then
        install -m 0644 "$src/extra/boot/keryx-syslinux.png" "$profile/syslinux/keryx.png"
        printf 'MENU BACKGROUND keryx.png\n' >> "$profile/syslinux/archiso_head.cfg"
    fi
    sed -i -e 's/#9033ccff/#ffa7adff/' -e 's/#50ffffff/#d7ffffff/' \
        -e 's/#30ffffff/#a8ffffff/' "$profile/syslinux/archiso_head.cfg"
    sed -i 's/It allows you to install Arch Linux or perform system maintenance.*/Try Keryx without installing or changing your disks./' "$profile/syslinux/archiso_sys-linux.cfg"
    cat >>"$profile/syslinux/archiso_sys-linux.cfg" <<'SAFE_BIOS'

LABEL keryx-software
TEXT HELP
Try the desktop with software graphics if normal startup shows a black screen.
ENDTEXT
MENU LABEL Keryx Linux (software graphics)
LINUX /%INSTALL_DIR%/boot/%ARCH%/vmlinuz-linux
INITRD /%INSTALL_DIR%/boot/%ARCH%/initramfs-linux.img
APPEND archisobasedir=%INSTALL_DIR% archisosearchuuid=%ARCHISO_UUID% keryx.software %KERNEL_PARAMS%
SAFE_BIOS
    sed -e 's/^title.*/title    Keryx Linux (software graphics)/' \
      -e 's/^sort-key.*/sort-key 04/' -e '/^options[[:space:]]/s/$/ keryx.software/' \
      "$profile/efiboot/loader/entries/01-archiso-linux.conf" >"$profile/efiboot/loader/entries/04-keryx-software.conf"


    etc=$profile/airootfs/etc
    # This ISO boots from local media, so omit inherited PXE/NBD build hooks.
    # A missing NBD client must not leave a partially built initramfs.
    sed -i -E -e 's/ archiso_pxe_(common|nbd|http|nfs)//g' \
      -e 's/^COMPRESSION=.*/COMPRESSION="zstd"/' \
      -e 's/^COMPRESSION_OPTIONS=.*/COMPRESSION_OPTIONS=(-3)/' \
      "$etc/mkinitcpio.conf.d/archiso.conf"
    systems=$etc/systemd/system
    # Strip installer automation, root auto-login and remote login from copied profile.
    rm -f -- "$profile/airootfs/root/.automated_script.sh" "$profile/airootfs/root/.zlogin" \
      "$profile/airootfs/usr/local/bin/Installation_guide" "$profile/airootfs/usr/local/bin/choose-mirror" \
      "$systems/getty@tty1.service.d/autologin.conf" "$etc/ssh/sshd_config.d/10-archiso.conf" \
      "$systems/choose-mirror.service" "$systems/multi-user.target.wants/choose-mirror.service" \
      "$systems/multi-user.target.wants/sshd.service" "$systems/multi-user.target.wants/iwd.service" \
      "$systems/multi-user.target.wants/systemd-networkd.service" "$systems/network-online.target.wants/systemd-networkd-wait-online.service" \
      "$systems/sockets.target.wants/systemd-networkd.socket" "$systems/dbus-org.freedesktop.network1.service" \
      "$systems/sockets.target.wants/pcscd.socket" "$systems"/cloud-init.target.wants/cloud-{config,final,init-local,init-main,init-network}.service \
      "$systems"/multi-user.target.wants/{hv_fcopy_daemon,hv_kvp_daemon,hv_vss_daemon,vboxservice,vmtoolsd,vmware-vmblock-fuse}.service
    # Root and the live session have locked passwords; no wheel or automatic sudo.
    printf '%s\n' 'root:x:0:0:root:/root:/usr/bin/bash' >"$etc/passwd"
    printf '%s\n' 'root:!:20000::::::' >"$etc/shadow"
    chmod 400 "$etc/shadow"
    [[ -f $etc/greetd/config.toml ]] || die "Missing greetd default session configuration."
    mkdir -p -- "$etc/sysusers.d" "$etc/tmpfiles.d" "$etc/NetworkManager/conf.d" "$systems/multi-user.target.wants"
    cat >"$etc/sysusers.d/05-keryx-live.conf" <<'SYSUSERS'
u keryx 1000 "Keryx live session" /home/keryx /usr/bin/bash
SYSUSERS
    cat >"$etc/tmpfiles.d/keryx-live.conf" <<'TMPFILES'
C /home/keryx 0700 keryx keryx - /etc/skel
d /home/keryx/.config 0700 keryx keryx -
C /home/keryx/.config/niri 0755 keryx keryx - /etc/skel/.config/niri
C /home/keryx/.config/ironbar 0755 keryx keryx - /etc/skel/.config/ironbar
C /home/keryx/.config/alacritty 0755 keryx keryx - /etc/skel/.config/alacritty
Z /home/keryx - keryx keryx - -
TMPFILES
    cat >"$etc/NetworkManager/conf.d/20-keryx.conf" <<'NETWORK'
[main]
dns=systemd-resolved
NETWORK
    printf 'keryx\n' >"$etc/hostname"
    printf 'LANG=en_US.UTF-8\n' >"$etc/locale.conf"
    printf 'en_US.UTF-8 UTF-8\nid_ID.UTF-8 UTF-8\n' >"$etc/locale.gen"
    printf '%s\n' 'Keryx Linux · niri live preview' >"$etc/motd"
    printf '%s\n' 'Keryx Linux' 'Arch Linux foundation · live session' >"$etc/issue"
    ln -sfn -- /usr/lib/systemd/system/graphical.target "$systems/default.target"
    ln -sfn -- /usr/lib/systemd/system/greetd.service "$systems/display-manager.service"
    ln -sfn -- /usr/lib/systemd/system/bluetooth.service "$systems/multi-user.target.wants/bluetooth.service"
    ln -sfn -- /usr/lib/systemd/system/power-profiles-daemon.service "$systems/multi-user.target.wants/power-profiles-daemon.service"
    ln -sfn -- /usr/lib/systemd/system/NetworkManager.service "$systems/multi-user.target.wants/NetworkManager.service"
    # Locales must exist before greetd instead of depending on on-demand generation by UI.
    mkdir -p -- "$etc/pacman.d/hooks"
    cat >"$etc/pacman.d/hooks/90-keryx-locales.hook" <<'LOCALES'
[Trigger]
Operation = Install
Operation = Upgrade
Type = Package
Target = glibc

[Action]
Description = Generating Keryx English and Indonesian locales
When = PostTransaction
Exec = /usr/bin/locale-gen
LOCALES
    bash -n "$profile/profiledef.sh"
    printf '%s\n' "$profile"
}

case ${1:-} in
  --prepare)
    [[ $# = 2 ]] || die "Usage: ./build.sh --prepare /path/for/new/profile"
    prepare "$(realpath -m -- "$2")"
    exit;;
  --check)
    [[ $# = 1 ]] || die "Usage: ./build.sh --check"
    bash -n "$src/build.sh"
    awk '/^[A-Za-z0-9@+_.-]+$/ { if (seen[$0]++) exit 1; n++ } END { if (!n) exit 1 }' "$src/packages.x86_64"
    echo 'Build script syntax and package-list format checked.'
    exit;;
  '') [[ $# = 0 ]] || die "Unexpected arguments.";;
  *) die "Usage: ./build.sh [--check | --prepare /path/for/new/profile]";;
esac
command -v mkarchiso >/dev/null || die 'Run from a disposable Arch Linux x86_64 VM with archiso installed.'
[[ "$(uname -m)" == x86_64 ]] || die 'The current profile targets x86_64 only.'
args=()
if [[ -n ${KERYX_PACMAN_CONF:-} ]]; then
    override=$(realpath -e -- "$KERYX_PACMAN_CONF")
    [[ -f $override ]] || die 'KERYX_PACMAN_CONF must name a build-only pacman configuration file.'
    args+=(-C "$override")
fi

stage=$(mktemp -d "${KERYX_BUILD_PARENT:-$src}/build-XXXXXXXX")
profile=$stage/profile
prepare "$profile" >/dev/null
mkdir -- "$stage/out"
printf 'Building in %s\n' "$stage"
mkarchiso -v "${args[@]}" -m iso -w "$stage/work" -o "$stage/out" "$profile" 2>&1 | tee "$stage/build.log"
(
  cd "$stage/out"
  shopt -s nullglob
  isos=(*.iso)
  [[ ${#isos[@]} = 1 && -s ${isos[0]} ]] || die 'Expected exactly one nonempty ISO.'
  sha256sum -- "${isos[0]}" >SHA256SUMS
)
printf 'ISO and SHA256SUMS: %s/out/\n' "$stage"