//! Mod settings: an overlay drawn over the game (F9) and mods/settings.ini.
//!
//! Scroll speed: the hunt view scrolls when the mouse is near a screen edge (0x406980,
//! ported here). The original moves up to 16 pixels a call sideways and 8 up or down, as
//! often as its loop runs; here the edge part is measured in time (that many pixels per
//! 1/60 s, the original's fullscreen rate) and multiplied by the setting (10% to 400%),
//! with fractions carried over so slow settings still move smoothly.
//!
//! Video: windowed or fullscreen (a borderless window over the whole screen), and the
//! window size, which dragging the window's edges also changes. Both apply at once. The
//! art is prepared for the size the game starts at; at a larger one it is enlarged until
//! the next start, and the overlay can restart the game.
//!
//! Cheats: the game's own three typed cheats (DHDOEINHEAT, DHSTEALTH, DHBAMBI), as
//! switches. Like typing them, turning one on marks the hunt's trophies "Cheated!".

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use windows_sys::Win32::Foundation::{POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::*;

use crate::log;
use crate::view::{GH, GW};

static SCROLL_PCT: AtomicU32 = AtomicU32::new(100);
/// The overlay is showing, and which of its rows is selected.
static OPEN: AtomicBool = AtomicBool::new(false);
static SEL: AtomicU32 = AtomicU32::new(0);
/// NVIDIA RTX Video Super Resolution on the whole screen (see vsr.rs).
static RTX: AtomicBool = AtomicBool::new(false);
/// Hunts fill a wide screen with more scenery (sides.rs).
static WIDE: AtomicBool = AtomicBool::new(true);
/// Hold your breath with Shift (breath.rs).
static BREATH: AtomicBool = AtomicBool::new(true);
/// Texture pack chosen in the window; used at the next start.
static PACK: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
/// The pack the game started with (the art in use now).
static LOADED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
/// The guide chosen in the window ("" for the pack's first), and the one the game started
/// with (voice.rs).
static GUIDE: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
static LOADED_GUIDE: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

const MIN_PCT: i32 = 10;
const MAX_PCT: i32 = 400;
const SPEEDS: [i32; 10] = [10, 25, 50, 75, 100, 125, 150, 200, 300, 400];
/// Fullscreen (borderless) instead of a window; and the size of the window's inside.
static FULL: AtomicBool = AtomicBool::new(false);
static SIZE: std::sync::Mutex<(i32, i32)> = std::sync::Mutex::new((1280, 960));
/// The game object (the `this` of 0x406980), for the cheats; 0 until the game loop runs.
static GAME: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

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
        if let Some(v) = l.strip_prefix("guide=") {
            *GUIDE.lock().unwrap() = v.trim().to_string();
            *LOADED_GUIDE.lock().unwrap() = v.trim().to_string();
        }
        if let Some(v) = l.strip_prefix("hold_breath=") {
            BREATH.store(v.trim() != "0", Ordering::Relaxed);
        }
        if let Some(v) = l.strip_prefix("wide_hunts=") {
            WIDE.store(v.trim() != "0", Ordering::Relaxed);
        }
        if let Some(v) = l.strip_prefix("rtx_vsr=") {
            RTX.store(v.trim() == "1", Ordering::Relaxed);
        }
        if let Some(v) = l.strip_prefix("display=") {
            FULL.store(v.trim().eq_ignore_ascii_case("fullscreen"), Ordering::Relaxed);
        }
        if let Some(v) = l.strip_prefix("window_size=") {
            // Pixels, or how many times 640x480 (older versions).
            let size = match v.trim().split_once('x') {
                Some((w, h)) => w.parse().ok().zip(h.parse().ok()),
                None => v.trim().parse::<i32>().ok().map(|n| n.clamp(1, 4)).map(|n| (GW * n, GH * n)),
            };
            if let Some((w, h)) = size {
                *SIZE.lock().unwrap() = (w.clamp(GW, 16384), h.clamp(GH, 16384));
            }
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
    let guide = GUIDE.lock().unwrap().clone();
    let (w, h) = *SIZE.lock().unwrap();
    let _ = std::fs::write(
        ini(),
        format!(
            "scroll_speed={}\nhold_breath={}\npack={}\nguide={guide}\nrtx_vsr={}\ndisplay={}\nwindow_size={w}x{h}\nwide_hunts={}\n",
            SCROLL_PCT.load(Ordering::Relaxed),
            BREATH.load(Ordering::Relaxed) as u8,
            pack,
            RTX.load(Ordering::Relaxed) as u8,
            if FULL.load(Ordering::Relaxed) { "fullscreen" } else { "windowed" },
            WIDE.load(Ordering::Relaxed) as u8
        ),
    );
}

/// Whether the game fills the screen (borderless).
pub fn fullscreen() -> bool {
    load_once();
    FULL.load(Ordering::Relaxed)
}

/// Alt+Enter, or the Display row: fills the screen or goes back to a window.
pub fn toggle_fullscreen() {
    let on = !FULL.fetch_xor(true, Ordering::Relaxed);
    save();
    log::line(if on { "settings: fullscreen" } else { "settings: windowed" });
    crate::window::set_fullscreen(on);
}

/// The size for the window's inside: DH_SCALE (run.ps1 -Scale) wins over the setting. No
/// larger than fits the screen.
pub fn window_size() -> (i32, i32) {
    load_once();
    let forced = std::env::var("DH_SCALE").ok().and_then(|v| v.parse::<i32>().ok()).map(|n| n.clamp(1, 4));
    let (w, h) = forced.map_or(*SIZE.lock().unwrap(), |n| (GW * n, GH * n));
    let max = crate::window::largest();
    if w > max.0 && h > max.1 { max } else { (w, h) }
}

/// The player dragged the window to this size.
pub fn set_window_size(w: i32, h: i32) {
    let old = std::mem::replace(&mut *SIZE.lock().unwrap(), (w, h));
    if old != (w, h) {
        save();
    }
}

/// How many times the game's size the frame should be composed at for the picture's size
/// now (see fake::scale): the next whole number up, so that HD art is not enlarged.
pub fn scale() -> usize {
    let (w, h) = if fullscreen() { crate::window::full_size() } else { window_size() };
    let w = w.min(h * GW / GH);
    // For tests: DH_FRAME_SCALE=4 composes as for a 4K screen.
    if let Some(k) = std::env::var("DH_FRAME_SCALE").ok().and_then(|v| v.parse::<usize>().ok()) {
        return k.clamp(2, 4);
    }
    // Not a whole step more for a few pixels.
    ((w - GW / 8) / GW + 1).clamp(2, 4) as usize
}

/// Whether hunts fill the sides of a wide picture. Never with the original art.
pub fn wide_hunts() -> bool {
    load_once();
    WIDE.load(Ordering::Relaxed) && !shown_pack(&LOADED.lock().unwrap()).eq_ignore_ascii_case("Original")
}

/// Whether holding Shift holds the breath (steadies the aim).
pub fn hold_breath() -> bool {
    load_once();
    BREATH.load(Ordering::Relaxed)
}

/// The texture pack in mods/settings.ini ("" or "Original" for the original art).
pub fn pack() -> String {
    load_once();
    PACK.lock().unwrap().clone()
}

/// The guide in mods/settings.ini ("" for the pack's first).
pub fn guide() -> String {
    load_once();
    LOADED_GUIDE.lock().unwrap().clone()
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

/// Edge scrolling's clock and the fractions of a pixel not moved yet.
static SCROLL: std::sync::Mutex<Option<(std::time::Instant, f32, f32)>> = std::sync::Mutex::new(None);

/// Port of 0x406980 (thiscall on the hunt view): scroll when the cursor is near an edge.
unsafe extern "thiscall" fn edge_scroll(this: *mut u8) {
    unsafe {
        if GAME.swap(this as usize, Ordering::Relaxed) == 0 {
            log::line("settings: edge scrolling runs");
        }
        let rd = |o: usize| *(this.add(o) as *const i32);
        if rd(0x18c) == 0 || OPEN.load(Ordering::Relaxed) {
            *SCROLL.lock().unwrap() = None;
            return;
        }
        // Through the game's import slot, so the mod's cursor mapping applies.
        let get_cursor: unsafe extern "system" fn(*mut POINT) -> i32 = core::mem::transmute(*(0x453a14usize as *const usize));
        let mut p = POINT { x: 0, y: 0 };
        if get_cursor(&mut p) == 0 {
            return;
        }
        // With scenery beside the view, the edges are those of the whole picture.
        if let Some(x) = crate::input::wide_x() {
            p.x = x;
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
        // The edge part in time: the original's step per 1/60 s, times the setting, with
        // the fractions carried. The mouse part (+0x190/+0x194, moving the raised gun or
        // scope) is the player's own hand and stays as it is.
        let (ex, ey) = {
            let now = std::time::Instant::now();
            let mut g = SCROLL.lock().unwrap();
            let st = g.get_or_insert((now, 0.0, 0.0));
            let dt = (now - st.0).as_secs_f32().min(0.05);
            st.0 = now;
            let f = dt * 60.0 * SCROLL_PCT.load(Ordering::Relaxed) as f32 / 100.0;
            if dx == 0 {
                st.1 = 0.0;
            }
            if dy == 0 {
                st.2 = 0.0;
            }
            st.1 += dx as f32 * f;
            st.2 += dy as f32 * f;
            let (ix, iy) = (st.1.trunc(), st.2.trunc());
            st.1 -= ix;
            st.2 -= iy;
            (ix as i32, iy as i32)
        };
        let sx = ex + rd(0x190);
        let sy = ey + rd(0x194);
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
// scale. While it shows, the game gets no keys or mouse input (input.rs); the mouse
// moves our own pointer and clicks the rows.

#[derive(Clone, Copy, PartialEq)]
enum Row {
    Head(&'static str),
    Scroll,
    Breath,
    Display,
    Size,
    Wide,
    Rtx,
    Pack,
    Guide,
    Doe,
    Stealth,
    MapDeer,
    Restart,
    Close,
}

const LAYOUT: [Row; 17] = [
    Row::Head("Controls"),
    Row::Scroll,
    Row::Breath,
    Row::Head("Video and voice"),
    Row::Display,
    Row::Size,
    Row::Wide,
    Row::Rtx,
    Row::Pack,
    Row::Guide,
    Row::Head("Cheats"),
    Row::Doe,
    Row::Stealth,
    Row::MapDeer,
    Row::Head(""),
    Row::Restart,
    Row::Close,
];

/// Panel and row layout in game pixels (640x480).
const PX: i32 = 100;
const PY: i32 = 3;
const PW: i32 = 440;
const PH: i32 = 474;
const TOP: i32 = PY + 44;
const ROW_H: i32 = 22;
const HEAD_H: i32 = 22;
/// The value column: "<" and ">" buttons around the value.
const VAL_L: i32 = PX + PW - 190;
const VAL_R: i32 = PX + PW - 18;
const ARROW_W: i32 = 22;

/// The row under the mouse (index into LAYOUT, or u32::MAX).
static HOVER: AtomicU32 = AtomicU32::new(u32::MAX);

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// The selectable rows' indexes in LAYOUT.
fn picks() -> Vec<usize> {
    (0..LAYOUT.len()).filter(|&i| !matches!(LAYOUT[i], Row::Head(_))).collect()
}

/// Top and height of each row.
fn row_box(i: usize) -> (i32, i32) {
    let mut y = TOP;
    for (j, r) in LAYOUT.iter().enumerate() {
        let h = match r {
            Row::Head("") => 8,
            Row::Head(_) => HEAD_H,
            _ => ROW_H,
        };
        if j == i {
            return (y, h);
        }
        y += h;
    }
    (y, 0)
}

fn row_at(x: i32, y: i32) -> Option<usize> {
    if x < PX || x >= PX + PW {
        return None;
    }
    (0..LAYOUT.len()).find(|&i| {
        let (t, h) = row_box(i);
        !matches!(LAYOUT[i], Row::Head(_)) && y >= t && y < t + h
    })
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
    HOVER.store(u32::MAX, Ordering::Relaxed);
    if !open {
        save();
        log::line(&format!(
            "settings: scroll speed {}%, pack '{}', RTX {}, {} {:?}",
            SCROLL_PCT.load(Ordering::Relaxed),
            PACK.lock().unwrap(),
            RTX.load(Ordering::Relaxed) as u8,
            if FULL.load(Ordering::Relaxed) { "fullscreen" } else { "windowed" },
            *SIZE.lock().unwrap()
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

/// The guide of the pack `pack` with the setting `guide`; None when the pack has none.
fn shown_guide(pack: &std::sync::Mutex<String>, guide: &std::sync::Mutex<String>) -> Option<String> {
    let guides = crate::voice::pack_guides(&pack.lock().unwrap());
    crate::voice::pick(guides, &guide.lock().unwrap())
}

/// The cheat switches: (object, offset) of each flag, when the game has set them up.
unsafe fn cheat_flag(row: Row) -> Option<*mut u32> {
    let mut g = GAME.load(Ordering::Relaxed) as *const u8;
    if g.is_null() {
        g = dh_game::engine::small::GAME.load(Ordering::Relaxed) as *const u8;
        GAME.store(g as usize, Ordering::Relaxed);
    }
    if g.is_null() {
        return None;
    }
    unsafe {
        let (obj, off) = match row {
            Row::Doe => (*(g.add(8) as *const *mut u8), 0xc0),
            Row::Stealth => (*(g.add(8) as *const *mut u8), 0xc4),
            Row::MapDeer => (*(g.add(4) as *const *mut u8), 0xdc),
            _ => return None,
        };
        (!obj.is_null()).then(|| obj.add(off) as *mut u32)
    }
}

/// Settings that only apply at the next start differ from the running game's.
fn restart_needed() -> bool {
    !shown_pack(&PACK.lock().unwrap()).eq_ignore_ascii_case(&shown_pack(&LOADED.lock().unwrap()))
        || shown_guide(&PACK, &GUIDE) != shown_guide(&LOADED, &LOADED_GUIDE)
        || art_enlarged()
}

/// The picture is larger than the art was prepared for.
fn art_enlarged() -> bool {
    scale() > crate::fake::scale()
}

/// The sizes the Window size row goes through: steps of half the game's size, and the
/// largest that fits.
fn sizes() -> Vec<(i32, i32)> {
    let max = crate::window::largest();
    let mut v: Vec<_> = (2..).map(|i| (GW * i / 2, GH * i / 2)).take_while(|s| s.0 < max.0).collect();
    v.push(max);
    v
}

/// Starts the game again (to apply video, art or voice changes) and ends this one.
fn restart() {
    save();
    log::line("settings: restarting the game to apply the settings");
    unsafe {
        use windows_sys::Win32::System::LibraryLoader::GetModuleFileNameW;
        use windows_sys::Win32::System::Threading::{CreateProcessW, GetCurrentProcess, TerminateProcess, PROCESS_INFORMATION, STARTUPINFOW};
        let mut exe = [0u16; 520];
        let n = GetModuleFileNameW(core::ptr::null_mut(), exe.as_mut_ptr(), exe.len() as u32);
        if n == 0 {
            return;
        }
        // The settings decide the size now, not a -Scale given to run.ps1.
        windows_sys::Win32::System::Environment::SetEnvironmentVariableW(wide("DH_SCALE").as_ptr(), core::ptr::null());
        let mut si: STARTUPINFOW = core::mem::zeroed();
        si.cb = core::mem::size_of::<STARTUPINFOW>() as u32;
        let mut pi: PROCESS_INFORMATION = core::mem::zeroed();
        if CreateProcessW(exe.as_ptr(), core::ptr::null_mut(), core::ptr::null(), core::ptr::null(), 0, 0, core::ptr::null(), core::ptr::null(), &si, &mut pi) != 0 {
            TerminateProcess(GetCurrentProcess(), 0);
        } else {
            log::line("settings: could not restart the game");
        }
    }
}

fn step_in<T: Copy + PartialEq>(list: &[T], cur: T, dir: i32, wrap: bool) -> T {
    let i = list.iter().position(|&v| v == cur).unwrap_or(0) as i32;
    let j = if wrap { (i + dir).rem_euclid(list.len() as i32) } else { (i + dir).clamp(0, list.len() as i32 - 1) };
    list[j as usize]
}

/// Changes row `row` (index into LAYOUT) one step in direction `dir` (+1 or -1).
fn change(row: usize, dir: i32) {
    match LAYOUT[row] {
        Row::Scroll => {
            let cur = SCROLL_PCT.load(Ordering::Relaxed) as i32;
            let cur = *SPEEDS.iter().min_by_key(|&&v| (v - cur).abs()).unwrap();
            SCROLL_PCT.store(step_in(&SPEEDS, cur, dir, false) as u32, Ordering::Relaxed);
        }
        Row::Display => toggle_fullscreen(),
        Row::Size => {
            if FULL.load(Ordering::Relaxed) {
                return;
            }
            // The setting counts from here on, not a -Scale given to run.ps1.
            let cur = window_size().0;
            unsafe { windows_sys::Win32::System::Environment::SetEnvironmentVariableW(wide("DH_SCALE").as_ptr(), core::ptr::null()) };
            let all = sizes();
            let next = if dir > 0 { all.iter().find(|s| s.0 > cur) } else { all.iter().rev().find(|s| s.0 < cur) };
            if let Some(&s) = next {
                *SIZE.lock().unwrap() = s;
                crate::window::resize_client(s);
            }
        }
        Row::Pack => {
            let names = pack_names();
            let cur = shown_pack(&PACK.lock().unwrap());
            let idx: Vec<usize> = (0..names.len()).collect();
            let i = names.iter().position(|n| n.eq_ignore_ascii_case(&cur)).unwrap_or(0);
            let n = names[step_in(&idx, i, dir, true)].clone();
            *PACK.lock().unwrap() = if n == "Original" { String::new() } else { n };
        }
        Row::Guide => {
            let Some(cur) = shown_guide(&PACK, &GUIDE) else { return };
            let names = crate::voice::pack_guides(&PACK.lock().unwrap());
            let idx: Vec<usize> = (0..names.len()).collect();
            let i = names.iter().position(|n| *n == cur).unwrap_or(0);
            if let Some(n) = names.get(step_in(&idx, i, dir, true)) {
                *GUIDE.lock().unwrap() = n.clone();
            }
        }
        Row::Wide => {
            WIDE.fetch_xor(true, Ordering::Relaxed);
        }
        Row::Rtx => {
            RTX.fetch_xor(true, Ordering::Relaxed);
        }
        Row::Breath => {
            BREATH.fetch_xor(true, Ordering::Relaxed);
        }
        r @ (Row::Doe | Row::Stealth | Row::MapDeer) => unsafe {
            let Some(p) = cheat_flag(r) else { return };
            *p = (*p == 0) as u32;
            // As typing the cheat does: the hunt counts as cheated.
            *((GAME.load(Ordering::Relaxed) + 0x1ac) as *mut u32) = 1;
            log::line(&format!("settings: cheat {} {}", cheat_name(r), if *p != 0 { "on" } else { "off" }));
        },
        Row::Restart => {
            if restart_needed() {
                restart();
            }
            return;
        }
        Row::Close => {
            toggle();
            return;
        }
        Row::Head(_) => return,
    }
    save();
    crate::fake::redraw();
}

fn cheat_name(r: Row) -> &'static str {
    match r {
        Row::Doe => "doe in heat",
        Row::Stealth => "stealth",
        _ => "deer on map",
    }
}

/// A key pressed while the overlay shows (virtual-key code).
pub fn key(vk: u32) {
    let p = picks();
    let n = p.len() as u32;
    let sel = SEL.load(Ordering::Relaxed) % n;
    HOVER.store(u32::MAX, Ordering::Relaxed);
    match vk {
        0x1b | 0x78 => toggle(), // Esc, F9
        0x26 => SEL.store((sel + n - 1) % n, Ordering::Relaxed),
        0x28 => SEL.store((sel + 1) % n, Ordering::Relaxed),
        0x25 => change(p[sel as usize], -1),
        0x27 | 0x0d | 0x20 => change(p[sel as usize], 1),
        _ => return,
    }
    crate::fake::redraw();
}

/// The mouse moved to (x, y) in game pixels while the overlay shows.
pub fn hover(x: i32, y: i32) {
    // Only a highlight: the keyboard's selection stays where the keys put it.
    let h = row_at(x, y).map_or(u32::MAX, |i| i as u32);
    if HOVER.swap(h, Ordering::Relaxed) != h {
        crate::fake::redraw();
    }
}

/// A click at (x, y) in game pixels while the overlay shows: `dir` +1 for the left
/// button, -1 for the right. On a value, its "<" goes back and anything else forward.
pub fn click(x: i32, y: i32, dir: i32) {
    let Some(i) = row_at(x, y) else { return };
    if let Some(s) = picks().iter().position(|&j| j == i) {
        SEL.store(s as u32, Ordering::Relaxed);
    }
    let d = if (VAL_L..VAL_L + ARROW_W).contains(&x) && has_arrows(LAYOUT[i]) { -1 } else { dir };
    change(i, d);
}

/// The mouse wheel over the overlay: changes the row under the mouse.
pub fn wheel(x: i32, y: i32, up: bool) {
    if let Some(i) = row_at(x, y) {
        if has_arrows(LAYOUT[i]) {
            change(i, if up { 1 } else { -1 });
        }
    }
}

fn has_arrows(r: Row) -> bool {
    matches!(r, Row::Scroll | Row::Size | Row::Pack | Row::Guide) || (r == Row::Display)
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
    match crate::vsr::status() {
        crate::vsr::Status::Ai => ("Running on the GPU; the NVIDIA driver accepted AI upscaling.".into(), GREEN),
        crate::vsr::Status::Plain => ("Running, but the driver refused AI upscaling (plain scaling).".into(), AMBER),
        crate::vsr::Status::Failed => ("Could not start; see dh_ddraw.log.".into(), RED),
        crate::vsr::Status::Off => ("Starting...".into(), GREY),
    }
}

const GREEN: u32 = 0x0060_e070;
const AMBER: u32 = 0x0040_c0f0;
const DIM: u32 = 0x00b0_b0b0;

/// The note of a row about the picture's size.
fn size_note(value: String, note: &str) -> (String, String, u32) {
    if art_enlarged() {
        (value, "Works now; restart the game for the sharpest art at this size.".into(), AMBER)
    } else {
        (value, note.into(), DIM)
    }
}

/// A row's value text and its note (shown at the bottom when the row is selected).
fn row_text(r: Row) -> (String, String, u32) {
    let on_off = |b: bool| if b { "ON".to_string() } else { "OFF".to_string() };
    match r {
        Row::Head(_) => (String::new(), String::new(), DIM),
        Row::Scroll => (
            format!("{}%", SCROLL_PCT.load(Ordering::Relaxed)),
            "How fast the hunt view turns when the mouse is at a screen edge (100% is the original).".into(),
            DIM,
        ),
        Row::Display => {
            let v = if FULL.load(Ordering::Relaxed) { "Fullscreen" } else { "Windowed" };
            size_note(v.into(), "Fullscreen is as large as the screen allows in the game's shape. Alt+Enter also switches.")
        }
        Row::Size => {
            if FULL.load(Ordering::Relaxed) {
                let (w, h) = crate::window::full_size();
                size_note(format!("{w}x{h}"), "In fullscreen the picture is as large as the screen allows.")
            } else {
                let (w, h) = window_size();
                size_note(format!("{w}x{h}"), "The size of the window. You can also drag its edges.")
            }
        }
        Row::Breath => (
            on_off(BREATH.load(Ordering::Relaxed)),
            "Hold Shift while aiming to steady the sway, for up to 5 seconds.".into(),
            DIM,
        ),
        Row::Wide => (
            on_off(WIDE.load(Ordering::Relaxed)),
            "In fullscreen, more of the scenery instead of black beside the hunt. Not with the Original art.".into(),
            DIM,
        ),
        Row::Rtx => {
            let (n, c) = rtx_status();
            (on_off(RTX.load(Ordering::Relaxed)), n, c)
        }
        Row::Pack => {
            let loaded = shown_pack(&LOADED.lock().unwrap());
            let chosen = shown_pack(&PACK.lock().unwrap());
            let (n, c) = if chosen.eq_ignore_ascii_case(&loaded) {
                ("The art in use now.".to_string(), GREEN)
            } else {
                (format!("Applies on restart (now: {loaded})."), AMBER)
            };
            (chosen, n, c)
        }
        Row::Guide => match (shown_guide(&PACK, &GUIDE), shown_guide(&LOADED, &LOADED_GUIDE)) {
            (None, _) if shown_pack(&PACK.lock().unwrap()).eq_ignore_ascii_case("Original") => {
                ("Original".into(), "The Original art keeps the guide of 1997.".into(), DIM)
            }
            (None, _) => ("Original".into(), "This art pack has no guides of its own.".into(), DIM),
            (Some(g), now) => {
                if now.as_ref() != Some(&g) {
                    let now = now.unwrap_or("Original".into());
                    (g, format!("Applies on restart (now: {now})."), AMBER)
                } else {
                    (g, "Who talks to you on the hunt.".into(), GREEN)
                }
            }
        },
        r @ (Row::Doe | Row::Stealth | Row::MapDeer) => {
            let what = match r {
                Row::Doe => "Doe-in-heat scent: bucks come to you (DHDOEINHEAT).",
                Row::Stealth => "Deer do not notice you (DHSTEALTH).",
                _ => "The map shows where the deer are (DHBAMBI).",
            };
            match unsafe { cheat_flag(r) } {
                Some(p) => (on_off(unsafe { *p } != 0), format!("{what} Marks trophies Cheated!"), DIM),
                None => ("-".into(), "Available once the game is under way (open the map).".into(), AMBER),
            }
        }
        Row::Restart => {
            if restart_needed() {
                (String::new(), "Starts the game again with the new video, art and voice settings.".into(), AMBER)
            } else {
                (String::new(), "Nothing to apply: every setting is in effect.".into(), DIM)
            }
        }
        Row::Close => (String::new(), "Saves and closes this menu (F9 or Esc).".into(), DIM),
    }
}

/// Draws the overlay on the frame, which is `k` times the game's size.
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
            DrawTextW(dc, w.as_mut_ptr(), -1, &mut r, flags | DT_NOPREFIX);
            SelectObject(dc, old);
        };
        const ONE: u32 = DT_SINGLELINE | DT_VCENTER;
        SetBkMode(dc, TRANSPARENT as _);
        const WHITE: u32 = 0x00ff_ffff;
        const GOLD: u32 = 0x0060_c8f0;
        fill(&rc(PX - 2, PY - 2, PW + 4, PH + 4), GOLD);
        fill(&rc(PX, PY, PW, PH), 0x0018_1c18);
        let big = font(20, true);
        let mid = font(14, true);
        let head = font(12, true);
        let small = font(12, false);
        text("Mod settings", &rc(PX + 16, PY + 8, PW - 32, 30), WHITE, big, DT_LEFT | ONE);
        let p = picks();
        let sel = p[(SEL.load(Ordering::Relaxed) as usize) % p.len()];
        let hover = HOVER.load(Ordering::Relaxed) as usize;
        for (i, r) in LAYOUT.iter().enumerate() {
            let (y, h) = row_box(i);
            if let Row::Head(name) = r {
                text(&name.to_uppercase(), &rc(PX + 14, y, PW - 28, h), GOLD, head, DT_LEFT | DT_SINGLELINE | DT_BOTTOM);
                continue;
            }
            if i == sel || i == hover {
                fill(&rc(PX + 8, y + 1, PW - 16, h - 2), if i == sel { 0x0040_4a38 } else { 0x002c_322a });
            }
            let label = match r {
                Row::Scroll => "Hunt view scroll speed",
                Row::Breath => "Hold breath (Shift)",
                Row::Display => "Display",
                Row::Size => "Window size",
                Row::Wide => "Widescreen hunts",
                Row::Rtx => "RTX Video Super Resolution",
                Row::Pack => "Art pack",
                Row::Guide => "Hunting guide",
                Row::Doe => "Doe in heat",
                Row::Stealth => "Stealth",
                Row::MapDeer => "Show deer on the map",
                Row::Restart => "Restart the game to apply",
                Row::Close => "Close",
                Row::Head(_) => "",
            };
            let (value, _, _) = row_text(*r);
            let dim = (*r == Row::Restart && !restart_needed()) || (*r == Row::Size && FULL.load(Ordering::Relaxed));
            text(label, &rc(PX + 22, y, PW - 44, h), if dim { DIM } else { WHITE }, mid, DT_LEFT | ONE);
            if has_arrows(*r) {
                let vr = rc(VAL_L, y, VAL_R - VAL_L, h);
                text("<", &rc(VAL_L, y, ARROW_W, h), GOLD, mid, DT_CENTER | ONE);
                text(">", &rc(VAL_R - ARROW_W, y, ARROW_W, h), GOLD, mid, DT_CENTER | ONE);
                text(&value, &vr, GOLD, mid, DT_CENTER | ONE);
            } else {
                let col = match value.as_str() {
                    "ON" => GREEN,
                    _ => GOLD,
                };
                text(&value, &rc(VAL_L, y, VAL_R - VAL_L, h), col, mid, DT_CENTER | ONE);
            }
        }
        // The selected row's note.
        let (_, note, note_col) = row_text(LAYOUT[if hover < LAYOUT.len() { hover } else { sel }]);
        let (ly, lh) = row_box(LAYOUT.len() - 1);
        let ny = ly + lh + 6;
        fill(&rc(PX + 8, ny, PW - 16, 1), 0x0040_4a38);
        text(&note, &rc(PX + 16, ny + 4, PW - 32, 34), note_col, small, DT_LEFT | DT_WORDBREAK);
        text(
            "Click, wheel or arrow keys to change. F9 or Esc closes.",
            &rc(PX + 16, PY + PH - 22, PW - 32, 18),
            DIM,
            small,
            DT_CENTER | ONE,
        );
        // Our own pointer: the game's cursor does not move while the menu has the mouse.
        let mut ci: windows_sys::Win32::UI::WindowsAndMessaging::CURSORINFO = core::mem::zeroed();
        ci.cbSize = core::mem::size_of_val(&ci) as u32;
        let shown = windows_sys::Win32::UI::WindowsAndMessaging::GetCursorInfo(&mut ci) != 0 && ci.flags & 1 != 0;
        if !shown {
            let pt = crate::view::cursor_in_frame(k);
            let s = k.max(1);
            let pts = [(0, 0), (0, 17), (4, 13), (7, 20), (10, 19), (7, 12), (12, 12)];
            let poly: Vec<POINT> = pts.iter().map(|&(x, y)| POINT { x: pt.x + x * s, y: pt.y + y * s }).collect();
            let pen = CreatePen(PS_SOLID, s, 0);
            let br = CreateSolidBrush(WHITE);
            let op = SelectObject(dc, pen as _);
            let ob = SelectObject(dc, br as _);
            Polygon(dc, poly.as_ptr(), poly.len() as i32);
            SelectObject(dc, op);
            SelectObject(dc, ob);
            DeleteObject(pen as _);
            DeleteObject(br as _);
        }
        for f in [big, mid, head, small] {
            DeleteObject(f as _);
        }
    }
}
