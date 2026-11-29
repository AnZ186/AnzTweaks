//! Hand-ported tweaks whose Python version has loops/conditionals that the
//! declarative catalog cannot express.

use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::OnceLock;

const DATA_JSON: &str = include_str!("../custom_data.json");

#[derive(Deserialize)]
struct Data {
    #[serde(rename = "TELEMETRY_HOSTS")]
    telemetry_hosts: Vec<String>,
    #[serde(rename = "GAME_EXES")]
    game_exes: Vec<String>,
    #[serde(rename = "BLOCKED_GUIDS")]
    blocked_guids: Vec<Vec<String>>,
    #[serde(rename = "BLOATWARE_APPS")]
    bloatware_apps: Vec<String>,
    #[serde(rename = "TELEMETRY_TASKS")]
    telemetry_tasks: Vec<String>,
    #[serde(rename = "OTHER_TASKS")]
    other_tasks: Vec<String>,
}

fn data() -> &'static Data {
    static D: OnceLock<Data> = OnceLock::new();
    D.get_or_init(|| serde_json::from_str(DATA_JSON).expect("custom_data.json invalid"))
}

fn set(hive: &str, path: &str, name: &str, value: Value) -> (bool, String) {
    match crate::reg_set(hive, path, name, &value, "dword") {
        Ok(()) => (true, format!("Set {name} = {value}")),
        Err(e) => (false, e),
    }
}

fn set_sz(hive: &str, path: &str, name: &str, value: &str) -> (bool, String) {
    match crate::reg_set(hive, path, name, &json!(value), "sz") {
        Ok(()) => (true, format!("Set {name} = {value}")),
        Err(e) => (false, e),
    }
}

pub fn apply(id: &str) -> Option<(bool, String)> {
    Some(match id {
        "block_telemetry_hosts" => block_telemetry_hosts(),
        "remove_bloatware" => remove_bloatware(),
        "set_game_priority" => set_game_priority(),
        "remove_oneDrive" => remove_onedrive(),
        "clean_context_menu" => clean_context_menu(),
        "optimize_nic" => optimize_nic(),
        "disable_nic_power_saving" => disable_nic_power_saving(),
        "tcp_ack_frequency" => tcp_ack_frequency(),
        "optimize_power_settings" => optimize_power_settings(),
        "set_amd_gpu_perf" => set_amd_gpu_perf(),
        "disable_telemetry_tasks" => disable_tasks(&data().telemetry_tasks),
        "disable_other_tasks" => disable_tasks(&data().other_tasks),
        "create_restore_point" => create_restore_point(),
        _ => return None,
    })
}

fn block_telemetry_hosts() -> (bool, String) {
    const HOSTS: &str = r"C:\Windows\System32\drivers\etc\hosts";
    let existing = match std::fs::read_to_string(HOSTS) {
        Ok(s) => s,
        Err(e) => return (false, e.to_string()),
    };
    let mut add = String::new();
    for entry in &data().telemetry_hosts {
        if !existing.contains(entry.as_str()) {
            add.push('\n');
            add.push_str(entry);
        }
    }
    match std::fs::OpenOptions::new().append(true).open(HOSTS).and_then(|mut f| {
        use std::io::Write;
        f.write_all(add.as_bytes())
    }) {
        Ok(()) => (true, format!("{} telemetry hosts blocked", data().telemetry_hosts.len())),
        Err(e) => (false, e.to_string()),
    }
}

fn remove_bloatware() -> (bool, String) {
    let apps = data().bloatware_apps.join("','");
    let script = format!(
        "$e=@();foreach($a in ('{apps}')){{$p=Get-AppxPackage $a -EA 0;\
         if($p){{try{{Remove-AppxPackage $p -EA Stop}}catch{{$e+=$a}}}}}};\
         if($e){{'FAIL:'+($e -join ',')}}else{{'OK'}}"
    );
    let (ok, out) = crate::run_cmd(&[
        "powershell".into(),
        "-NoProfile".into(),
        "-Command".into(),
        script,
    ]);
    if let Some(failed) = out.strip_prefix("FAIL:") {
        return (false, format!("Failed: {failed}"));
    }
    if ok {
        (true, "Bloatware apps removed".into())
    } else {
        (false, out)
    }
}

