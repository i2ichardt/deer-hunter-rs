//! The hunter name box of the hunting options, drawn as a modern text field (texture
//! packs, scaled window). The game's own Edit control stays underneath and does the
//! editing (typing, clipboard, selection); its window region is empty, so it never
//! shows. What it holds is drawn here at the window's full resolution: a rounded field,
//! smooth text, a highlighted border while it has the focus, and a caret. The picture is
//! made again only when the text, the selection, the focus or the caret changes.
//!
//! The control lays its text out with its own small font, so clicks are turned into
//! character positions here. Unlike the original, moving the mouse over the box does not
//! take the focus (and select everything), and leaving it does not lose the focus.

use std::sync::Mutex;
use std::time::Instant;

use windows_sys::Win32::Foundation::{HWND, POINT, RECT, SIZE};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetFocus, ReleaseCapture, SetCapture, SetFocus};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const EM_GETSEL: u32 = 0xb0;
const EM_SETSEL: u32 = 0xb1;

/// The field around the control's rectangle, in game pixels: left, top, right, bottom.
const GROW: (i32, i32, i32, i32) = (4, 2, 6, 4);
/// Room between the field's side and the text, the corner radius and the text's size.
const PAD: i32 = 7;
const RADIUS: f32 = 4.0;
const TEXT: i32 = 13;

const FIELD: u32 = 0xfafaf6;
const INK: u32 = 0x22201c;
const HINT: u32 = 0x8c8880;
const BORDER: u32 = 0x8a8070;
const ACCENT: u32 = 0xd9641e;
const SELECTED: u32 = 0xf7cba6;

/// The finished picture: its place in the window's pixels and 0xAARRGGBB, straight alpha.
pub struct Tile {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub px: Vec<u32>,
}

/// What the picture shows.
#[derive(Clone, PartialEq)]
struct Look {
    /// The field in game pixels.
    field: (i32, i32, i32, i32),
    text: Vec<u16>,
    sel: (usize, usize),
    focus: bool,
    caret: bool,
}

struct Box_ {
    edit: usize,
    look: Look,
    /// Where each character ends, in window pixels from the text's start (first is 0).
    ends: Vec<i32>,
    /// How far the text is scrolled to the left.
    scroll: i32,
    /// The end of the selection that moves.
    active: usize,
    /// The caret blinks from here on.
    blink: Instant,
    /// The mouse is selecting, from this character.
    drag: Option<usize>,
    /// Typing belongs to the box until something else is clicked.
    keep: bool,
}

static BOX: Mutex<Option<Box_>> = Mutex::new(None);
static TILE: Mutex<Option<Tile>> = Mutex::new(None);

/// The picture to lay over the frame, if the box is showing.
pub fn tile() -> std::sync::MutexGuard<'static, Option<Tile>> {
    TILE.lock().unwrap()
}

/// The visible Edit control in the game's window.
fn find(main: HWND) -> HWND {
    unsafe extern "system" fn each(child: HWND, l: isize) -> i32 {
        unsafe {
            let mut name = [0u8; 16];
            let n = GetClassNameA(child, name.as_mut_ptr(), name.len() as i32) as usize;
            if name[..n].eq_ignore_ascii_case(b"Edit") && IsWindowVisible(child) != 0 {
                *(l as *mut HWND) = child;
                return 0;
            }
        }
        1
    }
    let mut found: HWND = core::ptr::null_mut();
    unsafe { EnumChildWindows(main, Some(each), &mut found as *mut HWND as isize) };
    found
}

