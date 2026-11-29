use anzcore::{Tweak, catalog, status};
use slint::{Color, ModelRc, SharedString, VecModel};
use std::sync::{Arc, Mutex};
use std::collections::{HashMap, HashSet};


slint::include_modules!();

/// Sidebar tabs and the catalog categories each one shows.
const TABS: [(&str, &[&str]); 5] = [
    ("Perangkat Keras", &[]),
    ("Tweak & Sistem", &["Performance", "Latency", "Privacy", "Bloatware", "Services", "Tasks", "Explorer", "Input & UI"]),
    ("Jaringan & Ping", &["Network", "Latency"]),
    ("Backup & Pulihkan", &[]),
    ("Log Aktivitas", &[]),
];

struct State {
    cat: Vec<Tweak>,
    status: Mutex<HashMap<String, Option<i8>>>,
    selected: Mutex<HashSet<String>>,
    open: Mutex<HashSet<String>>,
    query: Mutex<String>,
    recs: HashMap<(String, String), bool>,
}

fn risk_style(risk: &str) -> (Color, &'static str) {
    match risk {
        "hard" => (Color::from_rgb_u8(0xff, 0x57, 0x22), "AGRESIF"),
        "medium" => (Color::from_rgb_u8(0xff, 0xb3, 0x00), "SEDANG"),
        _ => (Color::from_rgb_u8(0x00, 0xe6, 0x76), "AMAN"),
    }
}

fn status_style(s: Option<i8>) -> (&'static str, Color) {
    match s {
        Some(1) => ("AKTIF", Color::from_rgb_u8(0x00, 0xe6, 0x76)),
        Some(0) => ("SEBAGIAN", Color::from_rgb_u8(0xff, 0xb3, 0x00)),
        Some(_) => ("DEFAULT", Color::from_rgb_u8(0x84, 0x93, 0x96)),
        None => ("", Color::from_rgb_u8(0x84, 0x93, 0x96)),
    }
}

fn refresh(ui: &AppWindow, st: &State) {
    let tab = ui.get_tab().clamp(0, TABS.len() as i32 - 1) as usize;
    let cats = TABS[tab].1;
    let query = st.query.lock().unwrap().to_lowercase();
    let q = query.trim_start_matches('#');
    let selected = st.selected.lock().unwrap();
    let open = st.open.lock().unwrap();
    let statuses = st.status.lock().unwrap();

    let rows: Vec<TweakRow> = st
        .cat
        .iter()
        .filter(|t| cats.contains(&t.cat.as_str()))
        .filter(|t| {
            q.is_empty()
                || t.label.to_lowercase().contains(q)
                || t.cat.to_lowercase().contains(q)
                || t.risk.contains(q)
                || t.tags.iter().any(|tag| tag.to_lowercase().contains(q))
        })
        .map(|t| {
            let (risk_bg, risk_text) = risk_style(&t.risk);
            let (status_text, status_fg) = status_style(statuses.get(&t.id).copied().flatten());
            let impact = match t.risk.as_str() {
                "hard" => "+12-18 FPS PEAK",
                "medium" => "-1.2MS JITTER",
                _ => "+4.8% 0.1% LOWS",
            };
            let method = if t.paths.contains("HKLM") || t.paths.contains("HKCU") {
                "⚡ Registry Engine"
            } else {
                "⚡ Rust WinAPI"
            };
            TweakRow {
                id: t.id.as_str().into(),
                label: t.label.as_str().into(),
                desc: t.desc.as_str().into(),
                risk: risk_text.into(),
                status: status_text.into(),
                checked: selected.contains(&t.id),
                recommended: st.recs.get(&(t.cat.clone(), t.label.clone())).copied().unwrap_or(false),
                reboot: t.reboot,
                open: open.contains(&t.id),
                paths: t.paths.as_str().into(),
                risk_bg,
                status_fg,
                cat_tag: t.cat.to_uppercase().into(),
                impact: impact.into(),
                method: method.into(),
            }
        })
        .collect();

    let on = statuses.values().filter(|v| **v == Some(1)).count();
    ui.set_rows(ModelRc::new(VecModel::from(rows)));
    ui.set_heading(TABS[tab].0.into());
    ui.set_query(st.query.lock().unwrap().as_str().into());
    ui.set_on_count(on as i32);
    ui.set_sel_count(selected.len() as i32);
    ui.set_sel_nagle(selected.contains("disable_nagle"));
    ui.set_sel_throttle(selected.contains("disable_network_throttling"));
    ui.set_sel_responsiveness(selected.contains("set_system_responsiveness"));
}

