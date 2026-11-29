//! Hardware-based recommendation profile (ported from profiles.py).

use crate::detector::HardwareInfo;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;

const DATA_JSON: &str = include_str!("../recommend_data.json");

#[derive(Deserialize)]
struct Data {
    always: Vec<(String, String)>,
    never: Vec<(String, String)>,
}

fn data() -> &'static Data {
    static D: OnceLock<Data> = OnceLock::new();
    D.get_or_init(|| serde_json::from_str(DATA_JSON).expect("recommend_data.json invalid"))
}

fn supports_hags(name: &str) -> bool {
    if name.is_empty() {
        return false;
    }
    const SKIP: [&str; 7] = [
        "microsoft basic display", "virtualbox", "vmware", "parsec",
        "intel(r) uhd", "intel(r) hd", "intel(r) iris",
    ];
    let low = name.to_lowercase();
    !SKIP.iter().any(|s| low.contains(s))
}

pub fn recommend(info: &HardwareInfo) -> HashMap<(String, String), bool> {
    let mut recs: HashMap<(String, String), bool> = HashMap::new();
    fn put(recs: &mut HashMap<(String, String), bool>, cat: &str, label: &str, v: bool) {
        recs.insert((cat.to_string(), label.to_string()), v);
    }

    for (cat, label) in &data().always {
        put(&mut recs, cat, label, true);
    }

    let ssd = info.storage_type == "SSD";
    let gpu = info.gpu_name.to_lowercase();
    let is_nvidia = gpu.contains("nvidia");
    let is_amd = gpu.contains("amd") || gpu.contains("radeon");
    let ram_gb = info.ram_total / (1024 * 1024 * 1024);
    let desk = !info.is_laptop;

    let rules: [(&str, &str, bool); 22] = [
        ("Performance", "High Performance Power Plan", desk),
        ("Performance", "Disable Prefetcher/Superfetch", ssd),
        ("Performance", "Enable TRIM", ssd),
        ("Services", "Disable SysMain", ssd),
        ("Services", "Disable Tablet Input", desk),
        ("Network", "Disable IPv6", false),
        ("Network", "Disable TCP Auto-Tuning", true),
        ("Network", "Disable Delivery Optimization", true),
        ("Network", "Disable Auto Driver Updates", true),
        ("Explorer", "Remove OneDrive", false),
        ("Input & UI", "Disable USB Selective Suspend", desk),
        ("Privacy", "Disable NVIDIA Telemetry", is_nvidia),
        ("Performance", "Merge Svchost Processes", ram_gb >= 4),
        ("Latency", "Processor Boost Aggressive", desk),
        ("Tasks", "Disable Scheduled Defrag", ssd),
        ("Latency", "Disable HPET (needs reboot)", true),
        ("Latency", "Enable GPU Hardware Scheduling", supports_hags(&info.gpu_name)),
        ("Latency", "Optimize Power Settings", desk),
        ("Latency", "Disable Power Throttling", desk),
        ("Latency", "NVIDIA PowerMizer Max Perf", is_nvidia),
        ("Latency", "AMD GPU Max Performance", is_amd),
        ("Latency", "Disable RAM Compression", ram_gb >= 8),
    ];
    for (cat, label, v) in rules {
        put(&mut recs, cat, label, v);
    }

    for (cat, label) in &data().never {
        put(&mut recs, cat, label, false);
    }
    recs
}
