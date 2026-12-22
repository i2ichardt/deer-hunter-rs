//! Deer debug menu (F10 in the hunt view): brings a deer into view and makes it walk,
//! run, stand, eat/scrape or drop, in a chosen direction as seen from the hunter, so each
//! animation can be checked against the way the deer really moves.
//!
//! Directions are on screen: N walks straight away from you, S straight at you, E to the
//! right, W to the left, and the corners in between. The direction is kept relative to
//! the line from you to the deer at every step (E circles around you at the same
//! distance), so the game keeps choosing the art for that one direction. The deer starts
//! near the middle of the view, about 600 in front of you, and starts again once it
//! leaves the middle of the view or gets nearer than 350 or farther than 950, over and
//! over, until another choice or Release (the deer's own mind takes over again).
//! While a deer is held, a line at the top left says which art the game shows: the
//! animation (WALKNE...), whether it is mirrored, and the frame; every change of
//! animation is also written to dh_ddraw.log ("debug deer: ...").

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use windows_sys::Win32::Foundation::{POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::*;

use crate::log;

static OPEN: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Act {
    Walk,
    Run,
    Stand,
    Eat,
    Down,
}

#[derive(Clone, Copy)]
struct Hold {
    deer: usize,
    act: Act,
    /// Direction name and its (away, right) parts as seen from the hunter.
    dir: &'static str,
    fa: f64,
    fr: f64,
    /// The hunter, and the bearing of the middle of the view when it was asked.
    h: (f64, f64),
    bearing: f64,
    /// Put the deer at the start of the path on its next step.
    restart: bool,
}

struct State {
    hunt: usize,
    hold: Option<Hold>,
    /// Last choices, so Walk/Run and the compass combine.
    dir: usize,
    run: bool,
    /// What the status line shows, and the last logged art.
    status: String,
    last_art: (u32, bool, u32),
    note: String,
}

static STATE: Mutex<State> = Mutex::new(State {
    hunt: 0,
    hold: None,
    dir: 2,
    run: false,
    status: String::new(),
    last_art: (u32::MAX, false, 0),
    note: String::new(),
});

/// The eight directions: name and (away, right) parts as seen from the hunter.
const DIRS: [(&str, f64, f64); 8] = [
    ("N", 1.0, 0.0),
    ("NE", 0.7071, 0.7071),
    ("E", 0.0, 1.0),
    ("SE", -0.7071, 0.7071),
    ("S", -1.0, 0.0),
    ("SW", -0.7071, -0.7071),
    ("W", 0.0, -1.0),
    ("NW", 0.7071, -0.7071),
];

const ANIMS: [&str; 11] = ["DEADE", "EATE", "RUNN", "RUNNE", "SCRAPEE", "STANDE", "WALKE", "WALKN", "WALKNE", "WALKS", "WALKSE"];

pub fn install() {
    dh_game::engine::small::DEER_HOOK.store(deer_step as unsafe fn(*mut u8) as usize, Ordering::Relaxed);
}

pub fn open() -> bool {
    OPEN.load(Ordering::Relaxed)
}

/// Whether anything of the menu is drawn (the menu or the status line of a held deer).
pub fn visible() -> bool {
    open() || STATE.lock().unwrap().hold.is_some()
}

pub fn toggle() {
    let o = !OPEN.load(Ordering::Relaxed);
    OPEN.store(o, Ordering::Relaxed);
    log::line(if o { "debug deer: menu open (F10)" } else { "debug deer: menu closed" });
    crate::fake::redraw();
}

unsafe fn rd<T: Copy>(p: *const u8, o: usize) -> T {
    unsafe { core::ptr::read_unaligned(p.add(o) as *const T) }
}
unsafe fn wr<T>(p: *mut u8, o: usize, v: T) {
    unsafe { core::ptr::write_unaligned(p.add(o) as *mut T, v) }
}

/// Called after every hunt frame (deer_check's frame hook): remembers the hunt and keeps
/// the status line of a held deer current.
pub unsafe fn frame(hunt: *mut u8) {
    let mut st = STATE.lock().unwrap();
    st.hunt = hunt as usize;
    let Some(h) = st.hold else { return };
    unsafe {
        // The held deer must still be in this hunt.
        let mut node: *const u8 = rd(hunt, 0x30);
        let mut found = false;
        while !node.is_null() {
            if rd::<usize>(node, 8) == h.deer {
                found = true;
            }
            node = rd(node, 0);
        }
        if !found {
            st.hold = None;
            st.status.clear();
            return;
        }
        let deer = h.deer as *const u8;
        let s: *const u8 = rd(deer, 0x5c);
        let anim: u32 = rd(deer, 0x84);
        let world: *const u8 = rd(deer, 0x58);
        let cam: *const u8 = rd(world, 0x9c);
        let (dx, dy) = (rd::<f64>(deer, 0x10) - rd::<f64>(cam, 0x10), rd::<f64>(deer, 0x18) - rd::<f64>(cam, 0x18));
        let dist = (dx * dx + dy * dy).sqrt();
        let what = match h.act {
            Act::Walk => format!("walk {}", h.dir),
            Act::Run => format!("run {}", h.dir),
            Act::Stand => "stand".into(),
            Act::Eat => "eat / scrape".into(),
            Act::Down => "drop (dead)".into(),
        };
        if s.is_null() {
            st.status = format!("Debug deer: {what}, distance {dist:.0}: not drawn (too far?)");
            return;
        }
        let mirrored = rd::<u32>(s, 0x7c) != 0;
        let (frame, frames) = frame_index(s);
        let name = ANIMS.get(anim as usize).copied().unwrap_or("?");
        let side: u32 = rd(deer, 0x7c);
        let own = crate::looks::describe(h.deer);
        let art = match &own {
            Some((_, pic)) => pic.clone(),
            None => format!("{name}{frame:02}"),
        };
        let own = own.map_or(format!("  (frame {frame} of {frames})"), |k| format!("  ({})", k.0));
        st.status = format!(
            "Debug deer: {what}  |  {}  |  art {art}{}{own}  |  facing {}  |  distance {dist:.0}",
            crate::coats::name_of(h.deer),
            if mirrored { " mirrored" } else { "" },
            facing_name(side)
        );
        if (anim, mirrored, side) != st.last_art {
            st.last_art = (anim, mirrored, side);
            log::line(&format!(
                "debug deer: {what}: art {name}{} ({frames} frames), facing {} (side {side}), distance {dist:.0}",
                if mirrored { " mirrored" } else { "" },
                facing_name(side)
            ));
        }
    }
    drop(st);
    crate::fake::redraw_soon();
}

/// The deer's facing as the game keeps it (0..7, from the hunter's view): which way it
/// faces on screen.
fn facing_name(side: u32) -> &'static str {
    match side {
        0 => "E (right)",
        1 => "SE (toward you, right)",
        2 => "S (toward you)",
        3 => "SW (toward you, left)",
        4 => "W (left)",
        5 => "NW (away, left)",
        6 => "N (away)",
        7 => "NE (away, right)",
        _ => "?",
    }
}

