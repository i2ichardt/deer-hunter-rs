//! dh-analyze: the project's checker, in the spirit of f4decomp's `f4check`.
//!
//!   dh-analyze check-image            verify orig/game/DEERHUNT.EXE is the expected build
//!   dh-analyze scan                   find functions, (re)write config/functions.csv (keeps names/status)
//!   dh-analyze disasm <addr|name>     disassemble one function with names and string refs
//!   dh-analyze xrefs <addr|name>      who calls / references this function
//!   dh-analyze progress [--md]        ported / verified counts, by functions and bytes

mod pe;

use anyhow::{anyhow, bail, Context, Result};
use iced_x86::{Decoder, DecoderOptions, FlowControl, Formatter, Instruction, IntelFormatter, OpKind, Register};
use pe::Pe;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::PathBuf;

/// SHA-1 of the US retail DEERHUNT.EXE (1997-10-16 disc, PE timestamp 876935830).
const EXPECTED_SHA1: &str = "591718456a12d782c0fcb1c8f19164b769e3dab3";

/// Everything from here to the end of .text is statically linked MFC 4.2 and the
/// MSVC 5 C runtime: packed, unaligned functions that reference MFC/CRT data
/// (AfxWnd42s, "Microsoft Visual C++ Runtime Library"). Game + Sunstorm engine code
/// is 16-byte aligned and sits below. These are tagged `lib` and left out of progress.
const LIB_START: u32 = 0x0042_1520;

fn root() -> PathBuf {
    // Walk up from the current dir to the workspace root (the folder holding config/).
    let mut d = std::env::current_dir().unwrap();
    loop {
        if d.join("config").is_dir() && d.join("Cargo.toml").is_file() {
            return d;
        }
        if !d.pop() {
            return std::env::current_dir().unwrap();
        }
    }
}

fn image_path() -> PathBuf {
    std::env::var_os("DH_IMAGE").map(PathBuf::from).unwrap_or_else(|| root().join("orig/game/DEERHUNT.EXE"))
}

fn load_image() -> Result<Pe> {
    let p = image_path();
    let data = std::fs::read(&p).with_context(|| format!("reading {} (run tools/setup.ps1 first?)", p.display()))?;
    let sha = sha1_smol::Sha1::from(&data).digest().to_string();
    if sha != EXPECTED_SHA1 {
        bail!("IMAGE CHECK FAILED: {} has sha1 {sha}, expected {EXPECTED_SHA1}", p.display());
    }
    Pe::parse(data)
}

// ---------------------------------------------------------------- function table

#[derive(Clone, Debug)]
pub struct Func {
    pub addr: u32,
    pub size: u32,
    pub status: String,
    pub name: String,
    pub notes: String,
}

fn csv_path() -> PathBuf {
    root().join("config/functions.csv")
}

fn load_funcs() -> Result<BTreeMap<u32, Func>> {
    let mut m = BTreeMap::new();
    let Ok(text) = std::fs::read_to_string(csv_path()) else { return Ok(m) };
    for line in text.lines().skip(1) {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let mut it = line.splitn(5, ',');
        let addr = u32::from_str_radix(it.next().unwrap_or("").trim().trim_start_matches("0x"), 16)?;
        let size = it.next().unwrap_or("0").trim().parse()?;
        let status = it.next().unwrap_or("todo").trim().to_string();
        let name = it.next().unwrap_or("").trim().to_string();
        let notes = it.next().unwrap_or("").trim().to_string();
        m.insert(addr, Func { addr, size, status, name, notes });
    }
    Ok(m)
}

fn save_funcs(m: &BTreeMap<u32, Func>) -> Result<()> {
    let mut s = String::from("address,size,status,name,notes\n");
    for f in m.values() {
        writeln!(s, "0x{:08x},{},{},{},{}", f.addr, f.size, f.status, f.name, f.notes.replace(',', ";"))?;
    }
    std::fs::write(csv_path(), s)?;
    Ok(())
}

fn resolve(m: &BTreeMap<u32, Func>, s: &str) -> Result<u32> {
    if let Some(f) = m.values().find(|f| f.name == s) {
        return Ok(f.addr);
    }
    let h = s.trim_start_matches("0x").trim_start_matches("fn_").trim_start_matches("sub_");
    u32::from_str_radix(h, 16).map_err(|_| anyhow!("no function named or at '{s}'"))
}

fn display_name(m: &BTreeMap<u32, Func>, a: u32) -> String {
    match m.get(&a) {
        Some(f) if !f.name.is_empty() => f.name.clone(),
        _ => format!("fn_{a:08x}"),
    }
}

// ---------------------------------------------------------------- discovery

struct Explored {
    end: u32,
    calls: Vec<u32>,
    ok: bool,
}

