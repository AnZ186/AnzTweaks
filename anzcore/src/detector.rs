//! Hardware detection — registry + Win32, no PowerShell.

use std::process::Command;
use winreg::RegKey;
use winreg::enums::*;
use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

#[derive(Debug, Default, Clone)]
pub struct HardwareInfo {
    pub cpu_name: String,
    pub cpu_cores: usize,
    pub cpu_threads: usize,
    pub cpu_speed: u32,
    pub gpu_name: String,
    pub gpu_vram: u64,
    pub gpu_driver: String,
    pub ram_total: u64,
    pub storage_type: String,
    pub is_laptop: bool,
    pub win_ver: String,
    pub win_build: String,
}

fn reg_str(hive: &RegKey, path: &str, name: &str) -> String {
    hive.open_subkey(path)
        .and_then(|k| k.get_value::<String, _>(name))
        .unwrap_or_default()
}

fn reg_dword(hive: &RegKey, path: &str, name: &str) -> u32 {
    hive.open_subkey(path)
        .and_then(|k| k.get_value::<u32, _>(name))
        .unwrap_or(0)
}

fn cmd_out(argv: &[&str]) -> String {
    Command::new(argv[0])
        .args(&argv[1..])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

fn has_battery() -> bool {
    let mut ps: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
    let ok = unsafe { GetSystemPowerStatus(&mut ps) } != 0;
    ok && !matches!(ps.BatteryFlag, 0 | 128 | 255)
}

fn storage_type() -> String {
    // Model semua disk: SSD bisa bukan di index 0 (boot drive belum tentu disk pertama)
    let models = cmd_out(&["cmd", "/c", "wmic", "diskdrive", "get", "Model"]).to_uppercase();
    if models.contains("SSD") || models.contains("NVME") {
        return "SSD".into();
    }
    // MediaType "Fixed hard disk media" ambigu (HDD & SATA SSD sama) — hanya "4"/"ssd" yang pasti
    let out = cmd_out(&["cmd", "/c", "wmic", "diskdrive", "get", "MediaType", "/value"]);
    for line in out.lines() {
        let Some((_, v)) = line.trim().split_once('=') else { continue };
        if matches!(v.trim().to_lowercase().as_str(), "4" | "ssd" | "solid state") {
            return "SSD".into();
        }
    }
    // TRIM aktif (DisableDeleteNotify = 0) = sinyal SSD saat model tak mengandung "SSD"/"NVME"
    if cmd_out(&["cmd", "/c", "fsutil", "behavior", "query", "DisableDeleteNotify"]).contains("DisableDeleteNotify = 0") {
        return "SSD".into();
    }
    "HDD".into()
}

fn physical_cores() -> usize {
    let out = cmd_out(&["cmd", "/c", "wmic", "cpu", "get", "NumberOfCores", "/value"]);
    for line in out.lines() {
        if let Some(v) = line.trim().strip_prefix("NumberOfCores=") {
            if let Ok(n) = v.trim().parse() {
                return n;
            }
        }
    }
    std::thread::available_parallelism().map(|n| n.get()).unwrap_or(0)
}

pub fn detect() -> HardwareInfo {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let mut info = HardwareInfo::default();

    let cv = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    let build = reg_str(&hklm, cv, "CurrentBuildNumber");
    let major = reg_dword(&hklm, cv, "CurrentMajorVersionNumber");
    let minor = reg_dword(&hklm, cv, "CurrentMinorVersionNumber");
    // platform.version() / win32_ver()[1] both report "major.minor.build"
    info.win_ver = format!("{major}.{minor}.{build}");
    info.win_build = info.win_ver.clone();

    let cpu = r"HARDWARE\DESCRIPTION\System\CentralProcessor\0";
    info.cpu_name = reg_str(&hklm, cpu, "ProcessorNameString");
    info.cpu_speed = reg_dword(&hklm, cpu, "~MHz");
    info.cpu_threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(0);

    let mut mem: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    mem.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
    if unsafe { GlobalMemoryStatusEx(&mut mem) } != 0 {
        info.ram_total = mem.ullTotalPhys;
    }

    let gpu_class = r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";
    let mut gpu_is_basic = false;
    for i in 0..16 {
        let sub = format!("{gpu_class}\\{i:04}");
        let name = reg_str(&hklm, &sub, "DriverDesc");
        if name.is_empty() {
            continue; // Slim K: indeks bisa bolong; jangan break
        }
        let is_basic = name.to_lowercase().contains("basic display");
        // GPU nyata selalu menang atas Microsoft Basic Display Adapter (fallback driver)
        if info.gpu_name.is_empty() || (gpu_is_basic && !is_basic) {
            info.gpu_name = name;
            info.gpu_vram = reg_dword(&hklm, &sub, "HardwareInformation.AdapterRAM") as u64;
            info.gpu_driver = reg_str(&hklm, &sub, "DriverVersion");
            gpu_is_basic = is_basic;
        }
    }

    info.is_laptop = has_battery();
    info.cpu_cores = physical_cores();
    info.storage_type = storage_type();
    info
}

pub fn format_specs(i: &HardwareInfo) -> String {
    let mut s = format!("CPU    : {}\n", i.cpu_name);
    if i.cpu_cores > 0 {
        s.push_str(&format!("         {} cores / {} threads @ {} MHz\n", i.cpu_cores, i.cpu_threads, i.cpu_speed));
    }
    s.push_str(&format!("GPU    : {}\n", if i.gpu_name.is_empty() { "N/A" } else { &i.gpu_name }));
    if i.gpu_vram > 0 {
        s.push_str(&format!("         VRAM: {} GB\n", i.gpu_vram / (1024 * 1024 * 1024)));
    }
    if i.ram_total > 0 {
        s.push_str(&format!("RAM    : {} GB\n", i.ram_total / (1024 * 1024 * 1024)));
    }
    s.push_str(&format!("Storage: {}\n", if i.storage_type.is_empty() { "Unknown" } else { &i.storage_type }));
    s.push_str(&format!("Type   : {}\n", if i.is_laptop { "Laptop" } else { "Desktop" }));
    s.push_str(&format!("Windows: {} (build {})", i.win_ver, i.win_build));
    s
}
