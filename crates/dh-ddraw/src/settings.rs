//! Mod settings: a small window (F9 in the game) and mods/settings.ini.
//!
//! Scroll speed: the hunt view scrolls when the mouse is near a screen edge (0x406980,
//! ported here). The original moves up to 16 pixels a tick sideways and 8 up or down;
//! the setting multiplies that (25% to 400%).

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{GetStockObject, OffsetRect, DEFAULT_GUI_FONT};
use windows_sys::Win32::UI::Controls::{SetScrollInfo, SetScrollPos};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::log;

static SCROLL_PCT: AtomicU32 = AtomicU32::new(100);
static OPEN: AtomicBool = AtomicBool::new(false);
/// NVIDIA RTX Video Super Resolution on the whole screen (see vsr.rs).
static RTX: AtomicBool = AtomicBool::new(false);
/// Texture pack chosen in the window; used at the next start.
static PACK: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

const MIN_PCT: i32 = 25;
const MAX_PCT: i32 = 400;
const STEP: i32 = 25;

fn ini() -> std::path::PathBuf {
    crate::art::mods_dir().join("settings.ini")
}

pub fn load() {
    let text = std::fs::read_to_string(ini()).unwrap_or_default();
    for l in text.lines() {
        if let Some(v) = l.strip_prefix("pack=") {
            *PACK.lock().unwrap() = v.trim().to_string();
        }
        if let Some(v) = l.strip_prefix("rtx_vsr=") {
            RTX.store(v.trim() == "1", Ordering::Relaxed);
        }
        if let Some(v) = l.strip_prefix("scroll_speed=") {
            if let Ok(p) = v.trim().parse::<i32>() {
                SCROLL_PCT.store(p.clamp(MIN_PCT, MAX_PCT) as u32, Ordering::Relaxed);
            }
        }
    }
    log::line(&format!("settings: scroll speed {}% (F9 to change)", SCROLL_PCT.load(Ordering::Relaxed)));
}

fn save() {
    let _ = std::fs::create_dir_all(crate::art::mods_dir());
    let pack = PACK.lock().unwrap().clone();
    let _ = std::fs::write(ini(), format!("scroll_speed={}\npack={}\nrtx_vsr={}\n", SCROLL_PCT.load(Ordering::Relaxed), pack, RTX.load(Ordering::Relaxed) as u8));
}

/// The texture pack in mods/settings.ini ("" or "Original" for the original art).
pub fn pack() -> String {
    load_once();
    PACK.lock().unwrap().clone()
}

fn load_once() {
    static DONE: std::sync::Once = std::sync::Once::new();
    DONE.call_once(load);
}

/// Whether RTX Video Super Resolution is on.
pub fn rtx_vsr() -> bool {
    load_once();
    RTX.load(Ordering::Relaxed)
}