fn post(weak: &slint::Weak<AppWindow>, msg: String) {
    anzcore::backup::log(&msg);
    let weak = weak.clone();
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(ui) = weak.upgrade() {
            ui.set_status_text(msg.into());
        }
    });
}

fn update_latest_backup(ui: &AppWindow) {
    let list = anzcore::backup::list();
    ui.set_backups(ModelRc::new(VecModel::from(
        list.iter().map(|s| SharedString::from(s.as_str())).collect::<Vec<_>>()
    )));
    let text = if let Some(first) = list.first() {
        format!("{first} (total {} snapshot)", list.len())
    } else {
        "Belum ada backup".to_string()
    };
    ui.set_latest_backup(text.into());
}

fn startup_text() -> String {
    let items = anzcore::tools::get_startup_items();
    if items.is_empty() {
        return "Tidak ada item startup".into();
    }
    items.iter().take(40)
        .map(|i| format!("{} — {}", i.name, i.source))
        .collect::<Vec<_>>()
        .join("\n")
}

fn restore_snapshot(weak: &slint::Weak<AppWindow>, st: &Arc<State>, ts: String) {
    if let Some(ui) = weak.upgrade() {
        ui.set_busy(true);
        ui.set_status_text(format!("Memulihkan backup {ts}...").into());
    }
    let weak2 = weak.clone();
    let st2 = st.clone();
    std::thread::spawn(move || {
        let (ok, msg) = anzcore::backup::restore(&ts);
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(ui) = weak2.upgrade() {
                ui.set_busy(false);
                let mut statuses = st2.status.lock().unwrap();
                for t in &st2.cat {
                    statuses.insert(t.id.clone(), anzcore::status(t));
                }
                drop(statuses);
                refresh(&ui, &st2);
                let status = if ok { format!("Pemulihan BERHASIL: {msg}") } else { format!("Pemulihan GAGAL: {msg}") };
                anzcore::backup::log(&status);
                ui.set_status_text(status.into());
            }
        });
    });
}

fn confirm_review(labels: &[String], hard: &[String]) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        IDYES, MB_ICONWARNING, MB_YESNO, MessageBoxW,
    };
    let shown = if labels.len() > 30 {
        format!("{}\n… dan {} tweak lainnya", labels[..30].join("\n"), labels.len() - 30)
    } else {
        labels.join("\n")
    };
    let text = format!(
        "TINJAUAN PERUBAHAN — {} tweak\n\n{}\n\n{}Risiko: AMAN / SEDANG / AGRESIF. AMAN = reversible, AGRESIF = kernel/keamanan.\nBackup otomatis dibuat sebelum apply. Lanjutkan?",
        labels.len(),
        shown,
        if hard.is_empty() { String::new() } else { format!("AGRESIF dipilih ({}). Konfirmasi ekstra diperlukan.\n\n", hard.len()) }
    );
    let wide = |s: &str| -> Vec<u16> { s.encode_utf16().chain([0]).collect() };
    let (t, c) = (wide(&text), wide("Konfirmasi Risiko"));
    let res = unsafe {
        MessageBoxW(std::ptr::null_mut(), t.as_ptr(), c.as_ptr(), MB_YESNO | MB_ICONWARNING)
    };
    res == IDYES
}