/// Looks at the control and draws the box again if anything changed. Main thread only.
/// Gives the parts of the window (game pixels) that changed.
pub fn sync(main: HWND, k: i32) -> Vec<(i32, i32, i32, i32)> {
    let edit = find(main);
    if edit.is_null() {
        let old = BOX.lock().unwrap().take();
        *TILE.lock().unwrap() = None;
        return old.map(|b| b.look.field).into_iter().collect();
    }
    // No lock is held while the control is asked: its answers run the game's code.
    unsafe {
        let mut last = {
            let g = BOX.lock().unwrap();
            g.as_ref().filter(|b| b.edit == edit as usize).map(|b| (b.look.clone(), b.keep))
        };
        if last.is_none() {
            crate::fake::hide_control(edit);
        }
        // The panel takes the focus when the mouse leaves one of its buttons: give it back.
        if let Some((look, true)) = &last {
            if GetFocus() == GetParent(edit) {
                let sel = look.sel;
                SetFocus(edit);
                SendMessageA(edit, EM_SETSEL, sel.0, sel.1 as isize);
            }
        }
        let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        GetWindowRect(edit, &mut r);
        MapWindowPoints(core::ptr::null_mut(), main, &mut r as *mut RECT as *mut POINT, 2);
        let field = (r.left + GROW.0, r.top - GROW.1, r.right + GROW.2, r.bottom + GROW.3);
        let mut buf = [0u16; 512];
        let n = SendMessageW(edit, WM_GETTEXT, buf.len(), buf.as_mut_ptr() as isize).max(0) as usize;
        let text = buf[..n.min(buf.len())].to_vec();
        let (mut a, mut b) = (0u32, 0u32);
        SendMessageA(edit, EM_GETSEL, &mut a as *mut u32 as usize, &mut b as *mut u32 as isize);
        let sel = ((a as usize).min(text.len()), (b as usize).min(text.len()));
        let focus = GetFocus() == edit;

        let mut g = BOX.lock().unwrap();
        let fresh = last.take().is_none();
        if fresh {
            *g = Some(Box_ {
                edit: edit as usize,
                look: Look { field, text: vec![], sel: (0, 0), focus: false, caret: false },
                ends: vec![0],
                scroll: 0,
                active: 0,
                blink: Instant::now(),
                drag: None,
                keep: false,
            });
        }
        let Some(bx) = g.as_mut() else { return vec![] };
        if bx.look.text != text || bx.look.sel != sel || bx.look.focus != focus {
            bx.blink = Instant::now();
        }
        if bx.look.sel != sel {
            bx.active = if bx.look.sel.1 == sel.1 { sel.0 } else { sel.1 };
        }
        bx.active = bx.active.clamp(sel.0, sel.1);
        bx.keep |= focus;
        let rate = match GetCaretBlinkTime() {
            0 | u32::MAX => u128::MAX, // blinking is switched off
            t => t as u128,
        };
        let caret = focus && sel.0 == sel.1 && (bx.blink.elapsed().as_millis() / rate) % 2 == 0;
        let look = Look { field, text, sel, focus, caret };
        if look == bx.look && !fresh {
            return vec![];
        }
        let old = bx.look.field;
        bx.look = look;
        let t = draw(bx, k);
        drop(g);
        *TILE.lock().unwrap() = Some(t);
        crate::stats::name_box();
        if old == field { vec![field] } else { vec![old, field] }
    }
}

unsafe fn font(k: i32) -> HFONT {
    let face: Vec<u16> = "Segoe UI".encode_utf16().chain([0]).collect();
    // 4: ANTIALIASED_QUALITY, grey levels that can be blended.
    unsafe { CreateFontW(-TEXT * k, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 4, 0, face.as_ptr()) }
}

/// How much of the pixel at (x, y) lies inside a w x h rectangle with round corners.
fn round_rect(x: f32, y: f32, w: f32, h: f32, r: f32) -> f32 {
    let dx = (x - w / 2.0).abs() - (w / 2.0 - r);
    let dy = (y - h / 2.0).abs() - (h / 2.0 - r);
    let d = dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - r;
    (0.5 - d).clamp(0.0, 1.0)
}

fn mix(a: u32, b: u32, t: f32) -> u32 {
    let c = |s: u32| (((a >> s) & 0xff) as f32 * (1.0 - t) + ((b >> s) & 0xff) as f32 * t).round() as u32;
    c(16) << 16 | c(8) << 8 | c(0)
}

