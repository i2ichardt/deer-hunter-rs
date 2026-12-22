//! The game's window: any size, maximized, or filling the screen.
//!
//! The game made it a 640x480 popup for an exclusive fullscreen mode. It gets a title bar
//! and edges to drag here, or covers the monitor without either (Alt+Enter or F9 switch
//! at any time). What is shown in it is up to view.rs.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering};

use windows_sys::Win32::Foundation::{HWND, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::{RedrawWindow, RDW_ALLCHILDREN, RDW_VALIDATE, GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTOPRIMARY};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::view::{GH, GW};

const WINDOWED: u32 = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX | WS_THICKFRAME | WS_VISIBLE;

/// The window that was set up, and the game's own procedure for it.
static DONE: AtomicUsize = AtomicUsize::new(0);
static GAME_PROC: AtomicUsize = AtomicUsize::new(0);
static FULL: AtomicBool = AtomicBool::new(false);
/// Where the window was before it filled the screen.
static BEFORE: Mutex<Option<WINDOWPLACEMENT>> = Mutex::new(None);
/// Whether the game was the active app at the last look (2: not known).
static ACTIVE: AtomicU8 = AtomicU8::new(2);

/// How much larger the window is than its client area.
fn frame() -> (i32, i32) {
    let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    unsafe { AdjustWindowRectEx(&mut r, WINDOWED, 0, WS_EX_APPWINDOW) };
    (r.right - r.left, r.bottom - r.top)
}

/// The monitor the window is on: all of it, and the part without the taskbar.
fn monitor(hwnd: HWND) -> (RECT, RECT) {
    unsafe {
        let mut m: MONITORINFO = core::mem::zeroed();
        m.cbSize = core::mem::size_of::<MONITORINFO>() as u32;
        GetMonitorInfoW(MonitorFromWindow(hwnd, if hwnd.is_null() { MONITOR_DEFAULTTOPRIMARY } else { MONITOR_DEFAULTTONEAREST }), &mut m);
        (m.rcMonitor, m.rcWork)
    }
}

/// The largest client area of the game's shape that fits the screen with a title bar.
pub fn largest() -> (i32, i32) {
    let (_, work) = monitor(crate::fake::game_hwnd());
    let (fw, fh) = frame();
    let (w, h) = (work.right - work.left - fw, work.bottom - work.top - fh);
    let w = w.min(h * GW / GH).max(GW);
    (w, w * GH / GW)
}

/// The size of the picture in fullscreen.
pub fn full_size() -> (i32, i32) {
    let (m, _) = monitor(crate::fake::game_hwnd());
    let w = (m.right - m.left).min((m.bottom - m.top) * GW / GH);
    (w, w * GH / GW)
}

/// The game set its display mode: the window becomes ours, once.
pub unsafe fn setup(hwnd: HWND) {
    if DONE.swap(hwnd as usize, Ordering::Relaxed) == hwnd as usize {
        return; // it keeps the place and size the player gave it
    }
    unsafe {
        GAME_PROC.store(SetWindowLongA(hwnd, GWL_WNDPROC, proc as *const () as usize as i32) as usize, Ordering::Relaxed);
        SetWindowLongA(hwnd, GWL_EXSTYLE, WS_EX_APPWINDOW as i32);
        // Not every window in it is to paint itself again for each new size.
        let st = GetClassLongA(hwnd, GCL_STYLE);
        SetClassLongA(hwnd, GCL_STYLE, (st & !(CS_HREDRAW | CS_VREDRAW)) as i32);
    }
    set_fullscreen(crate::settings::fullscreen());
}

/// Fills the screen, or goes back to a window. Main thread only.
pub fn set_fullscreen(on: bool) {
    let hwnd = crate::fake::game_hwnd();
    if hwnd.is_null() {
        return;
    }
    FULL.store(on, Ordering::Relaxed);
    unsafe {
        let mut wp: WINDOWPLACEMENT = core::mem::zeroed();
        wp.length = core::mem::size_of::<WINDOWPLACEMENT>() as u32;
        if on {
            if GetWindowLongA(hwnd, GWL_STYLE) as u32 & WS_CAPTION == WS_CAPTION && GetWindowPlacement(hwnd, &mut wp) != 0 {
                *BEFORE.lock().unwrap() = Some(wp);
            }
            let (m, _) = monitor(hwnd);
            SetWindowLongA(hwnd, GWL_STYLE, (WS_POPUP | WS_VISIBLE) as i32);
            place(hwnd, HWND_TOP, m);
        } else {
            SetWindowLongA(hwnd, GWL_STYLE, WINDOWED as i32);
            let before = BEFORE.lock().unwrap().take();
            if let Some(wp) = before {
                SetWindowPlacement(hwnd, &wp);
                SetWindowPos(hwnd, HWND_NOTOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_FRAMECHANGED);
            } else {
                resize_client(crate::settings::window_size());
            }
        }
    }
    ACTIVE.store(2, Ordering::Relaxed);
    zorder(hwnd);
}

/// Gives the window a client area of this size, in the middle of its screen.
pub fn resize_client((w, h): (i32, i32)) {
    let hwnd = crate::fake::game_hwnd();
    if hwnd.is_null() || FULL.load(Ordering::Relaxed) {
        return;
    }
    unsafe {
        if IsZoomed(hwnd) != 0 {
            ShowWindow(hwnd, SW_RESTORE);
        }
        let (_, a) = monitor(hwnd);
        let (fw, fh) = frame();
        let (w, h) = ((w + fw).min(a.right - a.left), (h + fh).min(a.bottom - a.top));
        let (x, y) = (a.left + (a.right - a.left - w) / 2, a.top + (a.bottom - a.top - h) / 2);
        place(hwnd, HWND_NOTOPMOST, RECT { left: x, top: y, right: x + w, bottom: y + h });
    }
}

/// Moves the window to `r` on the screen. A minimized one (the game minimizes itself when
/// another window comes to the front, also while it starts) goes there when it comes back.
unsafe fn place(hwnd: HWND, after: HWND, r: RECT) {
    unsafe {
        if IsIconic(hwnd) != 0 {
            let mut wp: WINDOWPLACEMENT = core::mem::zeroed();
            wp.length = core::mem::size_of::<WINDOWPLACEMENT>() as u32;
            GetWindowPlacement(hwnd, &mut wp);
            // Counted from the corner of the part without the taskbar.
            let (m, work) = monitor(hwnd);
            let (dx, dy) = (work.left - m.left, work.top - m.top);
            wp.rcNormalPosition = RECT { left: r.left - dx, top: r.top - dy, right: r.right - dx, bottom: r.bottom - dy };
            wp.showCmd = SW_SHOWMINNOACTIVE as u32;
            SetWindowPlacement(hwnd, &wp);
            return;
        }
        SetWindowPos(hwnd, after, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_FRAMECHANGED | SWP_SHOWWINDOW);
    }
}

/// Fullscreen: while the game is the active app it sits on top (over the taskbar);
/// otherwise it lets other windows over it. Main thread only.
pub fn zorder(hwnd: HWND) {
    if hwnd.is_null() || !crate::fake::is_main_thread() || !FULL.load(Ordering::Relaxed) {
        return;
    }
    unsafe {
        let mut pid = 0u32;
        GetWindowThreadProcessId(GetForegroundWindow(), &mut pid);
        let active = pid == windows_sys::Win32::System::Threading::GetCurrentProcessId();
        if ACTIVE.swap(active as u8, Ordering::Relaxed) != active as u8 {
            let after = if active { HWND_TOPMOST } else { HWND_NOTOPMOST };
            SetWindowPos(hwnd, after, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        }
    }
}

/// Dragging an edge keeps the game's shape: the other side follows.
unsafe fn keep_shape(edge: u32, r: &mut RECT) {
    let (fw, fh) = frame();
    let (mut w, mut h) = ((r.right - r.left - fw).max(GW), (r.bottom - r.top - fh).max(GH));
    if matches!(edge, WMSZ_TOP | WMSZ_BOTTOM) {
        w = h * GW / GH;
    } else {
        h = w * GH / GW;
    }
    if matches!(edge, WMSZ_LEFT | WMSZ_TOPLEFT | WMSZ_BOTTOMLEFT) {
        r.left = r.right - w - fw;
    } else {
        r.right = r.left + w + fw;
    }
    if matches!(edge, WMSZ_TOP | WMSZ_TOPLEFT | WMSZ_TOPRIGHT) {
        r.top = r.bottom - h - fh;
    } else {
        r.bottom = r.top + h + fh;
    }
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, w: usize, l: isize) -> isize {
    let game = |msg, w, l| unsafe {
        let f: WNDPROC = core::mem::transmute(GAME_PROC.load(Ordering::Relaxed));
        CallWindowProcA(f, hwnd, msg, w, l)
    };
    unsafe {
        match msg {
            WM_SIZING => {
                keep_shape(w as u32, &mut *(l as *mut RECT));
                return 1;
            }
            WM_GETMINMAXINFO => {
                let r = game(msg, w, l);
                if !FULL.load(Ordering::Relaxed) {
                    // Any smaller, and the cursor could not point at every game pixel.
                    let (fw, fh) = frame();
                    (*(l as *mut MINMAXINFO)).ptMinTrackSize = POINT { x: GW + fw, y: GH + fh };
                }
                return r;
            }
            WM_SIZE if w as u32 != SIZE_MINIMIZED => {
                let r = game(msg, w, l);
                crate::fake::resized();
                crate::input::clip_again();
                return r;
            }
            WM_EXITSIZEMOVE => {
                let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                if IsZoomed(hwnd) == 0 && !FULL.load(Ordering::Relaxed) && GetClientRect(hwnd, &mut r) != 0 {
                    crate::settings::set_window_size(r.right, r.bottom);
                }
            }
            WM_WINDOWPOSCHANGED => {
                let r = game(msg, w, l);
                if (*(l as *const WINDOWPOS)).flags & (SWP_NOSIZE | SWP_FRAMECHANGED) != SWP_NOSIZE {
                    // The game's panels did not change, and one that paints itself loads the
                    // saved name again: what was typed in the name box would be lost.
                    RedrawWindow(hwnd, core::ptr::null(), core::ptr::null_mut(), RDW_VALIDATE | RDW_ALLCHILDREN);
                }
                return r;
            }
            // Part of the picture was lost.
            WM_PAINT => crate::fake::uncovered(),
            _ => {}
        }
    }
    game(msg, w, l)
}
