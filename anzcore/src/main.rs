use anzcore::{apply, catalog, status};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("list") => {
            let cat = catalog();
            for t in &cat {
                println!("{:<9} {:<22} {:<34} {}", t.risk, t.cat, t.label, t.id);
            }
            println!("\n{} tweaks", cat.len());
        }
        Some("status") => {
            let (mut on, mut part, mut off, mut skip) = (0, 0, 0, 0);
            for t in catalog() {
                match status(&t) {
                    Some(1) => on += 1,
                    Some(0) => part += 1,
                    Some(-1) => off += 1,
                    _ => skip += 1,
                }
                if !args[1..].is_empty() && !args[1..].contains(&t.id) {
                    continue;
                }
                let s = match status(&t) {
                    Some(1) => "AKTIF",
                    Some(0) => "SEBAGIAN",
                    Some(-1) => "DEFAULT",
                    _ => "-",
                };
                println!("{s:<9} {:<22} {}", t.cat, t.label);
            }
            println!("\non={on} partial={part} off={off} not-inspectable={skip}");
        }
        Some("apply") if args.len() > 1 => {
            for id in &args[1..] {
                match catalog().into_iter().find(|t| &t.id == id) {
                    Some(t) => {
                        let (ok, msg) = apply(&t);
                        println!("{} {:<34} {msg}", if ok { "OK  " } else { "FAIL" }, t.label);
                    }
                    None => println!("FAIL unknown id: {id}"),
                }
            }
        }
        Some("detect") => {
            let info = anzcore::detector::detect();
            if args[1..].iter().any(|a| a == "--json") {
                println!("{}", serde_json::json!({
                    "cpu_name": info.cpu_name, "cpu_cores": info.cpu_cores,
                    "cpu_threads": info.cpu_threads, "cpu_speed": info.cpu_speed,
                    "gpu_name": info.gpu_name, "gpu_vram": info.gpu_vram,
                    "gpu_driver": info.gpu_driver, "ram_total": info.ram_total,
                    "storage_type": info.storage_type, "is_laptop": info.is_laptop,
                    "win_ver": info.win_ver, "win_build": info.win_build,
                }));
            } else {
                println!("{}", anzcore::detector::format_specs(&info));
            }
        }
        Some("recommend") => {
            let info = anzcore::detector::detect();
            let recs = anzcore::profiles::recommend(&info);
            let cat = catalog();
            let mut on = 0;
            for t in &cat {
                if let Some(true) = recs.get(&(t.cat.clone(), t.label.clone())) {
                    on += 1;
                    println!("{:<22} {}", t.cat, t.label);
                }
            }
            println!("\n{on} recommended of {} tweaks", cat.len());
        }
        Some("backup") => {
            let (ok, msg, _ts) = anzcore::backup::create();
            println!("{} {msg}", if ok { "OK  " } else { "FAIL" });
            if !ok {
                std::process::exit(1);
            }
        }
        Some("backups") => {
            for b in anzcore::backup::list() {
                println!("{b}");
            }
        }
        Some("restore") if args.len() > 1 => {
            let (ok, msg) = anzcore::backup::restore(&args[1]);
            println!("{} {msg}", if ok { "OK  " } else { "FAIL" });
            if !ok {
                std::process::exit(1);
            }
        }
        _ => {
            eprintln!(
                "usage:\n  anzcore list\n  anzcore status [id...]\n  anzcore apply <id...>\n  \
                 anzcore detect [--json]\n  anzcore recommend\n  anzcore backup\n  \
                 anzcore backups\n  anzcore restore <timestamp>"
            );
            std::process::exit(2);
        }
    }
}
