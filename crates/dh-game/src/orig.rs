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

/// Calls an original `thiscall` function that takes no stack arguments.
pub unsafe fn thiscall0(addr: u32, this: *mut u8) -> u32 {
    let f: unsafe extern "thiscall" fn(*mut u8) -> u32 = unsafe { core::mem::transmute(addr as usize) };
    unsafe { f(this) }
}

/// Calls an original `thiscall` function with one stack argument.
pub unsafe fn thiscall1(addr: u32, this: *mut u8, a: u32) -> u32 {
    let f: unsafe extern "thiscall" fn(*mut u8, u32) -> u32 = unsafe { core::mem::transmute(addr as usize) };
    unsafe { f(this, a) }
}

/// Calls an original `thiscall` function with two stack arguments.
pub unsafe fn thiscall2(addr: u32, this: *mut u8, a: u32, b: u32) -> u32 {
    let f: unsafe extern "thiscall" fn(*mut u8, u32, u32) -> u32 = unsafe { core::mem::transmute(addr as usize) };
    unsafe { f(this, a, b) }
}

/// Calls an original `cdecl` function with one argument.
pub unsafe fn cdecl1(addr: u32, a: u32) -> u32 {
    let f: unsafe extern "C" fn(u32) -> u32 = unsafe { core::mem::transmute(addr as usize) };
    unsafe { f(a) }
}

/// Calls a Win32 import through the game's import slot (so any hook on it still applies).
pub unsafe fn import(slot: u32) -> usize {
    unsafe { *(slot as usize as *const usize) }
}