/// Lays the text out (ends, scroll) and draws the field.
unsafe fn draw(b: &mut Box_, k: i32) -> Tile {
    let f = b.look.field;
    let (w, h) = ((f.2 - f.0) * k, (f.3 - f.1) * k);
    let (pad, room) = (PAD * k, w - 2 * PAD * k);
    let hint: Vec<u16> = "Hunter name".encode_utf16().collect();
    let empty = b.look.text.is_empty();
    let shown = if empty { &hint } else { &b.look.text };
    // The text's shape: white on black, one channel of it is the coverage.
    let mut cover = vec![0u8; (w * h) as usize];
    unsafe {
        let dc = CreateCompatibleDC(core::ptr::null_mut());
        let mut bi: BITMAPINFO = core::mem::zeroed();
        bi.bmiHeader.biSize = core::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bi.bmiHeader.biWidth = w;
        bi.bmiHeader.biHeight = -h;
        bi.bmiHeader.biPlanes = 1;
        bi.bmiHeader.biBitCount = 32;
        let mut bits: *mut core::ffi::c_void = core::ptr::null_mut();
        let bm = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, core::ptr::null_mut(), 0);
        let fnt = font(k);
        let (ob, of) = (SelectObject(dc, bm as _), SelectObject(dc, fnt as _));
        let mut fit = vec![0i32; shown.len()];
        let mut size = SIZE { cx: 0, cy: 0 };
        GetTextExtentExPointW(dc, shown.as_ptr(), shown.len() as i32, 0, core::ptr::null_mut(), fit.as_mut_ptr(), &mut size);
        b.ends = if empty { vec![0] } else { [0].into_iter().chain(fit).collect() };
        // Keep the moving end of the selection in view, and no gap at the right.
        let at = b.ends[b.active.min(b.ends.len() - 1)];
        let total = *b.ends.last().unwrap();
        b.scroll = b.scroll.clamp((at - room + k).max(0), at.max(0)).min((total - room + k).max(0));
        if !bits.is_null() {
            SetBkMode(dc, TRANSPARENT as _);
            SetTextColor(dc, 0x00ff_ffff);
            TextOutW(dc, pad - b.scroll, (h - size.cy) / 2, shown.as_ptr(), shown.len() as i32);
            GdiFlush();
            let p = core::slice::from_raw_parts(bits as *const u32, (w * h) as usize);
            for (c, v) in cover.iter_mut().zip(p) {
                *c = (v >> 8) as u8;
            }
        }
        SelectObject(dc, ob);
        SelectObject(dc, of);
        DeleteObject(bm as _);
        DeleteObject(fnt as _);
        DeleteDC(dc);
    }
    let at = |i: usize| pad - b.scroll + b.ends[i.min(b.ends.len() - 1)];
    let (s0, s1) = (at(b.look.sel.0), at(b.look.sel.1));
    let line = if b.look.focus { (ACCENT, 1.0 * k as f32) } else { (BORDER, 0.5 * k as f32) };
    let (fw, fh, rad) = (w as f32, h as f32, RADIUS * k as f32);
    let (top, bottom) = (4 * k, h - 4 * k);
    let mut px = Vec::with_capacity((w * h) as usize);
    for y in 0..h {
        for x in 0..w {
            let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
            let mut c = FIELD;
            if x >= pad && x < w - pad + k {
                if x >= s0 && x < s1 && (top..bottom).contains(&y) {
                    c = SELECTED;
                }
                if x < w - pad {
                    c = mix(c, if empty { HINT } else { INK }, cover[(y * w + x) as usize] as f32 / 255.0);
                }
                if b.look.caret && x >= s1 && x < s1 + (k + 1) / 2 && (top..bottom).contains(&y) {
                    c = INK;
                }
            }
            let inner = round_rect(cx - line.1, cy - line.1, fw - 2.0 * line.1, fh - 2.0 * line.1, rad - line.1);
            let outer = round_rect(cx, cy, fw, fh, rad);
            px.push(((outer * 255.0).round() as u32) << 24 | mix(line.0, c, inner));
        }
    }
    Tile { x: f.0 * k, y: f.1 * k, w, h, px }
}

