//! anzcore — engine for AnzTweaks: tweak catalog, registry execution, status.

use serde::Deserialize;
use serde_json::Value;
use winreg::{RegKey, RegValue};
use winreg::enums::*;

pub mod backup;
pub mod custom;
pub mod detector;
pub mod gaming;
pub mod profiles;
pub mod tools;

pub const CATALOG_JSON: &str = include_str!("../catalog.json");

#[derive(Deserialize, Clone, Debug)]
pub struct Tweak {
    pub id: String,
    pub cat: String,
    pub label: String,
    pub desc: String,
    #[serde(default)]
    pub tags: Vec<String>,
    pub risk: String,
    pub reboot: bool,
    pub admin: bool,
    #[serde(default)]
    pub paths: String,
    pub combine: String,
    #[serde(default)]
    pub ops: Vec<Op>,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Op {
    Reg {
        hive: String,
        path: String,
        name: String,
        value: Value,
        vtype: String,
    },
    Regdel {
        hive: String,
        path: String,
        name: String,
    },
    Svc {
        name: String,
    },
    Task {
        path: String,
    },
    Cmd {
        argv: Vec<String>,
    },
}

pub fn catalog() -> Vec<Tweak> {
    serde_json::from_str(CATALOG_JSON).expect("catalog.json invalid")
}

fn hive(name: &str) -> Result<RegKey, String> {
    Ok(RegKey::predef(match name {
        "HKLM" => HKEY_LOCAL_MACHINE,
        "HKCU" => HKEY_CURRENT_USER,
        "HKCR" => HKEY_CLASSES_ROOT,
        "HKU" => HKEY_USERS,
        other => return Err(format!("unknown hive {other}")),
    }))
}

fn utf16z(s: &str) -> Vec<u8> {
    s.encode_utf16().chain([0]).flat_map(|c| c.to_le_bytes()).collect()
}

fn from_utf16z(b: &[u8]) -> String {
    let units: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
    let end = units.iter().position(|&c| c == 0).unwrap_or(units.len());
    String::from_utf16_lossy(&units[..end])
}

pub fn reg_set(hive_name: &str, path: &str, name: &str, value: &Value, vtype: &str) -> Result<(), String> {
    let (key, _) = hive(hive_name)?
        .create_subkey(path)
        .map_err(|e| format!("{path}: {e}"))?;
    match (vtype, value) {
        ("sz", Value::String(s)) => key.set_value(name, s),
        ("expand_sz", Value::String(s)) => key.set_raw_value(
            name,
            &RegValue {
                bytes: utf16z(s).into(),
                vtype: REG_EXPAND_SZ,
            },
        ),
        ("dword", v) => {
            let n = v.as_u64().ok_or_else(|| format!("{name}: expected number"))?;
            key.set_value(name, &(n as u32))
        }
        _ => return Err(format!("{name}: unsupported value type {vtype}")),
    }
    .map_err(|e| format!("{name}: {e}"))
}

pub fn reg_del(hive_name: &str, path: &str, name: &str) -> Result<(), String> {
    let key = match hive(hive_name)?.open_subkey_with_flags(path, KEY_SET_VALUE) {
        Ok(k) => k,
        Err(_) => return Ok(()), // already absent
    };
    match key.delete_value(name) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("{name}: {e}")),
    }
}

fn reg_get(hive_name: &str, path: &str, name: &str) -> Option<Vec<u8>> {
    Some(
        hive(hive_name)
            .ok()?
            .open_subkey_with_flags(path, KEY_QUERY_VALUE)
            .ok()?
            .get_raw_value(name)
            .ok()?
            .bytes
            .to_vec(),
    )
}

fn run(argv: &[String]) -> Result<String, String> {
    let out = std::process::Command::new(&argv[0])
        .args(&argv[1..])
        .output()
        .map_err(|e| format!("{}: {e}", argv[0]))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(if err.is_empty() { format!("{} failed: {:?}", argv[0], out.status.code()) } else { err })
    }
}

