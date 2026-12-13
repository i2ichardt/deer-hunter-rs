//! Replace original functions with Rust ones by writing `jmp rel32` over their first bytes.

use crate::log;
use core::ffi::c_void;
use windows_sys::Win32::System::Diagnostics::Debug::FlushInstructionCache;
use windows_sys::Win32::System::Memory::{VirtualProtect, PAGE_EXECUTE_READWRITE};
use windows_sys::Win32::System::Threading::GetCurrentProcess;

/// Only patch the exact build the addresses were taken from.
const EXPECTED_TIMESTAMP: u32 = 876_935_830;

unsafe fn exe_timestamp() -> u32 {
    let base = 0x0040_0000usize as *const u8;
    unsafe {
        let pe = base.add(*(base.add(0x3c) as *const u32) as usize);
        *(pe.add(8) as *const u32)
    }
}

pub unsafe fn patch_jmp(at: u32, to: *const ()) -> bool {
    let p = at as usize as *mut u8;
    let mut old = 0u32;
    unsafe {
        if VirtualProtect(p as *const c_void, 5, PAGE_EXECUTE_READWRITE, &mut old) == 0 {
            return false;
        }
        let rel = (to as usize as i32).wrapping_sub(at as i32 + 5);
        *p = 0xe9;
        core::ptr::write_unaligned(p.add(1) as *mut i32, rel);
        VirtualProtect(p as *const c_void, 5, old, &mut old);
        FlushInstructionCache(GetCurrentProcess(), p as *const c_void, 5);
    }
    true
}

pub fn install_all() {
    let ts = unsafe { exe_timestamp() };
    if ts != EXPECTED_TIMESTAMP {
        log::line(&format!("DEERHUNT.EXE timestamp {ts} is not the supported build; no hooks installed"));
        return;
    }
    // Send the game's own DirectDrawCreate call straight to us. Patching the code (not the
    // import table) matters: Windows may attach its 8-bit compatibility shim to this EXE,
    // which rewrites the import table and would otherwise handle fullscreen itself.
    if crate::fake::windowed() {
        let ok = unsafe { patch_jmp(0x0043_0bf0, crate::DirectDrawCreate as *const ()) };
        log::line(&format!("DirectDrawCreate thunk -> Rust: {}", if ok { "ok" } else { "FAILED" }));
    }
    if std::env::var("DH_HOOKS").is_ok_and(|v| v == "0") {
        log::line("DH_HOOKS=0: running the original code only");
        return;
    }
    let skip: Vec<u32> = std::env::var("DH_SKIP")
        .unwrap_or_default()
        .split(',')
        .filter_map(|s| u32::from_str_radix(s.trim().trim_start_matches("0x"), 16).ok())
        .collect();
    let mut n = 0;
    for port in dh_game::ports() {
        if skip.contains(&port.addr) {
            log::line(&format!("skip   0x{:08x} {}", port.addr, port.name));
            continue;
        }
        if unsafe { patch_jmp(port.addr, port.func) } {
            n += 1;
            log::line(&format!("hooked 0x{:08x} {}", port.addr, port.name));
        } else {
            log::line(&format!("FAILED 0x{:08x} {}", port.addr, port.name));
        }
    }
    log::line(&format!("{n} Rust functions active"));
    crate::hits::install();
    crate::help::install();
    crate::settings::install();
}