/// The sprite's current frame number (1-based) and frame count: its frames are a list at
/// +0x58 (nodes: next, prev, data) and the current one is at +0x74.
unsafe fn frame_index(s: *const u8) -> (u32, u32) {
    unsafe {
        let cur: usize = rd(s, 0x74);
        let mut node: *const u8 = rd(s, 0x5c);
        let (mut i, mut at) = (0u32, 0u32);
        while !node.is_null() && i < 256 {
            i += 1;
            if rd::<usize>(node, 8) == cur {
                at = i;
            }
            node = rd(node, 0);
        }
        (at, i)
    }
}

/// The world bearing of the middle of the hunt view, from the panorama projection.
unsafe fn view_bearing() -> Option<f64> {
    unsafe {
        let vx = crate::fake::VIEW_X.load(Ordering::Relaxed);
        if vx < 0 {
            return None;
        }
        let app = *(0x0044_f6ecusize as *const *const u8);
        if app.is_null() {
            return None;
        }
        let project: unsafe extern "thiscall" fn(*const u8, f64, f64, *mut f64, *mut i32) -> u32 = core::mem::transmute(0x0041_1770usize);
        let x_of = |a: f64| -> i32 {
            let mut sc = 0f64;
            let mut pt = [0i32; 2];
            project(rd(app, 0xc), a, 600.0, &mut sc, pt.as_mut_ptr());
            pt[0]
        };
        const PANO: i32 = 0xa00;
        let wrap = |d: i32| (d + PANO / 2).rem_euclid(PANO) - PANO / 2;
        let k = wrap(x_of(0.2) - x_of(0.0)) as f64 / 0.2;
        if k.abs() < 1.0 {
            return None;
        }
        let want = vx + 320;
        let mut a = wrap(want - x_of(0.0)) as f64 / k;
        for _ in 0..3 {
            a += wrap(want - x_of(a)) as f64 / k;
        }
        Some(a)
    }
}

