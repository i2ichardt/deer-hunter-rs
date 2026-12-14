//! Mod settings: an overlay drawn over the game (F9) and mods/settings.ini.
//!
//! Scroll speed: the hunt view scrolls when the mouse is near a screen edge (0x406980,
//! ported here). The original moves up to 16 pixels a call sideways and 8 up or down, as
//! often as its loop runs; here the edge part is measured in time (that many pixels per
//! 1/60 s, the original's fullscreen rate) and multiplied by the setting (10% to 400%),
//! with fractions carried over so slow settings still move smoothly.
//!
//! Video: windowed or fullscreen (a borderless window at the largest whole size that
//! fits the screen, on black), and the window size. Both apply at the next start; the
//! overlay can restart the game.
//!
//! Cheats: the game's own three typed cheats (DHDOEINHEAT, DHSTEALTH, DHBAMBI), as
//! switches. Like typing them, turning one on marks the hunt's trophies "Cheated!".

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
/// Hold your breath with Shift (breath.rs).
static BREATH: AtomicBool = AtomicBool::new(true);
/// Texture pack chosen in the window; used at the next start.
static PACK: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
/// The pack the game started with (the art in use now).
static LOADED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

const MIN_PCT: i32 = 10;
const MAX_PCT: i32 = 400;
const SPEEDS: [i32; 10] = [10, 25, 50, 75, 100, 125, 150, 200, 300, 400];
/// Fullscreen (borderless) instead of a window; and the window size (1..4 times 640x480).
static FULL: AtomicBool = AtomicBool::new(false);
static SIZE: AtomicU32 = AtomicU32::new(2);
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
        if let Some(v) = l.strip_prefix("hold_breath=") {
            BREATH.store(v.trim() != "0", Ordering::Relaxed);
        }
        if let Some(v) = l.strip_prefix("rtx_vsr=") {
            RTX.store(v.trim() == "1", Ordering::Relaxed);
        }
        if let Some(v) = l.strip_prefix("display=") {
            FULL.store(v.trim().eq_ignore_ascii_case("fullscreen"), Ordering::Relaxed);
        }
        if let Some(v) = l.strip_prefix("window_size=") {
            if let Ok(n) = v.trim().parse::<u32>() {
                SIZE.store(n.clamp(1, 4), Ordering::Relaxed);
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
    let _ = std::fs::write(
        ini(),
        format!(
            "scroll_speed={}\nhold_breath={}\npack={}\nrtx_vsr={}\ndisplay={}\nwindow_size={}\n",
            SCROLL_PCT.load(Ordering::Relaxed),
            BREATH.load(Ordering::Relaxed) as u8,
            pack,
            RTX.load(Ordering::Relaxed) as u8,
            if FULL.load(Ordering::Relaxed) { "fullscreen" } else { "windowed" },
            SIZE.load(Ordering::Relaxed)
        ),
    );
}

/// The screen size in pixels (as this DPI-unaware game sees it).
fn screen() -> (i32, i32) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};
    unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) }
}

/// The largest window size that fits the screen: whole (fullscreen) or with a title bar
/// and the taskbar (windowed).
fn max_size(full: bool) -> u32 {
    let (w, h) = screen();
    let h = if full { h } else { h - 80 };
    ((w / 640).min(h / 480)).clamp(1, 4) as u32
}

/// Whether the game starts fullscreen (borderless).
pub fn fullscreen() -> bool {
    load_once();
    FULL.load(Ordering::Relaxed)
}

/// The window scale the settings ask for (used when DH_SCALE is not set).
pub fn scale() -> usize {
    load_once();
    let full = FULL.load(Ordering::Relaxed);
    let want = if full { 4 } else { SIZE.load(Ordering::Relaxed) };
    want.min(max_size(full)) as usize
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
    Rtx,
    Pack,
    Doe,
    Stealth,
    MapDeer,
    Restart,
    Close,
}

const LAYOUT: [Row; 15] = [
    Row::Head("Controls"),
    Row::Scroll,
    Row::Breath,
    Row::Head("Video"),
    Row::Display,
    Row::Size,
    Row::Rtx,
    Row::Pack,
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
const ROW_H: i32 = 26;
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
            "settings: scroll speed {}%, pack '{}', RTX {}, {} {}x",
            SCROLL_PCT.load(Ordering::Relaxed),
            PACK.lock().unwrap(),
            RTX.load(Ordering::Relaxed) as u8,
            if FULL.load(Ordering::Relaxed) { "fullscreen" } else { "windowed" },
            SIZE.load(Ordering::Relaxed)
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
    let (full, k) = (FULL.load(Ordering::Relaxed), crate::fake::scale());
    let want = if std::env::var("DH_SCALE").is_ok_and(|v| !v.is_empty()) { k } else { scale() };
    !shown_pack(&PACK.lock().unwrap()).eq_ignore_ascii_case(&shown_pack(&LOADED.lock().unwrap()))
        || full != crate::fake::started_fullscreen()
        || want != k
}

/// Starts the game again (to apply video or art changes) and ends this one.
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
        Row::Display => {
            FULL.fetch_xor(true, Ordering::Relaxed);
        }
        Row::Size => {
            if FULL.load(Ordering::Relaxed) {
                return;
            }
            let sizes: Vec<u32> = (1..=max_size(false)).collect();
            let cur = SIZE.load(Ordering::Relaxed).min(max_size(false));
            SIZE.store(step_in(&sizes, cur, dir, false), Ordering::Relaxed);
        }
        Row::Pack => {
            let names = pack_names();
            let cur = shown_pack(&PACK.lock().unwrap());
            let idx: Vec<usize> = (0..names.len()).collect();
            let i = names.iter().position(|n| n.eq_ignore_ascii_case(&cur)).unwrap_or(0);
            let n = names[step_in(&idx, i, dir, true)].clone();
            *PACK.lock().unwrap() = if n == "Original" { String::new() } else { n };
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
    matches!(r, Row::Scroll | Row::Size | Row::Pack) || (r == Row::Display)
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
        return ("Has no effect at 1x: choose a larger window size.".into(), AMBER);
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
            (v.into(), "Fullscreen fills the screen with the largest size that fits, on black. Applies on restart.".into(), DIM)
        }
        Row::Size => {
            if FULL.load(Ordering::Relaxed) {
                let k = max_size(true);
                (format!("{k}x (fits)"), "In fullscreen the game uses the largest size that fits the screen.".into(), DIM)
            } else {
                let k = SIZE.load(Ordering::Relaxed).min(max_size(false));
                (format!("{k}x  {}x{}", 640 * k, 480 * k), "The window's size. Applies on restart.".into(), DIM)
            }
        }
        Row::Breath => (
            on_off(BREATH.load(Ordering::Relaxed)),
            "Hold Shift while aiming to steady the sway, for up to 5 seconds.".into(),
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
                (String::new(), "Starts the game again with the new video and art settings.".into(), AMBER)
            } else {
                (String::new(), "Nothing to apply: every setting is in effect.".into(), DIM)
            }
        }
        Row::Close => (String::new(), "Saves and closes this menu (F9 or Esc).".into(), DIM),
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
                Row::Rtx => "RTX Video Super Resolution",
                Row::Pack => "Art pack",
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
            let mut pt = POINT { x: 0, y: 0 };
            windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut pt);
            ScreenToClient(crate::fake::game_hwnd(), &mut pt);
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
