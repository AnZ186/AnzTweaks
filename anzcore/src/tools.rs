//! Standalone system tools for AnzTweaks (temp cleaner, restore point, DNS switcher,
//! startup manager, Windows features).

use std::collections::HashSet;
use std::path::PathBuf;
use winreg::RegKey;
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_QUERY_VALUE};

#[derive(Clone)]
pub struct StartupItem {
    pub name: String,
    pub command: String,
    pub source: String,
    pub hive: String,
}

pub fn get_startup_items() -> Vec<StartupItem> {
    let mut items = Vec::new();
    let mut seen = HashSet::new();
    for (hive, path) in [
        ("HKCU", r"Software\Microsoft\Windows\CurrentVersion\Run"),
        ("HKLM", r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run"),
        ("HKCU", r"Software\Microsoft\Windows\CurrentVersion\RunOnce"),
        ("HKLM", r"SOFTWARE\Microsoft\Windows\CurrentVersion\RunOnce"),
    ] {
        let root = if hive == "HKLM" { HKEY_LOCAL_MACHINE } else { HKEY_CURRENT_USER };
        let Ok(key) = RegKey::predef(root).open_subkey_with_flags(path, KEY_QUERY_VALUE) else { continue };
        for entry in key.enum_values().flatten() {
            let name = entry.0;
            if !seen.insert(name.clone()) {
                continue;
            }
            let units: Vec<u16> = entry.1.bytes.chunks_exact(2)
                .map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
            items.push(StartupItem {
                name: name.clone(),
                command: String::from_utf16_lossy(&units).trim_end_matches('\0').to_string(),
                source: path.to_string(),
                hive: hive.to_string(),
            });
        }
    }
    if let Some(appdata) = std::env::var_os("APPDATA") {
        let folder = PathBuf::from(appdata).join(r"Microsoft\Windows\Start Menu\Programs\Startup");
        for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
            let file = entry.file_name().to_string_lossy().to_string();
            if file.to_lowercase().ends_with(".lnk") && seen.insert(file.clone()) {
                items.push(StartupItem {
                    name: file.trim_end_matches(".lnk").to_string(),
                    command: entry.path().to_string_lossy().to_string(),
                    source: "Startup folder".into(),
                    hive: String::new(),
                });
            }
        }
    }
    items
}

pub fn disable_startup_item(name: &str) -> (bool, String) {
    let Some(item) = get_startup_items().into_iter().find(|i| i.name == name) else {
        return (false, format!("{name} tidak ditemukan"));
    };
    if item.source == "Startup folder" {
        match std::fs::remove_file(&item.command) {
            Ok(()) => (true, format!("{} dihapus dari Startup folder", item.name)),
            Err(e) => (false, e.to_string()),
        }
    } else {
        match crate::reg_del(&item.hive, &item.source, &item.name) {
            Ok(()) => (true, format!("{} dinonaktifkan", item.name)),
            Err(e) => (false, e),
        }
    }
}

pub fn feature_list() -> (bool, String) {
    let argv = ["dism".into(), "/online".into(), "/get-features".into(), "/format:table".into()];
    let (ok, out) = crate::run_cmd(&argv);
    if !ok {
        return (false, out);
    }
    let text = out.lines()
        .filter(|l| l.contains('|') && (l.contains("Enabled") || l.contains("Disabled")))
        .take(200)
        .collect::<Vec<_>>()
        .join("\n");
    (true, text)
}

pub fn set_feature(name: &str, enable: bool) -> (bool, String) {
    let argv = [
        "dism".into(),
        "/online".into(),
        if enable { "/enable-feature".into() } else { "/disable-feature".into() },
        format!("/featurename:{name}"),
        "/quiet".into(),
        "/norestart".into(),
    ];
    crate::run_cmd(&argv)
}

pub fn clean_temp() -> (bool, String) {
    let temp = match std::env::var("TEMP") {
        Ok(t) if !t.is_empty() => PathBuf::from(t),
        _ => return (false, "Folder %TEMP% tidak ditemukan".into()),
    };

    let mut freed: u64 = 0;
    let mut failed = 0;

    if let Ok(entries) = std::fs::read_dir(&temp) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                if let Ok(meta) = entry.metadata() {
                    freed += meta.len();
                }
                if std::fs::remove_file(&path).is_err() {
                    failed += 1;
                }
            } else if path.is_dir() {
                // calculate dir size
                for e in walkdir(&path) {
                    if let Ok(m) = e.metadata() {
                        freed += m.len();
                    }
                }
                if std::fs::remove_dir_all(&path).is_err() {
                    failed += 1;
                }
            }
        }
    }

    let mb = freed / (1024 * 1024);
    (failed < 10, format!("Dibersihkan {mb} MB dari folder temporary"))
}

