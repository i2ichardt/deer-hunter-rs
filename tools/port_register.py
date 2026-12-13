"""Rebuilds dh_game::ports() from the `/// 0x........` doc comments in crates/dh-game/src
and marks those functions `ported` in config/functions.csv."""
import csv, re, pathlib
ROOT = pathlib.Path(r"C:\Users\i2ich\OneDrive\Desktop\Deer Hunter\deer-hunter-rs")
SRC = ROOT / "crates/dh-game/src"
found = []
for f in sorted(SRC.rglob("*.rs")):
    mod = "::".join(f.relative_to(SRC).with_suffix("").parts)
    if mod in ("lib", "orig", "win"): continue
    lines = f.read_text().splitlines()
    for i, l in enumerate(lines):
        m = re.match(r"\s*/// 0x([0-9a-f]{8})\b(.*)", l)
        if not m: continue
        for j in range(i + 1, min(i + 25, len(lines))):
            g = re.match(r"\s*pub unsafe extern \"\w+\" fn (\w+)", lines[j])
            if g:
                doc = m.group(2).strip(" :")
                found.append((int(m.group(1), 16), mod.replace("/", "::"), g.group(1), doc)); break
            if not lines[j].strip().startswith("///"): break
rows = list(csv.DictReader(open(ROOT / "config/functions.csv")))
by = {int(r["address"], 16): r for r in rows}
seen = set(); entries = []
for a, mod, fn, doc in sorted(found):
    if a in seen: raise SystemExit(f"duplicate port {a:#x}")
    seen.add(a)
    r = by.get(a)
    if r is None: raise SystemExit(f"{a:#x} is not a known function")
    if int(r["size"]) < 5: raise SystemExit(f"{a:#x} is too small to hook")
    if r["status"] not in ("verified",): r["status"] = "ported"
    if not r["name"]: r["name"] = fn
    note = re.sub(r"\s+", " ", doc)[:200]
    if not r["notes"] or r["notes"].startswith("(") : r["notes"] = note
    entries.append(f'        Port {{ addr: 0x{a:08x}, name: "{r["name"]}", func: {mod}::{fn} as *const () }},')
lib = (SRC / "lib.rs").read_text()
lib = re.sub(r"(pub fn ports\(\) -> Vec<Port> \{\n    vec!\[\n)(.*?)(\n    \]\n\})", lambda m: m.group(1) + "\n".join(entries) + m.group(3), lib, flags=re.S)
(SRC / "lib.rs").write_text(lib, newline="\n")
w = csv.DictWriter(open(ROOT / "config/functions.csv", "w", newline=""), fieldnames=rows[0].keys()); w.writeheader(); w.writerows(rows)
print(len(entries), "ports")
