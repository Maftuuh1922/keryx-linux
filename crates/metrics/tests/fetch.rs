use std::process::Command;
#[test]
fn dashboard_fits_terminal() {
    for width in [32, 60, 74, 80, 110] {
        let output = Command::new(env!("CARGO_BIN_EXE_keryx-metrics"))
            .arg("--fetch")
            .env("COLUMNS", width.to_string())
            .env("NO_COLOR", "1")
            .output()
            .unwrap();
        assert!(output.status.success());
        let s = String::from_utf8(output.stdout).unwrap();
        for key in ["KERYX", "Perangkat", "RAM", "Kernel", "Sesi"] {
            assert!(s.contains(key), "{s}");
        }
        if width >= 60 { assert!(s.contains("█")); }
        assert!(!s.contains('\x1b'));
        for line in s.lines() {
            assert!(line.chars().count() < width, "{width}: {line}");
        }
    }
}