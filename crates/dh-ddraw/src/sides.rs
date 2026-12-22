//! Widescreen hunts: scenery beside the hunt view instead of black.
//!
//! The view stays the game's own 640 pixels in the middle, with the toolbar, the gun and
//! every rule of the game. What is beside it comes from the game's own drawing too: the
//! scene is all around the hunter, so it is drawn twice more with the view moved over by
//! its width (dh-game `draw_side`), on surfaces of their own. view.rs shows the three as
//! one picture. Only with a texture pack; the original art keeps its 4:3 picture.

use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::Mutex;

use dh_game::engine::small;

use crate::view::{View, GH, GW};

/// How much of the scene each side shows now, in game pixels (0: none).
static WIDTH: AtomicI32 = AtomicI32::new(0);

struct Sides {
    /// The left and the right side, each a whole frame of which one edge is used.
    px: [Vec<u32>; 2],
    /// The frame's rows below the view (the toolbar) start here, in game pixels.
    bottom: usize,
}
static SIDES: Mutex<Sides> = Mutex::new(Sides { px: [Vec::new(), Vec::new()], bottom: 0 });

pub fn install() {
    small::SIDES_HOOK.store(step as fn() as usize, Ordering::Relaxed);
}

/// Zero outside a hunt or the range at once: the menus show no new flips to notice it by.
pub fn width() -> i32 {
    match WIDTH.load(Ordering::Relaxed) {
        0 => 0,
        w if matches!(small::app_state(), HUNT | RANGE) && crate::settings::wide_hunts() => w,
        _ => 0,
    }
}

/// Game pixels each side needs for a picture area `v` in a window `cw` wide.
fn needed(v: View, cw: i32) -> i32 {
    let side = ((cw - v.w) / 2).max(0);
    if v.w <= 0 { 0 } else { ((side * GW + v.w - 1) / v.w).min(GW) }
}

/// The game's state (app field_18) in a hunt and on the target range.
const HUNT: u32 = 8;
const RANGE: u32 = 10;

/// Draws the sides again, or takes them away; before a new picture is shown.
pub fn refresh() {
    let scene = unsafe { small::scene_view() }.filter(|&(state, size, round, rc)| {
        if std::env::var_os("DH_SIDES_DEBUG").is_some() {
            static LAST: Mutex<Option<(u32, [i32; 2], bool, [i32; 4])>> = Mutex::new(None);
            let now = (state, size, round, rc);
            if LAST.lock().unwrap().replace(now) != Some(now) {
                crate::log::line(&format!("sides: state {state} scene {size:?} round {round} view {rc:?}"));
            }
        }
        (state == HUNT || state == RANGE) && round && size[0] >= 3 * GW && rc[0] == 0 && rc[2] == GW
    });
    let w = match scene {
        Some(_) if crate::settings::wide_hunts() => {
            let (v, cw) = crate::view::area();
            needed(v, cw)
        }
        _ => 0,
    };
    if w == 0 {
        WIDTH.store(0, Ordering::Relaxed);
        return;
    }
    if !small::SIDES_STALE.swap(false, Ordering::Relaxed) && w == width() {
        return;
    }
    let mut s = SIDES.lock().unwrap();
    for i in 0..2 {
        unsafe { small::draw_side(crate::fake::side_surface(i), i == 1, w) };
        let (x0, x1) = if i == 0 { (GW - w, GW) } else { (0, w) };
        crate::fake::compose_side(i, x0 as usize, x1 as usize, &mut s.px[i]);
    }
    s.bottom = scene.map_or(GH, |x| x.3[3]) as usize;
    WIDTH.store(w, Ordering::Relaxed);
}

/// A picture was left out so the game keeps its speed: the sides wait for the next one.
/// Drawn anyway, they took longer than leaving the picture out had saved, and a game that
/// was late once stayed slow.
static LEFT_OUT: AtomicBool = AtomicBool::new(false);

pub fn left_out() {
    LEFT_OUT.store(true, Ordering::Relaxed);
}

/// A step begins and something moved beside the view only: the game showed no new picture.
fn step() {
    if LEFT_OUT.swap(false, Ordering::Relaxed) {
        return;
    }
    if width() > 0 {
        refresh();
        crate::fake::redraw_soon();
    }
}

/// The window's pixels each side fills beside the picture area `v`.
pub fn pixels(v: View, cw: i32) -> i32 {
    match width() {
        0 => 0,
        w => (w * v.w / GW).min(v.x).min(cw - v.w - v.x),
    }
}

/// Gives both sides to `f` as frames like `frame` (the view's, fw x fh). Below the scene
/// they go on with the toolbar's own edge.
pub fn with(frame: &[u32], fw: usize, fh: usize, mut f: impl FnMut(usize, &[u32])) {
    let mut s = SIDES.lock().unwrap();
    let k = fw / GW as usize;
    let from = s.bottom * k;
    for (i, px) in s.px.iter_mut().enumerate() {
        if px.len() != fw * fh {
            continue;
        }
        // To and fro over a few plain pixels, so there is no seam.
        let n = 6 * k;
        for y in from..fh {
            let (row, bar) = (&mut px[y * fw..(y + 1) * fw], &frame[y * fw..(y + 1) * fw]);
            for d in 0..fw {
                let m = d % (2 * n);
                let m = if m < n { m } else { 2 * n - 1 - m };
                if i == 0 {
                    row[fw - 1 - d] = bar[m];
                } else {
                    row[d] = bar[fw - 1 - m];
                }
            }
        }
        f(i, px);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enough_for_the_window() {
        for (cw, vw) in [(1920, 1440), (2560, 1440), (3440, 1920), (1366, 1024), (1600, 1440)] {
            let v = View { x: (cw - vw) / 2, y: 0, w: vw, h: vw * 3 / 4 };
            let w = needed(v, cw);
            assert!(w * vw / GW >= v.x || w == GW, "{cw} {vw}: {w}");
        }
        assert_eq!(needed(View { x: 0, y: 0, w: 1280, h: 960 }, 1280), 0);
    }
}
