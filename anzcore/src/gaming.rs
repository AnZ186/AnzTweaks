//! Gaming Mode Live engine: auto-boost while gaming, timer resolution, standby list purge, pause non-critical background apps.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};

pub const GAME_EXES: &[&str] = &[
    "csgo.exe", "cs2.exe", "fortniteclient-win64-shipping.exe",
    "gta5.exe", "cyberpunk2077.exe", "valorant.exe", "javaw.exe",
    "league of legends.exe", "dota2.exe", "overwatch.exe",
    "rainbowsix.exe", "battlefield2042.exe", "modernwarfare.exe",
    "apexlegends.exe", "rocketleague.exe", "minecraft.exe",
];

pub const OBS_PROCESSES: &[&str] = &[
    "obs64.exe", "obs32.exe", "streamlabs.exe", "streamlabs obs.exe",
];

pub const DEFAULT_PROTECTED: &[&str] = &[
    "obs64.exe", "obs32.exe", "streamlabs.exe", "brave.exe", "chrome.exe",
    "msedge.exe", "firefox.exe", "discord.exe", "voicemeeter.exe",
    "audiodg.exe", "explorer.exe", "anztweaks.exe", "anzcore.exe",
];

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct GamingConfig {
    pub enabled: bool,
    pub purge_ram: bool,
    pub timer: bool,
    pub allow_suspend: bool,
    pub protected: Vec<String>,
    pub suspend: Vec<String>,
}

impl Default for GamingConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            purge_ram: true,
            timer: true,
            allow_suspend: false,
            protected: DEFAULT_PROTECTED.iter().map(|s| s.to_string()).collect(),
            suspend: vec!["epicgameslauncher.exe".into(), "steamwebhelper.exe".into()],
        }
    }
}

pub fn config_path() -> PathBuf {
    crate::backup::root().join("gaming_mode.json")
}

pub fn load_config() -> GamingConfig {
    let p = config_path();
    if let Ok(bytes) = std::fs::read(&p) {
        if let Ok(cfg) = serde_json::from_slice::<GamingConfig>(&bytes) {
            return cfg;
        }
    }
    GamingConfig::default()
}

pub fn save_config(cfg: &GamingConfig) -> bool {
    let p = config_path();
    if let Some(parent) = p.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_vec_pretty(cfg) {
        std::fs::write(&p, json).is_ok()
    } else {
        false
    }
}

// ---------------------------------------------------------------- Win32 & NT bindings
const TH32CS_SNAPPROCESS: u32 = 0x2;
const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
const PROCESS_SUSPEND_RESUME: u32 = 0x0800;

#[repr(C)]
struct PROCESSENTRY32W {
    dw_size: u32,
    cnt_usage: u32,
    th32_process_id: u32,
    th32_default_heap_id: usize,
    th32_module_id: u32,
    cnt_threads: u32,
    th32_parent_process_id: u32,
    pc_pri_class_base: i32,
    dw_flags: u32,
    sz_exe_file: [u16; 260],
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateToolhelp32Snapshot(dw_flags: u32, th32_process_id: u32) -> isize;
    fn Process32FirstW(h_snapshot: isize, lppe: *mut PROCESSENTRY32W) -> i32;
    fn Process32NextW(h_snapshot: isize, lppe: *mut PROCESSENTRY32W) -> i32;
    fn CloseHandle(h_object: isize) -> i32;
    fn OpenProcess(dw_desired_access: u32, b_inherit_handle: i32, dw_process_id: u32) -> isize;
    fn QueryFullProcessImageNameW(h_process: isize, dw_flags: u32, lp_exe_name: *mut u16, lpdw_size: *mut u32) -> i32;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn GetForegroundWindow() -> isize;
    fn GetWindowThreadProcessId(h_wnd: isize, lpdw_process_id: *mut u32) -> u32;
}

#[link(name = "ntdll")]
unsafe extern "system" {
    fn NtSetTimerResolution(desired_resolution: u32, set_resolution: u8, current_resolution: *mut u32) -> i32;
    fn NtSetSystemInformation(system_information_class: i32, system_information: *const std::ffi::c_void, system_information_length: u32) -> i32;
    fn NtSuspendProcess(process_handle: isize) -> i32;
    fn NtResumeProcess(process_handle: isize) -> i32;
}

pub fn list_processes() -> HashMap<String, Vec<u32>> {
    let mut map: HashMap<String, Vec<u32>> = HashMap::new();
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == -1 || snap == 0 {
            return map;
        }

        let mut entry = std::mem::zeroed::<PROCESSENTRY32W>();
        entry.dw_size = std::mem::size_of::<PROCESSENTRY32W>() as u32;

        if Process32FirstW(snap, &mut entry) != 0 {
            loop {
                let len = entry.sz_exe_file.iter().position(|&c| c == 0).unwrap_or(entry.sz_exe_file.len());
                let exe = String::from_utf16_lossy(&entry.sz_exe_file[..len]).to_lowercase();
                map.entry(exe).or_default().push(entry.th32_process_id);

                if Process32NextW(snap, &mut entry) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
    }
    map
}

pub fn get_foreground_exe() -> Option<String> {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd == 0 {
            return None;
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 {
            return None;
        }
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h == 0 {
            return None;
        }
        let mut buf = [0u16; 260];
        let mut size = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut size);
        CloseHandle(h);
        if ok != 0 && size > 0 {
            let full = String::from_utf16_lossy(&buf[..size as usize]);
            let p = Path::new(&full);
            p.file_name().map(|f| f.to_string_lossy().to_lowercase())
        } else {
            None
        }
    }
}

