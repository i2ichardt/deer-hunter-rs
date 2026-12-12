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

#![cfg(target_arch = "x86")]

mod hook;
mod log;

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
        hook::install_all();
    }
    TRUE
}
