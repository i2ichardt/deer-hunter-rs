//! The text beside the mounts in the trophy room, readable on any pack's picture of the wall.
//!
//! The game writes it in yellow with a black shadow, in the nearest colors the screen's
//! palette has. A pack's own wall (`pictures/DEERHUNT/146.png`) brings its own palette, and
//! the yellow can end up the color of the wood. With an art pack the text is therefore drawn
//! into the HD layer: light on dark walls, dark on light ones, over a soft halo that is just
//! strong enough for the brightest or darkest spots behind it. The original art keeps the
//! game's own text.

use std::sync::Mutex;

use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::Graphics::Gdi::*;

/// An entry the game wants to write: its DC, the text, the corner of its box in the game's
/// pixels, and whether it is the trophy just taken (red in the game).
struct Entry {
    hdc: u32,
    text: Vec<u8>,
    at: (i32, i32),
    new: bool,
}
static ENTRIES: Mutex<Vec<Entry>> = Mutex::new(Vec::new());

/// The box is 100 wide in the game; the bolder letters need a little more for the same lines.
const WIDTH: i32 = 110;
const HEIGHT: i32 = 300;
/// Room around the text for the halo.
const EDGE: i32 = 6;

pub fn install() {
    dh_game::engine::small::TROPHY_TEXT_HOOK
        .store(entry as unsafe fn(u32, *const u8, i32, i32, i32, bool) -> bool as usize, std::sync::atomic::Ordering::Relaxed);
}

/// The game is about to write an entry. True: it is drawn here when the DC is released.
unsafe fn entry(hdc: u32, text: *const u8, len: i32, x: i32, y: i32, new: bool) -> bool {
    if crate::art::pack_dir().is_none() || text.is_null() || len <= 0 {
        return false;
    }
    let text = unsafe { core::slice::from_raw_parts(text, len as usize) }.to_vec();
    ENTRIES.lock().unwrap().push(Entry { hdc, text, at: (x, y), new });
    true
}

/// Whether text waits for this DC.
pub fn waiting(hdc: u32) -> bool {
    ENTRIES.lock().unwrap().iter().any(|e| e.hdc == hdc)
}

type Rgb = [f32; 3];

fn rgb(c: u32) -> Rgb {
    [16, 8, 0].map(|s| ((c >> s) & 0xff) as f32)
}
/// How bright a color looks, 0 to 1 (WCAG relative luminance).
fn luminance(c: Rgb) -> f32 {
    let f = c.map(|v| {
        let v = v / 255.0;
        if v <= 0.040_45 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    });
    0.2126 * f[0] + 0.7152 * f[1] + 0.0722 * f[2]
}
/// WCAG contrast of two luminances, 1 to 21.
fn contrast(a: f32, b: f32) -> f32 {
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}
fn blend(a: Rgb, b: Rgb, t: f32) -> Rgb {
    core::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

/// What an entry is written with.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Look {
    ink: Rgb,
    halo: Rgb,
    /// The halo's strength next to the letters, 0 to 1.
    strength: f32,
}

/// Up to this brightness of the wall the text is light.
const MIDDLE: f32 = 0.35;

/// Light or dark text for a wall this bright; `room` is how bright it is behind all entries
/// together, so entries on much the same wall look the same.
fn light_text(wall: f32, room: f32) -> bool {
    wall < if room < MIDDLE { MIDDLE + 0.12 } else { MIDDLE - 0.12 }
}

/// Ink and halo; `worst` is the color behind the text that is hardest to read it on.
fn look(light: bool, worst: Rgb, new: bool) -> Look {
    let (ink, halo) = match (light, new) {
        (true, false) => (0xfff0b4, 0x000000),
        (true, true) => (0xff8468, 0x000000),
        (false, false) => (0x1c1209, 0xffffff),
        (false, true) => (0x960000, 0xffffff),
    };
    let (ink, halo) = (rgb(ink), rgb(halo));
    let want = if new { 5.0 } else { 7.0 };
    let mut strength = 0.4;
    while strength < 0.95 && contrast(luminance(ink), luminance(blend(worst, halo, strength))) < want {
        strength += 0.05;
    }
    Look { ink, halo, strength }
}

/// The text's shape, one byte of coverage a pixel, `EDGE` away from the sides, with the
/// height the text takes.
unsafe fn shape(text: &[u8], k: i32) -> Option<(Vec<u8>, i32)> {
    let (w, h) = ((WIDTH + 2 * EDGE) * k, (HEIGHT + 2 * EDGE) * k);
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
        if bits.is_null() {
            DeleteDC(dc);
            return None;
        }
        // The game's font and size, bolder; 4: ANTIALIASED_QUALITY.
        let font = CreateFontA(14 * k, 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, 4, 0, c"Times New Roman".as_ptr() as _);
        let (ob, of) = (SelectObject(dc, bm as _), SelectObject(dc, font as _));
        SetBkMode(dc, TRANSPARENT as _);
        SetTextColor(dc, 0x00ff_ffff);
        let mut rc = RECT { left: EDGE * k, top: EDGE * k, right: (EDGE + WIDTH) * k, bottom: (EDGE + HEIGHT) * k };
        let used = DrawTextA(dc, text.as_ptr(), text.len() as i32, &mut rc, 0x10); // DT_WORDBREAK
        GdiFlush();
        let cover = core::slice::from_raw_parts(bits as *const u32, (w * h) as usize).iter().map(|v| (v >> 8) as u8).collect();
        SelectObject(dc, ob);
        SelectObject(dc, of);
        DeleteObject(bm as _);
        DeleteObject(font as _);
        DeleteDC(dc);
        Some((cover, used.clamp(1, HEIGHT * k)))
    }
}