fn set_game_priority() -> (bool, String) {
    const BASE: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options";
    let exes = &data().game_exes;
    let (mut count, mut fails) = (0, Vec::new());
    for exe in exes {
        let perf = format!("{BASE}\\{exe}\\PerfOptions");
        let (a, _) = set("HKLM", &perf, "CpuPriorityClass", json!(6));
        let (b, _) = set("HKLM", &format!("{BASE}\\{exe}"), "DisableFullscreenOptimizations", json!(1));
        if a || b {
            count += 1;
        } else {
            fails.push(exe.clone());
        }
    }
    let mut msg = format!("Set priority + FSO for {count}/{} executables", exes.len());
    if !fails.is_empty() {
        msg.push_str(&format!(" | Failed: {}", fails[..fails.len().min(3)].join(", ")));
    }
    (fails.is_empty(), msg)
}

fn remove_onedrive() -> (bool, String) {
    let _ = crate::run_cmd(&["taskkill".into(), "/f".into(), "/im".into(), "OneDrive.exe".into()]);
    let sysroot = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    let setup = std::path::Path::new(&sysroot).join("SysWOW64").join("OneDriveSetup.exe");
    let (ok, msg) = crate::run_cmd(&[setup.to_string_lossy().into_owned(), "/uninstall".into()]);
    if ok { (true, "OneDrive uninstalled".into()) } else { (false, msg) }
}

fn clean_context_menu() -> (bool, String) {
    const SUB: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Shell Extensions\Blocked";
    let guids = &data().blocked_guids;
    let mut fails = Vec::new();
    for pair in guids {
        // pair = [name, guid] — Python writes value name=guid, data=name
        let name = pair.first().cloned().unwrap_or_default();
        let guid = pair.get(1).cloned().unwrap_or_default();
        let (ok, _) = set_sz("HKLM", SUB, &guid, &name);
        if !ok {
            fails.push(name);
        }
    }
    if fails.is_empty() {
        (true, format!("Blocked {} context menu entries", guids.len()))
    } else {
        (false, format!("Failed: {}", fails.join(", ")))
    }
}

fn optimize_nic() -> (bool, String) {
    const BASE: &str = r"SYSTEM\CurrentControlSet\Control\Class\{4d36e972-e325-11ce-bfc1-08002be10318}";
    let mut count = 0;
    for i in 0..16 {
        let sub = format!("{BASE}\\{i:04}");
        let mut applied = 0;
        for (name, val) in [
            ("*LsoV2IPv4", 0),
            ("*LsoV2IPv6", 0),
            ("*InterruptModeration", 0),
            ("PnPCapabilities", 24),
        ] {
            if set("HKLM", &sub, name, json!(val)).0 {
                applied += 1;
            }
        }
        if applied > 0 {
            count += 1;
        }
    }
    (count > 0, format!("Applied LSO/IntMod/PowerMgmt off to {count} NIC interfaces"))
}

fn disable_nic_power_saving() -> (bool, String) {
    const BASE: &str = r"SYSTEM\CurrentControlSet\Control\Class\{4d36e972-e325-11ce-bfc1-08002be10318}";
    let mut count = 0;
    for i in 0..16 {
        let sub = format!("{BASE}\\{i:04}");
        let mut applied = 0;
        for (name, val) in [
            ("*FlowControl", 0),
            ("*GreenEthernet", 0),
            ("*EEE", 0),
        ] {
            if set("HKLM", &sub, name, json!(val)).0 {
                applied += 1;
            }
        }
        if applied > 0 {
            count += 1;
        }
    }
    (count > 0, format!("FlowControl/GreenEthernet/EEE off on {count} NIC interfaces"))
}

