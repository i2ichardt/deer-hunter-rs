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
    ClipCursor, GetWindow, IsWindowVisible, GW_CHILD, GW_HWNDNEXT, CreateWindowExA, GetCursorPos, GetMessageA, IsChild, PeekMessageA, GetForegroundWindow, GetMessagePos, GetSystemMetrics, GetWindowRect,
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
const IAT_GETMESSAGEA: u32 = 0x00453a20;
const IAT_GETCLIENTRECT: u32 = 0x00453a0c;
const IAT_PEEKMESSAGEA: u32 = 0x00453a1c;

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
        patch_iat(IAT_GETMESSAGEA, get_message as *const () as usize);
        patch_iat(IAT_GETCLIENTRECT, get_client_rect as *const () as usize);
        patch_iat(IAT_PEEKMESSAGEA, peek_message as *const () as usize);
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

/// Display scale: the window shows the game k times larger (DH_SCALE). The game itself
/// and its child windows keep working in 640x480 coordinates; only the physical mouse
/// position is scaled, here and in the message hooks below.
fn k() -> i32 {
    dd::scale() as i32
}

/// Physical screen point -> the game's client coordinates.
fn to_game(p: POINT) -> POINT {
    let o = origin();
    POINT { x: (p.x - o.x).div_euclid(k()), y: (p.y - o.y).div_euclid(k()) }
}

/// Tests (DH_FAKE_CURSOR=1): the game sees the mouse where the last posted mouse message
/// put it, not the real cursor, so a test can run while someone uses the PC.
fn fake_cursor() -> Option<POINT> {
    static ON: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var("DH_FAKE_CURSOR").is_ok_and(|v| v == "1"));
    if !*ON {
        return None;
    }
    let v = FAKE_POS.load(std::sync::atomic::Ordering::Relaxed);
    (v != u64::MAX).then(|| POINT { x: (v >> 32) as i32, y: v as u32 as i32 })
}
static FAKE_POS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(u64::MAX);

unsafe extern "system" fn get_cursor_pos(p: *mut POINT) -> i32 {
    unsafe {
        if let (Some(f), false) = (fake_cursor(), p.is_null()) {
            *p = f;
            return 1;
        }
        let r = GetCursorPos(p);
        if r != 0 && !dd::game_hwnd().is_null() {
            *p = to_game(*p);
        }
        r
    }
}

unsafe extern "system" fn set_cursor_pos(x: i32, y: i32) -> i32 {
    let o = origin();
    unsafe { SetCursorPos(x * k() + o.x + k() / 2, y * k() + o.y + k() / 2) }
}

/// The game keeps the cursor inside the view while a gun or the binoculars are up.
static AIMING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

unsafe extern "system" fn clip_cursor(r: *const RECT) -> i32 {
    AIMING.store(!r.is_null(), std::sync::atomic::Ordering::Relaxed);
    unsafe {
        if r.is_null() || GetForegroundWindow() != dd::game_hwnd() {
            return ClipCursor(core::ptr::null());
        }
        let (o, k) = (origin(), k());
        let t = RECT { left: (*r).left * k + o.x, top: (*r).top * k + o.y, right: (*r).right * k + o.x, bottom: (*r).bottom * k + o.y };
        ClipCursor(&t)
    }
}

#[repr(C)]
struct Msg {
    hwnd: HWND,
    message: u32,
    wparam: usize,
    lparam: isize,
    time: u32,
    pt: POINT,
}