fn decode_one(pe: &Pe, a: u32) -> Option<Instruction> {
    let b = pe.bytes_at(a, 16);
    if b.is_empty() {
        return None;
    }
    let mut d = Decoder::with_ip(32, b, a as u64, DecoderOptions::NONE);
    let i = d.decode();
    (!i.is_invalid()).then_some(i)
}

fn explore(pe: &Pe, text: (u32, u32), start: u32, known: &BTreeSet<u32>) -> Explored {
    let in_text = |a: u32| a >= text.0 && a < text.1;
    let mut work = vec![start];
    let mut seen = BTreeSet::new();
    let mut end = start;
    let mut calls = Vec::new();
    let mut ok = true;
    while let Some(mut a) = work.pop() {
        loop {
            if seen.contains(&a) {
                break;
            }
            if !in_text(a) {
                ok = false;
                break;
            }
            let Some(ins) = decode_one(pe, a) else {
                ok = false;
                break;
            };
            seen.insert(a);
            let next = a + ins.len() as u32;
            end = end.max(next);
            match ins.flow_control() {
                FlowControl::Next | FlowControl::IndirectCall => a = next,
                FlowControl::Call => {
                    if ins.op0_kind() == OpKind::NearBranch32 {
                        calls.push(ins.near_branch32());
                    }
                    a = next;
                }
                FlowControl::ConditionalBranch => {
                    work.push(ins.near_branch_target() as u32);
                    a = next;
                }
                FlowControl::UnconditionalBranch => {
                    let t = ins.near_branch_target() as u32;
                    let tail = t < start || t.wrapping_sub(start) > 0x8000 || (known.contains(&t) && t != start);
                    if tail {
                        calls.push(t);
                        break;
                    }
                    a = t;
                }
                FlowControl::IndirectBranch => {
                    // MSVC switch: jmp dword ptr [reg*4 + table], table placed right after the function.
                    if ins.op0_kind() == OpKind::Memory && ins.memory_index_scale() == 4 && ins.memory_base() == Register::None {
                        let table = ins.memory_displacement32();
                        if in_text(table) {
                            let mut e = table;
                            while let Some(t) = pe.read_u32(e) {
                                if t < start || !in_text(t) || t.wrapping_sub(start) > 0x8000 {
                                    break;
                                }
                                work.push(t);
                                e += 4;
                            }
                            end = end.max(e);
                        }
                    }
                    break;
                }
                _ => break, // ret, int3, hlt, ...
            }
        }
    }
    Explored { end, calls, ok }
}

fn scan(pe: &Pe) -> Result<BTreeMap<u32, Func>> {
    let t = pe.section(".text").ok_or(anyhow!("no .text"))?;
    let text = (pe.image_base + t.va, pe.image_base + t.va + t.vsize);
    let in_text = |a: u32| a >= text.0 && a < text.1;

    // Seeds: entry point, plus code pointers stored in data (vtables, message maps, callbacks).
    let mut seeds: BTreeSet<u32> = BTreeSet::new();
    seeds.insert(pe.entry);
    for sec in pe.sections.iter().filter(|s| s.name == ".rdata" || s.name == ".data") {
        let base = pe.image_base + sec.va;
        let mut o = 0;
        while o + 4 <= sec.raw_size {
            if let Some(v) = pe.read_u32(base + o) {
                if in_text(v) && decode_one(pe, v).is_some() {
                    seeds.insert(v);
                }
            }
            o += 4;
        }
    }

    let mut funcs: BTreeMap<u32, (u32, bool)> = BTreeMap::new();
    let mut pending: Vec<u32> = seeds.iter().copied().collect();
    let mut known = seeds.clone();
    for _round in 0..16 {
        while let Some(s) = pending.pop() {
            if funcs.contains_key(&s) {
                continue;
            }
            let e = explore(pe, text, s, &known);
            funcs.insert(s, (e.end, e.ok));
            for c in e.calls {
                if in_text(c) && known.insert(c) {
                    pending.push(c);
                }
            }
        }
        // Fill gaps: code only reached through computed calls.
        let mut cursor = text.0;
        let spans: Vec<(u32, u32)> = funcs.iter().map(|(&a, &(e, _))| (a, e)).collect();
        for (a, e) in spans.iter().copied().chain(std::iter::once((text.1, text.1))) {
            if a > cursor {
                let mut g = cursor;
                while g < a && matches!(pe.bytes_at(g, 1).first(), Some(0xcc | 0x90 | 0x00)) {
                    g += 1;
                }
                if a - g >= 8 && decode_one(pe, g).is_some() && known.insert(g) {
                    pending.push(g);
                }
            }
            cursor = cursor.max(e);
        }
        if pending.is_empty() {
            break;
        }
    }

    // Clamp each function at the next start and trim trailing padding.
    let starts: Vec<u32> = funcs.keys().copied().collect();
    let mut out = BTreeMap::new();
    for (i, &a) in starts.iter().enumerate() {
        let (mut e, ok) = funcs[&a];
        if let Some(&n) = starts.get(i + 1) {
            e = e.min(n);
        }
        while e > a + 1 && matches!(pe.bytes_at(e - 1, 1).first(), Some(0xcc)) {
            e -= 1;
        }
        let mut name = String::new();
        if a == pe.entry {
            name = "entry".into();
        } else if let Some(ins) = decode_one(pe, a) {
            if ins.flow_control() == FlowControl::IndirectBranch && ins.memory_base() == Register::None {
                if let Some(imp) = pe.imports.get(&ins.memory_displacement32()) {
                    name = format!("imp_{}", imp.split('!').nth(1).unwrap_or(imp).trim_start_matches('#'));
                }
            }
        }
        let notes = if ok { String::new() } else { "decode-error".into() };
        out.insert(a, Func { addr: a, size: e - a, status: "todo".into(), name, notes });
    }
    Ok(out)
}

