//! Where the picture is in the game's window, and how it gets there.
//!
//! The frame is composed at a whole multiple of the game's 640x480 (`fake::scale`), so HD
//! art lines up with the game's pixels. The window can have any size, or fill the screen:
//! the frame is resized to the largest 4:3 area that fits it, in the middle, with black
//! beside or above it. The mouse goes the other way through the same area.

use std::sync::Mutex;

use windows_sys::Win32::Foundation::{HWND, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::WindowsAndMessaging::{GetClientRect, GetCursorPos};

/// The game's screen. It never uses another mode.
pub const GW: i32 = 640;
pub const GH: i32 = 480;

/// The picture's place in the window's client area, in pixels.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct View {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

/// The largest 4:3 area in the middle of a client area.
fn fit(cw: i32, ch: i32) -> View {
    let (w, h) = if cw * GH <= ch * GW { (cw, cw * GH / GW) } else { (ch * GW / GH, ch) };
    View { x: (cw - w) / 2, y: (ch - h) / 2, w, h }
}

fn client(hwnd: HWND) -> (i32, i32) {
    let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    if !hwnd.is_null() {
        unsafe { GetClientRect(hwnd, &mut r) };
    }
    (r.right, r.bottom)
}

/// The game window's picture area. While the window is minimized it has none; the game's
/// own size stands in, so nothing divides by zero.
pub fn view() -> View {
    let (w, h) = client(crate::fake::game_hwnd());
    let v = fit(w, h);
    if v.w > 0 && v.h > 0 { v } else { View { x: 0, y: 0, w: GW, h: GH } }
}

/// The picture area and the width of the window it is in.
pub fn area() -> (View, i32) {
    let v = view();
    (v, client(crate::fake::game_hwnd()).0.max(v.w))
}

impl View {
    /// A pixel of the client area -> the game pixel shown there (outside 0..640, 0..480
    /// beside the picture).
    pub fn to_game(self, p: POINT) -> POINT {
        self.to_frame(p, 1)
    }

    /// The same in the pixels of a frame k times the game's size.
    pub fn to_frame(self, p: POINT, k: i32) -> POINT {
        // From the middle of the pixel, so to_client and back gives the same game pixel.
        let f = |p: i32, size: i32, game: i32| ((2 * p as i64 + 1) * (game * k) as i64).div_euclid(2 * size as i64) as i32;
        POINT { x: f(p.x - self.x, self.w, GW), y: f(p.y - self.y, self.h, GH) }
    }

    /// The client pixel in the middle of a game pixel.
    pub fn to_client(self, x: i32, y: i32) -> POINT {
        let f = |v: i32, size: i32, game: i32| ((2 * v as i64 + 1) * size as i64).div_euclid(2 * game as i64) as i32;
        POINT { x: self.x + f(x, self.w, GW), y: self.y + f(y, self.h, GH) }
    }

    /// The client pixels that a rectangle of the picture, `(w, h)` in size, touches.
    fn cover(self, r: (usize, usize, usize, usize), w: usize, h: usize) -> (usize, usize, usize, usize) {
        let (vw, vh) = (self.w as usize, self.h as usize);
        (r.0 * vw / w, r.1 * vh / h, (r.2 * vw).div_ceil(w), (r.3 * vh).div_ceil(h))
    }

    /// A rectangle of the game's screen in the client area.
    pub fn rect(self, r: &RECT) -> RECT {
        let c = |v: i32| v.max(0) as usize;
        let (x0, y0, x1, y1) = self.cover((c(r.left), c(r.top), c(r.right), c(r.bottom)), GW as usize, GH as usize);
        RECT { left: self.x + x0 as i32, top: self.y + y0 as i32, right: self.x + x1 as i32, bottom: self.y + y1 as i32 }
    }
}

/// The real mouse in the window's client area.
fn cursor() -> POINT {
    let mut p = POINT { x: 0, y: 0 };
    unsafe {
        GetCursorPos(&mut p);
        ScreenToClient(crate::fake::game_hwnd(), &mut p);
    }
    p
}

/// The real mouse in game pixels, for the mod's own menus.
pub fn cursor_in_game() -> (i32, i32) {
    let p = view().to_game(cursor());
    (p.x, p.y)
}

/// The real mouse in the pixels of the frame, for the pointer the mod's menus draw.
pub fn cursor_in_frame(k: i32) -> POINT {
    view().to_frame(cursor(), k)
}

/// For each output pixel in from..to: the first source pixel under it, and how much of it
/// each one covers (in 256ths).
struct Taps {
    n: usize,
    at: Vec<(u32, u32)>,
    weights: Vec<u32>,
}

fn taps(src: usize, dst: usize, from: usize, to: usize) -> Taps {
    let n = src.div_ceil(dst) + 1;
    let mut t = Taps { n, at: Vec::with_capacity(to - from), weights: Vec::with_capacity((to - from) * n) };
    for i in from..to {
        // The output pixel covers a..b, in units of 1/dst of a source pixel.
        let (a, b) = (i * src, (i + 1) * src);
        let first = a / dst;
        let last = b.div_ceil(dst).min(src);
        let mut left = 256;
        for j in 0..n {
            let s = first + j;
            let part = (b.min((s + 1) * dst)).saturating_sub(a.max(s * dst)) * 256;
            let w = if s + 1 >= last { left } else { ((part + src / 2) / src).min(left) };
            left -= w;
            t.weights.push(w as u32);
        }
        t.at.push((first as u32, (last - first) as u32));
    }
    t
}

/// Resizes the frame `src` (sw x sh) to vw x vh, of which only the part `r` is made. Each
/// output pixel is the average of what it covers: made smaller, nothing is skipped; made
/// larger, the pixels keep sharp, even edges. At a whole fraction it is exact.
fn resize(src: &[u32], sw: usize, sh: usize, vw: usize, vh: usize, r: (usize, usize, usize, usize), out: &mut [u32]) {
    let (w, h) = (r.2 - r.0, r.3 - r.1);
    let tx = taps(sw, vw, r.0, r.2);
    let ty = taps(sh, vh, r.1, r.3);
    let (c0, c1) = (tx.at[0].0 as usize, (tx.at[w - 1].0 + tx.at[w - 1].1) as usize);
    let rows = |from: usize, out: &mut [u32]| {
        const RB: u32 = 0xFF_00FF;
        // One row of source pixels, mixed from those above each other: red and blue in one
        // number, green in the other.
        let mut mixed = vec![(0u32, 0u32); c1 - c0];
        for (i, line) in out.chunks_exact_mut(w).enumerate() {
            let i = from + i;
            let (y0, ny) = (ty.at[i].0 as usize, ty.at[i].1 as usize);
            for j in 0..ny {
                let f = ty.weights[i * ty.n + j];
                let s = &src[(y0 + j) * sw + c0..(y0 + j) * sw + c1];
                if j == 0 {
                    for (m, p) in mixed.iter_mut().zip(s) {
                        *m = ((p & RB) * f + 0x80_0080, ((p >> 8) & 0xFF) * f + 0x80);
                    }
                } else {
                    for (m, p) in mixed.iter_mut().zip(s) {
                        *m = (m.0 + (p & RB) * f, m.1 + ((p >> 8) & 0xFF) * f);
                    }
                }
            }
            for ((o, &(x0, nx)), f) in line.iter_mut().zip(&tx.at).zip(tx.weights.chunks_exact(tx.n)) {
                let x0 = x0 as usize - c0;
                let (mut rb, mut g) = (0x80_0080, 0x80);
                for (m, f) in mixed[x0..x0 + nx as usize].iter().zip(f) {
                    rb += ((m.0 >> 8) & RB) * f;
                    g += (m.1 >> 8) * f;
                }
                *o = (rb >> 8) & RB | g & 0xFF00;
            }
        }
    };
    static CORES: std::sync::LazyLock<usize> =
        std::sync::LazyLock::new(|| std::thread::available_parallelism().map_or(1, |n| n.get()).clamp(1, 6));
    let parts = if w * h < 200_000 { 1 } else { *CORES };
    let band = h.div_ceil(parts);
    std::thread::scope(|s| {
        let mut bands = out[..w * h].chunks_mut(band * w).enumerate();
        let mine = bands.next();
        for (i, b) in bands {
            let rows = &rows;
            s.spawn(move || rows(i * band, b));
        }
        if let Some((_, b)) = mine {
            rows(0, b);
        }
    });
}

/// Debug: the next picture is also written to dh_window.bmp.
pub static SAVE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The picture area the last frame went to.
static LAST: Mutex<Option<(View, i32, i32, i32)>> = Mutex::new(None);
static OUT: Mutex<Vec<u32>> = Mutex::new(Vec::new());

static WIDE: Mutex<Vec<u32>> = Mutex::new(Vec::new());

/// Black around the picture.
unsafe fn black(dc: HDC, cw: i32, ch: i32, v: View) {
    unsafe {
        let black = GetStockObject(BLACK_BRUSH) as HBRUSH;
        for (l, t, r, b) in [(0, 0, cw, v.y), (0, v.y + v.h, cw, ch), (0, v.y, v.x, v.y + v.h), (v.x + v.w, v.y, cw, v.y + v.h)] {
            if r > l && b > t {
                FillRect(dc, &RECT { left: l, top: t, right: r, bottom: b }, black);
            }
        }
    }
}

/// Copies w x h pixels to the window at (x, y): columns from `left` of rows `pitch` long.
#[allow(clippy::too_many_arguments)]
unsafe fn blit(dc: HDC, x: i32, y: i32, w: usize, h: usize, px: &[u32], pitch: usize, left: usize) {
    unsafe {
        let mut bmi: BITMAPINFOHEADER = core::mem::zeroed();
        bmi.biSize = core::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bmi.biWidth = pitch as i32;
        bmi.biHeight = -(h as i32);
        bmi.biPlanes = 1;
        bmi.biBitCount = 32;
        bmi.biCompression = BI_RGB;
        SetDIBitsToDevice(dc, x, y, w as u32, h as u32, left as i32, 0, 0, h as u32,
            px.as_ptr() as *const _, &bmi as *const BITMAPINFOHEADER as *const _, DIB_RGB_COLORS);
    }
}

/// Puts parts of the frame (its pixels: left, top, right, bottom) on the window; None for
/// all of it, with the black around it. All of it goes out too when the window has a new
/// size. Gives the number of pixels drawn.
pub fn show(hwnd: HWND, frame: &[u32], fw: usize, fh: usize, parts: Option<&[(usize, usize, usize, usize)]>) -> usize {
    let (cw, ch) = client(hwnd);
    let v = fit(cw, ch);
    if v.w <= 0 || v.h <= 0 {
        return 0; // minimized
    }
    let whole = [(0, 0, fw, fh)];
    // A hunt with scenery beside the view: the sides and the view go out as one picture.
    let side = crate::sides::pixels(v, cw);
    let now = (v, cw, ch, side);
    let moved = LAST.lock().unwrap().replace(now) != Some(now);
    let save = SAVE.swap(false, std::sync::atomic::Ordering::Relaxed);
    let mut copy = if save { vec![0u32; (cw * ch) as usize] } else { vec![] };
    let parts = parts.filter(|_| !moved && !save);
    let same = (v.w as usize, v.h as usize) == (fw, fh);
    let mut out = OUT.lock().unwrap();
    let mut drawn = 0;
    if side > 0 && parts.is_none() {
        let (vw, vh, side) = (v.w as usize, v.h as usize, side as usize);
        let tw = vw + 2 * side;
        let mut all = WIDE.lock().unwrap();
        all.resize(tw * vh, 0);
        let mut lay = |px: &[u32], pitch: usize, w: usize, at: usize| {
            for (to, from) in all.chunks_exact_mut(tw).zip(px.chunks(pitch)) {
                to[at..at + w].copy_from_slice(&from[..w]);
            }
        };
        if same {
            lay(frame, fw, vw, side);
        } else {
            let n = (vw * vh).max(out.len());
            out.resize(n, 0);
            resize(frame, fw, fh, vw, vh, (0, 0, vw, vh), &mut out);
            lay(&out, vw, vw, side);
        }
        crate::sides::with(frame, fw, fh, |i, px| {
            // The left side ends at its frame's right edge, the right one starts at the left.
            let l = if i == 0 { vw - side } else { 0 };
            let n = (side * vh).max(out.len());
            out.resize(n, 0);
            resize(px, fw, fh, vw, vh, (l, 0, l + side, vh), &mut out);
            lay(&out, side, side, if i == 0 { 0 } else { side + vw });
        });
        let x = v.x - side as i32;
        unsafe {
            let dc = GetDC(hwnd);
            black(dc, cw, ch, View { x, y: v.y, w: tw as i32, h: v.h });
            blit(dc, x, v.y, tw, vh, &all, tw, 0);
            ReleaseDC(hwnd, dc);
        }
        if save {
            for (y, row) in all.chunks_exact(tw).take(vh).enumerate() {
                let to = (v.y as usize + y) * cw as usize + x as usize;
                copy[to..to + tw].copy_from_slice(row);
            }
            let _ = crate::fake::write_bmp("dh_window.bmp", cw as usize, ch as usize, &copy);
        }
        return tw * vh;
    }
    unsafe {
        let dc = GetDC(hwnd);
        if parts.is_none() {
            black(dc, cw, ch, v);
        }
        for &p in parts.unwrap_or(&whole) {
            let r = if same { p } else { v.cover(p, fw, fh) };
            let (w, h) = (r.2 - r.0, r.3 - r.1);
            if w == 0 || h == 0 {
                continue;
            }
            // The rows of the part, as a picture of their own.
            let (px, pitch, left) = if same {
                (&frame[r.1 * fw..], fw, r.0)
            } else {
                if out.len() < w * h {
                    out.resize(w * h, 0);
                }
                resize(frame, fw, fh, v.w as usize, v.h as usize, r, &mut out);
                (&out[..], w, 0)
            };
            blit(dc, v.x + r.0 as i32, v.y + r.1 as i32, w, h, px, pitch, left);
            drawn += w * h;
            if save {
                for y in 0..h {
                    let to = (v.y as usize + r.1 + y) * cw as usize + v.x as usize + r.0;
                    copy[to..to + w].copy_from_slice(&px[y * pitch + left..y * pitch + left + w]);
                }
            }
        }
        ReleaseDC(hwnd, dc);
    }
    if save {
        let _ = crate::fake::write_bmp("dh_window.bmp", cw as usize, ch as usize, &copy);
    }
    drawn
}

/// A bitmap the size of the frame that GDI can draw on.
struct Canvas {
    dc: usize,
    bmp: usize,
    bits: usize,
    w: usize,
    h: usize,
}
static CANVAS: Mutex<Option<Canvas>> = Mutex::new(None);

/// Copies the frame, lets `draw` draw over it, and gives the result to `then`.
pub fn drawn_over<R>(frame: &[u32], w: usize, h: usize, draw: impl FnOnce(HDC), then: impl FnOnce(&[u32]) -> R) -> R {
    let mut g = CANVAS.lock().unwrap();
    unsafe {
        if g.as_ref().is_none_or(|c| (c.w, c.h) != (w, h)) {
            if let Some(c) = g.take() {
                DeleteDC(c.dc as HDC);
                DeleteObject(c.bmp as _);
            }
            let mut bi: BITMAPINFO = core::mem::zeroed();
            bi.bmiHeader.biSize = core::mem::size_of::<BITMAPINFOHEADER>() as u32;
            bi.bmiHeader.biWidth = w as i32;
            bi.bmiHeader.biHeight = -(h as i32);
            bi.bmiHeader.biPlanes = 1;
            bi.bmiHeader.biBitCount = 32;
            let dc = CreateCompatibleDC(core::ptr::null_mut());
            let mut bits: *mut core::ffi::c_void = core::ptr::null_mut();
            let bmp = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, core::ptr::null_mut(), 0);
            if bits.is_null() {
                DeleteDC(dc);
                return then(frame);
            }
            SelectObject(dc, bmp as _);
            *g = Some(Canvas { dc: dc as usize, bmp: bmp as usize, bits: bits as usize, w, h });
        }
        let c = g.as_ref().unwrap();
        let px = core::slice::from_raw_parts_mut(c.bits as *mut u32, w * h);
        px.copy_from_slice(&frame[..w * h]);
        draw(c.dc as HDC);
        GdiFlush();
        then(px)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picture_area() {
        assert_eq!(fit(1280, 960), View { x: 0, y: 0, w: 1280, h: 960 });
        assert_eq!(fit(1920, 1080), View { x: 240, y: 0, w: 1440, h: 1080 });
        assert_eq!(fit(1000, 1000), View { x: 0, y: 125, w: 1000, h: 750 });
    }

    /// The game puts the cursor somewhere and reads it back while aiming: a pixel off
    /// would turn the view by itself.
    #[test]
    fn mouse_round_trip() {
        for (w, h) in [(640, 480), (641, 481), (800, 600), (1111, 700), (1280, 960), (1324, 993), (1920, 1080), (3840, 2160)] {
            let v = fit(w, h);
            for x in 0..GW {
                assert_eq!(v.to_game(v.to_client(x, 0)).x, x, "{w}x{h}");
            }
            for y in 0..GH {
                assert_eq!(v.to_game(v.to_client(0, y)).y, y, "{w}x{h}");
            }
            assert_eq!(v.to_game(POINT { x: v.x, y: v.y }).x, 0);
            assert_eq!(v.to_game(POINT { x: v.x + v.w - 1, y: v.y }).x, GW - 1);
            assert_eq!(v.to_game(POINT { x: v.x - 1, y: v.y }).x, -1);
        }
    }

    #[test]
    fn resizing() {
        let (sw, sh) = (64usize, 48usize);
        let src: Vec<u32> = (0..sw * sh).map(|i| (i as u32).wrapping_mul(0x9E37_79B1) & 0xFF_FFFF).collect();
        // Doubled and halved again: the same picture.
        let big: Vec<u32> = (0..4 * sw * sh).map(|i| src[i / (2 * sw) / 2 * sw + i % (2 * sw) / 2]).collect();
        let mut out = vec![0; sw * sh];
        resize(&big, 2 * sw, 2 * sh, sw, sh, (0, 0, sw, sh), &mut out);
        assert!(out == src);
        for (vw, vh) in [(100, 75), (48, 36), (64, 48), (130, 97), (20, 15)] {
            // One colour stays that colour.
            let mut all = vec![0; vw * vh];
            resize(&vec![0xFF_80FF; sw * sh], sw, sh, vw, vh, (0, 0, vw, vh), &mut all);
            assert!(all.iter().all(|&p| p == 0xFF_80FF), "{vw}x{vh}");
            // A part made alone is the same as in the whole.
            resize(&src, sw, sh, vw, vh, (0, 0, vw, vh), &mut all);
            let r = (3, 5, vw - 2, vh - 4);
            let mut part = vec![0; (r.2 - r.0) * (r.3 - r.1)];
            resize(&src, sw, sh, vw, vh, r, &mut part);
            for (i, p) in part.iter().enumerate() {
                assert_eq!(*p, all[(r.1 + i / (r.2 - r.0)) * vw + r.0 + i % (r.2 - r.0)], "{vw}x{vh}");
            }
        }
    }
}