/// Box blur with radius `r`, along the rows and then the columns.
fn blur(px: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> {
    let line = |src: &[f32], dst: &mut [f32], start: usize, step: usize, n: usize| {
        let at = |i: usize| src[start + i * step];
        let mut sum: f32 = (0..r.min(n)).map(at).sum();
        for i in 0..n {
            if i + r < n {
                sum += at(i + r);
            }
            if i > r {
                sum -= at(i - r - 1);
            }
            dst[start + i * step] = sum.max(0.0) / (2 * r + 1) as f32;
        }
    };
    let (mut a, mut b) = (vec![0.0; px.len()], vec![0.0; px.len()]);
    for y in 0..h {
        line(px, &mut a, y * w, 1, w);
    }
    for x in 0..w {
        line(&a, &mut b, x, w, h);
    }
    b
}

/// Writes the entries waiting for this DC into the HD layer of its surface (`w` x `h` of the
/// game's pixels, `k` times that in the layer); `low` gives the 8-bit picture's color where
/// the layer has none.
pub fn draw(hdc: u32, hd: &mut [u32], w: usize, h: usize, k: usize, low: impl Fn(usize, usize) -> u32) {
    let mine: Vec<Entry> = {
        let mut g = ENTRIES.lock().unwrap();
        let (mine, rest) = core::mem::take(&mut *g).into_iter().partition(|e| e.hdc == hdc);
        *g = rest;
        mine
    };
    let (tw, edge) = ((WIDTH + 2 * EDGE) as usize * k, EDGE * k as i32);
    struct Ready {
        cover: Vec<u8>,
        rows: usize,
        at: (i32, i32),
        new: bool,
        /// The colors behind the text, darkest first, with their brightness.
        wall: Vec<(f32, Rgb)>,
        mean: f32,
    }
    let (fw, fh) = ((w * k) as i32, (h * k) as i32);
    let color = |hd: &[u32], x: i32, y: i32| {
        let v = hd[(y * fw + x) as usize];
        rgb(if v >> 24 == 0xff { v } else { low(x as usize / k, y as usize / k) })
    };
    let mut ready = Vec::new();
    for e in mine {
        let Some((cover, used)) = (unsafe { shape(&e.text, k as i32) }) else { continue };
        let at = (e.at.0 * k as i32 - edge, e.at.1 * k as i32 - edge);
        let rows = (used + 2 * edge) as usize;
        let mut wall = Vec::new();
        for (i, c) in cover[..rows * tw].iter().enumerate() {
            let (x, y) = (at.0 + (i % tw) as i32, at.1 + (i / tw) as i32);
            if *c > 127 && x >= 0 && y >= 0 && x < fw && y < fh {
                let c = color(hd, x, y);
                wall.push((luminance(c), c));
            }
        }
        if wall.is_empty() {
            continue;
        }
        wall.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mean = wall.iter().map(|p| p.0).sum::<f32>() / wall.len() as f32;
        ready.push(Ready { cover, rows, at, new: e.new, wall, mean });
    }
    let room = ready.iter().map(|r| r.mean).sum::<f32>() / ready.len().max(1) as f32;
    for r in &ready {
        let light = light_text(r.mean, room);
        let worst = r.wall[(r.wall.len() - 1) * if light { 95 } else { 5 } / 100].1;
        let l = look(light, worst, r.new);
        let cover: Vec<f32> = r.cover[..r.rows * tw].iter().map(|c| *c as f32 / 255.0).collect();
        let halo = blur(&blur(&cover, tw, r.rows, k), tw, r.rows, k);
        for (i, (c, g)) in cover.iter().zip(&halo).enumerate() {
            let (x, y) = (r.at.0 + (i % tw) as i32, r.at.1 + (i / tw) as i32);
            if (*c == 0.0 && *g < 0.002) || x < 0 || y < 0 || x >= fw || y >= fh {
                continue;
            }
            let p = blend(blend(color(hd, x, y), l.halo, (g * 4.0).min(1.0) * l.strength), l.ink, *c);
            let p = p.map(|v| v.round().clamp(0.0, 255.0) as u32);
            hd[(y * fw + x) as usize] = 0xff00_0000 | p[0] << 16 | p[1] << 8 | p[2];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_wall_color_gives_readable_text() {
        for r in (0..=255).step_by(15) {
            for g in (0..=255).step_by(15) {
                for b in (0..=255).step_by(15) {
                    let c = [r as f32, g as f32, b as f32];
                    for new in [false, true] {
                        let light = light_text(luminance(c), luminance(c));
                        let l = look(light, c, new);
                        let got = contrast(luminance(l.ink), luminance(blend(c, l.halo, l.strength)));
                        assert!(got >= if new { 4.5 } else { 7.0 }, "{c:?} {l:?} {got}");
                    }
                }
            }
        }
    }

    #[test]
    fn much_the_same_wall_gives_the_same_text() {
        assert!(light_text(0.40, 0.30) && light_text(0.30, 0.30));
        assert!(!light_text(0.30, 0.40) && !light_text(0.40, 0.40));
        // But a bright corner of a dark room gets its own.
        assert!(!light_text(0.8, 0.2) && light_text(0.05, 0.6));
    }

    #[test]
    fn blur_keeps_the_middle_of_a_flat_area() {
        let b = blur(&[1.0; 81], 9, 9, 2);
        assert!((b[40] - 1.0).abs() < 1e-4 && b[0] < b[40]);
    }
}