/// In a scaled window, mouse messages arrive for whatever real window is under the
/// physical cursor. Send each one to the game window that is under the cursor in game
/// coordinates instead (or to the window that has the mouse captured), with matching
/// coordinates.
unsafe fn remap_mouse(m: *mut Msg) {
    const WM_MOUSEFIRST: u32 = 0x200;
    const WM_MOUSELAST: u32 = 0x209; // up to WM_MBUTTONDBLCLK; the wheel uses screen coordinates
    unsafe {
        let msg = &mut *m;
        let main = dd::game_hwnd();
        if k() == 1 || main.is_null() || !(WM_MOUSEFIRST..=WM_MOUSELAST).contains(&msg.message) {
            return;
        }
        let o = origin();
        // Where the mouse physically is: lParam in the receiving window's client area
        // (msg.pt would do for real input, but not for posted messages).
        let mut phys = POINT { x: (msg.lparam & 0xffff) as i16 as i32, y: ((msg.lparam >> 16) & 0xffff) as i16 as i32 };
        ClientToScreen(msg.hwnd, &mut phys);
        let g = to_game(phys);
        FAKE_POS.store(((g.x as u32 as u64) << 32) | g.y as u32 as u64, std::sync::atomic::Ordering::Relaxed);
        let screen = POINT { x: g.x + o.x, y: g.y + o.y };
        if dd::menu_kept() {
            match crate::name_box::mouse(msg.message, msg.wparam, phys.x - o.x, phys.y - o.y, k()) {
                crate::name_box::Mouse::Pass => {}
                crate::name_box::Mouse::Taken => {
                    msg.message = 0;
                    return;
                }
                crate::name_box::Mouse::Panel(w) => {
                    let mut c = screen;
                    ScreenToClient(w, &mut c);
                    msg.hwnd = w;
                    msg.lparam = ((c.y as u16 as u32) << 16 | c.x as u16 as u32) as isize;
                    msg.pt = screen;
                    return;
                }
            }
        }
        let cap = windows_sys::Win32::UI::Input::KeyboardAndMouse::GetCapture();
        let target = if !cap.is_null() && (cap == main || IsChild(main, cap) != 0) {
            cap
        } else {
            // Deepest visible game window under the point.
            // By rectangle, not ChildWindowFromPointEx: that honours window regions, and
            // the name box has an empty one in a scaled window (see fake.rs).
            let mut w = main;
            'down: loop {
                let mut child = GetWindow(w, GW_CHILD);
                while !child.is_null() {
                    let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                    GetWindowRect(child, &mut r);
                    let inside = screen.x >= r.left && screen.x < r.right && screen.y >= r.top && screen.y < r.bottom;
                    if inside && IsWindowVisible(child) != 0 && windows_sys::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled(child) != 0 {
                        w = child;
                        continue 'down;
                    }
                    child = GetWindow(child, GW_HWNDNEXT);
                }
                break;
            }
            w
        };
        let mut c = screen;
        ScreenToClient(target, &mut c);
        msg.hwnd = target;
        msg.lparam = ((c.y as u16 as u32) << 16 | c.x as u16 as u32) as isize;
        msg.pt = screen;
        if msg.message == 0x201 && std::env::var("DH_TRACE").is_ok_and(|v| v == "1") {
            log::line(&format!("mouse down at game {},{} -> window {:?} ({},{})", g.x, g.y, target, c.x, c.y));
        }
    }
}

/// F9 shows the settings overlay. While it shows, keys and the mouse go to it and the game
/// gets WM_NULL instead. `removed`: the message is being taken off the queue (act on it
/// only then, so a peeked message is not handled twice).
unsafe fn overlay_filter(m: *mut Msg, removed: bool) {
    unsafe {
        let msg = &mut *m;
        let first_press = msg.lparam & (1 << 30) == 0;
        if msg.message == 0x100 && msg.wparam == 0x78 {
            if removed && first_press {
                crate::settings::toggle();
            }
            msg.message = 0;
            return;
        }
        // F10 (a system key): the deer debug menu.
        if (msg.message == 0x100 || msg.message == 0x104) && msg.wparam == 0x79 && !crate::settings::overlay_open() {
            if removed && first_press {
                crate::debug_menu::toggle();
            }
            msg.message = 0;
            return;
        }
        if (msg.message == 0x101 || msg.message == 0x105) && msg.wparam == 0x79 {
            msg.message = 0;
            return;
        }
        if !crate::settings::overlay_open() && crate::debug_menu::open() {
            match msg.message {
                0x100 | 0x104 => {
                    if removed {
                        crate::debug_menu::key(msg.wparam as u32);
                    }
                    msg.message = 0;
                }
                0x101 | 0x102 | 0x105 | 0x106 => msg.message = 0,
                0x200..=0x20e => {
                    if removed && (msg.message == 0x201 || msg.message == 0x203) {
                        let mut p = POINT { x: 0, y: 0 };
                        GetCursorPos(&mut p);
                        ScreenToClient(dd::game_hwnd(), &mut p);
                        let k = dd::scale() as i32;
                        crate::debug_menu::click(p.x.div_euclid(k), p.y.div_euclid(k));
                    }
                    if removed && msg.message == 0x200 {
                        crate::fake::redraw();
                    }
                    msg.message = 0;
                }
                _ => {}
            }
            return;
        }
        if !crate::settings::overlay_open() {
            return;
        }
        match msg.message {
            0x100 | 0x104 => {
                if removed {
                    crate::settings::key(msg.wparam as u32);
                }
                msg.message = 0;
            }
            0x101 | 0x102 | 0x105 | 0x106 => msg.message = 0,
            0x200..=0x20e => {
                if removed {
                    // The real cursor, in game pixels.
                    let mut p = POINT { x: 0, y: 0 };
                    GetCursorPos(&mut p);
                    ScreenToClient(dd::game_hwnd(), &mut p);
                    let k = dd::scale() as i32;
                    let (x, y) = (p.x.div_euclid(k), p.y.div_euclid(k));
                    match msg.message {
                        0x200 => crate::settings::hover(x, y),
                        0x201 | 0x203 => crate::settings::click(x, y, 1),
                        0x204 | 0x206 => crate::settings::click(x, y, -1),
                        0x20a => crate::settings::wheel(x, y, (msg.wparam >> 16) as i16 > 0),
                        _ => {}
                    }
                }
                msg.message = 0;
            }
            _ => {}
        }
    }
}

