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
    ClipCursor, GetWindow, IsWindowVisible, GW_CHILD, GW_HWNDNEXT, CreateWindowExA, ShowWindow, SW_SHOWNA, GetCursorPos, GetMessageA, IsChild, PeekMessageA, GetForegroundWindow, GetMessagePos, GetSystemMetrics, GetWindowRect,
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
    unsafe { crate::colors::install_iat() };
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

/// Physical screen point -> the game's client coordinates. The game itself and its child
/// windows keep working in 640x480 coordinates, whatever size the picture has (view.rs);
/// only the physical mouse position is converted, here and in the message hooks below.
/// Over the black beside the picture the mouse counts as being at the picture's edge.
fn to_game(p: POINT) -> POINT {
    let (o, v) = (origin(), crate::view::view());
    let c = POINT { x: p.x - o.x, y: p.y - o.y };
    let g = v.to_game(c);
    // The black is as wide on both sides.
    let inside = c.x >= 0 && c.y >= 0 && c.x < v.w + 2 * v.x + 1 && c.y < v.h + 2 * v.y + 1;
    if inside { at_edge(g) } else { g }
}

/// The nearest point of the game's screen.
fn at_edge(g: POINT) -> POINT {
    POINT { x: g.x.clamp(0, crate::view::GW - 1), y: g.y.clamp(0, crate::view::GH - 1) }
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
/// Where across the hunt view the mouse is while there is scenery beside it, for edge
/// scrolling: counted from the edge of the whole picture near either one, else the middle.
pub fn wide_x() -> Option<i32> {
    let side = crate::sides::width();
    if side == 0 || AIMING.load(std::sync::atomic::Ordering::Relaxed) {
        return None;
    }
    let x = if fake_cursor().is_some() {
        FAKE_X.load(std::sync::atomic::Ordering::Relaxed)
    } else {
        crate::view::cursor_in_game().0
    };
    Some(at_wide_edge(x, side))
}

fn at_wide_edge(x: i32, side: i32) -> i32 {
    const NEAR: i32 = 25;
    if x < NEAR - side {
        (x + side).max(0)
    } else if x >= crate::view::GW + side - NEAR {
        (x - side).min(crate::view::GW - 1)
    } else {
        crate::view::GW / 2
    }
}

/// The posted mouse message's place, not kept inside the view.
static FAKE_X: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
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
    // Tests: the real cursor is left alone, and its moves do not swallow the posted ones.
    if fake_cursor().is_some() {
        return 1;
    }
    let (o, v) = (origin(), crate::view::view());
    let c = v.to_client(x, y);
    let middle = POINT { x: o.x + c.x, y: o.y + c.y };
    let mut to = middle;
    let mut aim = AIM.lock().unwrap();
    unsafe {
        // What the mouse moved since the game's last aiming move stays for the next one.
        let mut now = POINT { x: 0, y: 0 };
        if let (Some((at, rest)), true) = (aim.taken.take(), GetCursorPos(&mut now) != 0) {
            to.x += now.x - at.0;
            to.y += now.y - at.1;
            aim.rest = rest;
        }
        aim.middle = AIMING.load(std::sync::atomic::Ordering::Relaxed).then_some((middle.x, middle.y, x, y));
        SetCursorPos(to.x, to.y)
    }
}

/// Aiming: the game turns by the cursor's distance from the view's middle and puts the
/// cursor back there. In the original a pixel of the mouse was a pixel of the game. It stays
/// so at every window size: the same hand movement turns the gun equally far.
struct Aim {
    /// Where the cursor counts from, on the screen and in the game.
    middle: Option<(i32, i32, i32, i32)>,
    /// Movement not given to the game yet (more than fits in the picture).
    rest: (i32, i32),
    /// The cursor in the move the game got last, and the rest once it used that move.
    taken: Option<((i32, i32), (i32, i32))>,
}

static AIM: std::sync::Mutex<Aim> = std::sync::Mutex::new(Aim { middle: None, rest: (0, 0), taken: None });

impl Aim {
    /// The game pixel an aiming move with the cursor at `p` goes to.
    fn target(&mut self, p: POINT) -> Option<POINT> {
        let Some((mx, my, gx, gy)) = self.middle else {
            self.taken = Some(((p.x, p.y), (0, 0)));
            return None;
        };
        let (wx, wy) = (gx + p.x - mx + self.rest.0, gy + p.y - my + self.rest.1);
        let g = at_edge(POINT { x: wx, y: wy });
        self.taken = Some(((p.x, p.y), (wx - g.x, wy - g.y)));
        Some(g)
    }
}

/// The game keeps the cursor inside the view while a gun or the binoculars are up.
static AIMING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The rectangle it asked for, in game pixels.
static CLIP: std::sync::Mutex<Option<[i32; 4]>> = std::sync::Mutex::new(None);

unsafe extern "system" fn clip_cursor(r: *const RECT) -> i32 {
    if AIMING.swap(!r.is_null(), std::sync::atomic::Ordering::Relaxed) == r.is_null() {
        *AIM.lock().unwrap() = Aim { middle: None, rest: (0, 0), taken: None };
    }
    *CLIP.lock().unwrap() = unsafe { r.as_ref() }.map(|r| [r.left, r.top, r.right, r.bottom]);
    clip_again()
}