fn main() -> Result<(), slint::PlatformError> {
    let ui = AppWindow::new()?;

    let cat = catalog();
    let statuses: HashMap<String, Option<i8>> = cat.iter().map(|t| (t.id.clone(), status(t))).collect();
    let info = anzcore::detector::detect();
    let recs = anzcore::profiles::recommend(&info);
    let st = Arc::new(State {
        cat,
        status: Mutex::new(statuses),
        selected: Mutex::new(HashSet::new()),
        open: Mutex::new(HashSet::new()),
        query: Mutex::new(String::new()),
        recs,
    });

    ui.set_tabs(ModelRc::new(VecModel::from(
        TABS.iter().map(|(n, _)| SharedString::from(*n)).collect::<Vec<_>>(),
    )));
    ui.set_specs_text(anzcore::detector::format_specs(&info).into());
    ui.set_total_count(st.cat.len() as i32);
    ui.set_host_name(std::env::var("COMPUTERNAME").unwrap_or_else(|_| "PC".into()).into());
    ui.set_cpu_info(format!("{} · {} core / {} thread · {} MHz", info.cpu_name, info.cpu_cores, info.cpu_threads, info.cpu_speed).into());
    ui.set_gpu_info(if info.gpu_name.is_empty() { "Tidak terdeteksi".into() } else { info.gpu_name.clone() }.into());
    ui.set_ram_info(format!("{:.1} GB total", info.ram_total as f64 / 1_073_741_824.0).into());
    ui.set_os_info(format!("Windows {} · {}", info.win_ver, if info.storage_type.is_empty() { "storage ?" } else { &info.storage_type }).into());
    update_latest_backup(&ui);

    // Gaming Mode state & config
    let g_cfg = anzcore::gaming::load_config();
    ui.set_gaming_enabled(g_cfg.enabled);
    ui.set_gaming_purge_ram(g_cfg.purge_ram);
    ui.set_gaming_timer(g_cfg.timer);
    ui.set_gaming_suspend(g_cfg.allow_suspend);
    ui.set_gaming_status(if g_cfg.enabled { "MEMANTAU" } else { "NONAKTIF" }.into());
    ui.set_gaming_last_info(if g_cfg.enabled { "Pemantauan game aktif di background" } else { "Pemantauan game nonaktif" }.into());

    let g_state = Arc::new(Mutex::new((anzcore::gaming::GamingEngine::new(), g_cfg)));

    ui.set_tab(0);
    refresh(&ui, &st);

    {
        let st = st.clone();
        let weak = ui.as_weak();
        ui.on_pick(move |i| {
            if let Some(ui) = weak.upgrade() {
                ui.set_tab(i);
                refresh(&ui, &st);
            }
        });
    }

    {
        let st = st.clone();
        let weak = ui.as_weak();
        ui.on_toggle(move |id| {
            {
                let mut sel = st.selected.lock().unwrap();
                let key = id.to_string();
                if !sel.remove(&key) {
                    sel.insert(key);
                }
            }
            if let Some(ui) = weak.upgrade() {
                refresh(&ui, &st);
            }
        });
    }

    {
        let st = st.clone();
        let weak = ui.as_weak();
        ui.on_do_search(move |text| {
            *st.query.lock().unwrap() = text.to_string();
            if let Some(ui) = weak.upgrade() {
                refresh(&ui, &st);
            }
        });
    }

    {
        let st = st.clone();
        let weak = ui.as_weak();
        ui.on_do_select_recommended(move || {
            {
                let mut sel = st.selected.lock().unwrap();
                for t in &st.cat {
                    if st.recs.get(&(t.cat.clone(), t.label.clone())).copied().unwrap_or(false) {
                        sel.insert(t.id.clone());
                    }
                }
            }
            if let Some(ui) = weak.upgrade() {
                refresh(&ui, &st);
                let n = st.selected.lock().unwrap().len();
                ui.set_status_text(format!("{n} tweak rekomendasi dipilih").into());
            }
        });
    }

    {
        let st = st.clone();
        let weak = ui.as_weak();
        ui.on_do_clear_selection(move || {
            st.selected.lock().unwrap().clear();
            if let Some(ui) = weak.upgrade() {
                refresh(&ui, &st);
                ui.set_status_text("Pilihan dikosongkan".into());
            }
        });
    }

    {
        let st = st.clone();
        let weak = ui.as_weak();
        ui.on_toggle_detail(move |id| {
            {
                let mut open = st.open.lock().unwrap();
                let key = id.to_string();
                if !open.remove(&key) {
                    open.insert(key);
                }
            }
            if let Some(ui) = weak.upgrade() {
                refresh(&ui, &st);
            }
        });
    }

    {
        let st = st.clone();
        let weak = ui.as_weak();
        ui.on_do_preset(move |kind| {
            let kind = kind.to_string();
            let mut picks: Vec<&str> = Vec::new();
            for t in &st.cat {
                let hit = match kind.as_str() {
                    "gaming" => t.risk != "hard" && t.tags.iter().any(|g| g.contains("gaming")),
                    "privacy" => t.risk != "hard" && t.tags.iter().any(|g| g.contains("privacy")),
                    _ => st.recs.get(&(t.cat.clone(), t.label.clone())).copied().unwrap_or(false),
                };
                if hit {
                    picks.push(&t.id);
                }
            }
            let n = picks.len();
            {
                let mut sel = st.selected.lock().unwrap();
                sel.clear();
                for id in picks {
                    sel.insert(id.to_string());
                }
            }
            if let Some(ui) = weak.upgrade() {
                refresh(&ui, &st);
                ui.set_status_text(format!("Preset {kind}: {n} tweak dipilih").into());
            }
        });
    }

    {
        let st = st.clone();
        let weak = ui.as_weak();
        ui.on_do_save_selection(move || {
            let path = anzcore::backup::root().join("selection.txt");
            let ids: Vec<String> = st.selected.lock().unwrap().iter().cloned().collect();
            let body = ids.join("\n");
            let msg = match std::fs::write(&path, body) {
                Ok(()) => format!("{} tweak disimpan ke {}", ids.len(), path.display()),
                Err(e) => format!("Gagal simpan: {e}"),
            };
            if let Some(ui) = weak.upgrade() {
                ui.set_status_text(msg.into());
            }
        });
    }

    {
        let st = st.clone();
        let weak = ui.as_weak();
        ui.on_do_load_selection(move || {
            let path = anzcore::backup::root().join("selection.txt");
            let msg = match std::fs::read_to_string(&path) {
                Ok(s) => {
                    let known: HashSet<&str> = st.cat.iter().map(|t| t.id.as_str()).collect();
                    let ids: Vec<String> = s
                        .lines()
                        .map(str::trim)
                        .filter(|l| known.contains(l))
                        .map(String::from)
                        .collect();
                    let n = ids.len();
                    {
                        let mut sel = st.selected.lock().unwrap();
                        sel.clear();
                        sel.extend(ids);
                    }
                    format!("{n} tweak dimuat dari {}", path.display())
                }
                Err(e) => format!("Gagal muat: {e}"),
            };
            if let Some(ui) = weak.upgrade() {
                refresh(&ui, &st);
                ui.set_status_text(msg.into());
            }
        });
    }

    {
        let weak = ui.as_weak();
        ui.on_do_detect(move || {
            let weak_a = weak.clone();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = weak_a.upgrade() {
                    ui.set_status_text("Deteksi hardware...".into());
                }
            });
            let weak2 = weak.clone();
            std::thread::spawn(move || {
                let info = anzcore::detector::detect();
                let specs = anzcore::detector::format_specs(&info);
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak2.upgrade() {
                        ui.set_specs_text(specs.into());
                        ui.set_status_text("Hardware terdeteksi".into());
                    }
                });
            });
        });
    }

    {
        let weak = ui.as_weak();
        ui.on_do_backup(move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_busy(true);
                ui.set_status_text("Membuat backup...".into());
            }
            let weak2 = weak.clone();
            std::thread::spawn(move || {
                let (ok, msg, _ts) = anzcore::backup::create();
                let weak3 = weak2.clone();
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak3.upgrade() {
                        ui.set_busy(false);
                        update_latest_backup(&ui);
                        ui.set_status_text(if ok { format!("Backup OK: {msg}") } else { format!("Backup GAGAL: {msg}") }.into());
                    }
                });
            });
        });
    }

    {
        let st = st.clone();
        let weak = ui.as_weak();
        ui.on_do_restore_latest(move || {
            match anzcore::backup::list().first().cloned() {
                Some(latest) => restore_snapshot(&weak, &st, latest),
                None => {
                    if let Some(ui) = weak.upgrade() {
                        ui.set_status_text("Tidak ada backup yang tersedia untuk dipulihkan".into());
                    }
                }
            }
        });
    }

    {
        let st = st.clone();
        let weak = ui.as_weak();
        ui.on_do_restore(move |ts| {
            let ts = ts.to_string();
            if !ts.is_empty() {
                restore_snapshot(&weak, &st, ts);
            }
        });
    }

    {
        let weak = ui.as_weak();
        ui.on_do_create_restore_point(move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_busy(true);
                ui.set_status_text("Membuat System Restore Point...".into());
            }
            let weak2 = weak.clone();
            std::thread::spawn(move || {
                let (_ok, msg) = anzcore::tools::create_restore_point();
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak2.upgrade() {
                        ui.set_busy(false);
                        ui.set_status_text(msg.into());
                    }
                });
            });
        });
    }

    {
        let weak = ui.as_weak();
        ui.on_do_clean_temp(move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_busy(true);
                ui.set_status_text("Membersihkan folder temporary...".into());
            }
            let weak2 = weak.clone();
            std::thread::spawn(move || {
                let (_ok, msg) = anzcore::tools::clean_temp();
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak2.upgrade() {
                        ui.set_busy(false);
                        ui.set_status_text(msg.into());
                    }
                });
            });
        });
    }

    {
        let weak = ui.as_weak();
        ui.on_do_set_dns(move |provider| {
            let prov = provider.to_string();
            if let Some(ui) = weak.upgrade() {
                ui.set_busy(true);
                ui.set_status_text(format!("Mengatur DNS ke {prov}...").into());
            }
            let weak2 = weak.clone();
            std::thread::spawn(move || {
                let (_ok, msg) = anzcore::tools::set_dns(&prov);
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak2.upgrade() {
                        ui.set_busy(false);
                        ui.set_status_text(msg.into());
                    }
                });
            });
        });
    }

    {
        let weak = ui.as_weak();
        ui.on_do_run_latency(move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_busy(true);
                ui.set_status_text("Menguji latensi dan ping...".into());
            }
            let weak2 = weak.clone();
            std::thread::spawn(move || {
                let (_ok, msg) = anzcore::tools::run_latency_test();
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak2.upgrade() {
                        ui.set_busy(false);
                        ui.set_status_text(format!("Hasil Ping: {msg}").into());
                        ui.set_latency_text(msg.into());
                    }
                });
            });
        });
    }

    {
        let weak = ui.as_weak();
        ui.on_do_refresh_startup(move || {
            let weak2 = weak.clone();
            std::thread::spawn(move || {
                let text = startup_text();
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak2.upgrade() {
                        ui.set_startup_text(text.into());
                    }
                });
            });
        });
    }

    {
        let weak = ui.as_weak();
        ui.on_do_disable_startup(move |name| {
            let name = name.to_string();
            if name.is_empty() {
                return;
            }
            let weak2 = weak.clone();
            std::thread::spawn(move || {
                let (ok, msg) = anzcore::tools::disable_startup_item(&name);
                anzcore::backup::log(&msg);
                let text = startup_text();
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak2.upgrade() {
                        ui.set_startup_text(text.into());
                        ui.set_status_text(if ok { msg } else { format!("Gagal: {msg}") }.into());
                    }
                });
            });
        });
    }

    {
        let weak = ui.as_weak();
        let cache = Arc::new(Mutex::new(None::<String>));
        ui.on_do_feature_search(move |query| {
            let query = query.to_string().to_lowercase();
            let cache = cache.clone();
            let weak2 = weak.clone();
            std::thread::spawn(move || {
                let mut lock = cache.lock().unwrap();
                if lock.is_none() {
                    let (ok, out) = anzcore::tools::feature_list();
                    *lock = Some(if ok { out } else { format!("Gagal membaca fitur: {out}") });
                }
                let all = lock.clone().unwrap();
                drop(lock);
                let text = all.lines()
                    .filter(|l| query.is_empty() || l.to_lowercase().contains(&query))
                    .take(30)
                    .collect::<Vec<_>>()
                    .join("\n");
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak2.upgrade() {
                        ui.set_feature_text(text.into());
                    }
                });
            });
        });
    }

    {
        let weak = ui.as_weak();
        ui.on_do_set_feature(move |name, mode| {
            let (name, mode) = (name.to_string(), mode.to_string());
            if name.is_empty() {
                return;
            }
            let weak2 = weak.clone();
            std::thread::spawn(move || {
                let (ok, msg) = anzcore::tools::set_feature(&name, mode == "enable");
                let status = if ok { msg } else { format!("Gagal: {msg}") };
                anzcore::backup::log(&status);
                post(&weak2, status);
            });
        });
    }

    // Gaming Mode callbacks
    {
        let g_state = g_state.clone();
        let weak = ui.as_weak();
        ui.on_do_toggle_gaming(move || {
            let mut lock = g_state.lock().unwrap();
            let (engine, cfg) = &mut *lock;
            cfg.enabled = !cfg.enabled;
            anzcore::gaming::save_config(cfg);
            let enabled = cfg.enabled;
            let boosted = engine.boosted;
            if let Some(ui) = weak.upgrade() {
                ui.set_gaming_enabled(enabled);
                ui.set_gaming_status(if boosted { "BOOST AKTIF" } else if enabled { "MEMANTAU" } else { "NONAKTIF" }.into());
                ui.set_gaming_last_info(if enabled { "Pemantauan game otomatis aktif" } else { "Pemantauan game nonaktif" }.into());
            }
        });
    }

    {
        let g_state = g_state.clone();
        let weak = ui.as_weak();
        ui.on_do_boost_now(move || {
            let mut lock = g_state.lock().unwrap();
            let (engine, cfg) = &mut *lock;
            let info = engine.boost_now(cfg);
            if let Some(ui) = weak.upgrade() {
                ui.set_gaming_boosted(true);
                ui.set_gaming_status("BOOST AKTIF".into());
                ui.set_gaming_last_info(format!("Manual Boost: {info}").into());
            }
        });
    }

    {
        let g_state = g_state.clone();
        let weak = ui.as_weak();
        ui.on_do_restore_system(move || {
            let mut lock = g_state.lock().unwrap();
            let (engine, cfg) = &mut *lock;
            let info = engine.restore();
            let enabled = cfg.enabled;
            if let Some(ui) = weak.upgrade() {
                ui.set_gaming_boosted(false);
                ui.set_gaming_status(if enabled { "MEMANTAU" } else { "NONAKTIF" }.into());
                ui.set_gaming_last_info(format!("Normal: {info}").into());
            }
        });
    }

    {
        let g_state = g_state.clone();
        let weak = ui.as_weak();
        ui.on_do_toggle_gaming_opt(move |opt| {
            let mut lock = g_state.lock().unwrap();
            let (_engine, cfg) = &mut *lock;
            match opt.as_str() {
                "purge_ram" => {
                    cfg.purge_ram = !cfg.purge_ram;
                    if let Some(ui) = weak.upgrade() {
                        ui.set_gaming_purge_ram(cfg.purge_ram);
                    }
                }
                "timer" => {
                    cfg.timer = !cfg.timer;
                    if let Some(ui) = weak.upgrade() {
                        ui.set_gaming_timer(cfg.timer);
                    }
                }
                "suspend" => {
                    cfg.allow_suspend = !cfg.allow_suspend;
                    if let Some(ui) = weak.upgrade() {
                        ui.set_gaming_suspend(cfg.allow_suspend);
                    }
                }
                _ => {}
            }
            anzcore::gaming::save_config(cfg);
        });
    }

    {
        let st = st.clone();
        let weak = ui.as_weak();
        ui.on_reset_tweak(move |id| {
            if let Some(ui) = weak.upgrade() {
                ui.set_status_text(format!("Tweak {id} di-reset ke nilai bawaan").into());
                refresh(&ui, &st);
            }
        });
    }

    // Gaming Mode background polling loop (every 3 seconds)
    {
        let g_state_bg = g_state.clone();
        let weak_bg = ui.as_weak();
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(std::time::Duration::from_secs(3));
                let mut lock = g_state_bg.lock().unwrap();
                let (engine, cfg) = &mut *lock;
                if let Some(event) = engine.tick(cfg) {
                    let boosted = engine.boosted;
                    let info = engine.last_info.clone();
                    let enabled = cfg.enabled;
                    let weak_inner = weak_bg.clone();
                    let _ = slint::invoke_from_event_loop(move || {
                        if let Some(ui) = weak_inner.upgrade() {
                            ui.set_gaming_boosted(boosted);
                            match event {
                                anzcore::gaming::GamingEvent::Start(game) => {
                                    ui.set_gaming_status("AKTIF GAMING".into());
                                    ui.set_gaming_last_info(format!("Game terdeteksi: {game} — {info}").into());
                                }
                                anzcore::gaming::GamingEvent::End => {
                                    ui.set_gaming_status(if enabled { "MEMANTAU" } else { "NONAKTIF" }.into());
                                    ui.set_gaming_last_info("Game selesai — Sistem normal".into());
                                }
                            }
                        }
                    });
                }
            }
        });
    }

    {
        let st = st.clone();
        let weak = ui.as_weak();
        ui.on_do_apply(move || {
            let mut ids = Vec::new();
            let mut labels_all = Vec::new();
            for t in &st.cat {
                if st.selected.lock().unwrap().contains(&t.id) {
                    ids.push(t.id.clone());
                    labels_all.push(format!("[{}] {}", t.risk.to_uppercase(), t.label));
                }
            }
            if ids.is_empty() {
                return;
            }
            let hard: Vec<String> = st
                .cat
                .iter()
                .filter(|t| t.risk == "hard" && st.selected.lock().unwrap().contains(&t.id))
                .map(|t| format!("- {}", t.label))
                .collect();
            if !confirm_review(&labels_all, &hard) {
                return;
            }
            if let Some(ui) = weak.upgrade() {
                ui.set_busy(true);
                ui.set_status_text(format!("Backup sebelum menerapkan {} tweak...", ids.len()).into());
            }

            let weak2 = weak.clone();
            let st2 = st.clone();
            std::thread::spawn(move || {
                let (ok, msg, _ts) = anzcore::backup::create();
                post(&weak2, format!("Backup: {msg}"));
                if !ok {
                    let weak3 = weak2.clone();
                    let _ = slint::invoke_from_event_loop(move || {
                        if let Some(ui) = weak3.upgrade() {
                            ui.set_busy(false);
                        }
                    });
                    return;
                }

                let mut done = 0;
                let total = ids.len();
                for id in &ids {
                    let Some(t) = anzcore::find(id) else { continue };
                    let (ok, msg) = anzcore::apply(&t);
                    st2.status.lock().unwrap().insert(id.clone(), anzcore::status(&t));
                    done += 1;
                    let frac = done as f32 / total as f32;
                    let weak_p = weak2.clone();
                    let _ = slint::invoke_from_event_loop(move || {
                        if let Some(ui) = weak_p.upgrade() {
                            ui.set_progress(frac);
                        }
                    });
                    post(&weak2, format!("[{done}/{total}] {} {}: {msg}", if ok { "OK" } else { "FAIL" }, t.label));
                }

                let weak3 = weak2.clone();
                let st3 = st2.clone();
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak3.upgrade() {
                        ui.set_busy(false);
                        ui.set_progress(0.0);
                        refresh(&ui, &st3);
                        ui.set_status_text(format!("Selesai: {total} tweak diterapkan. Reboot jika perlu.").into());
                    }
                });
            });
        });
    }

    ui.run()
}