pub fn set_timer_resolution(enable: bool, ms: f64) -> bool {
    let desired = (ms * 10000.0) as u32;
    let mut cur: u32 = 0;
    unsafe {
        let r = NtSetTimerResolution(desired, if enable { 1 } else { 0 }, &mut cur);
        r == 0
    }
}

pub fn purge_standby_list() -> (bool, String) {
    let cmd: u32 = 4; // MemoryPurgeStandbyList
    unsafe {
        let r = NtSetSystemInformation(80, &cmd as *const u32 as *const std::ffi::c_void, std::mem::size_of::<u32>() as u32);
        if r == 0 {
            (true, "Standby list berhasil dibersihkan".into())
        } else {
            (false, "Purge standby list gagal (perlu Administrator)".into())
        }
    }
}

fn rw_process(pid: u32, suspend: bool) -> bool {
    unsafe {
        let h = OpenProcess(PROCESS_SUSPEND_RESUME, 0, pid);
        if h == 0 {
            return false;
        }
        let r = if suspend {
            NtSuspendProcess(h)
        } else {
            NtResumeProcess(h)
        };
        CloseHandle(h);
        r == 0
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GamingEvent {
    Start(String),
    End,
}

pub struct GamingEngine {
    pub boosted: bool,
    pub current_game: Option<String>,
    pub suspended: Vec<u32>,
    pub timer_on: bool,
    pub last_info: String,
}

impl Default for GamingEngine {
    fn default() -> Self {
        Self {
            boosted: false,
            current_game: None,
            suspended: Vec::new(),
            timer_on: false,
            last_info: "Idle".into(),
        }
    }
}

impl GamingEngine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn tick(&mut self, cfg: &GamingConfig) -> Option<GamingEvent> {
        if !cfg.enabled && !self.boosted {
            return None;
        }

        let procs = list_processes();
        let games: HashSet<&str> = GAME_EXES.iter().copied().collect();

        if !self.boosted {
            let fg = get_foreground_exe();
            let mut detected_game = None;
            if let Some(ref f) = fg {
                if games.contains(f.as_str()) {
                    detected_game = Some(f.clone());
                }
            }
            if detected_game.is_none() {
                for g in games {
                    if procs.contains_key(g) {
                        detected_game = Some(g.to_string());
                        break;
                    }
                }
            }

            if let Some(game) = detected_game {
                self.boost(&game, cfg, &procs);
                return Some(GamingEvent::Start(game));
            }
            None
        } else {
            // Already boosted: check if the game is still running
            if let Some(ref g) = self.current_game {
                if g == "manual" || procs.contains_key(g) {
                    return None;
                }
            }
            self.restore();
            Some(GamingEvent::End)
        }
    }

    pub fn boost_now(&mut self, cfg: &GamingConfig) -> String {
        let procs = list_processes();
        self.boost("manual", cfg, &procs);
        self.last_info.clone()
    }

    fn boost(&mut self, game: &str, cfg: &GamingConfig, procs: &HashMap<String, Vec<u32>>) {
        self.boosted = true;
        self.current_game = Some(game.to_string());
        let mut notes = Vec::new();

        if cfg.purge_ram {
            let (ok, _msg) = purge_standby_list();
            notes.push(if ok { "Standby RAM dibersihkan" } else { "RAM Purge gagal (perlu Admin)" });
        }

        if cfg.timer {
            self.timer_on = set_timer_resolution(true, 0.5);
            notes.push(if self.timer_on { "Timer 0.5ms aktif" } else { "Timer gagal" });
        }

        if cfg.allow_suspend && !cfg.suspend.is_empty() {
            let streaming = OBS_PROCESSES.iter().any(|&o| procs.contains_key(o));
            if streaming {
                notes.push("Streaming OBS aktif (suspend dilewati)");
            } else {
                let games: HashSet<&str> = GAME_EXES.iter().copied().collect();
                let mut protected: HashSet<String> = DEFAULT_PROTECTED.iter().map(|s| s.to_lowercase()).collect();
                for p in &cfg.protected {
                    protected.insert(p.trim().to_lowercase());
                }

                for exe in &cfg.suspend {
                    let e = exe.trim().to_lowercase();
                    if e.is_empty() || protected.contains(&e) || games.contains(e.as_str()) {
                        continue;
                    }
                    if let Some(pids) = procs.get(&e) {
                        for &pid in pids {
                            if rw_process(pid, true) {
                                self.suspended.push(pid);
                            }
                        }
                    }
                }
                if !self.suspended.is_empty() {
                    notes.push(format!("{} proses di-pause", self.suspended.len()).leak());
                }
            }
        }

        self.last_info = if notes.is_empty() {
            "Boost aktif".into()
        } else {
            notes.join("; ")
        };
    }

    pub fn restore(&mut self) -> String {
        if self.timer_on {
            set_timer_resolution(false, 0.5);
            self.timer_on = false;
        }
        for &pid in &self.suspended {
            rw_process(pid, false);
        }
        let count = self.suspended.len();
        self.suspended.clear();
        self.boosted = false;
        self.current_game = None;
        self.last_info = if count > 0 {
            format!("Sistem normal ({count} proses di-resume)")
        } else {
            "Sistem normal".into()
        };
        self.last_info.clone()
    }
}