// ---------------------------------------------------------------- disassembly

fn string_at(pe: &Pe, va: u32) -> Option<String> {
    let rva = va.wrapping_sub(pe.image_base);
    pe.sections.iter().find(|s| (s.name == ".rdata" || s.name == ".data") && rva >= s.va && rva < s.va + s.raw_size)?;
    let b = pe.bytes_at(va, 128);
    let n = b.iter().position(|&c| c == 0)?;
    (n >= 3 && b[..n].iter().all(|&c| (0x20..0x7f).contains(&c) || c == b'\n' || c == b'\t'))
        .then(|| String::from_utf8_lossy(&b[..n]).replace('\n', "\\n"))
}

fn disasm(pe: &Pe, m: &BTreeMap<u32, Func>, a: u32) -> Result<String> {
    let size = match m.get(&a) {
        Some(f) => f.size,
        None => bail!("0x{a:08x} is not a function start in config/functions.csv"),
    };
    let bytes = pe.bytes_at(a, size as usize);
    let mut d = Decoder::with_ip(32, bytes, a as u64, DecoderOptions::NONE);
    let mut fmt = IntelFormatter::new();
    fmt.options_mut().set_hex_prefix("0x");
    fmt.options_mut().set_hex_suffix("");
    let mut out = String::new();
    writeln!(out, "; {} at 0x{a:08x}, {size} bytes", display_name(m, a))?;
    let mut text = String::new();
    while d.can_decode() {
        let ins = d.decode();
        text.clear();
        fmt.format(&ins, &mut text);
        let ip = ins.ip32();
        let raw: String = pe.bytes_at(ip, ins.len()).iter().map(|b| format!("{b:02x}")).collect();
        let mut note = String::new();
        if matches!(ins.flow_control(), FlowControl::Call | FlowControl::UnconditionalBranch | FlowControl::ConditionalBranch)
            && ins.op0_kind() == OpKind::NearBranch32
        {
            let t = ins.near_branch32();
            if m.contains_key(&t) && t != a {
                note = display_name(m, t);
            }
        }
        for op in 0..ins.op_count() {
            let v = match ins.op_kind(op) {
                OpKind::Immediate32 => Some(ins.immediate32()),
                OpKind::Memory if ins.memory_base() == Register::None => Some(ins.memory_displacement32()),
                _ => None,
            };
            if let Some(v) = v {
                if let Some(imp) = pe.imports.get(&v) {
                    note = imp.clone();
                } else if let Some(s) = string_at(pe, v) {
                    note = format!("\"{s}\"");
                } else if m.contains_key(&v) {
                    note = format!("&{}", display_name(m, v));
                }
            }
        }
        if note.is_empty() {
            writeln!(out, "{ip:08x}  {raw:<20} {text}")?;
        } else {
            writeln!(out, "{ip:08x}  {raw:<20} {text:<40} ; {note}")?;
        }
    }
    Ok(out)
}

fn xrefs(pe: &Pe, m: &BTreeMap<u32, Func>, target: u32) -> Vec<(u32, u32)> {
    let mut v = Vec::new();
    for f in m.values() {
        let bytes = pe.bytes_at(f.addr, f.size as usize);
        let mut d = Decoder::with_ip(32, bytes, f.addr as u64, DecoderOptions::NONE);
        while d.can_decode() {
            let ins = d.decode();
            let hit = (ins.op0_kind() == OpKind::NearBranch32 && ins.near_branch32() == target)
                || (0..ins.op_count()).any(|o| ins.op_kind(o) == OpKind::Immediate32 && ins.immediate32() == target);
            if hit {
                v.push((f.addr, ins.ip32()));
            }
        }
    }
    v
}

// ---------------------------------------------------------------- progress

