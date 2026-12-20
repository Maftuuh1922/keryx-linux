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

## Membangun dan memasang

Keryx dibangun dari sumber dan berlisensi MIT, jadi siapa pun dapat
memakai, memodifikasi, dan memasang ulang. Belum ada ISO siap-cetak di
repo ini (lihat [Status](#status)); ISO yang sudah diaudit dan diuji boot
akan diterbitkan sebagai [Rilis](../../releases), bukan commit besar di
riwayat Git.

**Prasyarat (mesin build):** Arch Linux x86-64, Rust/Cargo, C linker,
pkg-config, dan GTK3 untuk lapisan desktop. Membuat ISO memerlukan
`archiso` resmi dan sangat disarankan dilakukan di VM kosong — jangan
menulis ke disk yang berisi data penting.

**Desktop saja (pengembangan / pengujian):**

    cargo build --release --manifest-path crates/shell/Cargo.toml
    cargo test --manifest-path crates/shell/Cargo.toml

**ISO Arch (di dalam VM, bukan di host berisi data):**

    ./scripts/prepare-build.sh ./out/archiso-source
    ./out/archiso-source/build.sh --check   # verifikasi tanpa menulis apa pun
    sudo ./out/archiso-source/build.sh      # hanya di VM; menghasilkan file ISO

Periksa [docs/VALIDATION.md](docs/VALIDATION.md) untuk apa yang benar-benar
sudah diuji, dan [docs/HANDOFF.md](docs/HANDOFF.md) untuk batas keamanan
serta daftar pemeriksaan sebelum memasang ke perangkat nyata.

## Status

Desktop Rust sedang dikembangkan. **Belum ada ISO Rust yang diterbitkan di
repo ini.** Komponen yang sudah diuji dan batas pengujiannya tercantum di
[catatan validasi](docs/VALIDATION.md). Jangan menganggap hasil uji VM
sebagai jaminan kompatibilitas semua laptop.

Keryx bukan OS yang seluruhnya ditulis dalam Rust: kernel dan paket inti
tetap berasal dari Arch Linux. Yang diprioritaskan dalam Rust adalah lapisan
desktop dan komponen baru Keryx.
