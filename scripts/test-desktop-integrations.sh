#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
base=desktop/archiso/overlay
KERYX_STATUS_READONLY=1 sh "$base/usr/local/bin/keryx-idle"
grep -Fxq swayidle desktop/archiso/packages.x86_64
grep -Fxq xdg-desktop-portal-gnome desktop/archiso/packages.x86_64
grep -Fxq org.freedesktop.impl.portal.ScreenCast=gnome "$base/etc/skel/.config/xdg-desktop-portal/niri-portals.conf"
grep -Fxq org.freedesktop.impl.portal.FileChooser=gtk "$base/etc/skel/.config/xdg-desktop-portal/niri-portals.conf"
printf '%s\n' 'PASS desktop integration checks (not a screen cast or PAM test)'
