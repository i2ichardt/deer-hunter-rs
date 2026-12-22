//! Debug (DH_PRESENT_STATS=1): once a second, the log says how many frames were shown,
//! how many pixels went to the window, how often the name box was painted and how long
//! all that took, and how many steps the hunt made (the original's clock: 37 a second).

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{LazyLock, Mutex};
use std::time::Instant;

static FRAMES: AtomicU64 = AtomicU64::new(0);
static PIXELS: AtomicU64 = AtomicU64::new(0);
static BOXES: AtomicU64 = AtomicU64::new(0);
static MICROS: AtomicU64 = AtomicU64::new(0);
/// Pictures left out to keep the game's speed.
pub static LEFT_OUT: AtomicU64 = AtomicU64::new(0);

/// A frame was drawn; `pixels` of it went to the window.
pub fn frame(pixels: usize) {
    FRAMES.fetch_add(1, Relaxed);
    PIXELS.fetch_add(pixels as u64, Relaxed);
}

/// The name box was painted.
pub fn name_box() {
    BOXES.fetch_add(1, Relaxed);
}

/// Adds the time until it is dropped.
pub struct Timer(Instant);

pub fn timer() -> Timer {
    Timer(Instant::now())
}

impl Drop for Timer {
    fn drop(&mut self) {
        MICROS.fetch_add(self.0.elapsed().as_micros() as u64, Relaxed);
    }
}

/// Called often from the watchdog thread.
pub fn report() {
    static ON: LazyLock<bool> = LazyLock::new(|| std::env::var("DH_PRESENT_STATS").is_ok_and(|v| v == "1"));
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    if !*ON {
        return;
    }
    let mut last = LAST.lock().unwrap();
    if last.is_some_and(|t| t.elapsed().as_millis() < 1000) {
        return;
    }
    *last = Some(Instant::now());
    let v = [&FRAMES, &PIXELS, &BOXES, &MICROS].map(|a| a.swap(0, Relaxed));
    crate::log::line(&format!(
        "present: {} frames, {} pixels drawn, name box painted {} times, {:.1} ms, {} game steps",
        v[0], v[1], v[2], v[3] as f64 / 1000.0,
        dh_game::engine::small::STEPS.swap(0, Relaxed)
    ));
    crate::log::line(&format!(
        "steps: at most {} ms late, lost time given up {} times, {} pictures left out",
        dh_game::engine::small::MOST_LATE.swap(0, Relaxed),
        dh_game::engine::small::GIVEN_UP.swap(0, Relaxed),
        LEFT_OUT.swap(0, Relaxed)
    ));
}
