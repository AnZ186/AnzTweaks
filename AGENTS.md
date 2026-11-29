# AGENTS.md — AnzTweaksRust

Workspace Cargo mandiri. Python legacy ada di `G:\AnzProject\AnzTweaks` (referensi parity, bukan source aktif).

## Design System (WAJIB)

Sebelum ubah UI/UX, baca `DESIGN.md`. Design system aktif: "Cyber-Industrial Telemetry" — Void Slate `#0B0F14`, Obsidian `#121820`, Electric Cyan `#00E5FF`, Oxide `#FF5722`, hairline `#202A36`. Font Hanken Grotesk/Inter + Space Mono. Radius 8px card/button, 12px container, pill 9999px. Risk: Emerald `#00E676` aman, Amber `#FFB300` sedang, Oxide `#FF5722` agresif. 5 tab Slint. renderer-software (tanpa wgpu).

## Layout

| Path | Role |
|------|------|
| `anztweaks/ui/app.slint` | GUI Slint aktif: `TactileSwitch`, `CyberTweakCard`, animasi State-driven |
| `anztweaks/src/main.rs` | Glue Slint↔anzcore; `refresh()`, callbacks apply/backup/restore/tools/gaming; log via `anzcore::backup::log()` |
| `anzcore/` | Engine: `catalog.json` (151 tweak), `custom.rs` (13 custom), `detector.rs`, `profiles.rs`, `backup.rs`, `gaming.rs`, `tools.rs`, CLI `anzcore` |
| `parity_status.py` | Differential test vs Python legacy di `..\AnzTweaks\src`; butuh `anzcore.exe` debug |
| `backups/` | Snapshot registry/service/hosts/BCD, `gaming_mode.json`, `selection.txt`, `logs/anztweaks.log` |

`backup::root()` mencari `Cargo.toml` (root ini) atau `src/` (root Python lama) dari lokasi exe. `parity_status.py` membaca Python dari sibling `..\AnzTweaks`.

## Commands

```powershell
cargo check --workspace
cargo build -p anzcore
cargo test -p anzcore
cargo build --release -p anztweaks
python parity_status.py
```

Tidak ada lint/typecheck suite. `parity_status.py` = 1 diff known (`disable_biometrics`, bug Python).

## Rules

- Tweak = data di `catalog.json` + `recommend_data.json` (+ `backup_data.json` untuk path baru). Loop/kondisi masuk `custom.rs` dengan `ops: []` + dispatch.
- `disable_cpu_mitigations` = `hard`, opt-in, reboot, masuk `never` di `recommend_data.json`. Jangan auto-enable.
- Status telemetri wajib data nyata (`detector.rs` / ping sungguhan); jangan hardcode angka.
- Background work = `std::thread::spawn` + `slint::invoke_from_event_loop`. Jangan blokir event loop UI.
- `confirm_review()` muncul sebelum apply; backup otomatis dibuat lebih dulu.
- Dagangkan restore arbitrary snapshot lewat `restore_snapshot()`, bukan duplikasi logika.
- Font/warna mengikuti token `DESIGN.md`, jangan pakai `gui.py` legacy sebagai acuan UI.

## Work Log — Catatan Perubahan oleh AI

> Append saja. Jangan hapus entri lama.

## 2026-11-30 — Sesi: Release workflow otomatis

### Perubahan
- `.github/workflows/release.yml` (baru) — trigger `push` tag `v*`, `windows-latest`, `cargo build --release --workspace`, lalu `gh release create` dengan `anztweaks.exe` + `anzcore.exe` sebagai asset. `permissions: contents: write`, token dari `secrets.GITHUB_TOKEN`.
- `README.md` — catatan binary prebuilt tersedia di GitHub Release; tag `v*` memicu build + upload.
- `AGENTS.md` — entri ini.

### Verifikasi
- Tag `v0.1.0` dipush; workflow Release run `46302940076` sukses di `windows-latest` (semua step hijau).
- Release `v0.1.0` terbit dengan 2 asset: `anztweaks.exe` (8.48 MB) + `anzcore.exe` (0.52 MB).
- CI workflow belum pernah jalan (belum ada push/PR setelahnya).

### Known issues
- `gh release create` gagal kalau tag/release sudah ada; hapus release dulu sebelum re-tag.
- Tanpa numeric-ID noreply, author commit mungkin tidak terattribution ke akun GitHub.

## 2026-11-30 — Sesi: Persiapan repo open source (MIT) + GitHub CI

### Perubahan
- `LICENSE` — MIT, copyright 2026 Anzissquid and AnzTweaks contributors.
- `README.md` — fitur, requirements, build/run, CLI engine, test, struktur project, security notes (Spectre/Meltdown opt-in).
- `.gitignore` — tambah `target/` (build output Rust).
- `Cargo.toml` — `[profile.release]` dipindah dari `anztweaks/Cargo.toml` ke workspace root (hilangkan warning profil diabaikan); metadata `license`/`description` di kedua package.
- `.github/workflows/ci.yml` — checkout + stable toolchain + `cargo check/test/build --release --workspace` di `windows-latest`.
- `anzcore/src/lib.rs`, `tools.rs` — sisa branding `TweakSJML` diganti `AnzTweaks` (termasuk deskripsi restore point).
- Hapus `__pycache__` hasil generate.

### Verifikasi
- `cargo check --workspace`, `cargo test -p anzcore` (2 test lolos), `cargo build --release --workspace` OK setelah perubahan metadata.
- Git init branch `main`, remote `https://github.com/AnZ186/AnzTweaks.git`, commit `c5643c4` ter-push. Author lokal: `AnZ186 <AnZ186@users.noreply.github.com>`.

### Known issues
- `gh` CLI tidak terinstall; push butuh remote + kredensial git yang sudah ada.
- `parity_status.py` masih bergantung pada repo Python sibling `..\AnzTweaks`; bersifat opsional, bukan runtime.

## 2026-11-30 — Sesi: Pemisahan repo Rust dari Python

### Perubahan
- Pindah `rust/` lama → root `G:\AnzProject\AnzTweaksRust` (`anzcore/`, `anztweaks/`, `target/`, `parity_status.py`, `Cargo.toml`, `Cargo.lock`). Folder Python `G:\AnzProject\AnzTweaks` tidak diubah selain `AGENTS.md`.
- `anzcore/src/backup.rs` — `root()` kini mengenali marker `Cargo.toml` selain `src/`, supaya backup/log tetap di root Cargo.
- `parity_status.py` — `ROOT` = root Rust, `PY_ROOT` = sibling `..\AnzTweaks`, `EXE` = `target/debug/anzcore.exe`.
- Salin `backups/` (snapshot + `gaming_mode.json` + `selection.txt`), `DESIGN.md`, `.gitignore` ke root Rust; file Python lama tetap utuh.
- `AGENTS.md` baru di root Rust (file ini); `AGENTS.md` Python dapat entri Work Log.

### Verifikasi
- `cargo check --workspace`, `cargo test -p anzcore`, `cargo build --release -p anztweaks -p anzcore`, `python parity_status.py` di root baru — exit 0 (parity 1 diff known).
- `target\debug\anzcore.exe backups` + `target\release\anzcore.exe backups` menampilkan 6 snapshot hasil salinan.

### Known issues
- `target/` ikut dipindah; fingerprint lama berisi path absolut lama, rebuild normal akan menulis ulang.
- Saran pending tetap: dialog review Slint penuh, refresh eksplisit cache DISM, fix `disable_biometrics` di Python.
