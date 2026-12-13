//! Mod settings: an overlay drawn over the game (F9) and mods/settings.ini.
//!
//! Scroll speed: the hunt view scrolls when the mouse is near a screen edge (0x406980,
//! ported here). The original moves up to 16 pixels a tick sideways and 8 up or down;
//! the setting multiplies that (25% to 400%).

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use windows_sys::Win32::Foundation::{POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::*;

use crate::log;

static SCROLL_PCT: AtomicU32 = AtomicU32::new(100);
/// The overlay is showing, and which of its rows is selected.
static OPEN: AtomicBool = AtomicBool::new(false);
static SEL: AtomicU32 = AtomicU32::new(0);
/// NVIDIA RTX Video Super Resolution on the whole screen (see vsr.rs).
static RTX: AtomicBool = AtomicBool::new(false);
/// Texture pack chosen in the window; used at the next start.
static PACK: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
/// The pack the game started with (the art in use now).
static LOADED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

const MIN_PCT: i32 = 25;
const MAX_PCT: i32 = 400;
const STEP: i32 = 25;

fn ini() -> std::path::PathBuf {
    crate::art::mods_dir().join("settings.ini")
}

pub fn load() {
    let text = std::fs::read_to_string(ini()).unwrap_or_default();
    for l in text.lines() {
        if let Some(v) = l.strip_prefix("pack=") {
            *PACK.lock().unwrap() = v.trim().to_string();
            *LOADED.lock().unwrap() = v.trim().to_string();
        }
        if let Some(v) = l.strip_prefix("rtx_vsr=") {
            RTX.store(v.trim() == "1", Ordering::Relaxed);
        }
        if let Some(v) = l.strip_prefix("scroll_speed=") {
            if let Ok(p) = v.trim().parse::<i32>() {
                SCROLL_PCT.store(p.clamp(MIN_PCT, MAX_PCT) as u32, Ordering::Relaxed);
            }
        }
    }
    log::line(&format!("settings: scroll speed {}% (F9 to change)", SCROLL_PCT.load(Ordering::Relaxed)));
}

fn save() {
    let _ = std::fs::create_dir_all(crate::art::mods_dir());
    let pack = PACK.lock().unwrap().clone();
    let _ = std::fs::write(ini(), format!("scroll_speed={}\npack={}\nrtx_vsr={}\n", SCROLL_PCT.load(Ordering::Relaxed), pack, RTX.load(Ordering::Relaxed) as u8));
}

/// The texture pack in mods/settings.ini ("" or "Original" for the original art).
pub fn pack() -> String {
    load_once();
    PACK.lock().unwrap().clone()
}

fn load_once() {
    static DONE: std::sync::Once = std::sync::Once::new();
    DONE.call_once(load);
}

/// Whether RTX Video Super Resolution is on.
pub fn rtx_vsr() -> bool {
    load_once();
    RTX.load(Ordering::Relaxed)
}

/// Names of the packs in mods/packs.
fn packs() -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(crate::art::mods_dir().join("packs"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

pub fn install() {
    load_once();
    unsafe { crate::hook::patch_jmp(0x406980, edge_scroll as *const ()) };
}

/// Port of 0x406980 (thiscall on the hunt view): scroll when the cursor is near an edge.
unsafe extern "thiscall" fn edge_scroll(this: *mut u8) {
    unsafe {
        let rd = |o: usize| *(this.add(o) as *const i32);
        if rd(0x18c) == 0 || OPEN.load(Ordering::Relaxed) {
            return;
        }
        // Through the game's import slot, so the mod's cursor mapping applies.
        let get_cursor: unsafe extern "system" fn(*mut POINT) -> i32 = core::mem::transmute(*(0x453a14usize as *const usize));
        let mut p = POINT { x: 0, y: 0 };
        if get_cursor(&mut p) == 0 {
            return;
        }
        let dx = if p.x < 0x19 {
            -(1i32 << (4 - p.x / 6))
        } else if p.x <= 0x266 {
            0
        } else {
            1i32 << (4 - (0x27f - p.x) / 6).max(0)
        };
        let dy = if p.y < 0xd {
            -(1i32 << (3 - p.y / 4))
        } else if p.y <= 0x1d2 {
            0
        } else {
            1i32 << (3 - (0x1df - p.y) / 4).max(0)
        };
        let k = SCROLL_PCT.load(Ordering::Relaxed) as i32;
        let sx = ((dx + rd(0x190)) * k + if dx < 0 { -50 } else { 50 }) / 100;
        let sy = ((dy + rd(0x194)) * k + if dy < 0 { -50 } else { 50 }) / 100;
        let view = *((*(this.add(0x80) as *const usize) + 0x2f0) as *const usize) as *mut u8;
        let scroll_to: unsafe extern "thiscall" fn(*mut u8, i32, i32) = core::mem::transmute(0x41a210usize);
        let view_rect: unsafe extern "thiscall" fn(*mut u8, *mut RECT) = core::mem::transmute(0x419990usize);
        let set_pan: unsafe extern "thiscall" fn(*mut u8, i32) = core::mem::transmute(0x40b090usize);
        scroll_to(view, sx, sy);
        let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        view_rect(view, &mut r);
        if r.left + 0x140 > 0xa00 {
            r.left -= 0xa00;
        }
        set_pan(*(this.add(8) as *const usize) as *mut u8, r.left + 0x140);
        *(this.add(0x194) as *mut i32) = 0;
        *(this.add(0x190) as *mut i32) = 0;
    }
}

// --- the overlay -------------------------------------------------------------------
//
// Drawn by the presenter (fake.rs) over each frame, in game coordinates times the window
// scale. While it shows, the game gets no keys or mouse input (input.rs).

const ROWS: u32 = 4;
/// Panel and row layout in game pixels (640x480).
const PX: i32 = 110;
const PY: i32 = 80;
const PW: i32 = 420;
const PH: i32 = 320;
const ROW_Y: i32 = PY + 58;
const ROW_H: i32 = 52;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// Whether the overlay is showing.
pub fn overlay_open() -> bool {
    OPEN.load(Ordering::Relaxed)
}

/// F9: shows or hides the overlay.
pub fn toggle() {
    let open = !OPEN.load(Ordering::Relaxed);
    OPEN.store(open, Ordering::Relaxed);
    SEL.store(0, Ordering::Relaxed);
    if !open {
        save();
        log::line(&format!(
            "settings: scroll speed {}%, pack '{}', RTX {}",
            SCROLL_PCT.load(Ordering::Relaxed),
            PACK.lock().unwrap(),
            RTX.load(Ordering::Relaxed) as u8
        ));
    }
    crate::fake::redraw();
}

fn pack_names() -> Vec<String> {
    let mut v = vec!["Original".to_string()];
    v.extend(packs());
    v
}

fn shown_pack(p: &str) -> String {
    if p.is_empty() { "Original".into() } else { p.into() }
}

/// Changes row `row` one step in direction `dir` (+1 or -1).
fn change(row: u32, dir: i32) {
    match row {
        0 => {
            let p = (SCROLL_PCT.load(Ordering::Relaxed) as i32 + dir * STEP).clamp(MIN_PCT, MAX_PCT);
            SCROLL_PCT.store(p as u32, Ordering::Relaxed);
        }
        1 => {
            let names = pack_names();
            let cur = shown_pack(&PACK.lock().unwrap());
            let i = names.iter().position(|n| n.eq_ignore_ascii_case(&cur)).unwrap_or(0) as i32;
            let n = names[(i + dir).rem_euclid(names.len() as i32) as usize].clone();
            *PACK.lock().unwrap() = if n == "Original" { String::new() } else { n };
        }
        2 => {
            RTX.fetch_xor(true, Ordering::Relaxed);
        }
        _ => {
            toggle();
            return;
        }
    }
    save();
    crate::fake::redraw();
}

/// A key pressed while the overlay shows (virtual-key code).
pub fn key(vk: u32) {
    let sel = SEL.load(Ordering::Relaxed);
    match vk {
        0x1b | 0x78 => toggle(), // Esc, F9
        0x26 => SEL.store((sel + ROWS - 1) % ROWS, Ordering::Relaxed),
        0x28 => SEL.store((sel + 1) % ROWS, Ordering::Relaxed),
        0x25 => change(sel, -1),
        0x27 | 0x0d | 0x20 => change(sel, 1),
        _ => return,
    }
    crate::fake::redraw();
}

/// A left click at (x, y) in game pixels while the overlay shows.
pub fn click(x: i32, y: i32) {
    if x < PX || x >= PX + PW || y < ROW_Y || y >= ROW_Y + ROWS as i32 * ROW_H {
        return;
    }
    let row = ((y - ROW_Y) / ROW_H) as u32;
    SEL.store(row, Ordering::Relaxed);
    let dir = if row < 2 && x < PX + PW / 2 + 60 { -1 } else { 1 };
    change(row, dir);
}

/// What the RTX row says about the upscaler: text and colour.
fn rtx_status() -> (String, u32) {
    const GREEN: u32 = 0x0060_e070;
    const AMBER: u32 = 0x0040_c0f0;
    const RED: u32 = 0x0050_50f0;
    const GREY: u32 = 0x00a0_a0a0;
    if !RTX.load(Ordering::Relaxed) {
        return ("Off: the window is scaled the usual way.".into(), GREY);
    }
    if crate::fake::scale() < 2 {
        return ("Has no effect: start the game with -Scale 2 or more.".into(), AMBER);
    }
    match crate::vsr::status() {
        crate::vsr::Status::Ai => ("Running on the GPU; the NVIDIA driver accepted AI upscaling.".into(), GREEN),
        crate::vsr::Status::Plain => ("Running, but the driver refused AI upscaling (plain scaling).".into(), AMBER),
        crate::vsr::Status::Failed => ("Could not start; see dh_ddraw.log.".into(), RED),
        crate::vsr::Status::Off => ("Starting...".into(), GREY),
    }
}

/// Draws the overlay on the window DC; `k` is the window scale.
pub unsafe fn draw(dc: HDC, k: i32) {
    if !OPEN.load(Ordering::Relaxed) {
        return;
    }
    unsafe {
        let rc = |x: i32, y: i32, w: i32, h: i32| RECT { left: x * k, top: y * k, right: (x + w) * k, bottom: (y + h) * k };
        let fill = |r: &RECT, c: u32| {
            let b = CreateSolidBrush(c);
            FillRect(dc, r, b);
            DeleteObject(b as _);
        };
        let face = wide("Segoe UI");
        let font = |px: i32, bold: bool| CreateFontW(-px * k, 0, 0, 0, if bold { 700 } else { 400 }, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr());
        let text = |s: &str, r: &RECT, c: u32, f: HFONT, flags: u32| {
            // USER32 reads the text even with a length of 0, so never pass an empty one.
            if s.is_empty() {
                return;
            }
            let old = SelectObject(dc, f as _);
            SetTextColor(dc, c);
            let mut w = wide(s);
            let mut r = *r;
            DrawTextW(dc, w.as_mut_ptr(), -1, &mut r, flags | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX);
            SelectObject(dc, old);
        };
        SetBkMode(dc, TRANSPARENT as _);
        const WHITE: u32 = 0x00ff_ffff;
        const GOLD: u32 = 0x0060_c8f0;
        const DIM: u32 = 0x00b0_b0b0;
        fill(&rc(PX - 2, PY - 2, PW + 4, PH + 4), GOLD);
        fill(&rc(PX, PY, PW, PH), 0x0018_1c18);
        let big = font(22, true);
        let mid = font(16, true);
        let small = font(13, false);
        text("Mod settings", &rc(PX + 16, PY + 10, PW - 32, 36), WHITE, big, DT_LEFT);
        let sel = SEL.load(Ordering::Relaxed);
        let loaded = shown_pack(&LOADED.lock().unwrap());
        let chosen = shown_pack(&PACK.lock().unwrap());
        let (pack_note, pack_col) = if chosen.eq_ignore_ascii_case(&loaded) {
            ("In use now.".to_string(), 0x0060_e070)
        } else {
            (format!("Restart the game to switch from {loaded}."), 0x0040_c0f0)
        };
        let (rtx_note, rtx_col) = rtx_status();
        let rows: [(&str, String, String, u32); 4] = [
            ("Hunt view scroll speed", format!("<  {}%  >", SCROLL_PCT.load(Ordering::Relaxed)), "How fast the view turns at the screen edges.".into(), DIM),
            ("Art pack", format!("<  {chosen}  >"), pack_note, pack_col),
            ("RTX Video Super Resolution", if RTX.load(Ordering::Relaxed) { "ON".into() } else { "OFF".into() }, rtx_note, rtx_col),
            ("Close", String::new(), String::new(), DIM),
        ];
        for (i, (label, value, note, note_col)) in rows.iter().enumerate() {
            let y = ROW_Y + i as i32 * ROW_H;
            if i as u32 == sel {
                fill(&rc(PX + 8, y, PW - 16, ROW_H - 4), 0x0040_4a38);
            }
            let line = if note.is_empty() { ROW_H - 4 } else { 26 };
            text(label, &rc(PX + 18, y, PW - 36, line), WHITE, mid, DT_LEFT);
            text(value, &rc(PX + 18, y, PW - 36, line), GOLD, mid, DT_RIGHT);
            if !note.is_empty() {
                text(note, &rc(PX + 18, y + 24, PW - 36, 22), *note_col, small, DT_LEFT);
            }
        }
        text(
            "Up/Down choose   Left/Right or click change   F9 or Esc close",
            &rc(PX + 16, PY + PH - 34, PW - 32, 24),
            DIM,
            small,
            DT_CENTER,
        );
        for f in [big, mid, small] {
            DeleteObject(f as _);
        }
    }
}