/// The part of a text between spaces around character `i`.
fn word(t: &[u16], i: usize) -> (usize, usize) {
    let sp = |c: &u16| *c == 0x20;
    let i = i.min(t.len());
    let a = t[..i].iter().rposition(sp).map_or(0, |p| p + 1);
    let b = t[i..].iter().position(sp).map_or(t.len(), |p| i + p);
    (a, b)
}

/// What becomes of a mouse message.
pub enum Mouse {
    /// Not the box's business.
    Pass,
    /// Handled here; the game does not get it.
    Taken,
    /// The mouse moves over the field: for the panel behind it, so a lit button goes dark.
    Panel(HWND),
}

/// A mouse message at (x, y), in the window's pixels. Main thread only.
pub fn mouse(msg: u32, buttons: usize, x: i32, y: i32, k: i32) -> Mouse {
    let (edit, inside, drag, i, sel, active, text) = {
        let mut g = BOX.lock().unwrap();
        let Some(b) = g.as_mut() else { return Mouse::Pass };
        let f = b.look.field;
        let inside = x >= f.0 * k && x < f.2 * k && y >= f.1 * k && y < f.3 * k;
        // The gap between two characters nearest to the mouse.
        let tx = x - f.0 * k - PAD * k + b.scroll;
        let i = (0..b.ends.len()).min_by_key(|&i| (b.ends[i] - tx).abs()).unwrap_or(0);
        (b.edit as HWND, inside, b.drag, i, b.look.sel, b.active, b.look.text.clone())
    };
    let set = |f: &mut dyn FnMut(&mut Box_)| {
        if let Some(b) = BOX.lock().unwrap().as_mut() {
            f(b);
        }
    };
    let select = |from: usize, to: usize| unsafe {
        SendMessageA(edit, EM_SETSEL, from.min(to), from.max(to) as isize);
    };
    unsafe {
        if IsWindow(edit) == 0 || IsWindowVisible(edit) == 0 {
            return Mouse::Pass;
        }
        if let Some(from) = drag {
            match msg {
                WM_MOUSEMOVE if buttons & 1 != 0 => {
                    select(from, i);
                    set(&mut |b| b.active = i);
                }
                _ => {
                    set(&mut |b| b.drag = None);
                    ReleaseCapture();
                }
            }
            return Mouse::Taken;
        }
        match msg {
            WM_LBUTTONDOWN | WM_LBUTTONDBLCLK if inside => {
                if GetFocus() != edit {
                    SetFocus(edit); // selects everything, as the game wants it
                }
                if msg == WM_LBUTTONDBLCLK {
                    let (a, b) = word(&text, i);
                    select(a, b);
                } else {
                    // With Shift, on from the other end of the selection.
                    let from = if buttons & 4 == 0 { i } else if active == sel.0 { sel.1 } else { sel.0 };
                    select(from, i);
                    SetCapture(edit);
                    set(&mut |b| {
                        b.drag = Some(from);
                        b.active = i;
                        b.blink = Instant::now();
                    });
                }
                Mouse::Taken
            }
            WM_LBUTTONDOWN => {
                // A click elsewhere: the box lets go of the keyboard.
                set(&mut |b| b.keep = false);
                if GetFocus() == edit {
                    SetFocus(GetParent(edit));
                }
                Mouse::Pass
            }
            WM_MOUSEMOVE if inside && buttons & 1 == 0 => {
                SetCursor(LoadCursorW(core::ptr::null_mut(), IDC_IBEAM));
                Mouse::Panel(GetParent(edit))
            }
            _ if inside && msg != WM_MOUSEMOVE => Mouse::Taken,
            _ => Mouse::Pass,
        }
    }
}
