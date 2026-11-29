//! Backup / restore: registry exports, service start types, hosts, BCD, Appx list.

use serde::Deserialize;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const DATA_JSON: &str = include_str!("../backup_data.json");
const HOSTS: &str = r"C:\Windows\System32\drivers\etc\hosts";

#[derive(Deserialize)]
struct Data {
    #[serde(rename = "REGISTRY_PATHS")]
    registry_paths: Vec<String>,
    #[serde(rename = "SERVICES")]
    services: Vec<String>,
}

fn data() -> &'static Data {
    static D: OnceLock<Data> = OnceLock::new();
    D.get_or_init(|| serde_json::from_str(DATA_JSON).expect("backup_data.json invalid"))
}

/// Backups live at the Cargo workspace root (or the legacy Python root).
pub fn root() -> PathBuf {
    let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("."));
    let start = exe.parent().map(Path::to_path_buf).unwrap_or_else(|| PathBuf::from("."));
    let mut dir = start.clone();
    for _ in 0..5 {
        if dir.join("Cargo.toml").is_file() || dir.join("src").is_dir() {
            return dir.join("backups");
        }
        match dir.parent() {
            Some(p) => dir = p.to_path_buf(),
            None => break,
        }
    }
    start.join("backups")
}

/// Append diagnostic line. Silent failure: logging must never block a tweak.
pub fn log(line: &str) {
    let dir = root().join("logs");
    let _ = std::fs::create_dir_all(&dir);
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs()).unwrap_or(0);
    let _ = std::fs::OpenOptions::new().create(true).append(true)
        .open(dir.join("anztweaks.log"))
        .and_then(|mut f| std::io::Write::write_all(&mut f, format!("{secs} {line}\n").as_bytes()));
}

pub fn timestamp() -> String {
    // shortcut: local time via cmd-free chrono-less formatting, Windows-only
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;
    let (y, m, d, hh, mm, ss) = civil_from_unix(now);
    format!("{y:04}-{m:02}-{d:02}_{hh:02}-{mm:02}-{ss:02}")
}

