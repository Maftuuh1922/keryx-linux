<p align="center">
  <h1>Keryx Linux</h1>
  <p><b>Desktop Arch yang ringan, tenang, dan mudah dipelajari.</b></p>
  <p>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-informational" alt="MIT"></a>
    <a href="https://github.com/Maftuuh1922/keryx-linux/releases/latest"><img src="https://img.shields.io/github/v/release/Maftuuh1922/keryx-linux?label=rilis" alt="Rilis"></a>
    <img src="https://img.shields.io/badge/Arch%20Linux-x86--64-1793d1" alt="Arch x86-64">
    <img src="https://img.shields.io/badge/Wayland-niri-2b2b2b" alt="niri">
    <img src="https://img.shields.io/badge/desktop-Rust%20%2B%20GTK3-b74c16" alt="Rust + GTK3">
  </p>
</p>

**Keryx adalah distro independen berbasis Arch dengan lapisan desktop Rust-first.**
Kernel dan paket inti tetap Arch Linux; niri menyusun jendela; kontrol desktop
(status, notifikasi, pengaturan, monitor) ditulis dalam Rust dan terasa akrab
bagi pengguna Linux maupun pendatang dari Windows.

## Fitur

- **Bilah status & Pusat Kendali** — Wi-Fi, Bluetooth, volume, baterai (kesehatan,
  Wh, riwayat ASCII), dan Ethernet dalam kapsul rapi; klik membuka kontrol yang benar.
- **Dynamic Island** — notifikasi, media MPRIS, lirik sinkron, sampul bulat; gaya
  visualnya menyebar ke seluruh jendela Keryx.
- **Task Manager** — hibrida Windows × btop: 10 halaman, meter ASCII, CPU per-core,
  startup, layanan, aplikasi default, dan tabel proses dari `/proc`.
- **App Drawer**, **Pusat Pengaturan** lengkap, dan **terminal dashboard** responsif.
- **Identitas sendiri** — wordmark KERYX, wallpaper Akropolis/Talaria/Nox, aksen
  mengikuti wallpaper, mode tampilan Solid sampai Liquid Glass.

![Pusat Kendali Keryx](docs/screenshots/control-center-rust.png)

*Pusat Kendali Rust — pratinjau aplikasi, bukan hasil boot ISO.*

## Bangun & pasang

Berlisensi MIT — siapa pun dapat memakai dan memodifikasinya. **ISO siap-cetak
belum diterbitkan**; bangun dari sumber (sangat disarankan di VM kosong):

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
