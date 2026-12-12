//! Mouse, coordinate and safety glue for windowed mode.
//!
//! The game was written for fullscreen, where its window sits at the screen's top-left and
//! screen coordinates double as drawing coordinates (it draws dialogs at their
//! GetWindowRect position). In a window we give it a "virtual screen" whose origin is our
//! client area's top-left: every USER32 call that deals in screen coordinates is patched in
//! the EXE's import table to translate by that origin. A watchdog thread releases the mouse lock whenever the
//! game isn't the active window, and Ctrl+Shift+F12 always kills the game.

use crate::{fake as dd, log};
use core::ffi::c_void;
use windows_sys::Win32::Foundation::{POINT, RECT};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Graphics::Gdi::{ClientToScreen, MapWindowPoints, ScreenToClient};
use windows_sys::Win32::System::Memory::{VirtualProtect, PAGE_READWRITE};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, TerminateProcess};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_CONTROL, VK_F12, VK_SHIFT};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    ClipCursor, CreateWindowExA, GetCursorPos, GetForegroundWindow, GetMessagePos, GetSystemMetrics, GetWindowRect,
    MoveWindow, SetCursorPos, SetWindowPos, WindowFromPoint, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
};

// Import table slots in DEERHUNT.EXE (USER32).
const IAT_CLIPCURSOR: u32 = 0x004539f8;
const IAT_SETCURSORPOS: u32 = 0x004539fc;
const IAT_GETCURSORPOS: u32 = 0x00453a14;
const IAT_MOVEWINDOW: u32 = 0x00453898;
const IAT_CLIENTTOSCREEN: u32 = 0x004538bc;
const IAT_SCREENTOCLIENT: u32 = 0x00453908;
const IAT_SETWINDOWPOS: u32 = 0x00453984;
const IAT_GETSYSTEMMETRICS: u32 = 0x00453a00;
const IAT_MAPWINDOWPOINTS: u32 = 0x00453a5c;
const IAT_GETWINDOWRECT: u32 = 0x00453a6c;
const IAT_GETMESSAGEPOS: u32 = 0x00453a8c;
const IAT_WINDOWFROMPOINT: u32 = 0x00453a98;
const IAT_CREATEWINDOWEXA: u32 = 0x00453960;

pub(crate) unsafe fn patch_iat(slot: u32, f: usize) {
    let p = slot as usize as *mut usize;
    let mut old = 0u32;
    unsafe {
        VirtualProtect(p as *const c_void, 4, PAGE_READWRITE, &mut old);
        *p = f;
        VirtualProtect(p as *const c_void, 4, old, &mut old);
    }
}

pub fn install_iat() {
    if !dd::windowed() {
        return;
    }
    unsafe {
        patch_iat(IAT_GETCURSORPOS, get_cursor_pos as *const () as usize);
        patch_iat(IAT_SETCURSORPOS, set_cursor_pos as *const () as usize);
        patch_iat(IAT_CLIPCURSOR, clip_cursor as *const () as usize);
        patch_iat(IAT_MOVEWINDOW, move_window as *const () as usize);
        patch_iat(IAT_CLIENTTOSCREEN, client_to_screen as *const () as usize);
        patch_iat(IAT_SCREENTOCLIENT, screen_to_client as *const () as usize);
        patch_iat(IAT_SETWINDOWPOS, set_window_pos as *const () as usize);
        patch_iat(IAT_GETSYSTEMMETRICS, get_system_metrics as *const () as usize);
        patch_iat(IAT_MAPWINDOWPOINTS, map_window_points as *const () as usize);
        patch_iat(IAT_GETWINDOWRECT, get_window_rect as *const () as usize);
        patch_iat(IAT_GETMESSAGEPOS, get_message_pos as *const () as usize);
        patch_iat(IAT_WINDOWFROMPOINT, window_from_point as *const () as usize);
        patch_iat(IAT_CREATEWINDOWEXA, create_window_ex as *const () as usize);
    }
    crate::art::install_iat();
}

fn origin() -> POINT {
    let mut p = POINT { x: 0, y: 0 };
    let h = dd::game_hwnd();
    if !h.is_null() {
        unsafe { ClientToScreen(h, &mut p) };
    }
    p
}

