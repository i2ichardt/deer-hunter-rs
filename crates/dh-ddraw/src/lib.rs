//! `ddraw.dll` proxy: the way Rust code gets into the original game.
//!
//! DEERHUNT.EXE imports only `DirectDrawCreate` from DDRAW.dll. Windows loads a
//! `ddraw.dll` from the game's own folder before the system one, so this DLL is loaded
//! at startup. On load it patches every ported function (dh-game) into the game's code,
//! and it forwards `DirectDrawCreate` to the real system DirectDraw.
//!
//! This is also where the graphics upgrade will live: wrapping the IDirectDraw /
//! IDirectDrawSurface objects handed to the game lets us take over presentation
//! (higher resolution, filtering, replacement sprites) without touching game logic.
//!
//! Environment switches, for A/B testing a port against the original:
//!   DH_HOOKS=0            install no hooks (pure original game, still logged)
//!   DH_SKIP=4044e0,...    leave these original functions in place
//!   DH_FULLSCREEN=1       original exclusive fullscreen instead of a window
//!   DH_FRAME_SCALE=4      compose the frame at 4 times 640x480, whatever the window size
//!   DH_AUTOQUIT=20        close the game automatically after 20 seconds (for tests)
//!
//! Ctrl+Shift+F12 always kills the game.

#![cfg(target_arch = "x86")]

mod art;
mod buttons;
mod trophy_text;
mod help;
mod hits;
mod fake;
mod hook;
mod input;
mod live;
mod name_box;
mod settings;
mod sides;
mod stats;
mod view;
mod voice;
mod vsr;
mod window;
mod log;
mod looks;
mod deer_check;
mod debug_menu;
mod breath;
mod coats;
mod colors;
mod dib;

use core::ffi::c_void;
use std::sync::OnceLock;
use windows_sys::Win32::Foundation::HMODULE;
type BOOL = i32;
const TRUE: BOOL = 1;
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryA};
use windows_sys::Win32::System::SystemInformation::GetSystemDirectoryA;
use windows_sys::Win32::System::SystemServices::DLL_PROCESS_ATTACH;

type DirectDrawCreateFn = unsafe extern "system" fn(*mut c_void, *mut *mut c_void, *mut c_void) -> i32;

static REAL_CREATE: OnceLock<Option<DirectDrawCreateFn>> = OnceLock::new();

fn real_create() -> Option<DirectDrawCreateFn> {
    *REAL_CREATE.get_or_init(|| unsafe {
        let mut buf = [0u8; 260];
        let n = GetSystemDirectoryA(buf.as_mut_ptr(), buf.len() as u32) as usize;
        let mut path = buf[..n].to_vec();
        path.extend_from_slice(b"\\ddraw.dll\0");
        let m = LoadLibraryA(path.as_ptr());
        if m.is_null() {
            log::line("could not load the system ddraw.dll");
            return None;
        }
        GetProcAddress(m, b"DirectDrawCreate\0".as_ptr()).map(|p| core::mem::transmute(p))
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn DirectDrawCreate(guid: *mut c_void, out: *mut *mut c_void, outer: *mut c_void) -> i32 {
    // Re-apply: a compatibility shim may have rewritten the import table since load.
    input::install_iat();
    if fake::windowed() {
        return unsafe { fake::create(out) };
    }
    match real_create() {
        Some(f) => {
            let hr = unsafe { f(guid, out, outer) };
            log::line(&format!("DirectDrawCreate -> 0x{hr:08x}"));
            hr
        }
        None => 0x8007_007eu32 as i32, // HRESULT_FROM_WIN32(ERROR_MOD_NOT_FOUND)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllMain(_module: HMODULE, reason: u32, _reserved: *mut c_void) -> BOOL {
    if reason == DLL_PROCESS_ATTACH {
        // The EXE is mapped but its entry point has not run yet: safe to patch code.
        // Only kernel32 calls here (loader lock is held).
        input::MAIN_TID.store(unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadId() }, std::sync::atomic::Ordering::Relaxed);
        log::line("--- dh ddraw.dll loaded (Ctrl+Shift+F12 quits the game at any time)");
        std::panic::set_hook(Box::new(|p| log::line(&format!("PANIC: {p}"))));
        hook::install_all();
        deer_check::install();
        debug_menu::install();
        coats::install();
        buttons::install();
        trophy_text::install();
        voice::install();
        dh_game::engine::small::LOOK_PLACE_HOOK.store(looks::place as unsafe fn(*mut u8, *mut i32) -> bool as usize, std::sync::atomic::Ordering::Relaxed);
        dh_game::engine::small::LOOK_KILL_HOOK.store(looks::kill as unsafe fn(*mut u8, i32, i32) -> i32 as usize, std::sync::atomic::Ordering::Relaxed);
        // Tests with their own cursor run while someone uses the PC.
        dh_game::engine::small::NO_PAUSE.store(std::env::var("DH_FAKE_CURSOR").is_ok_and(|v| v == "1"), std::sync::atomic::Ordering::Relaxed);
        breath::install();
        dib::install();
        dh_game::engine::small::SCOPE_LENS_HOOK.store(fake::scope_lens as unsafe fn(*mut u8, *const i32, *mut i32) -> bool as usize, std::sync::atomic::Ordering::Relaxed);
        dh_game::engine::small::SCOPE_PIECE_HOOK.store(fake::scope_piece as unsafe fn(*mut u8, *const i32, bool) as usize, std::sync::atomic::Ordering::Relaxed);
        sides::install();
        input::install_iat();
        input::start_watchdog();
    }
    TRUE
}
