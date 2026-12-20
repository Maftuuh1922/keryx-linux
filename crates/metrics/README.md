# keryx-metrics

Rust CLI dengan standard library saja. Mengambil sampel CPU 100 ms, memori
berdasarkan MemAvailable, dan status carrier LAN/Wi-Fi. Ini tidak menguji
akses internet, dan tidak membaca nama jaringan, alamat IP, log, atau akun.
Field yang gagal dibaca bernilai null. Tidak ada daemon, telemetry, atau
akses root.

Build: cargo build --release --offline
Test: cargo test --offline