unsafe extern "system" fn get_cursor_pos(p: *mut POINT) -> i32 {
    unsafe {
        let r = GetCursorPos(p);
        let h = dd::game_hwnd();
        if r != 0 && !h.is_null() {
            ScreenToClient(h, p);
        }
        r
    }
}

unsafe extern "system" fn set_cursor_pos(x: i32, y: i32) -> i32 {
    let o = origin();
    unsafe { SetCursorPos(x + o.x, y + o.y) }
}

unsafe extern "system" fn clip_cursor(r: *const RECT) -> i32 {
    unsafe {
        if r.is_null() || GetForegroundWindow() != dd::game_hwnd() {
            return ClipCursor(core::ptr::null());
        }
        let o = origin();
        let t = RECT { left: (*r).left + o.x, top: (*r).top + o.y, right: (*r).right + o.x, bottom: (*r).bottom + o.y };
        ClipCursor(&t)
    }
}

unsafe extern "system" fn client_to_screen(h: HWND, p: *mut POINT) -> i32 {
    unsafe {
        let r = ClientToScreen(h, p);
        let o = origin();
        (*p).x -= o.x;
        (*p).y -= o.y;
        r
    }
}

unsafe extern "system" fn screen_to_client(h: HWND, p: *mut POINT) -> i32 {
    unsafe {
        let o = origin();
        (*p).x += o.x;
        (*p).y += o.y;
        ScreenToClient(h, p)
    }
}

unsafe extern "system" fn map_window_points(from: HWND, to: HWND, pts: *mut POINT, n: u32) -> i32 {
    unsafe {
        let o = origin();
        let pts_slice = std::slice::from_raw_parts_mut(pts, n as usize);
        if from.is_null() {
            for p in pts_slice.iter_mut() {
                p.x += o.x;
                p.y += o.y;
            }
        }
        let r = MapWindowPoints(from, to, pts, n);
        if to.is_null() {
            for p in std::slice::from_raw_parts_mut(pts, n as usize) {
                p.x -= o.x;
                p.y -= o.y;
            }
        }
        r
    }
}

unsafe extern "system" fn get_window_rect(h: HWND, r: *mut RECT) -> i32 {
    unsafe {
        if h == dd::game_hwnd() && !h.is_null() {
            let (w, ht) = dd::screen_size();
            *r = RECT { left: 0, top: 0, right: w, bottom: ht };
            return 1;
        }
        let res = GetWindowRect(h, r);
        let o = origin();
        (*r).left -= o.x;
        (*r).right -= o.x;
        (*r).top -= o.y;
        (*r).bottom -= o.y;
        res
    }
}

unsafe extern "system" fn get_system_metrics(i: i32) -> i32 {
    let (w, h) = dd::screen_size();
    match i {
        0 => w, // SM_CXSCREEN
        1 => h, // SM_CYSCREEN
        _ => unsafe { GetSystemMetrics(i) },
    }
}

unsafe extern "system" fn get_message_pos() -> u32 {
    let v = unsafe { GetMessagePos() };
    let o = origin();
    let x = (v & 0xffff) as i16 as i32 - o.x;
    let y = (v >> 16) as i16 as i32 - o.y;
    (x as u16 as u32) | ((y as u16 as u32) << 16)
}

unsafe extern "system" fn window_from_point(p: POINT) -> HWND {
    let o = origin();
    unsafe { WindowFromPoint(POINT { x: p.x + o.x, y: p.y + o.y }) }
}

unsafe extern "system" fn move_window(h: HWND, x: i32, y: i32, w: i32, ht: i32, repaint: i32) -> i32 {
    if h == dd::game_hwnd() && !h.is_null() {
        return 1; // our window keeps its place and size
    }
    unsafe { MoveWindow(h, x, y, w, ht, repaint) }
}

unsafe extern "system" fn set_window_pos(h: HWND, after: HWND, x: i32, y: i32, w: i32, ht: i32, flags: u32) -> i32 {
    if h == dd::game_hwnd() && !h.is_null() {
        return unsafe { SetWindowPos(h, after, x, y, w, ht, flags | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER) };
    }
    unsafe { SetWindowPos(h, after, x, y, w, ht, flags) }
}

