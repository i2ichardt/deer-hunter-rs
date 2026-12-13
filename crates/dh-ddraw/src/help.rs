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
    // DH_HELP, or else help\index.html next to DEERHUNT.EXE (an installed copy).
    let page = std::env::var_os("DH_HELP")
        .unwrap_or_else(|| crate::art::game_dir().join("help").join("index.html").into_os_string());
    let Some(page) = Some(page).filter(|p| std::path::Path::new(p).exists()) else {
        log::line("help: no offline help page (DH_HELP); run tools/archive_site.py");
        return 1;
    };
    log::line(&format!("help: opening {}", page.to_string_lossy()));
    // A new thread: the browser start can take a moment and the game keeps running.
    std::thread::spawn(move || {
        use std::os::windows::ffi::OsStrExt;
        let w: Vec<u16> = page.encode_wide().chain([0]).collect();
        let open: Vec<u16> = "open\0".encode_utf16().collect();
        // .html files are often associated with an editor, so start the web browser
        // (the program that opens http links) with the page; fall back to the .html
        // association when there is none.
        let browser = browser_exe();
        unsafe {
            match &browser {
                Some(exe) => {
                    let args: Vec<u16> = "\"".encode_utf16().chain(page.encode_wide()).chain("\"\0".encode_utf16()).collect();
                    windows_sys::Win32::UI::Shell::ShellExecuteW(
                        core::ptr::null_mut(),
                        open.as_ptr(),
                        exe.as_ptr(),
                        args.as_ptr(),
                        core::ptr::null(),
                        1, // SW_SHOWNORMAL
                    )
                }
                None => windows_sys::Win32::UI::Shell::ShellExecuteW(
                    core::ptr::null_mut(),
                    open.as_ptr(),
                    w.as_ptr(),
                    core::ptr::null(),
                    core::ptr::null(),
                    1, // SW_SHOWNORMAL
                ),
            }
        };
    });
    1
}

/// The default web browser: the executable registered to open http links.
fn browser_exe() -> Option<Vec<u16>> {
    use windows_sys::Win32::UI::Shell::{AssocQueryStringW, ASSOCSTR_EXECUTABLE};
    let proto: Vec<u16> = "http\0".encode_utf16().collect();
    let verb: Vec<u16> = "open\0".encode_utf16().collect();
    let mut buf = [0u16; 1024];
    let mut len = buf.len() as u32;
    let hr = unsafe { AssocQueryStringW(0, ASSOCSTR_EXECUTABLE, proto.as_ptr(), verb.as_ptr(), buf.as_mut_ptr(), &mut len) };
    if hr != 0 || buf[0] == 0 {
        return None;
    }
    let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    log::line(&format!("help: browser {}", String::from_utf16_lossy(&buf[..n])));
    Some(buf[..=n.min(buf.len() - 1)].to_vec())
}
