"""Differential check: anzcore status vs Python STATUS_EXPECTED, live registry.

Run: python parity_status.py    (from AnzTweaksRust root, after cargo build)
"""
import ast
import json
import os
import subprocess
import sys
import winreg

ROOT = os.path.dirname(os.path.abspath(__file__))
PY_ROOT = os.path.join(os.path.dirname(ROOT), "AnzTweaks")
sys.path.insert(0, os.path.join(PY_ROOT, "src"))
import detector  # noqa: E402
EXE = os.path.join(ROOT, "target", "debug", "anzcore.exe")
HIVES = {"HKLM": winreg.HKEY_LOCAL_MACHINE, "HKCU": winreg.HKEY_CURRENT_USER}


def load_expected():
    tree = ast.parse(open(os.path.join(PY_ROOT, "src", "gui.py"), encoding="utf-8").read())
    for st in tree.body:
        if isinstance(st, ast.AnnAssign) and getattr(st.target, "id", "") == "STATUS_EXPECTED":
            return ast.literal_eval(st.value)
    raise SystemExit("STATUS_EXPECTED not found")


def read(hive, path, name):
    try:
        with winreg.OpenKey(HIVES[hive], path, 0, winreg.KEY_QUERY_VALUE) as k:
            return winreg.QueryValueEx(k, name)[0]
    except OSError:
        return None


def py_status(entries):
    hits = 0
    for hive, path, name, want in entries:
        if read(hive, path, name) == want:
            hits += 1
    return "AKTIF" if hits == len(entries) else "SEBAGIAN" if hits else "DEFAULT"


def rust_status():
    out = subprocess.run([EXE, "status"], capture_output=True, text=True).stdout
    rows = {}
    for line in out.splitlines():
        if len(line) > 9 and line[:9].strip() in ("AKTIF", "SEBAGIAN", "DEFAULT", ""):
            status, cat, label = line[:9].strip(), line[10:32].strip(), line[33:].strip()
            if cat and label:
                rows[(cat, label)] = status or "?"
    return rows


def detect_diff():
    py = vars(detector.detect())
    out = subprocess.run([EXE, "detect", "--json"], capture_output=True, text=True)
    if out.returncode or not out.stdout.strip():
        print("detect: Rust CLI gagal:", out.stderr.strip())
        return 1
    rust = json.loads(out.stdout)
    diff = 0
    for key, want in py.items():
        got = rust.get(key)
        if got != want:
            diff += 1
            print(f"DIFF detect.{key}: python={want!r} rust={got!r}")
    print(f"detect: compared={len(py)} mismatched={diff}")
    return diff


def main():
    expected, rust = load_expected(), rust_status()
    checked = mismatched = 0
    for (cat, label), entries in expected.items():
        want = py_status(entries)
        got = rust.get((cat, label))
        if got is None:
            continue
        checked += 1
        if got != want:
            mismatched += 1
            print(f"DIFF {cat} / {label}: python={want} rust={got}")
    print(f"\ncompared={checked} mismatched={mismatched}")
    mismatched += detect_diff()
    return 1 if mismatched else 0


if __name__ == "__main__":
    sys.exit(main())
