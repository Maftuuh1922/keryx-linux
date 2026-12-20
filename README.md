# Keryx Linux

**Desktop Arch yang ringan, tenang, dan mudah dipelajari.**

Keryx Linux adalah proyek independen dengan desktop **Rust-first**. Dasar
sistem tetap Arch Linux. Keryx memakai niri untuk susunan jendela dan
membangun kontrol desktop yang terasa akrab, baik untuk pengguna Linux lama
maupun yang baru pindah dari Windows.

[Mulai melanjutkan](docs/HANDOFF.md) · [Arsitektur](docs/ARCHITECTURE.md) · [Roadmap](docs/ROADMAP.md) · [Validasi](docs/VALIDATION.md)

## Prinsip desain

- **Fitur penting mudah ditemukan.** Pencarian aplikasi, pengaturan tampilan
  dan ikon, Wi-Fi, volume, notifikasi, dan monitor sistem tersedia tanpa perlu
  menghafal perintah.
- **Efek bukan beban wajib.** Animasi bisa dipangkas, wallpaper tidak bergerak
  secara default, dan tidak ada model AI yang otomatis berjalan di latar.
- **Perangkat tetap di tangan pengguna.** Pemasang menunjukkan peringatan
  serta tujuan sebelum menulis. Fitur asisten bersifat opsional dan tidak
  mengambil alih disk, akun, atau izin.
- **Identitas sendiri.** Wordmark KERYX, wallpaper Akropolis dan Talaria,
  aksen yang mengikuti wallpaper, serta ikon status yang konsisten.

## Pratinjau visual

![Pratinjau tampilan Keryx dengan Akropolis dan panel kapsul](docs/screenshots/preview-02-live.jpg)

*Sesi live dari prototipe 0.2 sebelum migrasi desktop Rust. Ini bukan screenshot niri.*

![Pusat Kendali Rust dan terminal Alacritty dengan btop](docs/screenshots/control-center-terminal.jpg)

*Pusat Kendali dan terminal Alacritty menjalankan btop di layar uji. Ini pratinjau aplikasi, bukan hasil boot ISO niri atau tolok ukur RAM.*

## Lanjutkan pembangunan

Ikuti [brief handoff](docs/HANDOFF.md) untuk kebutuhan produk, langkah build,
batas keamanan, dan daftar pemeriksaan. Source ada di crates/ serta
desktop/archiso/.

## Status

Desktop Rust sedang dikembangkan. **Belum ada ISO Rust yang diterbitkan di
repo ini.** Komponen yang sudah diuji dan batas pengujiannya tercantum di
[catatan validasi](docs/VALIDATION.md). Jangan menganggap hasil uji VM
sebagai jaminan kompatibilitas semua laptop.

Keryx bukan OS yang seluruhnya ditulis dalam Rust: kernel dan paket inti
tetap berasal dari Arch Linux. Yang diprioritaskan dalam Rust adalah lapisan
desktop dan komponen baru Keryx.
