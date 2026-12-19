//! Test: does each deer show the animation for the way it is really moving?
//! (DH_CHECK_DEER=1, `run.ps1 -CheckDeer`.)
//!
//! After every hunt frame (hook in 0x40c3b0), each deer that is walking (mode 2) or
//! running (mode 3) is measured over the last half second: which way its sprite moved
//! across the panorama (left or right on screen) and whether its distance to the hunter
//! grew (going away) or shrank (coming closer). That is compared with the art it is drawn
//! with: the animation group (WALK_E, WALK_NE, RUN_N, ...) and the left-right mirror.
//! The unmirrored art faces right. A mismatch only counts once it has lasted 0.8 s, since
//! a deer turns its shown side one step at a time.
//!
//! Results go to dh_ddraw.log: one line per mismatch, and a summary every 20 seconds.

use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::log;

const WINDOW: Duration = Duration::from_millis(500);
const PERSIST: Duration = Duration::from_millis(800);
/// The panorama the deer sprites live in is 2560 pixels round.
const PANO: i32 = 0xa00;

struct Track {
    samples: VecDeque<(Instant, i32, f64)>,
    bad_since: Option<Instant>,
    reported: bool,
}

struct State {
    tracks: HashMap<usize, Track>,
    ok: u64,
    bad: u64,
    known: u64,
    mismatches: u64,
    since: Instant,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

pub fn install() {
    dh_game::engine::small::SHOT_HOOK.store(shot as unsafe fn(*mut u8, u32) as usize, std::sync::atomic::Ordering::Relaxed);
    if std::env::var("DH_CHECK_DEER").is_ok_and(|v| v == "1") {
        CHECK_ON.store(true, std::sync::atomic::Ordering::Relaxed);
        log::line("deer check: on (does each deer show the animation for the way it moves?)");
    }
    dh_game::engine::small::FRAME_HOOK.store(frame as unsafe fn(*mut u8) as usize, std::sync::atomic::Ordering::Relaxed);
}

static CHECK_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// After every hunt frame: the deer check when it is on, and the deer drop test.
unsafe fn frame(hunt: *mut u8) {
    unsafe {
        if CHECK_ON.load(std::sync::atomic::Ordering::Relaxed) {
            check(hunt);
        }
        drop_deer(hunt);
        crate::debug_menu::frame(hunt);
    }
}

/// Test helper: `dh_deer.req` in the game folder brings a deer 500 in front of the hunter,
/// in line with the tree nearest the middle of the view, and has it walk across in front
/// of that tree, so how a deer and a tree overlap can be seen on demand.
pub static DROP_NOW: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static LAST_LOOK: Mutex<Option<Instant>> = Mutex::new(None);

unsafe fn drop_deer(hunt: *mut u8) {
    {
        let mut l = LAST_LOOK.lock().unwrap();
        let due = l.is_none_or(|t| t.elapsed() >= Duration::from_millis(300));
        if !due && !DROP_NOW.load(std::sync::atomic::Ordering::Relaxed) {
            return;
        }
        *l = Some(Instant::now());
    }
    // The file may say "tree": the tree is first brought 700 in front of the hunter too.
    let req = std::fs::read_to_string("dh_deer.req").ok();
    let bring_tree = req.as_deref().is_some_and(|t| t.trim().eq_ignore_ascii_case("tree"));
    let req = req.map(|t| t.trim().to_ascii_lowercase());
    // "behind": the deer walks across 150 behind a near tree. "toward": it walks from
    // 850 in front to 450, straight at the hunter (the poses that face the hunter).
    let behind = req.as_deref() == Some("behind");
    let toward = req.as_deref() == Some("toward");
    // "away": it walks from 300 in front to 900, straight away from the hunter (north walk).
    let away = req.as_deref() == Some("away");
    let asked = DROP_NOW.swap(false, std::sync::atomic::Ordering::Relaxed) | std::fs::remove_file("dh_deer.req").is_ok();
    if !asked {
        return;
    }
    unsafe {
        let node: *const u8 = rd(hunt, 0x30);
        if node.is_null() {
            log::line("deer drop: no deer in this hunt");
            return;
        }
        let deer = rd::<*mut u8>(node, 8);
        let world: *mut u8 = rd(deer, 0x58);
        let cam: *const u8 = rd(world, 0x9c);
        let (cx, cy) = (rd::<f64>(cam, 0x10), rd::<f64>(cam, 0x18));
        // "goto": move the hunter next to the nearest tree instead (leave the hunt for the
        // map and come back to see the view from there).
        if req.as_deref().is_some_and(|t| t.trim().eq_ignore_ascii_case("goto")) {
            let first: unsafe extern "thiscall" fn(*mut u8) -> *const u8 = core::mem::transmute(0x0040_b970usize);
            let next: unsafe extern "thiscall" fn(*mut u8) -> *const u8 = core::mem::transmute(0x0040_b990usize);
            let mut best: Option<(f64, f64, f64)> = None;
            let mut o = first(world);
            while !o.is_null() {
                let kind: u32 = rd(o, 0x28);
                let (ox, oy) = (rd::<f64>(o, 0x10), rd::<f64>(o, 0x18));
                let d = ((ox - cx).powi(2) + (oy - cy).powi(2)).sqrt();
                if (0x15..=0x19).contains(&kind) && best.is_none_or(|b| d < b.2) {
                    best = Some((ox, oy, d));
                }
                o = next(world);
            }
            if let Some((tx, ty, d)) = best {
                let (nx, ny) = (tx + (cx - tx) / d * 350.0, ty + (cy - ty) / d * 350.0);
                let c = cam as *mut u8;
                (c.add(0x10) as *mut f64).write_unaligned(nx);
                (c.add(0x18) as *mut f64).write_unaligned(ny);
                log::line(&format!("deer drop: hunter moved from ({cx:.0}, {cy:.0}) to ({nx:.0}, {ny:.0}), 350 from the nearest tree (was {d:.0} away)"));
            }
            return;
        }
        // What is in view: each object's bearing projected into the panorama (as the deer
        // sprites are placed), against the view's left edge there.
        let vx = crate::fake::VIEW_X.load(std::sync::atomic::Ordering::Relaxed);
        if vx < 0 {
            log::line("deer drop: no hunt view yet");
            return;
        }
        let app = *(0x0044_f6ecusize as *const *const u8);
        let project: unsafe extern "thiscall" fn(*const u8, f64, f64, *mut f64, *mut i32) -> u32 = core::mem::transmute(0x0041_1770usize);
        let screen_x = |x: f64, y: f64| -> (i32, f64) {
            let (dx, dy) = (x - cx, y - cy);
            let d = (dx * dx + dy * dy).sqrt();
            let mut sc = 0f64;
            let mut pt = [0i32; 2];
            project(rd(app, 0xc), dy.atan2(dx), d, &mut sc, pt.as_mut_ptr());
            ((pt[0] - vx).rem_euclid(PANO), d)
        };
        let first: unsafe extern "thiscall" fn(*mut u8) -> *const u8 = core::mem::transmute(0x0040_b970usize);
        let next: unsafe extern "thiscall" fn(*mut u8) -> *const u8 = core::mem::transmute(0x0040_b990usize);
        let mut best: Option<(f64, f64, f64, u32, i32)> = None;
        let mut o = first(world);
        while !o.is_null() {
            let kind: u32 = rd(o, 0x28);
            let (ox, oy) = (rd::<f64>(o, 0x10), rd::<f64>(o, 0x18));
            let (sx, d) = screen_x(ox, oy);
            if std::env::var_os("DH_TRACE").is_some() {
                log::line(&format!("deer drop: object kind {kind:#x} at distance {d:.0}, screen x {sx} (view {vx})"));
            }
            // Trees, bushes and rocks are kinds 0x15..0x19 (0x12 stands, 0x13 signs).
            // "behind": the nearest tree in view, if near enough for a deer behind it to
            // show (under 850).
            let near_ok = !behind || d < 850.0;
            let better = if behind { best.is_none_or(|b| d < b.2) } else { best.is_none_or(|b| (sx - 320).abs() < (b.4 - 320).abs()) };
            let span = if behind { 30..610 } else { 100..540 };
            if (0x15..=0x19).contains(&kind) && near_ok && span.contains(&sx) && better {
                best = Some((ox, oy, d, kind, sx));
            }
            o = next(world);
        }
        let Some((tx, ty, d, kind, sx)) = best else {
            log::line("deer drop: no tree in view");
            return;
        };
        let (fx, fy) = ((tx - cx) / d, (ty - cy) / d);
        let mut o = first(world);
        while bring_tree && !o.is_null() {
            if (rd::<f64>(o, 0x10) - tx).abs() < 0.5 && (rd::<f64>(o, 0x18) - ty).abs() < 0.5 {
                (o.add(0x10) as *mut f64).write_unaligned(cx + fx * 700.0);
                (o.add(0x18) as *mut f64).write_unaligned(cy + fy * 700.0);
                log::line("deer drop: tree brought to 700 in front");
                break;
            }
            o = next(world);
        }
        let (bx, by, side) = if behind {
            (tx + fx * 150.0, ty + fy * 150.0, 150.0)
        } else if toward || away {
            (cx + fx * 450.0, cy + fy * 450.0, 0.0)
        } else if bring_tree { (cx + fx * 800.0, cy + fy * 800.0, 150.0) } else { (cx + fx * 500.0, cy + fy * 500.0, 120.0) };
        // Deer only show within 1000 of the hunter, and trees are farther: the deer walks
        // across the line to the tree 500 away, so it passes in front of it on screen.
        let (px, py) = (fy, -fx);
        let (x0, y0, ex, ey) = if toward {
            (cx + fx * 850.0, cy + fy * 850.0, cx + fx * 450.0, cy + fy * 450.0)
        } else if away {
            (cx + fx * 300.0, cy + fy * 300.0, cx + fx * 900.0, cy + fy * 900.0)
        } else {
            (bx - px * side, by - py * side, bx + px * side, by + py * side)
        };
        (deer.add(0x10) as *mut f64).write_unaligned(x0);
        (deer.add(0x18) as *mut f64).write_unaligned(y0);
        (deer.add(0xa0) as *mut f64).write_unaligned(ex);
        (deer.add(0xa8) as *mut f64).write_unaligned(ey);
        (deer.add(0x78) as *mut u32).write_unaligned(2);
        log::line(&format!(
            "deer drop: deer {deer:p} to ({x0:.0}, {y0:.0}) walking to ({ex:.0}, {ey:.0}), past object kind {kind:#x} at distance {d:.0}, screen x {sx}"
        ));
    }
}

/// The art of animation `anim`: its name, which way it faces on screen without the
/// mirror (1 right, 0 neither) and in depth (1 away from the hunter, -1 towards, 0 side on).
fn art(anim: u32) -> Option<(&'static str, i32, i32)> {
    Some(match anim {
        2 => ("RUN_N", 0, 1),
        3 => ("RUN_NE", 1, 1),
        6 => ("WALK_E", 1, 0),
        7 => ("WALK_N", 0, 1),
        8 => ("WALK_NE", 1, 1),
        9 => ("WALK_S", 0, -1),
        10 => ("WALK_SE", 1, -1),
        _ => return None,
    })
}

fn dir_name(lat: i32, dep: i32) -> String {
    let l = match lat {
        1 => "right",
        -1 => "left",
        _ => "",
    };
    let d = match dep {
        1 => "away",
        -1 => "closer",
        _ => "",
    };
    match (l.is_empty(), d.is_empty()) {
        (true, true) => "standing still".into(),
        (false, true) => l.into(),
        (true, false) => d.into(),
        _ => format!("{l} and {d}"),
    }
}

unsafe fn rd<T: Copy>(p: *const u8, o: usize) -> T {
    unsafe { core::ptr::read_unaligned(p.add(o) as *const T) }
}

unsafe fn check(hunt: *mut u8) {
    let now = Instant::now();
    let mut guard = STATE.lock().unwrap();
    let st = guard.get_or_insert_with(|| State { tracks: HashMap::new(), ok: 0, bad: 0, known: 0, mismatches: 0, since: now });
    let mut seen = Vec::new();
    unsafe {
        let mut node: *const u8 = rd(hunt, 0x30);
        while !node.is_null() {
            let deer: *const u8 = rd(node, 8);
            node = rd(node, 0);
            let mode: u32 = rd(deer, 0x74);
            let s: *mut u8 = rd(deer, 0x5c);
            if s.is_null() || !(mode == 2 || mode == 3) {
                continue;
            }
            let Some((name, lat0, dep)) = art(rd(deer, 0x84)) else { continue };
            let mirrored = rd::<u32>(s, 0x7c) != 0;
            let lat = if mirrored { -lat0 } else { lat0 };
            let vt: *const usize = rd(s, 0);
            let get_x: unsafe extern "thiscall" fn(*mut u8) -> i32 = core::mem::transmute(*vt.add(0x94 / 4));
            let x = get_x(s);
            let world: *const u8 = rd(deer, 0x58);
            let hunter: *const u8 = rd(world, 0x9c);
            let dx = rd::<f64>(deer, 0x10) - rd::<f64>(hunter, 0x10);
            let dy = rd::<f64>(deer, 0x18) - rd::<f64>(hunter, 0x18);
            let dist = (dx * dx + dy * dy).sqrt();
            seen.push(deer as usize);
            let t = st.tracks.entry(deer as usize).or_insert_with(|| Track { samples: VecDeque::new(), bad_since: None, reported: false });
            t.samples.push_back((now, x, dist));
            while t.samples.len() > 2 && now - t.samples[1].0 >= WINDOW {
                t.samples.pop_front();
            }
            let (t0, x0, d0) = t.samples[0];
            if now - t0 < WINDOW * 4 / 5 {
                continue;
            }
            let sx = (x - x0 + PANO / 2).rem_euclid(PANO) - PANO / 2;
            let rel = (dist - d0) / d0.max(1.0);
            let olat = if sx >= 6 { 1 } else if sx <= -6 { -1 } else { 0 };
            let odep = if rel > 0.02 { 1 } else if rel < -0.02 { -1 } else { 0 };
            let wrong_side = olat != 0 && lat != 0 && olat != lat;
            let wrong_depth = odep != 0 && dep != 0 && odep != dep;
            // Moving clearly sideways but drawn from the front or back.
            let end_on = olat != 0 && odep == 0 && lat == 0 && sx.abs() >= 12;
            // The game has no art of a deer running towards you: it uses RUN_N.
            let known = mode == 3 && name == "RUN_N" && odep == -1 && !wrong_side;
            if known {
                st.known += 1;
                t.bad_since = None;
                continue;
            }
            if wrong_side || wrong_depth || end_on {
                let since = *t.bad_since.get_or_insert(now);
                if now - since >= PERSIST {
                    st.bad += 1;
                    if !t.reported {
                        t.reported = true;
                        st.mismatches += 1;
                        log::line(&format!(
                            "deer check: MISMATCH deer {:p} ({}) moves {} (screen {:+} px, distance {:+.1}%) but is drawn as {}{} facing {}",
                            deer,
                            if mode == 3 { "running" } else { "walking" },
                            dir_name(olat, odep),
                            sx,
                            rel * 100.0,
                            name,
                            if mirrored { " mirrored" } else { "" },
                            dir_name(lat, dep),
                        ));
                    }
                } else {
                    st.ok += 1;
                }
            } else {
                if t.reported {
                    log::line(&format!("deer check: deer {:p} matches again ({}{})", deer, name, if mirrored { " mirrored" } else { "" }));
                }
                t.bad_since = None;
                t.reported = false;
                st.ok += 1;
            }
        }
    }
    st.tracks.retain(|k, _| seen.contains(k));
    if now - st.since >= Duration::from_secs(20) {
        let total = st.ok + st.bad + st.known;
        if total > 0 {
            log::line(&format!(
                "deer check: {} moving-deer frames checked, {} matched, {} mismatched ({} mismatches), {} running at you (no art for it in the game)",
                total, st.ok, st.bad, st.mismatches, st.known
            ));
        }
        st.since = now;
    }
}

/// Logs each shot trace: where it starts (hit point +0x60/+0x64, start top +0x5c), its drop
/// per depth (+0x74), range (+0x70) and the cursor; and where it ends or hits.
unsafe fn shot(t: *mut u8, ev: u32) {
    unsafe {
        let r = |o: usize| (t.add(o) as *const i32).read_unaligned();
        let drop = (t.add(0x74) as *const f32).read_unaligned();
        let what = ["start", "miss", "HIT"][ev.min(2) as usize];
        log::line(&format!(
            "shot {what}: point ({}, {}) top {} depth {} range {} drop {drop} kind {}",
            r(0x60), r(0x64), r(0x5c), r(0x7c), r(0x70), r(0x88)
        ));
    }
}