/// Carries out a choice: brings the first deer of the hunt into view and holds it.
fn command(act: Act) {
    command_inner(act);
    let st = STATE.lock().unwrap();
    if !st.note.is_empty() {
        log::line(&format!("debug deer: {:?}: {}", act, st.note));
    }
}

fn command_inner(act: Act) {
    let mut st = STATE.lock().unwrap();
    if act == Act::Walk || act == Act::Run {
        st.run = act == Act::Run;
    }
    let hunt = st.hunt as *const u8;
    st.note.clear();
    if hunt.is_null() {
        st.note = "Start a hunt first (this works in the hunt view).".into();
        return;
    }
    unsafe {
        let node: *const u8 = rd(hunt, 0x30);
        if node.is_null() {
            st.note = "There is no deer in this hunt.".into();
            return;
        }
        let deer = rd::<*mut u8>(node, 8);
        let Some(a) = view_bearing() else {
            st.note = "No hunt view yet.".into();
            return;
        };
        let world: *const u8 = rd(deer, 0x58);
        let cam: *const u8 = rd(world, 0x9c);
        let (hx, hy) = (rd::<f64>(cam, 0x10), rd::<f64>(cam, 0x18));
        let (ux, uy) = (a.cos(), a.sin());
        // The hunter's right on screen (see deer_pick_facing: this side is facing 0).
        let (rx, ry) = (uy, -ux);
        let _ = (rx, ry);
        let (name, fa, fr) = DIRS[st.dir % 8];
        let keep_place = matches!(act, Act::Stand | Act::Eat | Act::Down) && st.hold.is_some_and(|h| h.deer == deer as usize);
        st.hold = Some(Hold { deer: deer as usize, act, dir: name, fa, fr, h: (hx, hy), bearing: a, restart: !keep_place });
        st.last_art = (u32::MAX, false, 0);
        // Let it decide at once.
        wr(deer, 0x88, 0u32);
        log::line(&format!("debug deer: {act:?} {name} (deer {deer:p}, path middle 600 in front, bearing {a:.2})"));
    }
}

/// The deer the menu acts on: the held one, or the first of the hunt.
unsafe fn target(st: &State) -> usize {
    if let Some(h) = st.hold {
        return h.deer;
    }
    let hunt = st.hunt as *const u8;
    if hunt.is_null() {
        return 0;
    }
    let node: *const u8 = unsafe { rd(hunt, 0x30) };
    if node.is_null() { 0 } else { unsafe { rd(node, 8) } }
}

fn next_look(next: fn(usize) -> bool, none: &str) {
    let mut st = STATE.lock().unwrap();
    let deer = unsafe { target(&st) };
    st.note = if deer == 0 {
        "Start a hunt first (this works in the hunt view).".into()
    } else if !next(deer) {
        none.into()
    } else {
        String::new()
    };
}

fn release() {
    let mut st = STATE.lock().unwrap();
    if let Some(h) = st.hold.take() {
        unsafe {
            let d = h.deer as *mut u8;
            if h.act == Act::Down {
                wr(d, 0x74, 0u32);
            }
            wr(d, 0x78, 0u32);
            wr(d, 0x88, 0u32);
        }
        log::line("debug deer: released");
    }
    st.status.clear();
    drop(st);
    crate::fake::redraw();
}