pub fn run_cmd(argv: &[String]) -> (bool, String) {
    match run(argv) {
        Ok(s) => (true, s),
        Err(e) => (false, e),
    }
}

fn svc_disable(name: &str) -> (bool, String) {
    run_cmd(&["sc".into(), "config".into(), name.into(), "start=disabled".into()])
}

fn task_disable(path: &str) -> (bool, String) {
    run_cmd(&["schtasks".into(), "/change".into(), "/tn".into(), path.into(), "/disable".into(), "/f".into()])
}

fn run_op(op: &Op) -> (bool, String) {
    match op {
        Op::Reg { hive, path, name, value, vtype } => match reg_set(hive, path, name, value, vtype) {
            Ok(()) => (true, format!("Set {name} = {value}")),
            Err(e) => (false, e),
        },
        Op::Regdel { hive, path, name } => match reg_del(hive, path, name) {
            Ok(()) => (true, format!("Deleted {name}")),
            Err(e) => (false, e),
        },
        Op::Svc { name } => svc_disable(name),
        Op::Task { path } => task_disable(path),
        Op::Cmd { argv } => run_cmd(argv),
    }
}

/// Apply one tweak. Returns (ok, message).
pub fn apply(t: &Tweak) -> (bool, String) {
    if t.ops.is_empty() {
        return custom::apply(&t.id).unwrap_or((false, format!("no ops for {}", t.id)));
    }
    let mut ok = t.combine != "any"; // "all" starts true, "any" starts false
    let mut msgs = Vec::new();
    for op in &t.ops {
        let (o, m) = run_op(op);
        if t.combine == "any" {
            ok |= o;
        } else {
            ok &= o;
        }
        msgs.push(m);
    }
    (ok, msgs.join("; "))
}

/// 1 = applied, 0 = partial, -1 = not applied, None = not inspectable.
pub fn status(t: &Tweak) -> Option<i8> {
    let mut hits = 0usize;
    let mut total = 0usize;
    for op in &t.ops {
        let hit = match op {
            Op::Reg { hive, path, name, value, vtype } => {
                total += 1;
                match (vtype.as_str(), reg_get(hive, path, name)) {
                    ("dword", Some(b)) if b.len() == 4 => {
                        let cur = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
                        Some(cur as u64) == value.as_u64()
                    }
                    ("sz", Some(b)) => from_utf16z(&b) == value.as_str().unwrap_or_default(),
                    ("expand_sz", Some(b)) => from_utf16z(&b) == value.as_str().unwrap_or_default(),
                    _ => false,
                }
            }
            Op::Regdel { hive, path, name } => {
                total += 1;
                reg_get(hive, path, name).is_none()
            }
            Op::Svc { name } => {
                total += 1;
                matches!(reg_get("HKLM", &format!(r"SYSTEM\CurrentControlSet\Services\{name}"), "Start"),
                         Some(b) if b.first() == Some(&4))
            }
            // command-based ops (schtasks, bcdedit, dism, netsh) are not inspected
            Op::Task { .. } | Op::Cmd { .. } => continue,
        };
        if hit {
            hits += 1;
        }
    }
    if total == 0 {
        return None;
    }
    Some(if hits == total { 1 } else if hits > 0 { 0 } else { -1 })
}

pub fn find(id: &str) -> Option<Tweak> {
    catalog().into_iter().find(|t| t.id == id)
}

#[cfg(test)]
mod tests {
    #[test]
    fn new_tweaks_registered() {
        for id in [
            "release_qos_bandwidth", "disable_nic_power_saving", "disable_thumbnails",
            "block_bloatware_reinstall", "disable_cpu_mitigations",
        ] {
            assert!(super::find(id).is_some(), "{id} missing from catalog");
        }
        let cpu = super::find("disable_cpu_mitigations").unwrap();
        assert_eq!(cpu.risk, "hard");
        assert!(cpu.reboot);
        assert!(super::find("disable_nic_power_saving").unwrap().ops.is_empty());
    }
}
