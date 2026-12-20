mod fetch;
use keryx_metrics::{network_link, CpuTimes, Memory};
use std::{fs, path::Path, thread, time::Duration};

fn sample() -> Option<CpuTimes> {
    CpuTimes::parse(&fs::read_to_string("/proc/stat").ok()?)
}

fn main() {
    if std::env::args_os().len() == 2
        && std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--fetch"))
    {
        return fetch::show();
    }
    let panel = std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--panel"));
    if std::env::args_os().len() != 1 + usize::from(panel) {
        eprintln!("Usage: keryx-metrics [--panel|--fetch]");
        std::process::exit(2);
    }
    let cpu = sample().and_then(|prev| {
        thread::sleep(Duration::from_millis(100));
        prev.busy_percent(&sample()?)
    });
    let mem = fs::read_to_string("/proc/meminfo")
        .ok()
        .as_deref()
        .and_then(Memory::parse);
    if panel {
        let pct = |v: Option<u8>| v.map_or_else(|| "—".into(), |x| format!("{x}%"));
        println!(
            "CPU {}  RAM {}",
            pct(cpu),
            pct(mem.as_ref().map(Memory::used_percent))
        );
        return;
    }
    let link = network_link(Path::new("/sys/class/net"));
    fn number(v: Option<u8>) -> String {
        v.map_or_else(|| "null".into(), |x| x.to_string())
    }
    let link = link.map_or_else(|| "null".to_owned(), |s| format!("\"{}\"", s.label()));
    println!(
        "{{\"cpu_usage_percent\":{},\"memory_usage_percent\":{},\"network_carrier\":{}}}",
        number(cpu),
        number(mem.as_ref().map(Memory::used_percent)),
        link
    );
}