/// The game opens some screens (the scouting map, for one) as full-screen popup
/// windows at screen position 0,0. In a window that is the desktop's top-left corner,
/// away from the game. Such a popup owned by the game window becomes a child of it
/// instead: child coordinates are relative to our client area, which is exactly the
/// virtual screen, and the frame we draw into the game window shows through it.
unsafe extern "system" fn create_window_ex(
    ex: u32, class: *const u8, name: *const u8, mut style: u32, x: i32, y: i32, w: i32, h: i32,
    parent: HWND, menu: *mut c_void, inst: *mut c_void, param: *const c_void,
) -> HWND {
    const WS_POPUP: u32 = 0x8000_0000;
    const WS_CHILD: u32 = 0x4000_0000;
    let main = dd::game_hwnd();
    if !main.is_null() && parent == main && style & WS_POPUP != 0 && style & WS_CHILD == 0 {
        style = (style & !WS_POPUP) | WS_CHILD;
        log::line(&format!("popup window at {x},{y} {w}x{h} -> child of the game window"));
    }
    unsafe { CreateWindowExA(ex, class, name, style, x, y, w, h, parent, menu as _, inst as _, param) }
}

pub static MAIN_TID:std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Debug aid (DH_SAMPLE=1): log where the main thread is, once a second.
unsafe fn sample_main_thread() {
    use windows_sys::Win32::System::Diagnostics::Debug::{GetThreadContext, CONTEXT, CONTEXT_FULL_X86};
    use windows_sys::Win32::System::Threading::{OpenThread, ResumeThread, SuspendThread, THREAD_ALL_ACCESS};
    unsafe {
        let tid = MAIN_TID.load(std::sync::atomic::Ordering::Relaxed);
        let h = OpenThread(THREAD_ALL_ACCESS, 0, tid);
        if h.is_null() {
            return;
        }
        SuspendThread(h);
        let mut c: CONTEXT = core::mem::zeroed();
        c.ContextFlags = CONTEXT_FULL_X86;
        if GetThreadContext(h, &mut c) != 0 {
            let sp = c.Esp as *const u32;
            let stack: Vec<String> = (0..24).map(|i| format!("{:x}", *sp.add(i))).collect();
            log::line(&format!("main thread eip {:#x} esp {:#x} stack {}", c.Eip, c.Esp, stack.join(" ")));
        }
        ResumeThread(h);
        windows_sys::Win32::Foundation::CloseHandle(h);
    }
}

pub fn start_watchdog() {
    let sample = std::env::var("DH_SAMPLE").is_ok_and(|v| v == "1");
    let autoquit: Option<u64> = std::env::var("DH_AUTOQUIT").ok().and_then(|v| v.parse().ok());
    if let Some(s) = autoquit {
        log::line(&format!("DH_AUTOQUIT: the game will close itself after {s} s"));
    }
    let start = std::time::Instant::now();
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_millis(10));
        if dd::windowed() {
            dd::tick();
        }
        unsafe {
            if sample && start.elapsed().as_millis() % 1000 < 10 && start.elapsed().as_secs() >= 3 {
                sample_main_thread();
            }
            if autoquit.is_some_and(|s| start.elapsed().as_secs() >= s) {
                log::line("DH_AUTOQUIT: time is up, quitting");
                ClipCursor(core::ptr::null());
                TerminateProcess(GetCurrentProcess(), 0);
            }
            let down = |k: u16| GetAsyncKeyState(k as i32) as u16 & 0x8000 != 0;
            if down(VK_CONTROL) && down(VK_SHIFT) && down(VK_F12) {
                log::line("Ctrl+Shift+F12: quitting");
                ClipCursor(core::ptr::null());
                TerminateProcess(GetCurrentProcess(), 0);
            }
            let h = dd::game_hwnd();
            if dd::windowed() && !h.is_null() && GetForegroundWindow() != h {
                ClipCursor(core::ptr::null());
            }
        }
    });
}