/// Keeps the cursor where the game wants it, also after the window has a new size.
pub fn clip_again() -> i32 {
    let clip = *CLIP.lock().unwrap();
    unsafe {
        match clip {
            Some([left, top, right, bottom]) if GetForegroundWindow() == dd::game_hwnd() => {
                let (o, r) = (origin(), crate::view::view().rect(&RECT { left, top, right, bottom }));
                ClipCursor(&RECT { left: r.left + o.x, top: r.top + o.y, right: r.right + o.x, bottom: r.bottom + o.y })
            }
            _ => ClipCursor(core::ptr::null()),
        }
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

/// Mouse messages arrive for whatever real window is under the
/// physical cursor. Send each one to the game window that is under the cursor in game
/// coordinates instead (or to the window that has the mouse captured), with matching
/// coordinates.
unsafe fn remap_mouse(m: *mut Msg) {
    const WM_MOUSEFIRST: u32 = 0x200;
    const WM_MOUSELAST: u32 = 0x209; // up to WM_MBUTTONDBLCLK; the wheel uses screen coordinates
    unsafe {
        let msg = &mut *m;
        let main = dd::game_hwnd();
        if main.is_null() || !(WM_MOUSEFIRST..=WM_MOUSELAST).contains(&msg.message) {
            return;
        }
        let o = origin();
        // Where the mouse physically is: lParam in the receiving window's client area
        // (msg.pt would do for real input, but not for posted messages).
        let mut phys = POINT { x: (msg.lparam & 0xffff) as i16 as i32, y: ((msg.lparam >> 16) & 0xffff) as i16 as i32 };
        ClientToScreen(msg.hwnd, &mut phys);
        let client = POINT { x: phys.x - o.x, y: phys.y - o.y };
        let view = crate::view::view();
        let raw = view.to_game(client);
        let g = at_edge(raw);
        if (g.x, g.y) != (raw.x, raw.y) && !matches!(msg.message, 0x200 | 0x202 | 0x205 | 0x208) {
            msg.message = 0; // a click on the black beside the picture
            return;
        }
        FAKE_X.store(raw.x, std::sync::atomic::Ordering::Relaxed);
        FAKE_POS.store(((g.x as u32 as u64) << 32) | g.y as u32 as u64, std::sync::atomic::Ordering::Relaxed);
        let screen = POINT { x: g.x + o.x, y: g.y + o.y };
        if dd::menu_kept() {
            let k = dd::scale() as i32;
            let f = view.to_frame(client, k);
            match crate::name_box::mouse(msg.message, msg.wparam, f.x, f.y, k) {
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
            // the name box has an empty one (see fake.rs).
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
        // Alt+Enter: fullscreen or a window.
        if matches!(msg.message, 0x104..=0x106) && msg.wparam == 0x0d {
            if removed && msg.message == 0x104 && first_press {
                crate::settings::toggle_fullscreen();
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
                        let (x, y) = crate::view::cursor_in_game();
                        crate::debug_menu::click(x, y);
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
                    let (x, y) = crate::view::cursor_in_game();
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
                let v = crate::view::view();
                if let Some(g) = AIM.lock().unwrap().target(p) {
                    let (o, c) = (origin(), v.to_client(g.x, g.y));
                    p = POINT { x: o.x + c.x, y: o.y + c.y };
                }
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

/// The main window's client area can have any size; the game must keep seeing 640x480 (it centres dialogs with it).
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
    // The name box with a texture pack: name_box.rs draws it. The control itself is hidden
    // before it first shows, or it paints a small box at its unscaled place for a moment.
    const WS_VISIBLE: u32 = 0x1000_0000;
    let edit = class as usize > 0xffff && unsafe { core::ffi::CStr::from_ptr(class as _) }.to_bytes().eq_ignore_ascii_case(b"edit");
    let hide = edit && style & WS_VISIBLE != 0 && style & WS_CHILD != 0 && crate::art::pack_dir().is_some();
    if hide {
        style &= !WS_VISIBLE;
    }
    unsafe {
        let made = CreateWindowExA(ex, class, name, style, x, y, w, h, parent, menu as _, inst as _, param);
        if hide && !made.is_null() {
            dd::hide_control(made);
            ShowWindow(made, SW_SHOWNA);
        }
        made
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wide_picture_scrolls_at_its_own_edges() {
        // At the edge of the whole picture as at the view's in the original, nowhere else.
        assert_eq!(at_wide_edge(-107, 107), 0);
        assert_eq!(at_wide_edge(-83, 107), 24);
        assert_eq!(at_wide_edge(746, 107), 639);
        assert_eq!(at_wide_edge(722, 107), 615);
        for x in [-82, -1, 0, 24, 320, 639, 721] {
            assert_eq!(at_wide_edge(x, 107), 320);
        }
    }

    /// The same hand movement turns the gun equally far at every size, both ways.
    #[test]
    fn aiming_same_at_every_size() {
        for (w, h) in [(640, 480), (1000, 750), (1440, 1080), (2880, 2160)] {
            let v = crate::view::View { x: 0, y: 0, w, h };
            let c = v.to_client(320, 210);
            let mut aim = Aim { middle: Some((c.x, c.y, 320, 210)), rest: (0, 0), taken: None };
            for (step, n) in [(1, 120), (-1, 120), (3, 40), (-3, 40), (9, 14), (-9, 14)] {
                let mut turned = 0;
                for _ in 0..n {
                    let g = aim.target(POINT { x: c.x + step, y: c.y }).unwrap();
                    aim.rest = aim.taken.take().unwrap().1;
                    // As the game reads it from the message.
                    turned += v.to_game(v.to_client(g.x, g.y)).x - 320;
                }
                assert_eq!(turned, step * n, "{w}");
            }
            // More than fits in the picture at once comes with the next moves.
            let mut turned = aim.target(POINT { x: c.x + 700, y: c.y }).unwrap().x - 320;
            while aim.rest.0 != 0 || aim.taken.is_some() {
                aim.rest = aim.taken.take().unwrap().1;
                if aim.rest.0 != 0 {
                    turned += aim.target(POINT { x: c.x, y: c.y }).unwrap().x - 320;
                }
            }
            assert_eq!(turned, 700);
        }
    }
}