/// days-from-civil inverse (Howard Hinnant) — avoids a date crate.
fn civil_from_unix(ts: i64) -> (i64, u32, u32, u32, u32, u32) {
    let days = ts.div_euclid(86400);
    let secs = ts.rem_euclid(86400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    (
        if m <= 2 { y + 1 } else { y },
        m,
        d,
        (secs / 3600) as u32,
        (secs % 3600 / 60) as u32,
        (secs % 60) as u32,
    )
}

fn cmd(argv: &[&str]) -> (bool, String) {
    let owned: Vec<String> = argv.iter().map(|s| s.to_string()).collect();
    crate::run_cmd(&owned)
}

fn backup_registry(dir: &Path) -> serde_json::Map<String, serde_json::Value> {
    let reg_dir = dir.join("registry");
    let _ = std::fs::create_dir_all(&reg_dir);
    let mut out = serde_json::Map::new();
    for rp in &data().registry_paths {
        let fname = format!(
            "{}.reg",
            rp.replace('\\', "_").replace(' ', "_").replace(['{', '}'], "")
        );
        let fpath = reg_dir.join(&fname);
        let (ok, err) = cmd(&["reg", "export", rp, &fpath.to_string_lossy(), "/y"]);
        let status = if ok {
            "saved".to_string()
        } else if err.contains("does not exist") {
            format!("missing ({err})")
        } else {
            format!("error: {err}")
        };
        out.insert(rp.clone(), json!(status));
    }
    out
}

fn parse_start_type(out: &str) -> Option<String> {
    out.lines().find_map(|l| {
        let t = l.trim();
        let rest = t.strip_prefix("START_TYPE")?;
        let v = rest.trim_start_matches(|c: char| c == ':' || c.is_whitespace());
        let digits: String = v.chars().take_while(|c| c.is_ascii_digit()).collect();
        if digits.is_empty() { None } else { Some(digits) }
    })
}

fn backup_services(dir: &Path) -> serde_json::Map<String, serde_json::Value> {
    let svc_dir = dir.join("services");
    let _ = std::fs::create_dir_all(&svc_dir);
    let mut out = serde_json::Map::new();
    for svc in &data().services {
        let (ok, text) = cmd(&["sc", "qc", svc]);
        let status = if ok {
            match parse_start_type(&text) {
                Some(st) => {
                    let _ = std::fs::write(svc_dir.join(format!("{svc}.txt")), &st);
                    st
                }
                None => "unknown".to_string(),
            }
        } else {
            "missing".to_string()
        };
        out.insert(svc.clone(), json!(status));
    }
    out
}

fn backup_bcd(dir: &Path) -> bool {
    let (ok, out) = cmd(&["bcdedit", "/enum"]);
    if ok {
        let _ = std::fs::write(dir.join("bcd.txt"), out);
    }
    ok
}

fn backup_appx(dir: &Path) -> bool {
    let (ok, out) = cmd(&[
        "powershell", "-NoProfile", "-Command",
        "Get-AppxPackage | Select-Object Name | ConvertTo-Csv -NoTypeInformation",
    ]);
    if ok {
        let _ = std::fs::write(dir.join("appx.csv"), out);
    }
    ok
}

fn create_restore_point() {
    let _ = cmd(&[
        "powershell", "-NoProfile", "-Command",
        "Checkpoint-Computer -Description 'Windows Optimizer backup' -RestorePointType MODIFY_SETTINGS",
    ]);
}

/// Returns (ok, message, timestamp).
pub fn create() -> (bool, String, String) {
    let ts = timestamp();
    let dir = root().join(&ts);
    if let Err(e) = std::fs::create_dir_all(&dir) {
        return (false, e.to_string(), String::new());
    }
    create_restore_point();

    let registry = backup_registry(&dir);
    let services = backup_services(&dir);
    let hosts = std::fs::copy(HOSTS, dir.join("hosts.backup")).is_ok();
    let bcd = backup_bcd(&dir);
    let appx = backup_appx(&dir);

    let manifest = json!({
        "timestamp": ts,
        "registry": registry,
        "services": services,
        "hosts": hosts,
        "bcd": bcd,
        "appx": appx,
    });
    let _ = std::fs::write(
        dir.join("manifest.json"),
        serde_json::to_string_pretty(&manifest).unwrap_or_default(),
    );
    let reg_count = registry.values().filter(|v| v.as_str() == Some("saved")).count();
    let svc_count = services.values().filter(|v| **v != json!("missing")).count();
    (
        true,
        format!("Backup saved: {reg_count} keys, {svc_count} services, hosts, BCD, Appx"),
        ts,
    )
}

pub fn restore(ts: &str) -> (bool, String) {
    let dir = root().join(ts);
    if !dir.is_dir() {
        return (false, format!("Backup {ts} not found"));
    }
    let mut fails: Vec<String> = Vec::new();

    match std::fs::read_dir(dir.join("registry")) {
        Ok(entries) => {
            for e in entries.flatten() {
                let p = e.path();
                if p.extension().is_some_and(|x| x == "reg") {
                    let (ok, _) = cmd(&["reg", "import", &p.to_string_lossy()]);
                    if !ok {
                        fails.push(format!("reg: {}", e.file_name().to_string_lossy()));
                    }
                }
            }
        }
        Err(_) => fails.push("reg: registry dir not found".into()),
    }

    match std::fs::read_dir(dir.join("services")) {
        Ok(entries) => {
            for e in entries.flatten() {
                let p = e.path();
                if p.extension().is_some_and(|x| x == "txt") {
                    let svc = e.file_name().to_string_lossy().trim_end_matches(".txt").to_string();
                    let st = std::fs::read_to_string(&p).unwrap_or_default();
                    let (ok, _) = cmd(&["sc", "config", &svc, &format!("start={}", st.trim())]);
                    if !ok {
                        fails.push(format!("svc: {svc}"));
                    }
                }
            }
        }
        Err(_) => fails.push("svc: services dir not found".into()),
    }

    if std::fs::copy(dir.join("hosts.backup"), HOSTS).is_err() {
        fails.push("hosts restore failed".into());
    }

    if fails.is_empty() {
        (true, format!("Full restore from {ts} complete"))
    } else {
        let head: Vec<String> = fails.iter().take(5).cloned().collect();
        (false, format!("Partial restore: {}", head.join("; ")))
    }
}

pub fn list() -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(root()) else {
        return Vec::new();
    };
    let mut out: Vec<String> = entries
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    out.sort();
    out.reverse();
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn log_appends() {
        let marker = "anzcore-log-self-check";
        super::log(marker);
        let path = super::root().join("logs/anztweaks.log");
        assert!(std::fs::read_to_string(path).unwrap().contains(marker));
    }
}