/// Every deer's step, before it decides: the held deer gets what the menu asked for.
unsafe fn deer_step(deer: *mut u8) {
    let mut st = STATE.lock().unwrap();
    let Some(h) = st.hold.as_mut() else { return };
    if h.deer != deer as usize {
        return;
    }
    unsafe {
        let moving = matches!(h.act, Act::Walk | Act::Run);
        let wrap = |a: f64| (a + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
        let (mut px, mut py) = (rd::<f64>(deer, 0x10), rd::<f64>(deer, 0x18));
        let (dx, dy) = (px - h.h.0, py - h.h.1);
        let dist = (dx * dx + dy * dy).sqrt().max(1.0);
        let off = wrap(dy.atan2(dx) - h.bearing);
        let gone = moving && (dist < 350.0 || dist > 950.0 || off.abs() > 0.45);
        if h.restart || gone {
            let restart = h.restart;
            h.restart = false;
            // Start so the walk crosses the middle of the view.
            let (d0, b0) = if moving { (600.0 - h.fa * 230.0, h.bearing - h.fr * 0.35) } else { (600.0, h.bearing) };
            px = h.h.0 + b0.cos() * d0;
            py = h.h.1 + b0.sin() * d0;
            wr(deer, 0x10, px);
            wr(deer, 0x18, py);
            if restart {
                wr(deer, 0x88, 0u32);
            }
        }
        // The way to go now: away/right of the line from the hunter to the deer.
        let (dx, dy) = (px - h.h.0, py - h.h.1);
        let dist = (dx * dx + dy * dy).sqrt().max(1.0);
        let (ux, uy) = (dx / dist, dy / dist);
        let v = (ux * h.fa + uy * h.fr, uy * h.fa - ux * h.fr);
        if moving {
            // Already heading that way, so the art follows at once.
            let speed = (rd::<f64>(deer, 0x28).powi(2) + rd::<f64>(deer, 0x30).powi(2)).sqrt().max(0.01);
            wr(deer, 0x28, v.0 * speed);
            wr(deer, 0x30, v.1 * speed);
        }
        let (tx, ty) = if moving { (px + v.0 * 1000.0, py + v.1 * 1000.0) } else { (px, py) };
        // Target, wander and avoid points all on the path: a straight walk.
        for o in [0xa0usize, 0xb8, 0xd0] {
            wr(deer, o, tx);
            wr(deer, o + 8, ty);
        }
        let want: u32 = match h.act {
            Act::Stand => 0,
            Act::Eat => 1,
            Act::Walk => 2,
            Act::Run => 3,
            Act::Down => 4,
        };
        wr(deer, 0x78, want);
        if rd::<u32>(deer, 0x74) != want && rd::<u32>(deer, 0x74) != 4 {
            wr(deer, 0x88, 0u32);
        }
    }
}

// --- the menu ----------------------------------------------------------------------------

const PX: i32 = 400;
const PY: i32 = 40;
const PW: i32 = 228;
const PH: i32 = 390;
const B: i32 = 44; // compass button size
const GX: i32 = PX + (PW - 3 * B - 8) / 2;
const GY: i32 = PY + 40;

#[derive(Clone, Copy, PartialEq)]
enum Btn {
    Dir(usize),
    Walk,
    Run,
    Stand,
    Eat,
    Down,
    Release,
    Close,
    /// The next coat for the held (or first) deer.
    Coat,
    /// The next kind: doe, bigger and bigger bucks.
    Kind,
}

/// Every button and its box (game pixels).
fn buttons() -> Vec<(Btn, RECT)> {
    let r = |x: i32, y: i32, w: i32, h: i32| RECT { left: x, top: y, right: x + w, bottom: y + h };
    let mut v = Vec::new();
    // Compass: NW N NE / W . E / SW S SE.
    let grid = [(7, 0, 0), (0, 1, 0), (1, 2, 0), (6, 0, 1), (2, 2, 1), (5, 0, 2), (4, 1, 2), (3, 2, 2)];
    for (d, cx, cy) in grid {
        v.push((Btn::Dir(d), r(GX + cx * (B + 4), GY + cy * (B + 4), B, B)));
    }
    v.push((Btn::Stand, r(GX + B + 4, GY + B + 4, B, B)));
    let y = GY + 3 * (B + 4) + 6;
    let w = (PW - 32 - 8) / 2;
    v.push((Btn::Walk, r(PX + 16, y, w, 24)));
    v.push((Btn::Run, r(PX + 16 + w + 8, y, w, 24)));
    v.push((Btn::Eat, r(PX + 16, y + 30, w, 24)));
    v.push((Btn::Down, r(PX + 16 + w + 8, y + 30, w, 24)));
    v.push((Btn::Release, r(PX + 16, y + 60, w, 24)));
    v.push((Btn::Close, r(PX + 16 + w + 8, y + 60, w, 24)));
    v.push((Btn::Coat, r(PX + 16, y + 90, PW - 32, 24)));
    v.push((Btn::Kind, r(PX + 16, y + 120, PW - 32, 24)));
    v
}

fn press(b: Btn) {
    let run = STATE.lock().unwrap().run;
    match b {
        Btn::Dir(d) => {
            STATE.lock().unwrap().dir = d;
            command(if run { Act::Run } else { Act::Walk });
        }
        Btn::Walk => command(Act::Walk),
        Btn::Run => command(Act::Run),
        Btn::Stand => command(Act::Stand),
        Btn::Eat => command(Act::Eat),
        Btn::Down => command(Act::Down),
        Btn::Release => release(),
        Btn::Close => toggle(),
        Btn::Coat => next_look(crate::coats::next, "This texture pack has no other deer coats."),
        Btn::Kind => next_look(crate::looks::next, "This texture pack has no other kinds of deer."),
    }
    crate::fake::redraw();
}

/// A click at (x, y) in game pixels while the menu shows. Outside the panel the click is
/// ignored (the game does not get it while the menu shows).
pub fn click(x: i32, y: i32) {
    if std::env::var_os("DH_TRACE").is_some() {
        log::line(&format!("debug deer: menu click at {x},{y}"));
    }
    if let Some((b, _)) = buttons().into_iter().find(|(_, r)| x >= r.left && x < r.right && y >= r.top && y < r.bottom) {
        press(b);
    }
}

/// A key while the menu shows: the number pad (or 1-9) is the compass, 5 stands, R runs,
/// W walks, E eats, D drops, C changes the coat, K the kind, Space releases, Esc / F10 close.
pub fn key(vk: u32) {
    if std::env::var_os("DH_TRACE").is_some() {
        log::line(&format!("debug deer: menu key {vk:#x}"));
    }
    let dir = |d: usize| Some(Btn::Dir(d));
    let b = match vk {
        0x1b | 0x79 => Some(Btn::Close),
        0x68 | 0x38 | 0x26 => dir(0),
        0x69 | 0x39 => dir(1),
        0x66 | 0x36 | 0x27 => dir(2),
        0x63 | 0x33 => dir(3),
        0x62 | 0x32 | 0x28 => dir(4),
        0x61 | 0x31 => dir(5),
        0x64 | 0x34 | 0x25 => dir(6),
        0x67 | 0x37 => dir(7),
        0x65 | 0x35 => Some(Btn::Stand),
        0x52 => Some(Btn::Run),
        0x57 => Some(Btn::Walk),
        0x45 => Some(Btn::Eat),
        0x44 => Some(Btn::Down),
        0x20 => Some(Btn::Release),
        0x43 => Some(Btn::Coat),
        0x4b => Some(Btn::Kind),
        _ => None,
    };
    if let Some(b) = b {
        press(b);
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

/// Draws the menu and the held deer's status line on the frame (`k` times the game's size).
pub unsafe fn draw(dc: HDC, k: i32) {
    let st = STATE.lock().unwrap();
    let open = OPEN.load(Ordering::Relaxed);
    if !open && st.hold.is_none() {
        return;
    }
    unsafe {
        let rc = |r: RECT| RECT { left: r.left * k, top: r.top * k, right: r.right * k, bottom: r.bottom * k };
        let fill = |r: &RECT, c: u32| {
            let b = CreateSolidBrush(c);
            FillRect(dc, &rc(*r), b);
            DeleteObject(b as _);
        };
        let face = wide("Segoe UI");
        let font = |px: i32, bold: bool| CreateFontW(-px * k, 0, 0, 0, if bold { 700 } else { 400 }, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr());
        let text = |s: &str, r: &RECT, c: u32, f: HFONT, flags: u32| {
            if s.is_empty() {
                return;
            }
            let old = SelectObject(dc, f as _);
            SetTextColor(dc, c);
            let mut w = wide(s);
            let mut r = rc(*r);
            DrawTextW(dc, w.as_mut_ptr(), -1, &mut r, flags | DT_NOPREFIX);
            SelectObject(dc, old);
        };
        SetBkMode(dc, TRANSPARENT as _);
        const WHITE: u32 = 0x00ff_ffff;
        const GOLD: u32 = 0x0060_c8f0;
        const DIM: u32 = 0x00b0_b0b0;
        const ONE: u32 = DT_SINGLELINE | DT_VCENTER | DT_CENTER;
        let big = font(16, true);
        let mid = font(13, true);
        let small = font(11, false);
        let r = |x: i32, y: i32, w: i32, h: i32| RECT { left: x, top: y, right: x + w, bottom: y + h };
        if !st.status.is_empty() {
            let sr = r(4, 4, 632, 18);
            fill(&sr, 0x0018_1c18);
            text(&st.status, &r(8, 4, 624, 18), WHITE, small, DT_SINGLELINE | DT_VCENTER | DT_LEFT);
        }
        if open {
            fill(&r(PX - 2, PY - 2, PW + 4, PH + 4), GOLD);
            fill(&r(PX, PY, PW, PH), 0x0018_1c18);
            text("Deer debug", &r(PX, PY + 6, PW, 26), WHITE, big, ONE);
            let held = st.hold;
            for (b, br) in buttons() {
                let active = match (b, held) {
                    (Btn::Dir(d), Some(h)) => matches!(h.act, Act::Walk | Act::Run) && DIRS[d].0 == h.dir,
                    (Btn::Walk, _) => !st.run,
                    (Btn::Run, _) => st.run,
                    (Btn::Stand, Some(h)) => h.act == Act::Stand,
                    (Btn::Eat, Some(h)) => h.act == Act::Eat,
                    (Btn::Down, Some(h)) => h.act == Act::Down,
                    _ => false,
                };
                fill(&br, if active { 0x0030_7040 } else { 0x0040_4a38 });
                let coat = format!("Coat: {}", match target(&st) { 0 => "none".to_string(), d => crate::coats::name_of(d) });
                let kind = format!("Kind: {}", match target(&st) { 0 => "none", d => crate::looks::describe(d).map_or("buck", |k| k.0) });
                let label = match b {
                    Btn::Dir(d) => DIRS[d].0,
                    Btn::Walk => "Walk",
                    Btn::Run => "Run",
                    Btn::Stand => "Stand",
                    Btn::Eat => "Eat / scrape",
                    Btn::Down => "Drop (dead)",
                    Btn::Release => "Release",
                    Btn::Close => "Close",
                    Btn::Coat => coat.as_str(),
                    Btn::Kind => kind.as_str(),
                };
                text(label, &br, if active { WHITE } else { GOLD }, mid, ONE);
            }
            let note = if st.note.is_empty() {
                "N = away from you, S = toward you, E = right. Number pad works too. F10 or Esc closes; the deer keeps going."
            } else {
                st.note.as_str()
            };
            text(note, &r(PX + 10, PY + PH - 54, PW - 20, 50), if st.note.is_empty() { DIM } else { GOLD }, small, DT_CENTER | DT_WORDBREAK);
            // Our own pointer: the game's cursor does not move while the menu has the mouse.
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
        for f in [big, mid, small] {
            DeleteObject(f as _);
        }
    }
}