/// Names of the packs in mods/packs.
fn packs() -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(crate::art::mods_dir().join("packs"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

pub fn install() {
    load_once();
    unsafe { crate::hook::patch_jmp(0x406980, edge_scroll as *const ()) };
}

/// Port of 0x406980 (thiscall on the hunt view): scroll when the cursor is near an edge.
unsafe extern "thiscall" fn edge_scroll(this: *mut u8) {
    unsafe {
        let rd = |o: usize| *(this.add(o) as *const i32);
        if rd(0x18c) == 0 {
            return;
        }
        // Through the game's import slot, so the mod's cursor mapping applies.
        let get_cursor: unsafe extern "system" fn(*mut POINT) -> i32 = core::mem::transmute(*(0x453a14usize as *const usize));
        let mut p = POINT { x: 0, y: 0 };
        if get_cursor(&mut p) == 0 {
            return;
        }
        let dx = if p.x < 0x19 {
            -(1i32 << (4 - p.x / 6))
        } else if p.x <= 0x266 {
            0
        } else {
            1i32 << (4 - (0x27f - p.x) / 6).max(0)
        };
        let dy = if p.y < 0xd {
            -(1i32 << (3 - p.y / 4))
        } else if p.y <= 0x1d2 {
            0
        } else {
            1i32 << (3 - (0x1df - p.y) / 4).max(0)
        };
        let k = SCROLL_PCT.load(Ordering::Relaxed) as i32;
        let sx = ((dx + rd(0x190)) * k + if dx < 0 { -50 } else { 50 }) / 100;
        let sy = ((dy + rd(0x194)) * k + if dy < 0 { -50 } else { 50 }) / 100;
        let view = *((*(this.add(0x80) as *const usize) + 0x2f0) as *const usize) as *mut u8;
        let scroll_to: unsafe extern "thiscall" fn(*mut u8, i32, i32) = core::mem::transmute(0x41a210usize);
        let view_rect: unsafe extern "thiscall" fn(*mut u8, *mut RECT) = core::mem::transmute(0x419990usize);
        let set_pan: unsafe extern "thiscall" fn(*mut u8, i32) = core::mem::transmute(0x40b090usize);
        scroll_to(view, sx, sy);
        let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        view_rect(view, &mut r);
        if r.left + 0x140 > 0xa00 {
            OffsetRect(&mut r, -0xa00, 0);
        }
        set_pan(*(this.add(8) as *const usize) as *mut u8, r.left + 0x140);
        *(this.add(0x194) as *mut i32) = 0;
        *(this.add(0x190) as *mut i32) = 0;
    }
}

// --- the settings window ----------------------------------------------------------

const ID_LABEL: i32 = 100;
const ID_BAR: i32 = 101;
const ID_OK: i32 = 102;
const ID_PACK: i32 = 103;
const ID_RTX: i32 = 104;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

fn label_text() -> Vec<u16> {
    wide(&format!("Hunt view scroll speed: {}%", SCROLL_PCT.load(Ordering::Relaxed)))
}

/// Opens the settings window (once) on its own thread.
pub fn open() {
    if OPEN.swap(true, Ordering::AcqRel) {
        return;
    }
    std::thread::spawn(|| unsafe {
        let class = wide("DhModSettings");
        let wc = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: core::ptr::null_mut(),
            hIcon: core::ptr::null_mut(),
            hCursor: LoadCursorW(core::ptr::null_mut(), IDC_ARROW),
            hbrBackground: (15 + 1) as _, // COLOR_BTNFACE + 1
            lpszMenuName: core::ptr::null(),
            lpszClassName: class.as_ptr(),
        };
        RegisterClassW(&wc);
        let title = wide("Deer Hunter mod settings");
        // Centred over the game window.
        let mut gr = RECT { left: 0, top: 0, right: 800, bottom: 600 };
        GetWindowRect(crate::fake::game_hwnd(), &mut gr);
        let (x, y) = ((gr.left + gr.right) / 2 - 170, (gr.top + gr.bottom) / 2 - 75);
        let h = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            class.as_ptr(),
            title.as_ptr(),
            WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
            x,
            y,
            340,
            260,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null(),
        );
        let font = GetStockObject(DEFAULT_GUI_FONT);
        let child = |cls: &str, text: &[u16], style: u32, x, y, w, ht, id: i32| {
            let c = wide(cls);
            let hw = CreateWindowExW(0, c.as_ptr(), text.as_ptr(), WS_CHILD | WS_VISIBLE | style, x, y, w, ht, h, id as usize as _, core::ptr::null_mut(), core::ptr::null());
            SendMessageW(hw, WM_SETFONT, font as usize, 1);
            hw
        };
        child("STATIC", &label_text(), 0, 12, 10, 300, 18, ID_LABEL);
        let bar = child("SCROLLBAR", &wide(""), SBS_HORZ as u32, 12, 34, 300, 18, ID_BAR);
        let si = SCROLLINFO {
            cbSize: core::mem::size_of::<SCROLLINFO>() as u32,
            fMask: SIF_RANGE | SIF_POS | SIF_PAGE,
            nMin: MIN_PCT,
            nMax: MAX_PCT,
            nPage: 0,
            nPos: SCROLL_PCT.load(Ordering::Relaxed) as i32,
            nTrackPos: 0,
        };
        SetScrollInfo(bar, SB_CTL, &si, 1);
        child("STATIC", &wide("Art (texture pack), used from the next start:"), 0, 12, 64, 300, 18, 0);
        let combo = child("COMBOBOX", &wide(""), CBS_DROPDOWNLIST as u32 | WS_VSCROLL, 12, 84, 300, 200, ID_PACK);
        let cur = pack();
        let mut names = vec!["Original".to_string()];
        names.extend(packs());
        for (i, n) in names.iter().enumerate() {
            SendMessageW(combo, CB_ADDSTRING, 0, wide(n).as_ptr() as isize);
            if n.eq_ignore_ascii_case(&cur) || (i == 0 && cur.is_empty()) {
                SendMessageW(combo, CB_SETCURSEL, i, 0);
            }
        }
        let rtx = child("BUTTON", &wide("RTX Video Super Resolution (NVIDIA AI upscaling)"), BS_AUTOCHECKBOX as u32, 12, 120, 310, 20, ID_RTX);
        SendMessageW(rtx, BM_SETCHECK, rtx_vsr() as usize, 0);
        child("BUTTON", &wide("OK"), BS_DEFPUSHBUTTON as u32, 232, 175, 80, 26, ID_OK);
        child("STATIC", &wide("F9 opens this window."), 0, 12, 181, 200, 18, 0);
        let mut msg = core::mem::zeroed::<MSG>();
        while GetMessageW(&mut msg, core::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        OPEN.store(false, Ordering::Release);
    });
}

unsafe extern "system" fn wnd_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        match m {
            WM_HSCROLL => {
                let bar = l as HWND;
                let cur = GetScrollPos(bar, SB_CTL);
                let code = (w & 0xffff) as i32;
                let new = match code {
                    x if x == SB_LINELEFT as i32 || x == SB_PAGELEFT as i32 => cur - STEP,
                    x if x == SB_LINERIGHT as i32 || x == SB_PAGERIGHT as i32 => cur + STEP,
                    x if x == SB_THUMBTRACK as i32 || x == SB_THUMBPOSITION as i32 => ((w >> 16) as i32 + STEP / 2) / STEP * STEP,
                    _ => cur,
                }
                .clamp(MIN_PCT, MAX_PCT);
                SetScrollPos(bar, SB_CTL, new, 1);
                SCROLL_PCT.store(new as u32, Ordering::Relaxed);
                SetWindowTextW(GetDlgItem(h, ID_LABEL), label_text().as_ptr());
                0
            }
            WM_COMMAND if (w & 0xffff) as i32 == ID_PACK && (w >> 16) as u32 == CBN_SELCHANGE => {
                let combo = l as HWND;
                let i = SendMessageW(combo, CB_GETCURSEL, 0, 0);
                let mut buf = [0u16; 260];
                let n = SendMessageW(combo, CB_GETLBTEXT, i as usize, buf.as_mut_ptr() as isize).max(0) as usize;
                let name = String::from_utf16_lossy(&buf[..n.min(260)]);
                *PACK.lock().unwrap() = if name == "Original" { String::new() } else { name };
                0
            }
            WM_COMMAND if (w & 0xffff) as i32 == ID_RTX => {
                RTX.store(SendMessageW(l as HWND, BM_GETCHECK, 0, 0) == 1, Ordering::Relaxed);
                0
            }
            WM_COMMAND if (w & 0xffff) as i32 == ID_OK => {
                DestroyWindow(h);
                0
            }
            WM_DESTROY => {
                save();
                log::line(&format!("settings: scroll speed {}%", SCROLL_PCT.load(Ordering::Relaxed)));
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(h, m, w, l),
        }
    }
}
