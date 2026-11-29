# AnzTweaks (Rust)

Windows 10/11 utility for low-latency gaming. Toggles registry, service, scheduled-task, BCD, and network settings from a declarative catalog. Rust rewrite; the older Python version lives in a separate repository and is kept only as a parity reference.

> Registry and boot-config changes can affect system behavior. Backups are created automatically before applying. Read the risk labels before selecting a tweak.

## Features

- **151 tweaks** in five tabs: Perangkat Keras, Tweak & Sistem, Jaringan & Ping, Backup & Pulihkan, Log Aktivitas.
- Generic op interpreter (`reg`, `regdel`, `svc`, `task`, `cmd`) plus 13 hand-ported tweaks with loops/conditions.
- Hardware recommendations from `detector.rs`; live CPU/GPU/RAM/storage and ping data. No hardcoded telemetry numbers.
- Risk labels: `safe` (reversible), `medium` (services/reboot), `hard` (kernel/security trade-off). `hard` tweaks need extra confirmation.
- Gaming Mode: foreground-game detection, 0.5 ms timer resolution, standby-list purge, and suspend/resume of user-listed background apps. No process killing; streaming apps are excluded.
- Backup/restore: 69 registry branches, 21 services, hosts, BCD, Appx list, plus snapshot picker and one-click undo.
- Tools: restore point, `%TEMP%` cleanup, DNS switcher, latency test, Startup Manager, Windows Features.
- Background work runs on threads and posts results back to the Slint event loop.

## Requirements

- Windows 10 or 11.
- Administrator for most tweaks, backups, DISM, and Gaming Mode primitives.
- Rust stable with edition 2024 support (tested with 1.100). No extra system SDK needed.

## Build and run

```powershell
cargo build --release -p anztweaks
.\target\release\anztweaks.exe
```

Debug build: `cargo run -p anztweaks`.

Prebuilt Windows binaries are attached to each GitHub Release. Tagging a commit with `v*` (for example `v0.1.0`) triggers a workflow that builds and uploads `anztweaks.exe` and `anzcore.exe`.

## CLI engine

```powershell
cargo run -p anzcore -- list
cargo run -p anzcore -- status
cargo run -p anzcore -- detect --json
cargo run -p anzcore -- recommend
cargo run -p anzcore -- apply <tweak-id>
cargo run -p anzcore -- backup
cargo run -p anzcore -- backups
cargo run -p anzcore -- restore <timestamp>
```

## Tests

```powershell
cargo test -p anzcore
cargo check --workspace
```

`parity_status.py` is an optional differential check against the Python reference. It expects the legacy Python repo at `..\AnzTweaks` and a debug build of `anzcore.exe`. It is not needed to build or run this application.

## Project layout

| Path | Role |
|------|------|
| `anztweaks/ui/app.slint` | Slint GUI, software renderer, Cyber-Industrial Telemetry theme |
| `anztweaks/src/main.rs` | UI/engine glue, callbacks, background threads |
| `anzcore/catalog.json` | 151 tweak definitions and ops |
| `anzcore/custom_data.json` | Constants for hand-ported tweaks |
| `anzcore/recommend_data.json` | Always/never recommendation lists |
| `anzcore/backup_data.json` | Registry paths and services to back up |
| `anzcore/src/` | Engine, detector, profiles, backup, gaming, tools, CLI |
| `backups/` | Local snapshots, logs, `gaming_mode.json`, `selection.txt` (gitignored) |
| `DESIGN.md` | Design tokens for the UI |

## Security notes

- `disable_cpu_mitigations` turns off Spectre/Meltdown mitigations. It is `hard`, requires reboot, and is never auto-recommended. Enable it only if you accept the security trade-off.
- BCD tweaks change boot configuration; reboot is mandatory.
- Restore and snapshots do not delete personal files.
- Backups and logs are local and excluded from Git.

## License

MIT. See [LICENSE](LICENSE).
