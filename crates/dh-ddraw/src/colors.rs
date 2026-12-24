//! Keeps the game from changing Windows' colours.
//!
//! The original sets four system-wide colours while it runs (window and highlight, black
//! and white swapped) and puts them back when it quits. When it ends any other way (a
//! crash, the task manager, the F9 restart) they stay changed in every program, and the
//! next start takes them for the user's own. So its `SetSysColors` calls do nothing here,
//! and the one thing that showed the colours, the hunter name box, gets them inside the
//! game only.

use core::ffi::c_void;
use std::sync::Once;

use crate::log;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::Registry::{RegGetValueA, HKEY_CURRENT_USER, RRF_RT_REG_SZ};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const IAT_SETSYSCOLORS: u32 = 0x0045_39d8;
const IAT_DEFWINDOWPROCA: u32 = 0x0045_3a74;

const BLACK: u32 = 0;
const WHITE: u32 = 0xff_ffff;

/// The colours the game sets: index, name in the registry, the game's value.
const GAME: [(SYS_COLOR_INDEX, &core::ffi::CStr, u32); 4] = [
    (COLOR_WINDOW, c"Window", BLACK),
    (COLOR_WINDOWTEXT, c"WindowText", WHITE),
    (COLOR_HIGHLIGHT, c"Hilight", WHITE),
    (COLOR_HIGHLIGHTTEXT, c"HilightText", BLACK),
];

pub unsafe fn install_iat() {
    unsafe {
        crate::input::patch_iat(IAT_SETSYSCOLORS, set_sys_colors as *const () as usize);
        crate::input::patch_iat(IAT_DEFWINDOWPROCA, def_window_proc as *const () as usize);
    }
}

unsafe extern "system" fn set_sys_colors(_n: i32, _which: *const i32, _colors: *const u32) -> i32 {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        log::line("the game's change of the Windows colours is left out");
        repair();
    });
    1
}

/// The name box: white on black.
unsafe extern "system" fn def_window_proc(hwnd: HWND, msg: u32, w: usize, l: isize) -> isize {
    unsafe {
        if msg == WM_CTLCOLOREDIT {
            SetTextColor(w as HDC, WHITE);
            SetBkColor(w as HDC, BLACK);
            return GetStockObject(BLACK_BRUSH) as isize;
        }
        DefWindowProcA(hwnd, msg, w, l)
    }
}

/// Selected text in a picture of the name box (0x00RRGGBB, rows of `w`): Windows' own
/// highlight becomes the game's black on white.
pub fn game_selection(px: &mut [u32], w: usize) {
    let rgb = |i| {
        let c = unsafe { GetSysColor(i) };
        (c & 0xff) << 16 | c & 0xff00 | c >> 16 & 0xff
    };
    selection(px, w, rgb(COLOR_HIGHLIGHT), rgb(COLOR_HIGHLIGHTTEXT));
}

fn selection(px: &mut [u32], w: usize, back: u32, text: u32) {
    // The box itself is black and white: nothing can be told apart.
    if w == 0 || back == BLACK || back == WHITE || back == text {
        return;
    }
    // The part with the highlight's colour.
    let (mut l, mut t, mut r, mut b) = (usize::MAX, usize::MAX, 0, 0);
    for (i, _) in px.iter().enumerate().filter(|(_, p)| **p == back) {
        (l, t, r, b) = (l.min(i % w), t.min(i / w), r.max(i % w + 1), b.max(i / w + 1));
    }
    let ch = |c: u32| [16, 8, 0].map(|s| (c >> s & 0xff) as i32);
    let (from, to) = (ch(back), ch(text));
    let dir: [i32; 3] = core::array::from_fn(|i| to[i] - from[i]);
    let len: i32 = dir.iter().map(|d| d * d).sum();
    for y in t..b {
        for p in &mut px[y * w + l..y * w + r] {
            // How far the pixel is from the background to the text.
            let c = ch(*p);
            let along: i32 = (0..3).map(|i| (c[i] - from[i]) * dir[i]).sum();
            let v = 255 - (along.clamp(0, len) * 255 / len) as u32;
            *p = v << 16 | v << 8 | v;
        }
    }
}

/// An earlier version may have left the game's colours behind. If all four are live and
/// the user's saved ones differ, those are put back.
fn repair() {
    unsafe {
        if GAME.iter().any(|&(i, _, c)| GetSysColor(i) != c) || contrast_theme() {
            return;
        }
        let Some(saved) = GAME.iter().map(|(_, name, _)| saved(name)).collect::<Option<Vec<u32>>>() else { return };
        if saved.iter().zip(&GAME).all(|(s, g)| *s == g.2) {
            return;
        }
        let which = GAME.map(|g| g.0);
        let ok = windows_sys::Win32::Graphics::Gdi::SetSysColors(4, which.as_ptr(), saved.as_ptr());
        log::line(&format!("Windows still had the game's colours: the saved ones are back ({ok})"));
    }
}

/// A colour of the user's Windows settings.
fn saved(name: &core::ffi::CStr) -> Option<u32> {
    let mut buf = [0u8; 32];
    let mut n = buf.len() as u32;
    let r = unsafe {
        RegGetValueA(HKEY_CURRENT_USER, c"Control Panel\\Colors".as_ptr() as _, name.as_ptr() as _, RRF_RT_REG_SZ, core::ptr::null_mut(), buf.as_mut_ptr() as *mut c_void, &mut n)
    };
    if r != 0 {
        return None;
    }
    parse(core::ffi::CStr::from_bytes_until_nul(&buf).ok()?.to_str().ok()?)
}

/// "r g b" as a COLORREF.
fn parse(s: &str) -> Option<u32> {
    let v: Vec<u8> = s.split_whitespace().map(|p| p.parse().ok()).collect::<Option<_>>()?;
    let [r, g, b] = v[..] else { return None };
    Some(r as u32 | (g as u32) << 8 | (b as u32) << 16)
}

fn contrast_theme() -> bool {
    #[repr(C)]
    struct HighContrast {
        size: u32,
        flags: u32,
        scheme: *mut u8,
    }
    let mut h = HighContrast { size: core::mem::size_of::<HighContrast>() as u32, flags: 0, scheme: core::ptr::null_mut() };
    let ok = unsafe { SystemParametersInfoA(SPI_GETHIGHCONTRAST, h.size, &mut h as *mut _ as *mut c_void, 0) };
    ok == 0 || h.flags & 1 != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_colours_are_read() {
        assert_eq!(parse("0 120 212"), Some(13924352));
        assert_eq!(parse("255 255 255"), Some(WHITE));
        assert_eq!(parse("0 120"), None);
        assert_eq!(parse("0 120 300"), None);
    }

    #[test]
    fn selected_text_turns_black_on_white() {
        let (b, t) = (0x0078d4, 0xffffff);
        // Plain text to the left keeps its colours.
        let mut px = vec![0, 0xffffff, b, t, b, 0, 0, b, b, b];
        selection(&mut px, 5, b, t);
        assert_eq!(px, [0, WHITE, WHITE, 0, WHITE, 0, 0, WHITE, WHITE, WHITE]);
    }

    #[test]
    fn without_a_selection_nothing_changes() {
        let mut px = vec![0, 0xffffff, 0, 0xffffff];
        selection(&mut px, 2, 0x0078d4, 0xffffff);
        assert_eq!(px, [0, 0xffffff, 0, 0xffffff]);
    }
}
