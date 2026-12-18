//! Pictures the game draws straight onto a window with GDI (draw_dib, 0x4208a0), such as
//! the title splash: the HD version from the texture pack, found by the same
//! `<w>x<h>_<hash>` name as a surface the game filled itself (mods/pictures/index.txt).

use std::collections::HashMap;
use std::sync::Mutex;

use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::Graphics::Gdi::{
    BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HALFTONE, HDC, SetBrushOrgEx, SetStretchBltMode,
    StretchDIBits, WindowFromDC,
};
use windows_sys::Win32::UI::WindowsAndMessaging::GetClientRect;

/// HD pictures by name, at k times: None when the pack has none.
static CACHE: Mutex<Option<HashMap<String, Option<(usize, usize, std::sync::Arc<Vec<u32>>)>>>> = Mutex::new(None);

pub fn install() {
    dh_game::engine::small::DIB_HOOK.store(
        draw as unsafe fn(u32, i32, i32, i32, i32, *const u8, *const u8, u32) -> bool as usize,
        std::sync::atomic::Ordering::Relaxed,
    );
}

unsafe fn draw(hdc: u32, x: i32, y: i32, w: i32, h: i32, bits: *const u8, bmi: *const u8, rop: u32) -> bool {
    unsafe {
        // Only plain copies of 8-bit pictures.
        if hdc == 0 || bits.is_null() || bmi.is_null() || rop != 0x00CC_0020 {
            return false;
        }
        let bh = &*(bmi as *const BITMAPINFOHEADER);
        if bh.biBitCount != 8 || bh.biCompression != BI_RGB || w <= 0 || h <= 0 || w * h < 64 * 64 {
            return false;
        }
        let (wu, hu) = (w as usize, h.unsigned_abs() as usize);
        let pitch = (wu + 3) & !3;
        let bottom_up = bh.biHeight > 0;
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        for row in 0..hu {
            let r = if bottom_up { hu - 1 - row } else { row };
            let line = std::slice::from_raw_parts(bits.add(r * pitch), wu);
            for &b in line {
                hash = (hash ^ b as u64).wrapping_mul(0x0100_0000_01b3);
            }
        }
        let name = format!("{wu}x{hu}_{hash:016x}");
        let k = crate::fake::scale().max(1);
        // The window it goes to: the game's own scaled window, or another one (unscaled).
        let hwnd = WindowFromDC(hdc as HDC);
        let mut cr: RECT = core::mem::zeroed();
        if !hwnd.is_null() {
            GetClientRect(hwnd, &mut cr);
        }
        let scaled = k > 1 && cr.right >= 640 * k as i32;
        let hk = if scaled { k } else { 2 };
        let entry = {
            let mut c = CACHE.lock().unwrap();
            let map = c.get_or_insert_with(HashMap::new);
            map.entry(name.clone())
                .or_insert_with(|| {
                    let hd = crate::art::texture_hd(&name, wu, hu, hk);
                    crate::log::line(&format!(
                        "picture {name} on a window: {}",
                        if hd.is_some() { "HD art" } else { "no HD art" }
                    ));
                    hd.map(|v| (wu * hk, hu * hk, std::sync::Arc::new(v)))
                })
                .clone()
        };
        let Some((iw, ih, px)) = entry else { return false };
        // Alpha below 128 (0 in the HD layer) shows the 8-bit picture: fill from it.
        let mut out: Vec<u32> = Vec::with_capacity(iw * ih);
        for yy in 0..ih {
            for xx in 0..iw {
                let v = px[yy * iw + xx];
                if v != 0 {
                    out.push(v & 0x00FF_FFFF);
                } else {
                    let (sx, sy) = (xx / hk, yy / hk);
                    let r = if bottom_up { hu - 1 - sy } else { sy };
                    let i = *bits.add(r * pitch + sx) as usize;
                    let q = (bmi.add(bh.biSize as usize) as *const [u8; 4]).add(i).read();
                    out.push((q[2] as u32) << 16 | (q[1] as u32) << 8 | q[0] as u32);
                }
            }
        }
        let mut info: BITMAPINFO = core::mem::zeroed();
        info.bmiHeader.biSize = core::mem::size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = iw as i32;
        info.bmiHeader.biHeight = -(ih as i32);
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        info.bmiHeader.biCompression = BI_RGB;
        let (dx, dy, dw, dh) = if scaled {
            (x * k as i32, y * k as i32, w * k as i32, hu as i32 * k as i32)
        } else {
            (x, y, w, hu as i32)
        };
        SetStretchBltMode(hdc as HDC, HALFTONE as _);
        SetBrushOrgEx(hdc as HDC, 0, 0, core::ptr::null_mut());
        StretchDIBits(hdc as HDC, dx, dy, dw, dh, 0, 0, iw as i32, ih as i32, out.as_ptr() as *const _, &info,
            DIB_RGB_COLORS, 0x00CC_0020);
        true
    }
}
