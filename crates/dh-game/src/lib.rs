//! The decompilation itself: Rust reimplementations of DEERHUNT.EXE functions.
//!
//! Every ported function keeps the original's calling convention and memory layout so it
//! can be dropped into the running game in place of the original (see `dh-ddraw`, which
//! installs them). Each one is registered in [`ports`] and marked `ported` in
//! `config/functions.csv`; once it has been played with in-game and compared against the
//! original it becomes `verified`.
//!
//! Layout mirrors the original program:
//! - [`engine`]: Sunstorm's in-house engine (SGame, SSurface, SSprite, SScaledSprite, ...)
//! - [`game`]:   Deer Hunter itself (SDeer, SHunter, SHuntingMap, SScene, weapons, UI)
//! - [`orig`]:   addresses of original functions that ports still call into

#![cfg(target_arch = "x86")]
#![allow(clippy::missing_safety_doc)]

pub mod engine;
pub mod game;
pub mod orig;
pub mod win;

/// One original function replaced by Rust.
pub struct Port {
    /// Address of the original function in DEERHUNT.EXE.
    pub addr: u32,
    /// Name as used in config/functions.csv.
    pub name: &'static str,
    /// The Rust replacement (same calling convention and arguments).
    pub func: *const (),
}

/// Every ported function. Add new ports here.
pub fn ports() -> Vec<Port> {
    vec![
        Port { addr: 0x0041_99f0, name: "SRegion::GetRect", func: engine::region::get_rect as *const () },
        Port { addr: 0x0040_44e0, name: "SDeer::RandomTimerElapsed", func: game::deer::random_timer_elapsed as *const () },
    ]
}
