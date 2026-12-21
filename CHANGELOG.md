# Riwayat perubahan

Semua perubahan penting Keryx Linux dicatat di berkas ini. Yang terbaru di atas.
Format mengikuti [Keep a Changelog](https://keepachangelog.com/id/1.1.0/), dan
penomoran mengikuti [Semantic Versioning](https://semver.org/lang/id/).

## [0.3.0-rc.4] — 2026-12-21

- Verifikasi keymap konsol pada sistem target tanpa menjalankan `localectl` dalam kontainer sementara. RC3 berhenti di tahap tersebut sebelum bootloader dipasang; pengujian instalasi RC4 masih diperlukan.

## [0.3.0-rc.3] — 2026-12-21

Pratinjau desktop live x86-64, bukan rilis instalasi stabil.

- Dynamic Notch ringkas saat idle; kartu notifikasi membuka dan menutup dengan animasi, kecuali dalam mode Hemat.
- Pintasan resize, fullscreen, dan floating; panel perangkat dengan grafik berdasarkan data yang tersedia.
- Startup wallpaper menunggu output Wayland; installer Keryx menampilkan ringkasan akun dan konfirmasi disk terpisah.
- Integrasi portal screen sharing, GTKLock, dan auto-lock untuk sistem terpasang. Instalasi sampai reboot, screen sharing, dan autentikasi PAM masih perlu diverifikasi.

## [0.2.0] — 2026-12-20

Rilis pertama (ditandai) dari lapisan desktop Rust Keryx. **Source release** —
 artefak ISO yang bisa boot belum attached; lihat [Catatan rilis](#catatan-rilis).

### Ditambahkan

- **Dynamic Island** (layer-shell): notifikasi, media MPRIS, lirik sinkron, dan
  sampul bulat; finish/gaya menyebar ke seluruh jendela Keryx.
- **Task Manager**: 10 halaman (Windows × btop), meter ASCII, CPU per-core,
  aplikasi startup, layanan, aplikasi default, dan tabel proses dari `/proc`.
- **Bilah status**: Wi-Fi, Bluetooth, volume, baterai, dan Ethernet — dengan
  kontrol yang aman secara read-only dan guard konfirmasi untuk aksi memutus.
- **Detail baterai advance**: kesehatan %, siklus, Wh, dan estimasi waktu
  (fungsi murni, teruji) + grafik riwayat ASCII yang tersimpan antar-sesi.
- **Tampilan advance**: transparansi global (`alpha`) dan toggle blur jendela
  aplikasi/terminal sebagai `window-rule background-effect` niri terkelola
  (divalidasi `niri validate`).
- **App Drawer/launcher**, **Pusat Pengaturan**, dan **terminal dashboard** responsif.
- **Overlay archiso**: paket, profil install, konfigurasi skel, ikon wordmark/grid.
- **LICENSE MIT** (sesuai metadata crate) agar proyek dapat dipakai siapa pun.
- **README**: quickstart bangun/pasang, pratinjau visual, dan badge.

### Diverifikasi

- Tes: `keryx-shell` lib 11 lulus, bin 20 lulus (1 di-ignore); `keryx-metrics` 3 lulus.
- Build release bersih; konfigurasi niri serta rule tergenerated tervalidasi
  `niri validate`.

### Catatan rilis

- **Source release.** Belum ada artefak ISO. ISO yang sudah diaudit dan teruji
  boot akan attached pada rilis berikutnya setelah verifikasi di VM kosong.
- Keryx bukan OS yang seluruhnya Rust; kernel dan paket inti tetap Arch Linux.

## Fondasi (sebelum 0.2.0)

- Repositori awal, profil archiso pertama, dan handoff pemelihara
  (`docs/HANDOFF.md`, `docs/ARCHITECTURE.md`, `docs/ROADMAP.md`).