/// Makes a mouse move the game takes off the queue the newest one. Windows merges waiting
/// moves only while no other input lies between them, so any key (a held Shift above all)
/// leaves a row of old moves. The game aims by how far each one is from the view's middle
/// and then puts the cursor back there, so old moves would come late and count twice.
/// The moves up to the next click become one, and while aiming it says where the cursor
/// is now: the distance moved since the last frame, whatever the keyboard does.
unsafe fn latest_move(m: &mut Msg) {
    if m.message != 0x200 {
        return;
    }
    unsafe {
        let mut next: Msg = core::mem::zeroed();
        while PeekMessageA(&mut next as *mut Msg as _, core::ptr::null_mut(), 0x200, 0x20e, 0) != 0 && next.message == 0x200 {
            if PeekMessageA(&mut next as *mut Msg as _, core::ptr::null_mut(), 0x200, 0x200, 1) == 0 {
                break;
            }
            *m = core::mem::replace(&mut next, core::mem::zeroed());
        }
        let aiming = AIMING.load(std::sync::atomic::Ordering::Relaxed);
        if aiming && fake_cursor().is_none() && GetForegroundWindow() == dd::game_hwnd() {
            let mut p = POINT { x: 0, y: 0 };
            if GetCursorPos(&mut p) != 0 {
                m.pt = p;
                ScreenToClient(m.hwnd, &mut p);
                m.lparam = ((p.y as u16 as u32) << 16 | p.x as u16 as u32) as isize;
            }
        }
    }
}

unsafe extern "system" fn get_message(m: *mut Msg, h: HWND, a: u32, b: u32) -> i32 {
    let r = unsafe { GetMessageA(m as _, h, a, b) };
    if r > 0 {
        unsafe { latest_move(&mut *m) };
        unsafe { overlay_filter(m, true) };
        // The main window's own paint message: part of its picture was lost.
        if unsafe { (*m).message == 0x0f && (*m).hwnd == dd::game_hwnd() } {
            dd::menu_uncovered();
        }
        unsafe { remap_mouse(m) };
        dd::overlay_controls();
        dd::menu_step(false);
    }
    r
}

/// Shift held down (to hold the breath) repeats like any key, about 30 times a second,
/// but the game takes only one message a frame: the mouse would wait behind the repeats
/// and aiming would crawl. The game has no use for them, so they are dropped.
fn shift_repeat(m: &Msg) -> bool {
    matches!(m.message, 0x100 | 0x104) && m.wparam == VK_SHIFT as usize && m.lparam & (1 << 30) != 0
}

unsafe extern "system" fn peek_message(m: *mut Msg, h: HWND, a: u32, b: u32, remove: u32) -> i32 {
    let mut r = unsafe { PeekMessageA(m as _, h, a, b, remove) };
    while r != 0 && unsafe { shift_repeat(&*m) } {
        unsafe {
            if remove & 1 == 0 {
                let mut gone: Msg = core::mem::zeroed();
                PeekMessageA(&mut gone as *mut Msg as _, (*m).hwnd, (*m).message, (*m).message, 1);
            }
            r = PeekMessageA(m as _, h, a, b, remove);
        }
    }
    if r != 0 {
        if remove & 1 != 0 {
            unsafe { latest_move(&mut *m) };
        }
        unsafe { overlay_filter(m, remove & 1 != 0) };
        // Only looked at: get_message acts on it (the name box handles each click once).
        if remove & 1 != 0 || !dd::menu_kept() {
            unsafe { remap_mouse(m) };
        }
    } else if h.is_null() && a == 0 && b == 0 && dd::menu_kept() {
        let waiting = dd::menu_step(true);
        // The panels of the menu ask for messages without a pause, which kept a whole
        // processor core busy. Wait for one, or a moment (the caret blinks, or a drawing
        // is to be shown if no more of it follows).
        if waiting || dh_game::engine::small::screen_state().1 {
            use windows_sys::Win32::UI::WindowsAndMessaging::{MsgWaitForMultipleObjectsEx, MWMO_INPUTAVAILABLE, QS_ALLINPUT};
            let quiet = unsafe { MsgWaitForMultipleObjectsEx(0, core::ptr::null(), 15, QS_ALLINPUT, MWMO_INPUTAVAILABLE) } == 0x102;
            if waiting && quiet {
                dd::menu_step(true);
            }
        }
    }
    r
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

/// In a scaled window the main window's client area is k times the game's screen;
/// the game must keep seeing 640x480 (it centres dialogs with it).
unsafe extern "system" fn get_client_rect(h: HWND, r: *mut RECT) -> i32 {
    unsafe {
        if h == dd::game_hwnd() && !h.is_null() && !r.is_null() {
            let (w, ht) = dd::screen_size();
            *r = RECT { left: 0, top: 0, right: w, bottom: ht };
            return 1;
        }
        windows_sys::Win32::UI::WindowsAndMessaging::GetClientRect(h, r)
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
    if let Some(f) = fake_cursor() {
        return (f.x as u16 as u32) | ((f.y as u16 as u32) << 16);
    }
    let v = unsafe { GetMessagePos() };
    let g = to_game(POINT { x: (v & 0xffff) as i16 as i32, y: (v >> 16) as i16 as i32 });
    let (x, y) = (g.x, g.y);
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
