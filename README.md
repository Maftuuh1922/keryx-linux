<div align="center">
  <h1>Keryx Linux</h1>
  <p><b>Desktop Arch dengan niri, kontrol Rust, dan antarmuka Indonesia.</b></p>
  <p>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-informational" alt="MIT"></a>
    <a href="https://github.com/Maftuuh1922/keryx-linux/releases/latest"><img src="https://img.shields.io/github/v/release/Maftuuh1922/keryx-linux?label=rilis" alt="Rilis"></a>
    <img src="https://img.shields.io/badge/Arch%20Linux-x86--64-1793d1" alt="Arch x86-64">
    <img src="https://img.shields.io/badge/Wayland-niri-2b2b2b" alt="niri">
    <img src="https://img.shields.io/badge/desktop-Rust%20%2B%20GTK3-b74c16" alt="Rust + GTK3">
  </p>
</div>

**Keryx adalah distro independen berbasis Arch dengan lapisan desktop Rust-first.**
Kernel dan paket inti tetap Arch Linux; niri menyusun jendela; kontrol desktop
(status, notifikasi, pengaturan, monitor) ditulis dalam Rust dan terasa akrab
bagi pengguna Linux maupun pendatang dari Windows.

![Desktop Keryx dengan wallpaper Akropolis dan tiga kapsul panel](docs/screenshots/niri-desktop.jpg)

**Pratinjau sesi niri terisolasi, bukan boot ISO.** Terminal membaca sistem host Omarchy. Angka RAM di bawah bukan ukuran konsumsi Keryx.

![Terminal Alacritty dengan kuil ASCII dari keryx-fetch](docs/screenshots/niri-terminal.jpg)

| Pengaturan · Super + I | Notifikasi lokal · Super + Shift + N |
|:---:|:---:|
| ![Ringkasan](docs/screenshots/niri-settings.jpg) | ![Pesan uji melalui D-Bus privat](docs/screenshots/niri-history.jpg) |

**Pintasan:** `Super + Enter` terminal · `Super + Space` aplikasi · `Ctrl + Shift + Esc` pengelola tugas · `Super + B` btop.

## Fitur

- **Bilah status & Pusat Kendali** — Wi-Fi, Bluetooth, volume, baterai (kesehatan,
  Wh, riwayat ASCII), dan Ethernet dalam kapsul rapi; kontrol perangkat belum diuji di ISO.
- **Dynamic Island** — notifikasi, media MPRIS, lirik sinkron, sampul bulat; gaya
  dapat diatur di pengaturan tampilan.
- **Task Manager** — hibrida Windows × btop: 10 halaman, meter ASCII, CPU per-core,
  startup, layanan, aplikasi default, dan tabel proses dari `/proc`.
- **App Drawer**, **Pusat Pengaturan**, dan **terminal dashboard** responsif.
- **Identitas sendiri** — wordmark KERYX, wallpaper Akropolis/Talaria/Nox, aksen
  mengikuti wallpaper, mode tampilan Solid sampai Liquid Glass.

## Bangun citra live di VM

**v0.2.0 hanya berisi kode sumber.** ZIP GitHub bukan ISO. Gunakan VM Arch Linux x86-64 terpisah tanpa drive fisik atau folder host. Siapkan `base-devel`, `rust`, `gtk3`, `gtk-layer-shell`, `archiso` dan `git` di VM. Jalankan dari akar repositori sebagai pengguna biasa; hanya langkah terakhir memerlukan sudo di VM.

```sh
cargo build --release --manifest-path crates/shell/Cargo.toml   # desktop saja
./scripts/prepare-build.sh ./out/archiso-source                 # sumber ISO
./out/archiso-source/build.sh --check                           # verifikasi
sudo ./out/archiso-source/build.sh                              # ISO (hanya di VM)
```

[Rilis](https://github.com/Maftuuh1922/keryx-linux/releases) ·
[Riwayat perubahan](CHANGELOG.md) ·
[Arsitektur](docs/ARCHITECTURE.md) ·
[Roadmap](docs/ROADMAP.md) ·
[Validasi](docs/VALIDATION.md) ·
[Handoff](docs/HANDOFF.md)

## Status

Prototype **0.2** — lapisan desktop Rust sedang dikembangkan dan diuji pada sesi
Wayland terisolasi. **Belum ada ISO yang diterbitkan**; ISO teruji boot akan
dilepas di [Rilis](https://github.com/Maftuuh1922/keryx-linux/releases) setelah
verifikasi di VM kosong. Hasil uji VM bukan jaminan kompatibilitas semua laptop,
dan Keryx bukan OS yang seluruhnya ditulis dalam Rust: kernel serta paket inti
tetap berasal dari Arch Linux.