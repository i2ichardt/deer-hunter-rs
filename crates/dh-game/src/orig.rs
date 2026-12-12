//! Original functions that are still running from DEERHUNT.EXE.
//!
//! A port calls these instead of reimplementing them, so the game's state (heap, RNG,
//! MFC) stays the original's. When one gets ported itself, the call switches to Rust.

/// MSVC 5 CRT `rand()` at 0x00422780 (library code, never ported: calling it keeps the
/// game's random sequence identical to the original).
pub unsafe fn rand() -> i32 {
    let f: extern "C" fn() -> i32 = unsafe { core::mem::transmute(0x0042_2780usize) };
    f()
}
