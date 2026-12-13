//! How to Play and the in-hunt Help call WinHelpA on DEERHUNT.HLP. Windows 10 and 11
//! have no WinHelp viewer, so they show a dialog that sends you to a dead web page.
//! Instead, open a local page: `DH_HELP` (set by tools/run.ps1 to the offline copy of
//! the Sunstorm website in orig/website), in the default browser.

use crate::log;

const IAT_WINHELPA: u32 = 0x453A2C;
const HELP_QUIT: u32 = 2;

pub fn install() {
    unsafe { crate::input::patch_iat(IAT_WINHELPA, win_help as *const () as usize) };
}

unsafe extern "system" fn win_help(_hwnd: usize, _file: *const u8, cmd: u32, _data: usize) -> i32 {
    if cmd == HELP_QUIT {
        return 1;
    }
    let Some(page) = std::env::var_os("DH_HELP").filter(|p| std::path::Path::new(p).exists()) else {
        log::line("help: no offline help page (DH_HELP); run tools/archive_site.py");
        return 1;
    };
    log::line(&format!("help: opening {}", page.to_string_lossy()));
    // A new thread: the browser start can take a moment and the game keeps running.
    std::thread::spawn(move || {
        use std::os::windows::ffi::OsStrExt;
        let w: Vec<u16> = page.encode_wide().chain([0]).collect();
        let open: Vec<u16> = "open\0".encode_utf16().collect();
        unsafe {
            windows_sys::Win32::UI::Shell::ShellExecuteW(
                core::ptr::null_mut(),
                open.as_ptr(),
                w.as_ptr(),
                core::ptr::null(),
                core::ptr::null(),
                1, // SW_SHOWNORMAL
            )
        };
    });
    1
}
