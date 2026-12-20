use keryx_metrics::{network_link, CpuTimes, Memory};
use std::{fs, path::Path, thread, time::Duration};

fn sample() -> Option<CpuTimes> {
    CpuTimes::parse(&fs::read_to_string("/proc/stat").ok()?)
}

fn main() {
    if std::env::args().len() != 1 {
        eprintln!("Usage: keryx-metrics (reports local aggregate state as JSON)");
        std::process::exit(2);
    }
    let cpu = sample().and_then(|prev| {
        thread::sleep(Duration::from_millis(100));
        prev.busy_percent(&sample()?)
    });
    let mem = fs::read_to_string("/proc/meminfo").ok().as_deref().and_then(Memory::parse);
    let link = network_link(Path::new("/sys/class/net"));
    fn number(v: Option<u8>) -> String { v.map_or_else(|| "null".into(),|x| x.to_string()) }
    let link = link.map_or_else(|| "null".to_owned(),|s| format!("\"{}\"",s.label()));
    println!("{{\"cpu_usage_percent\":{},\"memory_usage_percent\":{},\"network_carrier\":{}}}",
             number(cpu),number(mem.as_ref().map(Memory::used_percent)),link);
}