fn progress(m: &BTreeMap<u32, Func>, md: bool) -> String {
    let mut by: BTreeMap<&str, (usize, u64)> = BTreeMap::new();
    for f in m.values() {
        let e = by.entry(f.status.as_str()).or_default();
        e.0 += 1;
        e.1 += f.size as u64;
    }
    let game: Vec<&Func> = m.values().filter(|f| f.status != "lib" && f.status != "thunk").collect();
    let total_n = game.len().max(1);
    let total_b: u64 = game.iter().map(|f| f.size as u64).sum::<u64>().max(1);
    let done = |st: &[&str]| {
        let v: Vec<_> = game.iter().filter(|f| st.contains(&f.status.as_str())).collect();
        (v.len(), v.iter().map(|f| f.size as u64).sum::<u64>())
    };
    let (pn, pb) = done(&["ported", "verified"]);
    let (vn, vb) = done(&["verified"]);
    let pct = |a: u64, b: u64| 100.0 * a as f64 / b as f64;
    let mut s = String::new();
    if md {
        let _ = writeln!(s, "| | functions | bytes |\n|---|---|---|");
        let _ = writeln!(s, "| game code (excl. CRT/MFC) | {total_n} | {total_b} |");
        let _ = writeln!(s, "| ported to Rust | {pn} ({:.2}%) | {pb} ({:.2}%) |", pct(pn as u64, total_n as u64), pct(pb, total_b));
        let _ = writeln!(s, "| verified in game | {vn} ({:.2}%) | {vb} ({:.2}%) |", pct(vn as u64, total_n as u64), pct(vb, total_b));
    } else {
        let _ = writeln!(s, "status        functions      bytes");
        for (k, (n, b)) in &by {
            let _ = writeln!(s, "{k:<12} {n:>10} {b:>10}");
        }
        let _ = writeln!(s, "\ngame code (excluding lib/thunk): {total_n} functions, {total_b} bytes");
        let _ = writeln!(s, "ported:   {pn:>5} functions ({:.2}%), {pb:>7} bytes ({:.2}%)", pct(pn as u64, total_n as u64), pct(pb, total_b));
        let _ = writeln!(s, "verified: {vn:>5} functions ({:.2}%), {vb:>7} bytes ({:.2}%)", pct(vn as u64, total_n as u64), pct(vb, total_b));
    }
    s
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("help");
    match cmd {
        "check-image" => {
            let pe = load_image()?;
            println!("IMAGE OK  {}  base 0x{:08x}  entry 0x{:08x}", image_path().display(), pe.image_base, pe.entry);
        }
        "scan" => {
            let pe = load_image()?;
            let old = load_funcs()?;
            let mut new = scan(&pe)?;
            for f in new.values_mut() {
                if let Some(o) = old.get(&f.addr) {
                    if !o.name.is_empty() {
                        f.name = o.name.clone();
                    }
                    f.status = o.status.clone();
                    if !o.notes.is_empty() {
                        f.notes = o.notes.clone();
                    }
                }
                if f.name.starts_with("imp_") && f.status == "todo" {
                    f.status = "thunk".into();
                } else if f.addr >= LIB_START && f.status == "todo" {
                    f.status = "lib".into();
                }
            }
            let lost: Vec<u32> = old.keys().copied().filter(|a| !new.contains_key(a)).collect();
            if !lost.is_empty() {
                eprintln!("warning: {} functions from the old table were not rediscovered; keeping them", lost.len());
                for a in lost {
                    new.insert(a, old[&a].clone());
                }
            }
            let t = pe.section(".text").unwrap();
            let covered: u64 = new.values().map(|f| f.size as u64).sum();
            save_funcs(&new)?;
            println!("{} functions, {covered} of {} .text bytes covered -> {}", new.len(), t.vsize, csv_path().display());
        }
        "disasm" => {
            let pe = load_image()?;
            let m = load_funcs()?;
            let a = resolve(&m, args.get(1).ok_or(anyhow!("usage: disasm <addr|name>"))?)?;
            print!("{}", disasm(&pe, &m, a)?);
        }
        "xrefs" => {
            let pe = load_image()?;
            let m = load_funcs()?;
            let a = resolve(&m, args.get(1).ok_or(anyhow!("usage: xrefs <addr|name>"))?)?;
            for (f, at) in xrefs(&pe, &m, a) {
                println!("{at:08x}  in {}", display_name(&m, f));
            }
        }
        "progress" => {
            let m = load_funcs()?;
            print!("{}", progress(&m, args.iter().any(|a| a == "--md")));
        }
        _ => {
            println!("usage: dh-analyze check-image | scan | disasm <addr|name> | xrefs <addr|name> | progress [--md]");
            println!("image: {} (override with DH_IMAGE)", image_path().display());
        }
    }
    Ok(())
}
