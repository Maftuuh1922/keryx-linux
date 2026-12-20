# Handoff pembangunan Keryx Linux

Repo: https://github.com/Maftuuh1922/keryx-linux

## Mandat

Lanjutkan Keryx sebagai desktop Linux independen berbasis **Arch x86‑64 +
niri**. Tulis komponen desktop Keryx dalam Rust; jangan mengganti kernel Linux
atau mengeklaim seluruh distro ditulis dalam Rust. Pertama buktikan sesi live
di VM. Jangan menyentuh drive pengguna atau menerbitkan ISO baru sebelum
verifikasi dan persetujuan pemilik.

### Yang diminta

- **Identitas.** Wallpaper awal Akropolis (kuil Yunani, halftone dan aksen ASCII
  halus); Talaria bersayap pilihan kedua; Nox cadangan. Wordmark berupa teks
  **KERYX**, bukan huruf K tunggal atau ikon jadi milik proyek lain. Aksen
  mengikuti wallpaper, dengan pilihan override. Buat screenshot desktop asli
  beserta terminal, bukan mockup.
- **Panel.** Tiga kapsul rounded, ikon sederhana dan orisinal. CPU (chip), RAM,
  LAN (port), Wi‑Fi (sinyal asli), volume, notifikasi, baterai ketika tersedia,
  daya, dan jam. Klik ikon harus membuka kontrol yang benar. Jangan
  menyamakan bentuk ikon dengan referensi lain. Sediakan akses monitor btop.
- **Pusat Pengaturan.** Indonesian-first, mudah untuk pengguna Windows:
  Aplikasi, Tampilan, Wallpaper, Ikon, Aksen, Animasi, Bahasa, Layar,
  Audio, Jaringan, Bluetooth jika tersedia, Aksesibilitas, Pintasan dan Daya.
  Mode Solid/Transparan/Blur/Liquid Glass/Hemat. Solid default; blur/kaca
  hanya jika kompositor dan perangkat benar-benar mendukungnya. Tampilkan
  keterbatasan, jangan berpura-pura sebuah toggle sudah mengubah sistem.
- **Notifikasi.** Pop-up bila sesuai, inbox lokal, riwayat, Jangan Ganggu,
  tombol bersihkan eksplisit. Tidak mengirim riwayat keluar dan tidak
  menjalankan aksi dari isi notifikasi.
- **Installer dan laptop.** Sesi live tanpa akun/password pribadi; tampilan
  installer sendiri. Drive tidak dipilih otomatis. Pemasang yang menyentuh
  disk harus menampilkan tinjauan dan konfirmasi terpisah. Uji GPU, kecerahan,
  Wi-Fi, audio, trackpad, tidur/bangun dan monitor. Jangan menjanjikan
  kompatibilitas semua laptop atau spesifikasi minimum tanpa pengukuran.
- **Asisten.** Opsional, tidak berjalan otomatis, tanpa kunci/API bawaan,
  tanpa akses root. Mulai dengan pelaporan status dan aksi desktop yang
  bisa dibatalkan. Perubahan disk, akun, serta privilege tetap manual.

## Yang sudah ada

| Komponen | Status |
| --- | --- |
| crates/metrics | Rust tanpa dependensi; tiga tes unit lulus. |
| crates/shell | Aplikasi Rust dengan GTK3; tiga tes unit lulus; tampilan dan perubahan preferensi diuji di layar virtual terisolasi. |
| crates/notify | Biner Rust; delapan tes lulus, termasuk pesan D-Bus terserialisasi dalam memori. Bus sesi desktop yang nyata belum diuji. |
| desktop/archiso | Profil niri; KDL divalidasi dengan niri resmi. Susunan file berhasil dibuat. Belum ada boot ISO gabungan. |
| Installer | Frontend transisi, bukan pengganti installer Rust. Alur disk tidak diuji sampai tuntas. |

Lihat juga docs/ARCHITECTURE.md, docs/ROADMAP.md, dan docs/VALIDATION.md.

## Mulai

Gunakan **VM Arch Linux x86‑64 milikmu**, bukan mesin yang menyimpan data
penting. Diperlukan Rust/Cargo, C linker, pkg-config, GTK3 untuk build shell,
dan archiso resmi. Pertahankan pemeriksaan tanda tangan paket. Setelah
meninjau source, pada mesin build yang sesuai:

    ./scripts/prepare-build.sh ./out/archiso-source
    ./out/archiso-source/build.sh --check
    sudo ./out/archiso-source/build.sh

Perintah terakhir membangun file ISO, bukan memasang ke disk. Jangan
menjalankannya di luar VM atau mengubah struktur perangkat tanpa meminta
konfirmasi. Gunakan build baru di VM lain **tanpa disk penting**. Uji
boot UEFI, panel klik, Super+I, pencarian aplikasi, terminal, notifikasi
dengan pesan sintetis, dan perubahan wallpaper/aksen. Uji boot pemasangan
sampai reboot hanya pada disk VM kosong yang dipilih eksplisit.

## Laporan yang harus dikembalikan

1. SHA commit, letak build, dan checksum ISO jika benar-benar terbentuk.
2. Daftar pengujian yang lulus, gagal, atau tidak dijalankan.
3. Screenshot **desktop + terminal** dan **pengaturan/riwayat notifikasi**
   dari ISO yang sama. Beri label jelas jika gambar hanya pratinjau aplikasi.
4. Risiko kompatibilitas dan langkah berikutnya. Jangan unggah file besar
   ke Git history; gunakan rilis setelah audit file dan lisensi.
