# Arsitektur

| Lapisan | Pilihan | Batas |
|---|---|---|
| Sistem dasar | Arch Linux, repo resmi | Kernel dan driver tetap Linux |
| Sesi Wayland | niri | Profil x86-64; kompatibilitas perangkat masih diuji |
| Panel | Rust/Wayland + ikon Keryx | Tampilkan status terukur, bukan angka rekayasa |
| Pengaturan dan peluncur | Rust | Berjalan saat dibuka; tanpa akses root |
| Notifikasi | Rust + D-Bus sesi | Riwayat terbatas dan lokal, mode Jangan Ganggu |
| Monitor | Rust metrics + opsi monitor TUI | Pembacaan carrier tidak berarti internet bekerja |
| Terminal | Alacritty + tema Keryx | Konfigurasi ditujukan ke Rust desktop |
| Asisten | Penghubung opsional | Tidak terpasang sebagai proses latar bawaan |
| Pemasang | Profil live dan backend terpandu | Butuh uji disk VM dan boot ulang sebelum distribusi umum |

## Alur sesi

Boot ISO → sesi live → pengenalan keyboard → pengaturan perangkat → opsi
instalasi terpisah. Pengguna dapat menutup pemasang dan kembali ke desktop
tanpa memilih drive. Pengujian bermula di VM tanpa disk penting.

## Keamanan dan privasi

Notifikasi dan metrik diproses lokal. Riwayat notifikasi tidak diunggah.
Peluncur hanya membuka aplikasi yang dipilih. Pengelola sesi tidak menjalankan
perintah shell dari notifikasi. Konfigurasi login, kredensial model, dan
artefak VM tidak diikutkan di repositori publik.
