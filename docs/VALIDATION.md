# Validasi

- Pratinjau 0.2 sebelum migrasi berhasil boot UEFI di QEMU tanpa disk instalasi.
  Screenshot yang dilabeli pratinjau berasal dari boot itu.
- Profil niri: KDL divalidasi dengan niri 26.04. Struktur staging source
  dibuat dengan tiga biner Rust; belum ada ISO niri yang di-boot.
- Metrik Rust: 3 tes lulus. Pusat Pengaturan Rust: 3 tes lulus serta uji GUI
  nyata di layar virtual; screenshot aplikasi bukan screenshot ISO.
- Notifikasi Rust: 8 tes lulus, termasuk D-Bus dalam memori. IPC pada bus
  sesi desktop asli masih perlu uji.
- Belum diuji: pemasangan sampai boot ulang, Secure Boot, driver laptop
  fisik, sleep/wake, dan integrasi model asisten.