fn tcp_ack_frequency() -> (bool, String) {
    use winreg::enums::HKEY_LOCAL_MACHINE;
    const BASE: &str = r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces";
    let root = match winreg::RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(BASE) {
        Ok(k) => k,
        Err(e) => return (false, format!("{BASE}: {e}")),
    };
    let mut count = 0;
    for guid in root.enum_keys().flatten() {
        let sub = format!("{BASE}\\{guid}");
        let mut ok = 0;
        for name in ["TcpAckFrequency", "TCPNoDelay"] {
            if set("HKLM", &sub, name, json!(1)).0 {
                ok += 1;
            }
        }
        if ok > 0 {
            count += 1;
        }
    }
    (count > 0, format!("TcpAckFrequency/TCPNoDelay set on {count} interfaces (reboot)"))
}

fn optimize_power_settings() -> (bool, String) {    let cmds = [
        ["-setacvalueindex", "SCHEME_CURRENT", "SUB_USB", "USBSELECTIVESUSPEND", "0"],
        ["-setacvalueindex", "SCHEME_CURRENT", "SUB_PCIEXPRESS", "ASPM", "0"],
        ["-setacvalueindex", "SCHEME_CURRENT", "SUB_PROCESSOR", "PROCTHROTTLEMAX", "100"],
    ];
    let mut fails = Vec::new();
    for c in cmds {
        let argv: Vec<String> = std::iter::once("powercfg".to_string())
            .chain(c.iter().map(|s| s.to_string()))
            .collect();
        let (ok, msg) = crate::run_cmd(&argv);
        if !ok {
            fails.push(msg);
        }
    }
    if fails.is_empty() {
        (true, "USB suspend, PCIe ASPM, processor max set for low latency".into())
    } else {
        (false, fails.join("; "))
    }
}

fn set_amd_gpu_perf() -> (bool, String) {
    const CLASS: &str = r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";
    let mut done = false;
    for i in 0..8 {
        let sub = format!("{CLASS}\\{i:04}\\AMD\\Performance");
        if set("HKLM", &sub, "TargetFrameRate", json!(0)).0 {
            done = true;
        }
    }
    if done {
        (true, "AMD TargetFrameRate disabled".into())
    } else {
        (false, "No AMD GPU entries found".into())
    }
}

fn disable_tasks(tasks: &[String]) -> (bool, String) {
    let mut fails = Vec::new();
    let mut count = 0;
    for task in tasks {
        if crate::run_cmd(&[
            "schtasks".into(),
            "/change".into(),
            "/tn".into(),
            task.clone(),
            "/disable".into(),
            "/f".into(),
        ])
        .0
        {
            count += 1;
        } else {
            fails.push(task.rsplit('\\').next().unwrap_or(task).to_string());
        }
    }
    let mut msg = format!("Disabled {count}/{} tasks", tasks.len());
    if !fails.is_empty() {
        msg.push_str(&format!(" | Failed: {}", fails[..fails.len().min(5)].join(", ")));
    }
    (fails.is_empty(), msg)
}

fn create_restore_point() -> (bool, String) {
    let (ok, out) = crate::run_cmd(&[
        "powershell".into(),
        "-NoProfile".into(),
        "-Command".into(),
        "Checkpoint-Computer -Description 'Windows Optimizer backup' -RestorePointType MODIFY_SETTINGS".into(),
    ]);
    if ok {
        return (true, "System Restore Point created".into());
    }
    let low = out.to_lowercase();
    if low.contains("denied") || low.contains("access") {
        return (false, "Run as admin to create Restore Point".into());
    }
    if low.contains("disabled") {
        return (false, "System Restore is disabled — enable it in System Protection first".into());
    }
    (false, if out.is_empty() { "Restore Point creation failed (may be disabled)".into() } else { out })
}