fn walkdir(dir: &std::path::Path) -> Vec<std::fs::DirEntry> {
    let mut files = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                files.extend(walkdir(&path));
            } else {
                files.push(entry);
            }
        }
    }
    files
}

pub fn create_restore_point() -> (bool, String) {
    let argv = [
        "powershell".to_string(),
        "-NoProfile".to_string(),
        "-Command".to_string(),
        "Checkpoint-Computer -Description 'AnzTweaks Safety Checkpoint' -RestorePointType MODIFY_SETTINGS".to_string(),
    ];
    let (ok, out) = crate::run_cmd(&argv);
    if ok {
        (true, "System Restore Point berhasil dibuat".into())
    } else {
        let err = out.to_lowercase();
        if err.contains("denied") || err.contains("access") {
            (false, "Jalankan sebagai Administrator untuk membuat Restore Point".into())
        } else if err.contains("disabled") {
            (false, "System Protection nonaktif — aktifkan di System Properties terlebih dahulu".into())
        } else {
            (false, if out.is_empty() { "Gagal membuat restore point".into() } else { out })
        }
    }
}

pub fn set_dns(provider: &str) -> (bool, String) {
    let (prim, sec) = match provider {
        "Cloudflare" => ("1.1.1.1", "1.0.0.1"),
        "Google" => ("8.8.8.8", "8.8.4.4"),
        "Quad9" => ("9.9.9.9", "149.112.112.112"),
        "OpenDNS" => ("208.67.222.222", "208.67.220.220"),
        "DHCP" | "Default" => ("", ""),
        _ => return (false, format!("Provider DNS tidak dikenal: {provider}")),
    };

    let get_adapters = [
        "powershell".to_string(),
        "-NoProfile".to_string(),
        "-Command".to_string(),
        "Get-NetAdapter -Physical | Where-Object {$_.Status -eq 'Up'} | Get-DnsClientServerAddress | Select-Object -ExpandProperty InterfaceIndex".to_string(),
    ];
    let (ok, out) = crate::run_cmd(&get_adapters);
    if !ok || out.trim().is_empty() {
        return (false, "Tidak ada adapter jaringan aktif yang ditemukan".into());
    }

    let mut fails = Vec::new();
    for line in out.lines() {
        let idx = line.trim();
        if idx.is_empty() {
            continue;
        }

        if prim.is_empty() {
            let cmd = ["netsh".into(), "interface".into(), "ip".into(), "set".into(), "dns".into(), format!("name={idx}"), "source=dhcp".into()];
            if !crate::run_cmd(&cmd).0 {
                fails.push(idx.to_string());
            }
        } else {
            let cmd1 = ["netsh".into(), "interface".into(), "ip".into(), "set".into(), "dns".into(), format!("name={idx}"), "source=static".into(), format!("addr={prim}"), "register=primary".into()];
            let ok1 = crate::run_cmd(&cmd1).0;
            let ok2 = if !sec.is_empty() {
                let cmd2 = ["netsh".into(), "interface".into(), "ip".into(), "add".into(), "dns".into(), format!("name={idx}"), format!("addr={sec}"), "index=2".into()];
                crate::run_cmd(&cmd2).0
            } else {
                true
            };
            if !ok1 || !ok2 {
                fails.push(idx.to_string());
            }
        }
    }

    if fails.is_empty() {
        let label = if prim.is_empty() { "DHCP (Otomatis)" } else { provider };
        (true, format!("DNS berhasil diset ke {label}"))
    } else {
        (false, format!("Gagal set DNS di adapter: {}", fails.join(", ")))
    }
}

pub fn run_latency_test() -> (bool, String) {
    let targets = ["1.1.1.1", "8.8.8.8", "google.com"];
    let mut reports = Vec::new();

    for target in targets {
        let argv = ["ping".to_string(), "-n".to_string(), "3".to_string(), target.to_string()];
        let (ok, out) = crate::run_cmd(&argv);
        if ok {
            let avg = out.lines().find(|l| l.contains("Average") || l.contains("Rata-rata"))
                .map(|l| l.trim().to_string())
                .unwrap_or_else(|| "OK".to_string());
            reports.push(format!("{target} ({avg})"));
        } else {
            reports.push(format!("{target} (Gagal)"));
        }
    }
    (true, reports.join(" | "))
}
