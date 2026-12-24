//! Our own DirectDraw, implemented in Rust.
//!
//! Instead of handing the game the system's DirectDraw (which on Windows 11 forces an
//! exclusive 8-bit fullscreen mode through a compatibility shim), the game gets objects
//! made here. Every surface is a plain 8-bit buffer (a GDI DIB section, so GetDC works
//! for the game's text). Whenever the game shows a frame (Flip, or drawing straight onto
//! the primary surface) we convert it with the current palette and draw it into the
//! game's window. The game never changes the display mode.
//!
//! Owning every pixel is also what the graphics upgrade needs: upscaling, filtering and
//! replacement art all hook in at `present`.

#![allow(clippy::too_many_arguments)]

use crate::log;
use core::ffi::c_void;
use std::cell::UnsafeCell;
use std::collections::HashSet;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{HWND, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateRectRgn, GetWindowRgnBox, SetWindowRgn, CreateDIBSection, DeleteDC, DeleteObject, GdiFlush, MapWindowPoints, SelectObject, SetDIBColorTable,
    BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HBITMAP, HDC, RGBQUAD,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{EnumChildWindows, GetClassNameA, GetWindowRect, IsWindowVisible};

type P = *mut c_void;

const DD_OK: i32 = 0;
const E_NOINTERFACE: i32 = 0x8000_4002u32 as i32;
const DDERR_UNSUPPORTED: i32 = 0x8000_4001u32 as i32;
const DDERR_INVALIDPARAMS: i32 = 0x8007_0057u32 as i32;
const DDERR_NOTFOUND: i32 = 0x8876_00ffu32 as i32;

const DDSD_CAPS: u32 = 0x1;
const DDSD_HEIGHT: u32 = 0x2;
const DDSD_WIDTH: u32 = 0x4;
const DDSD_PITCH: u32 = 0x8;
const DDSD_BACKBUFFERCOUNT: u32 = 0x20;
const DDSD_LPSURFACE: u32 = 0x800;
const DDSD_PIXELFORMAT: u32 = 0x1000;
const DDSD_CKSRCBLT: u32 = 0x10000;

const CAPS_BACKBUFFER: u32 = 0x4;
const CAPS_COMPLEX: u32 = 0x8;
const CAPS_FLIP: u32 = 0x10;
const CAPS_FRONTBUFFER: u32 = 0x20;
const CAPS_PRIMARY: u32 = 0x200;
const CAPS_VISIBLE: u32 = 0x8000;

const DDBLT_COLORFILL: u32 = 0x400;
const DDBLT_KEYSRC: u32 = 0x8000;
const DDBLT_KEYSRCOVERRIDE: u32 = 0x10000;
const DDBLTFAST_SRCCOLORKEY: u32 = 0x1;
const DDCKEY_SRCBLT: u32 = 0x8;

// ------------------------------------------------------------------ descriptors

#[repr(C)]
#[derive(Clone, Copy)]
struct PixelFormat {
    size: u32,
    flags: u32,
    fourcc: u32,
    bits: u32,
    masks: [u32; 4],
}
const PF_8BIT: PixelFormat = PixelFormat { size: 32, flags: 0x20 | 0x40, fourcc: 0, bits: 8, masks: [0; 4] };

/// DDSURFACEDESC (DirectX 5), 108 bytes.
#[repr(C)]
#[derive(Clone, Copy)]
struct SurfaceDesc {
    size: u32,
    flags: u32,
    height: u32,
    width: u32,
    pitch: i32,
    back_buffer_count: u32,
    refresh: u32,
    alpha_bits: u32,
    reserved: u32,
    surface: *mut u8,
    ck_dest_overlay: [u32; 2],
    ck_dest_blt: [u32; 2],
    ck_src_overlay: [u32; 2],
    ck_src_blt: [u32; 2],
    pf: PixelFormat,
    caps: u32,
}

// ------------------------------------------------------------------ global state

struct Screen {
    hwnd: usize,
    width: u32,
    height: u32,
    front: usize,
    back: usize,
    dirty: bool,
    last_present: Option<Instant>,
    last_dirty: Option<Instant>,
    /// Since when something drawn has been waiting to be shown.
    dirty_since: Option<Instant>,
}

static SCREEN: Mutex<Screen> =
    Mutex::new(Screen { hwnd: 0, width: 640, height: 480, front: 0, back: 0, dirty: false, last_present: None, last_dirty: None, dirty_since: None });

static UNSUPPORTED_SEEN: Mutex<Option<HashSet<&'static str>>> = Mutex::new(None);

static TRACE_NOW: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Debug trace (DH_TRACE=1, or a `dh_trace.req` file): the first 4000 interesting calls.
static TRACE_N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
fn trace(msg: impl FnOnce() -> String) {
    let n = &TRACE_N;
    static ON: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var("DH_TRACE").is_ok_and(|v| v == "1"));
    if (*ON || TRACE_NOW.load(std::sync::atomic::Ordering::Relaxed))
        && n.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 4000
    {
        log::line(&msg());
    }
}

fn surf_name(p: P) -> String {
    let s = SCREEN.lock().unwrap();
    if p as usize == s.front { "FRONT".into() } else if p as usize == s.back { "BACK".into() } else if p.is_null() { "null".into() } else {
        let x = unsafe { &*(p as *const Surface) };
        format!("{}x{}@{:x}", x.width, x.height, p as usize & 0xffff)
    }
}

fn unsupported(name: &'static str) -> i32 {
    let mut g = UNSUPPORTED_SEEN.lock().unwrap();
    if g.get_or_insert_with(HashSet::new).insert(name) {
        log::line(&format!("unsupported DirectDraw call: {name}"));
    }
    DDERR_UNSUPPORTED
}

pub fn windowed() -> bool {
    !std::env::var("DH_FULLSCREEN").is_ok_and(|v| v == "1")
}

pub fn screen_size() -> (i32, i32) {
    let s = SCREEN.lock().unwrap();
    (s.width as i32, s.height as i32)
}

pub fn game_hwnd() -> HWND {
    SCREEN.lock().unwrap().hwnd as HWND
}

// ------------------------------------------------------------------ objects

#[repr(C)]
struct DirectDraw {
    vtbl: *const usize,
    refs: u32,
}

#[repr(C)]
struct Palette {
    vtbl: *const usize,
    refs: u32,
    /// PALETTEENTRY as u32: r | g<<8 | b<<16 | flags<<24
    entries: [u32; 256],
}

#[repr(C)]
struct Surface {
    vtbl: *const usize,
    refs: u32,
    width: u32,
    height: u32,
    pitch: u32,
    bits: *mut u8,
    hbm: HBITMAP,
    dc: HDC,
    dc_palette_stamp: u64,
    palette: *mut Palette,
    src_key: Option<(u8, u8)>,
    caps: u32,
    back: *mut Surface,
    clipper: *mut Clipper,
    /// HD layer, scale() times the size: 0xFFRRGGBB where HD art was drawn, 0 where the
    /// 8-bit pixel shows through. None until HD art reaches this surface.
    hd: Option<Vec<u32>>,
    /// Whether we looked for HD sprite art for this surface (atlases only).
    hd_checked: bool,
    /// A sprite atlas with HD art: its HD layer is fixed.
    atlas: bool,
    /// The button pictures its HD layer holds in place of the usual ones (buttons.rs).
    faces: crate::buttons::Faces,
    /// The 8-bit pixels at Lock/GetDC time, to find what the game drew directly.
    snap: Option<Vec<u8>>,
    /// How many different pictures the game wrote into this surface directly. Surfaces it
    /// keeps rewriting are scratch space, not textures: no more lookups after a few.
    content_changes: u32,
    /// Hash of the pixels at the last texture check.
    content_hash: u64,
    /// Blts from this surface since its picture last changed (for live upscaling).
    stable_uses: u32,
    /// A live upscale was asked for this picture.
    live_asked: bool,
    /// Sprites drawn here, in order, for the full-resolution composite at present().
    recs: Vec<Rec>,
    /// Per 8-bit pixel: the draw number of the last plain (non-sprite) write, so a later
    /// overlay covers the sprites under it. None until needed.
    stamp: Option<Vec<u32>>,
    /// Sprites a plain background copy just painted over, still drawn (without the stamp
    /// test) until the game draws them again or a moment passes: the game repaints a
    /// panel's background first and its buttons after, and a frame shown in between
    /// should not lose them.
    ghosts: Vec<(Rec, Instant)>,
    /// Where recent pieces of registered pictures sit in this surface: (the picture's
    /// width and height, its x and y minus ours). A later partial redraw is matched with
    /// these first. Last, the share of its pixels that equalled the picture when it was found.
    tex_offsets: Vec<(usize, usize, i32, i32, f32)>,
    /// A scope with lens circles was just composed here, its art past the low-res outline
    /// as spill: the next keyed copy takes that along.
    lens: std::cell::Cell<bool>,
    /// Holds a magnified piece of the hunt view (scope_piece), or a copy of one: a whole
    /// picture, not a sprite. Cleared when it is copied, keyed, over the hunt view.
    zoomed: std::cell::Cell<bool>,
    /// render_scope is copying a piece of the panorama here and says where it is from:
    /// no search for it (scope_piece).
    placed: bool,
    /// The corner those pieces took up, as wide and high as the biggest.
    pieces: (i32, i32),
}

/// A sprite the game drew from an art atlas: where it went, in this surface's pixels.
/// present() draws the sprite's own full-resolution PNG there, alpha blended over the
/// background, instead of the 8-bit pixels.
#[derive(Clone)]
struct Rec {
    src: *const Surface,
    sr: (i32, i32, i32, i32),
    dr: (f32, f32, f32, f32),
    clip: (i32, i32, i32, i32),
    key: Option<(u8, u8)>,
    id: u32,
    art: Option<std::sync::Arc<crate::art::SpriteArt>>,
    /// Where a keyed copy left the sprite visible (the lens of the scope: the copy skipped
    /// the corners of its square): a rectangle in this surface's pixels and, per pixel, 1
    /// where it shows. None: all of the clip.
    vis: Option<std::sync::Arc<((i32, i32, i32, i32), Vec<u8>)>>,
    /// Drawn mirrored left-right (a Blt with DDBLTFX_MIRRORLEFTRIGHT: deer walking west).
    flip: bool,
}

/// For render_scope (dh-game SCOPE_LENS_HOOK): the bounding box, in sprite pixels, of
/// the lens circles the art pack sets for the scope frame at `sr` of atlas `dds`.
pub unsafe fn scope_lens(dds: *mut u8, sr: *const i32, out: *mut i32) -> bool {
    if dds.is_null() || sr.is_null() || out.is_null() {
        return false;
    }
    let s = unsafe { &*(dds as *const Surface) };
    let r = unsafe { core::slice::from_raw_parts(sr, 4) };
    if !s.atlas {
        return false;
    }
    let Some((aim, _)) = crate::art::aim(s.width, s.height, ((r[0] + r[2]) / 2).max(0) as u32, ((r[1] + r[3]) / 2).max(0) as u32) else {
        return false;
    };
    if aim.lenses.is_empty() {
        return false;
    }
    let mut b = [i32::MAX, i32::MAX, i32::MIN, i32::MIN];
    for &(cx, cy, rr) in &aim.lenses {
        b[0] = b[0].min((cx - rr).floor() as i32);
        b[1] = b[1].min((cy - rr).floor() as i32);
        b[2] = b[2].max((cx + rr).ceil() as i32);
        b[3] = b[3].max((cy + rr).ceil() as i32);
    }
    for (i, v) in b.iter().enumerate() {
        unsafe { *out.add(i) = *v };
    }
    true
}

/// The picture of the coat of the deer being drawn, when it is not the pack's usual one.
fn coat_for(src: &Surface, sr: (i32, i32, i32, i32)) -> Option<std::sync::Arc<crate::coats::Picture>> {
    // Our own picture of the deer (looks.rs): the whole canvas, whatever is in the atlas there.
    if let Some(p) = crate::looks::current(src.width, src.height) {
        return Some(p);
    }
    if crate::coats::current() == 0 {
        return None;
    }
    crate::coats::picture(src.width, src.height, ((sr.0 + sr.2) / 2).max(0) as u32, ((sr.1 + sr.3) / 2).max(0) as u32)
}

/// The sprite art for an atlas rectangle, looked up once.
fn art_for(src: &Surface, sr: (i32, i32, i32, i32)) -> Option<std::sync::Arc<crate::art::SpriteArt>> {
    // A deer in another coat: that coat's picture of the same pose (kept by coats.rs).
    if let Some(e) = coat_for(src, sr) {
        return Some(e.art.clone());
    }
    type Key = (usize, u32, u32, i32, i32, i32, i32);
    static CACHE: Mutex<Option<std::collections::HashMap<Key, Option<std::sync::Arc<crate::art::SpriteArt>>>>> = Mutex::new(None);
    // The size too: a freed surface's address can come back as another atlas.
    let key = (src as *const Surface as usize, src.width, src.height, sr.0, sr.1, sr.2, sr.3);
    let mut c = CACHE.lock().unwrap();
    let c = c.get_or_insert_with(Default::default);
    if c.len() > 20000 {
        c.clear();
    }
    c.entry(key).or_insert_with(|| crate::art::sprite_art(src.width, src.height, ((sr.0 + sr.2) / 2).max(0) as u32, ((sr.1 + sr.3) / 2).max(0) as u32)).clone()
}

/// Draw numbers: records and plain writes are ordered by them.
static DRAW_NO: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);
fn next_draw() -> u32 {
    DRAW_NO.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}
fn isect(a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)) -> (i32, i32, i32, i32) {
    (a.0.max(b.0), a.1.max(b.1), a.2.min(b.2), a.3.min(b.3))
}
fn empty(r: (i32, i32, i32, i32)) -> bool {
    r.0 >= r.2 || r.1 >= r.3
}
fn contains(outer: (i32, i32, i32, i32), r: (i32, i32, i32, i32)) -> bool {
    r.0 >= outer.0 && r.1 >= outer.1 && r.2 <= outer.2 && r.3 <= outer.3
}

impl Surface {
    /// The game wrote plain pixels over r: sprites wholly under it are gone.
    fn cover(&mut self, r: (i32, i32, i32, i32)) {
        if !self.recs.is_empty() {
            self.recs.retain(|x| !contains(r, x.clip));
        }
    }
    fn stamp_buf(&mut self) -> &mut Vec<u32> {
        let n = (self.width * self.height) as usize;
        self.stamp.get_or_insert_with(|| vec![0; n])
    }
    /// Marks r as overwritten by an opaque draw: earlier sprites there no longer show.
    fn stamp_rect(&mut self, r: (i32, i32, i32, i32)) {
        let b = isect(r, (0, 0, self.width as i32, self.height as i32));
        if empty(b) || (self.recs.is_empty() && self.stamp.is_none()) {
            return;
        }
        let (no, w) = (next_draw(), self.width as usize);
        let st = self.stamp_buf();
        for y in b.1 as usize..b.3 as usize {
            st[y * w + b.0 as usize..y * w + b.2 as usize].fill(no);
        }
    }
    /// Whether all of the record's area inside r was overwritten after it.
    fn rec_hidden(&self, rec: &Rec, r: (i32, i32, i32, i32)) -> bool {
        let Some(st) = &self.stamp else { return false };
        let b = isect(isect(rec.clip, r), (0, 0, self.width as i32, self.height as i32));
        if empty(b) {
            return false;
        }
        let w = self.width as usize;
        (b.1.max(0) as usize..b.3.max(0) as usize).all(|y| st[y * w + b.0.max(0) as usize..y * w + b.2.max(0) as usize].iter().all(|&v| v >= rec.id))
    }
    /// How much of the record's area was overwritten after it (0..1).
    fn covered_part(&self, rec: &Rec) -> f32 {
        let Some(st) = &self.stamp else { return 0.0 };
        let b = isect(rec.clip, (0, 0, self.width as i32, self.height as i32));
        if empty(b) {
            return 1.0;
        }
        let w = self.width as usize;
        let mut n = 0usize;
        for y in b.1 as usize..b.3 as usize {
            n += st[y * w + b.0 as usize..y * w + b.2 as usize].iter().filter(|&&v| v >= rec.id).count();
        }
        n as f32 / ((b.2 - b.0) * (b.3 - b.1)) as f32
    }
    fn push_rec(&mut self, r: Rec) {
        if !self.ghosts.is_empty() {
            self.ghosts.retain(|(g, t)| t.elapsed() < GHOST_LIFE && !(g.sr == r.sr && g.clip == r.clip));
        }
        if self.recs.len() >= 8000 {
            self.recs.drain(..2000);
        }
        self.recs.push(r);
    }
}

#[repr(C)]
struct Clipper {
    vtbl: *const usize,
    refs: u32,
    hwnd: usize,
    /// SetClipList rectangles; Blt only writes inside them. Empty means no clipping.
    rects: Vec<(i32, i32, i32, i32)>,
}

struct Interfaces {
    dd1: *mut DirectDraw,
    dd2: *mut DirectDraw,
}

struct Sync<T>(UnsafeCell<T>);
unsafe impl<T> core::marker::Sync for Sync<T> {}
static IFACES: Sync<Interfaces> = Sync(UnsafeCell::new(Interfaces { dd1: core::ptr::null_mut(), dd2: core::ptr::null_mut() }));
static PALETTE_STAMP: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

fn guid(a: u32, b: u16, c: u16, d: [u8; 8]) -> [u8; 16] {
    let a = a.to_le_bytes();
    let b = b.to_le_bytes();
    let c = c.to_le_bytes();
    [a[0], a[1], a[2], a[3], b[0], b[1], c[0], c[1], d[0], d[1], d[2], d[3], d[4], d[5], d[6], d[7]]
}
fn iid_unknown() -> [u8; 16] {
    guid(0, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46])
}
fn iid_dd1() -> [u8; 16] {
    guid(0x6C14DB80, 0xA733, 0x11CE, [0xA5, 0x21, 0x00, 0x20, 0xAF, 0x0B, 0xE5, 0x60])
}
fn iid_dd2() -> [u8; 16] {
    guid(0xB3A6F3E0, 0x2B43, 0x11CF, [0xA2, 0xDE, 0x00, 0xAA, 0x00, 0xB9, 0x33, 0x56])
}
fn iid_dds1() -> [u8; 16] {
    guid(0x6C14DB81, 0xA733, 0x11CE, [0xA5, 0x21, 0x00, 0x20, 0xAF, 0x0B, 0xE5, 0x60])
}
fn iid_dds2() -> [u8; 16] {
    guid(0x57805885, 0x6EEC, 0x11CF, [0x94, 0x41, 0xA8, 0x23, 0x03, 0xC1, 0x0E, 0x27])
}
fn iid_dds3() -> [u8; 16] {
    guid(0xDA044E00, 0x69B2, 0x11D0, [0xA1, 0xD5, 0x00, 0xAA, 0x00, 0xB8, 0xDF, 0xBB])
}

/// Entry point: replaces the system DirectDrawCreate.
pub unsafe fn create(out: *mut P) -> i32 {
    unsafe {
        let ifs = &mut *IFACES.0.get();
        if ifs.dd1.is_null() {
            ifs.dd1 = Box::into_raw(Box::new(DirectDraw { vtbl: DD1_VTBL.as_ptr(), refs: 0 }));
            ifs.dd2 = Box::into_raw(Box::new(DirectDraw { vtbl: DD2_VTBL.as_ptr(), refs: 0 }));
        }
        (*ifs.dd1).refs += 1;
        *out = ifs.dd1 as P;
    }
    log::line("DirectDrawCreate -> Rust DirectDraw (windowed)");
    DD_OK
}

// ------------------------------------------------------------------ IDirectDraw / IDirectDraw2

unsafe extern "system" fn dd_qi(_this: P, iid: *const [u8; 16], out: *mut P) -> i32 {
    unsafe {
        let id = *iid;
        let ifs = &*IFACES.0.get();
        let p = if id == iid_dd2() {
            ifs.dd2
        } else if id == iid_dd1() || id == iid_unknown() {
            ifs.dd1
        } else {
            log::line(&format!("IDirectDraw::QueryInterface for unknown {:02x?}", &id[..4]));
            *out = core::ptr::null_mut();
            return E_NOINTERFACE;
        };
        (*p).refs += 1;
        *out = p as P;
    }
    DD_OK
}
unsafe extern "system" fn dd_addref(this: P) -> u32 {
    unsafe {
        let d = this as *mut DirectDraw;
        (*d).refs += 1;
        (*d).refs
    }
}
unsafe extern "system" fn dd_release(this: P) -> u32 {
    unsafe {
        let d = this as *mut DirectDraw;
        (*d).refs = (*d).refs.saturating_sub(1);
        (*d).refs
    }
}
unsafe extern "system" fn dd_compact(_this: P) -> i32 {
    DD_OK
}
unsafe extern "system" fn dd_create_clipper(_this: P, _flags: u32, out: *mut P, _outer: P) -> i32 {
    unsafe {
        *out = Box::into_raw(Box::new(Clipper { vtbl: CLIPPER_VTBL.as_ptr(), refs: 1, hwnd: 0, rects: Vec::new() })) as P;
    }
    DD_OK
}
unsafe extern "system" fn dd_create_palette(_this: P, _flags: u32, entries: *const u32, out: *mut P, _outer: P) -> i32 {
    unsafe {
        let mut p = Box::new(Palette { vtbl: PALETTE_VTBL.as_ptr(), refs: 1, entries: [0; 256] });
        if !entries.is_null() {
            core::ptr::copy_nonoverlapping(entries, p.entries.as_mut_ptr(), 256);
        }
        *out = Box::into_raw(p) as P;
    }
    PALETTE_STAMP.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    DD_OK
}

unsafe fn new_surface(w: u32, h: u32, caps: u32) -> *mut Surface {
    let pitch = (w + 3) & !3;
    #[repr(C)]
    struct Bmi {
        h: BITMAPINFOHEADER,
        c: [RGBQUAD; 256],
    }
    unsafe {
        let mut bmi: Bmi = core::mem::zeroed();
        bmi.h.biSize = core::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bmi.h.biWidth = w as i32;
        bmi.h.biHeight = -(h as i32);
        bmi.h.biPlanes = 1;
        bmi.h.biBitCount = 8;
        bmi.h.biCompression = BI_RGB;
        bmi.h.biClrUsed = 256;
        let mut bits: *mut c_void = core::ptr::null_mut();
        let hbm = CreateDIBSection(core::ptr::null_mut(), &bmi as *const Bmi as *const _, DIB_RGB_COLORS, &mut bits, core::ptr::null_mut(), 0);
        Box::into_raw(Box::new(Surface {
            vtbl: SURF_VTBL.as_ptr(),
            refs: 1,
            width: w,
            height: h,
            pitch,
            bits: bits as *mut u8,
            hbm,
            dc: core::ptr::null_mut(),
            dc_palette_stamp: 0,
            palette: core::ptr::null_mut(),
            src_key: None,
            caps,
            back: core::ptr::null_mut(),
        clipper: core::ptr::null_mut(),
            hd: None,
            hd_checked: false,
            atlas: false,
            faces: Default::default(),
            snap: None,
            content_changes: 0,
            content_hash: 0,
            stable_uses: 0,
            live_asked: false,
            recs: Vec::new(),
            stamp: None,
            ghosts: Vec::new(),
            tex_offsets: Vec::new(),
            lens: std::cell::Cell::new(false),
            zoomed: std::cell::Cell::new(false),
            placed: false,
            pieces: (0, 0),
        }))
    }
}

unsafe extern "system" fn dd_create_surface(_this: P, desc: *const SurfaceDesc, out: *mut P, _outer: P) -> i32 {
    unsafe {
        let d = *desc;
        let caps = if d.flags & DDSD_CAPS != 0 { d.caps } else { 0 };
        let (sw, sh) = {
            let s = SCREEN.lock().unwrap();
            (s.width, s.height)
        };
        if caps & CAPS_PRIMARY != 0 {
            let front = new_surface(sw, sh, caps | CAPS_FRONTBUFFER | CAPS_VISIBLE);
            if d.flags & DDSD_BACKBUFFERCOUNT != 0 && d.back_buffer_count > 0 {
                let back = new_surface(sw, sh, (caps & !(CAPS_PRIMARY | CAPS_FRONTBUFFER | CAPS_VISIBLE)) | CAPS_BACKBUFFER);
                (*front).back = back;
            }
            let mut s = SCREEN.lock().unwrap();
            s.front = front as usize;
            s.back = (*front).back as usize;
            *out = front as P;
            log::line(&format!("primary surface {sw}x{sh}x8 (back buffer: {})", !(*front).back.is_null()));
            return DD_OK;
        }
        let w = if d.flags & DDSD_WIDTH != 0 { d.width } else { sw };
        let h = if d.flags & DDSD_HEIGHT != 0 { d.height } else { sh };
        if w == 0 || h == 0 {
            return DDERR_INVALIDPARAMS;
        }
        let s = new_surface(w, h, caps);
        if d.flags & DDSD_CKSRCBLT != 0 {
            (*s).src_key = Some((d.ck_src_blt[0] as u8, d.ck_src_blt[1] as u8));
        }
        *out = s as P;
        log::line(&format!("surface {w}x{h} caps 0x{caps:x}"));
    }
    DD_OK
}
unsafe extern "system" fn dd_duplicate_surface(_this: P, _s: P, _out: P) -> i32 {
    unsupported("DuplicateSurface")
}

fn mode_desc(w: u32, h: u32) -> SurfaceDesc {
    let mut d: SurfaceDesc = unsafe { core::mem::zeroed() };
    d.size = 108;
    d.flags = DDSD_WIDTH | DDSD_HEIGHT | DDSD_PITCH | DDSD_PIXELFORMAT;
    d.width = w;
    d.height = h;
    d.pitch = w as i32;
    d.refresh = 60;
    d.pf = PF_8BIT;
    d
}

type EnumModesCb = unsafe extern "system" fn(*mut SurfaceDesc, P) -> i32;
unsafe extern "system" fn dd_enum_display_modes(_this: P, _flags: u32, _filter: P, ctx: P, cb: Option<EnumModesCb>) -> i32 {
    if let Some(cb) = cb {
        for (w, h) in [(640, 480), (800, 600), (1024, 768)] {
            let mut d = mode_desc(w, h);
            if unsafe { cb(&mut d, ctx) } == 0 {
                break;
            }
        }
    }
    DD_OK
}
unsafe extern "system" fn dd_enum_surfaces(_this: P, _f: u32, _d: P, _c: P, _cb: P) -> i32 {
    unsupported("EnumSurfaces")
}
unsafe extern "system" fn dd_flip_to_gdi(_this: P) -> i32 {
    DD_OK
}
unsafe extern "system" fn dd_get_caps(_this: P, drv: *mut u32, hel: *mut u32) -> i32 {
    for caps in [drv, hel] {
        if caps.is_null() {
            continue;
        }
        unsafe {
            let size = (*caps).max(4) as usize;
            core::ptr::write_bytes(caps as *mut u8, 0, size);
            *caps = size as u32;
            let set = |i: usize, v: u32| {
                if (i + 1) * 4 <= size {
                    *caps.add(i) = v;
                }
            };
            // dwCaps: BLT | BLTSTRETCH | COLORKEY | PALETTE | BLTCOLORFILL
            set(1, 0x40 | 0x200 | 0x40_0000 | 0x8000 | 0x0400_0000);
            set(3, 0x200); // dwCKeyCaps: SRCBLT
            set(6, 0x4 | 0x40); // dwPalCaps: 8BIT | ALLOW256
            set(15, 64 << 20); // dwVidMemTotal
            set(16, 64 << 20); // dwVidMemFree
        }
    }
    DD_OK
}
unsafe extern "system" fn dd_get_display_mode(_this: P, d: *mut SurfaceDesc) -> i32 {
    let s = SCREEN.lock().unwrap();
    unsafe { *d = mode_desc(s.width, s.height) };
    DD_OK
}
unsafe extern "system" fn dd_get_fourcc(_this: P, n: *mut u32, _c: P) -> i32 {
    if !n.is_null() {
        unsafe { *n = 0 };
    }
    DD_OK
}
unsafe extern "system" fn dd_get_gdi_surface(_this: P, out: *mut P) -> i32 {
    let f = SCREEN.lock().unwrap().front as *mut Surface;
    if f.is_null() {
        return DDERR_NOTFOUND;
    }
    unsafe {
        (*f).refs += 1;
        *out = f as P;
    }
    DD_OK
}
unsafe extern "system" fn dd_get_monitor_frequency(_this: P, f: *mut u32) -> i32 {
    unsafe { *f = 60 };
    DD_OK
}
unsafe extern "system" fn dd_get_scan_line(_this: P, l: *mut u32) -> i32 {
    unsafe { *l = 0 };
    DD_OK
}
unsafe extern "system" fn dd_get_vb_status(_this: P, b: *mut i32) -> i32 {
    unsafe { *b = 1 };
    DD_OK
}
unsafe extern "system" fn dd_initialize(_this: P, _g: P) -> i32 {
    DD_OK
}
unsafe extern "system" fn dd_restore_display_mode(_this: P) -> i32 {
    DD_OK
}
unsafe extern "system" fn dd_set_cooperative_level(_this: P, hwnd: HWND, flags: u32) -> i32 {
    SCREEN.lock().unwrap().hwnd = hwnd as usize;
    log::line(&format!("SetCooperativeLevel(flags 0x{flags:x}): staying windowed"));
    DD_OK
}
unsafe extern "system" fn dd1_set_display_mode(this: P, w: u32, h: u32, bpp: u32) -> i32 {
    unsafe { dd2_set_display_mode(this, w, h, bpp, 0, 0) }
}
unsafe extern "system" fn dd2_set_display_mode(_this: P, w: u32, h: u32, bpp: u32, _rate: u32, _flags: u32) -> i32 {
    if w == 0 || h == 0 || bpp != 8 {
        // The game's WM_ACTIVATEAPP handler (0x41d570) calls this with a
        // screen object that never set a mode (all zeros). Real DirectDraw
        // fails that call, and the game then skips restoring the surfaces.
        // Succeeding here made it touch a null surface and crash.
        log::line(&format!("SetDisplayMode({w}x{h}x{bpp}) rejected: invalid mode"));
        return DDERR_INVALIDPARAMS;
    }
    log::line(&format!("SetDisplayMode({w}x{h}x{bpp}) -> {w}x{h} window"));
    let hwnd = {
        let mut s = SCREEN.lock().unwrap();
        s.width = w;
        s.height = h;
        s.hwnd as HWND
    };
    if !hwnd.is_null() {
        unsafe { crate::window::setup(hwnd) };
    }
    DD_OK
}
unsafe extern "system" fn dd_wait_for_vblank(_this: P, _flags: u32, _ev: P) -> i32 {
    wait_vblank();
    DD_OK
}
/// Waits for the next ~60 Hz "vertical blank", as a real WaitForVerticalBlank or a
/// fullscreen Flip does. Without it the game's animation loops (the map walk) run as
/// fast as the CPU allows.
fn wait_vblank() {
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    let mut last = LAST.lock().unwrap();
    let frame = Duration::from_micros(16_667);
    if let Some(t) = *last {
        let next = t + frame;
        let now = Instant::now();
        if next > now {
            std::thread::sleep(next - now);
        }
    }
    *last = Some(Instant::now());
}
unsafe extern "system" fn dd_get_available_vidmem(_this: P, _caps: P, total: *mut u32, free: *mut u32) -> i32 {
    unsafe {
        if !total.is_null() {
            *total = 64 << 20;
        }
        if !free.is_null() {
            *free = 64 << 20;
        }
    }
    DD_OK
}

// ------------------------------------------------------------------ IDirectDrawPalette

unsafe extern "system" fn pal_qi(_this: P, _iid: P, out: *mut P) -> i32 {
    unsafe { *out = core::ptr::null_mut() };
    E_NOINTERFACE
}
unsafe extern "system" fn pal_addref(this: P) -> u32 {
    unsafe {
        let p = this as *mut Palette;
        (*p).refs += 1;
        (*p).refs
    }
}
unsafe extern "system" fn pal_release(this: P) -> u32 {
    unsafe {
        let p = this as *mut Palette;
        (*p).refs = (*p).refs.saturating_sub(1);
        (*p).refs // never freed: surfaces may still point at it
    }
}
unsafe extern "system" fn pal_get_caps(_this: P, c: *mut u32) -> i32 {
    unsafe { *c = 0x4 | 0x40 };
    DD_OK
}
unsafe extern "system" fn pal_get_entries(this: P, _f: u32, start: u32, n: u32, out: *mut u32) -> i32 {
    unsafe {
        let p = this as *const Palette;
        for i in 0..n.min(256u32.saturating_sub(start)) {
            *out.add(i as usize) = (*p).entries[(start + i) as usize];
        }
    }
    DD_OK
}
unsafe extern "system" fn pal_initialize(_this: P, _a: P, _b: u32, _c: P) -> i32 {
    DD_OK
}
unsafe extern "system" fn pal_set_entries(this: P, _f: u32, start: u32, n: u32, src: *const u32) -> i32 {
    unsafe {
        let p = this as *mut Palette;
        for i in 0..n.min(256u32.saturating_sub(start)) {
            (*p).entries[(start + i) as usize] = *src.add(i as usize);
        }
    }
    PALETTE_STAMP.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    // Palette fades change the picture without drawing.
    let front = SCREEN.lock().unwrap().front as *mut Surface;
    if !front.is_null() && unsafe { (*front).palette } == this as *mut Palette {
        mark_dirty(true);
    }
    DD_OK
}

// ------------------------------------------------------------------ IDirectDrawClipper

unsafe extern "system" fn clip_qi(_this: P, _iid: P, out: *mut P) -> i32 {
    unsafe { *out = core::ptr::null_mut() };
    E_NOINTERFACE
}
unsafe extern "system" fn clip_addref(_this: P) -> u32 {
    1
}
unsafe extern "system" fn clip_release(_this: P) -> u32 {
    0
}
unsafe extern "system" fn clip_get_clip_list(_this: P, _r: P, _l: P, _s: P) -> i32 {
    unsupported("Clipper::GetClipList")
}
unsafe extern "system" fn clip_get_hwnd(this: P, h: *mut usize) -> i32 {
    unsafe { *h = (*(this as *mut Clipper)).hwnd };
    DD_OK
}
unsafe extern "system" fn clip_initialize(_this: P, _a: P, _b: u32) -> i32 {
    DD_OK
}
unsafe extern "system" fn clip_is_changed(_this: P, b: *mut i32) -> i32 {
    unsafe { *b = 0 };
    DD_OK
}
unsafe extern "system" fn clip_set_clip_list(this: P, l: P, _f: u32) -> i32 {
    // RGNDATA: a 32-byte header (dwSize, iType, nCount, nRgnSize, rcBound), then nCount RECTs.
    let rects: Vec<(i32, i32, i32, i32)> = if l.is_null() {
        Vec::new()
    } else {
        unsafe {
            let n = *(l as *const u32).add(2) as usize;
            let r = (l as *const u8).add(32) as *const RECT;
            (0..n).map(|i| { let x = *r.add(i); (x.left, x.top, x.right, x.bottom) }).collect()
        }
    };
    trace(|| format!("Clipper::SetClipList {rects:?}"));
    unsafe { (*(this as *mut Clipper)).rects = rects };
    DD_OK
}
unsafe extern "system" fn clip_set_hwnd(this: P, _f: u32, h: usize) -> i32 {
    unsafe { (*(this as *mut Clipper)).hwnd = h };
    DD_OK
}

// ------------------------------------------------------------------ IDirectDrawSurface 1/2/3

fn surf<'a>(p: P) -> &'a mut Surface {
    unsafe { &mut *(p as *mut Surface) }
}

fn is_front(p: P) -> bool {
    p as usize != 0 && SCREEN.lock().unwrap().front == p as usize
}

unsafe extern "system" fn s_qi(this: P, iid: *const [u8; 16], out: *mut P) -> i32 {
    unsafe {
        let id = *iid;
        if id == iid_dds1() || id == iid_dds2() || id == iid_dds3() || id == iid_unknown() {
            surf(this).refs += 1;
            *out = this;
            return DD_OK;
        }
        log::line(&format!("Surface::QueryInterface for unknown {:02x?}", &id[..4]));
        *out = core::ptr::null_mut();
    }
    E_NOINTERFACE
}
unsafe extern "system" fn s_addref(this: P) -> u32 {
    let s = surf(this);
    s.refs += 1;
    s.refs
}
unsafe extern "system" fn s_release(this: P) -> u32 {
    let s = surf(this);
    s.refs = s.refs.saturating_sub(1);
    s.refs // kept alive: cheap, and avoids use-after-free if the game over-releases
}
unsafe extern "system" fn s_add_attached(_this: P, _s: P) -> i32 {
    unsupported("AddAttachedSurface")
}
unsafe extern "system" fn s_add_overlay_dirty(_this: P, _r: P) -> i32 {
    unsupported("AddOverlayDirtyRect")
}

fn clip_rect(r: *const RECT, w: u32, h: u32) -> (i32, i32, i32, i32) {
    if r.is_null() {
        (0, 0, w as i32, h as i32)
    } else {
        unsafe { ((*r).left, (*r).top, (*r).right, (*r).bottom) }
    }
}

unsafe fn copy_rect(dst: &mut Surface, dr: (i32, i32, i32, i32), src: &Surface, sr: (i32, i32, i32, i32), key: Option<(u8, u8)>) {
    unsafe { copy_rect_clipped(dst, dr, src, sr, key, &[], false) }
}

/// Runs `row` for every row 0..n, on several threads when `pixels` make it worth it. Each
/// row must write only what belongs to it.
fn in_rows(n: i32, pixels: usize, row: &dyn Fn(i32)) {
    static CORES: std::sync::LazyLock<usize> = std::sync::LazyLock::new(|| std::thread::available_parallelism().map_or(1, |c| c.get()).min(8));
    let threads = (pixels / 60_000).min(*CORES).min(n.max(1) as usize);
    if threads < 2 {
        (0..n).for_each(row);
        return;
    }
    struct Shared<'a>(&'a dyn Fn(i32));
    // The caller's surfaces are only read, but for each row's own pixels.
    unsafe impl core::marker::Sync for Shared<'_> {}
    impl Shared<'_> {
        fn run(&self, next: &std::sync::atomic::AtomicI32, n: i32) {
            loop {
                let a = next.fetch_add(8, std::sync::atomic::Ordering::Relaxed);
                if a >= n {
                    return;
                }
                (a..(a + 8).min(n)).for_each(self.0);
            }
        }
    }
    let shared = Shared(row);
    let next = std::sync::atomic::AtomicI32::new(0);
    std::thread::scope(|s| {
        for _ in 1..threads {
            s.spawn(|| shared.run(&next, n));
        }
        shared.run(&next, n);
    });
}

/// Copy (and scale) src_rect of src into dst_rect of dst, skipping colour-keyed pixels
/// and, when `clip` is not empty, pixels outside every clip rectangle (the game clips
/// the raised rifle to the view above the toolbar this way).
unsafe fn copy_rect_clipped(
    dst: &mut Surface, dr: (i32, i32, i32, i32), src: &Surface, sr: (i32, i32, i32, i32), key: Option<(u8, u8)>,
    clip: &[(i32, i32, i32, i32)], mirror: bool,
) {
    unsafe { copy_rect_clipped_(dst, dr, src, sr, key, clip, mirror) };
}
/// `mirror`: the source is copied mirrored left-right (DDBLTFX_MIRRORLEFTRIGHT): the
/// game draws deer facing west from the east-facing frames this way.
unsafe fn copy_rect_clipped_(
    dst: &mut Surface, dr: (i32, i32, i32, i32), src: &Surface, sr: (i32, i32, i32, i32), key: Option<(u8, u8)>,
    clip: &[(i32, i32, i32, i32)], mirror: bool,
) {
    let (dw, dh) = (dr.2 - dr.0, dr.3 - dr.1);
    let (sw, sh) = (sr.2 - sr.0, sr.3 - sr.1);
    if dw <= 0 || dh <= 0 || sw <= 0 || sh <= 0 {
        return;
    }
    // Source column for destination column offset `x` (0..dw), mirrored when asked.
    let src_x = |x: i32| -> i32 {
        let o = if sw == dw { x } else { (x as i64 * sw as i64 / dw as i64) as i32 };
        if mirror { sr.2 - 1 - o } else { sr.0 + o }
    };
    // The HD layer samples a reversed source rectangle for a mirrored copy.
    let hsr = if mirror { (sr.2, sr.1, sr.0, sr.3) } else { sr };
    // Same surface: read from a copy so overlapping moves work.
    let tmp: Vec<u8>;
    let (sbits, spitch) = if core::ptr::eq(dst as *const Surface, src as *const Surface) {
        tmp = unsafe { std::slice::from_raw_parts(src.bits, (src.pitch * src.height) as usize).to_vec() };
        (tmp.as_ptr(), src.pitch as i32)
    } else {
        (src.bits as *const u8, src.pitch as i32)
    };
    // The 8-bit pixels of a deer in another coat, matched to the screen's palette.
    let coat = coat_for(src, sr).map(|e| (e.art.rect, e.low(&screen_pal32()), e.own_shape));
    let own_shape = coat.as_ref().is_some_and(|c| c.2);
    // HD layer: carried along when the source has one (a copy if it is the destination).
    let k = scale();
    let _hd_guard = hd_lock();
    let src_hd: Option<std::borrow::Cow<[u32]>> = match &src.hd {
        // The atlas has some other sprite there.
        _ if own_shape => None,
        Some(h) if core::ptr::eq(dst as *const Surface, src as *const Surface) => Some(std::borrow::Cow::Owned(h.clone())),
        Some(h) => Some(std::borrow::Cow::Borrowed(unsafe { &*(h.as_slice() as *const [u32]) })),
        None => None,
    };
    let mut dst_hd = dst.hd.take();
    if dst_hd.is_none() && src_hd.is_some() {
        dst_hd = Some(vec![0u32; dst.width as usize * k * dst.height as usize * k]);
    }
    let pal = if dst_hd.is_some() { screen_pal32() } else { [0; 256] };
    let dst_key = dst.src_key;
    // Full-resolution composite: a sprite from an art atlas is recorded and drawn at
    // present(); a surface holding recorded sprites passes them on where it is copied.
    let same = core::ptr::eq(dst as *const Surface, src as *const Surface);
    // Only sprites with PNG art are drawn at present; the rest (map dots, ...) take the
    // old path, so a screen full of tiny markers costs nothing extra.
    // Only the hunt scene (sprites scaled into its scratch and world surfaces, both
    // bigger than the screen) takes the new path; menus, the map and the toolbar keep
    // the proven one.
    let scene = dst.width * dst.height > 640 * 480;
    let record = k > 1 && !same && scene && (src.atlas || crate::art::is_atlas_size(src.width, src.height)) && (sr.2 - sr.0) * (sr.3 - sr.1) >= 144 && art_for(src, sr).is_some();
    let carry = k > 1 && !same && !record && !src.recs.is_empty();
    let bounds = (0, 0, dst.width as i32, dst.height as i32);
    let clips: Vec<(i32, i32, i32, i32)> = if clip.is_empty() { vec![bounds] } else { clip.to_vec() };
    if key.is_none() {
        let full = contains(dr, bounds);
        if full {
            dst.ghosts.clear();
        }
        for c in &clips {
            let cl = isect(isect(dr, bounds), *c);
            // Not under the hunt view (a piece of the scene all the way round): the scope is
            // drawn anew over it for every picture, and the trees magnified for the last one
            // would lie over its ring.
            if !full && !carry && src.width != 2560 && !dst.recs.is_empty() {
                let now = Instant::now();
                let gone: Vec<Rec> = dst.recs.iter().filter(|x| contains(cl, x.clip) && !is_deer(x)).cloned().collect();
                dst.ghosts.retain(|(_, t)| t.elapsed() < GHOST_LIFE);
                dst.ghosts.extend(gone.into_iter().map(|g| (g, now)));
                if dst.ghosts.len() > 64 {
                    let n = dst.ghosts.len() - 64;
                    dst.ghosts.drain(..n);
                }
            }
            dst.cover(cl);
            dst.stamp_rect(cl);
        }
        // A copy split by a clip list (other windows over the game) covers a sprite piece
        // by piece: drop the ones now wholly painted over. Not ones only mostly painted
        // over: the per-pixel stamp already hides the covered part, and dropping them lost
        // the rest. A deer walking in front of a tree restores the background under it a
        // pixel further on every frame, and the tree was erased along its trail.
        if !dst.recs.is_empty() {
            let area = isect(dr, bounds);
            let recs = core::mem::take(&mut dst.recs);
            dst.recs = recs.into_iter().filter(|r| empty(isect(r.clip, area)) || dst.covered_part(r) < 1.0).collect();
        }
    }
    // HD pixels are left alone for sprites (drawn at present) and for keyed copies of
    // surfaces holding them (the sprite composite); a plain copy carries the background.
    let skip_hd = record || (carry && key.is_some());
    // Source parts the carried records stand for. Elsewhere in the source the game drew
    // without HD art (a sprite pose the pack has no picture for): those pixels must show
    // as 8-bit, not stay hidden under the HD background. A deer walking towards the
    // hunter vanished that way.
    let mut carried: Vec<(i32, i32, i32, i32, u32)> = Vec::new();
    // Whether the source drew something over the carried sprite (draw number `rid`) at
    // this source pixel: there the source's own art shows, not the sprite.
    let src_covered = |sx: i32, sy: i32, rid: u32| -> bool {
        src.stamp.as_ref().is_some_and(|st| sx >= 0 && sy >= 0 && sx < src.width as i32 && sy < src.height as i32 && st[sy as usize * src.width as usize + sx as usize] >= rid)
    };
    // Whether the source has HD art of its own at this pixel (the magnified picture
    // behind a carried sprite): that background is copied, not the destination's.
    let src_has_hd = |sx: i32, sy: i32| -> bool {
        src_hd.as_deref().is_some_and(|b| {
            let (sw_k, i) = (src.width as usize * k, (sy.max(0) as usize * k) * src.width as usize * k + sx.max(0) as usize * k);
            sw_k > 0 && b.get(i).is_some_and(|&v| v != 0)
        })
    };
    // A copy that carries sprites passes on what the source drew over them too, and its
    // own opaque pixels hide the sprites already in the destination (the binoculars and
    // scope: the ring and hands are drawn over the magnified view in a scratch surface,
    // which is then copied, keyed, over the hunt view with its own trees). `carry_base`
    // is older than the carried sprites, newer than everything else.
    let carry_base = if carry { next_draw() } else { 0 };
    // (the source sprite's draw number, its number here, where it landed)
    let mut occlusion: Vec<(u32, u32, (i32, i32, i32, i32))> = Vec::new();
    if record {
        for c in &clips {
            let cl = isect(isect(dr, bounds), *c);
            if !empty(cl) {
                dst.push_rec(Rec {
                    src: src as *const Surface, sr, dr: (dr.0 as f32, dr.1 as f32, dr.2 as f32, dr.3 as f32),
                    clip: cl, key, id: next_draw(), art: art_for(src, sr), vis: None, flip: mirror,
                });
            }
        }
    } else if carry {
        let (fx, fy) = (dw as f32 / sw as f32, dh as f32 / sh as f32);
        carried.reserve(src.recs.len());
        let mx = |x: f32| if mirror { dr.0 as f32 + (sr.2 as f32 - x) * fx } else { dr.0 as f32 + (x - sr.0 as f32) * fx };
        let my = |y: f32| dr.1 as f32 + (y - sr.1 as f32) * fy;
        let src_recs = src.recs.clone();
        for r in src_recs {
            let inter = isect(r.clip, sr);
            // Partly painted over in the source (a scratch surface reused for the next
            // sprite): stale.
            let (e, h) = (empty(inter), !empty(inter) && src.rec_hidden(&r, sr));
            if e || h {
                continue;
            }
            carried.push((inter.0, inter.1, inter.2, inter.3, r.id));
            let (ix0, ix1) = if mirror { (inter.2, inter.0) } else { (inter.0, inter.2) };
            let mapped = (mx(ix0 as f32).round() as i32, my(inter.1 as f32).round() as i32,
                mx(ix1 as f32).round() as i32, my(inter.3 as f32).round() as i32);
            for c in &clips {
                let cl = isect(isect(isect(mapped, dr), bounds), *c);
                if !empty(cl) {
                    let nid = next_draw();
                    if src.stamp.is_some() {
                        occlusion.push((r.id, nid, cl));
                    }
                    // Through a keyed copy the sprite shows only where the copy wrote.
                    let vis = if key.is_some() || r.vis.is_some() {
                        let mut m = vec![1u8; ((cl.2 - cl.0) * (cl.3 - cl.1)) as usize];
                        let mut any_hidden = false;
                        for ty in cl.1..cl.3 {
                            let sy = sr.1 + ((ty - dr.1) as i64 * sh as i64 / dh as i64) as i32;
                            for tx in cl.0..cl.2 {
                                let sx = src_x(tx - dr.0);
                                let inside = sx >= 0 && sy >= 0 && sx < src.width as i32 && sy < src.height as i32;
                                let mut shown = inside;
                                if inside {
                                    if let Some((lo, hi)) = key {
                                        let px = unsafe { *src.bits.add((sy * src.pitch as i32 + sx) as usize) };
                                        shown = !(px >= lo && px <= hi);
                                        // Keyed only because the 8-bit sprite itself is see-through
                                        // there (nothing drew over it since): the HD art's own alpha
                                        // decides. Otherwise the art is cut to the game's low-res
                                        // outline, blocky and without thin antlers, when a far deer
                                        // is shrunk to a few game pixels.
                                        if !shown && r.art.is_some() && !src_covered(sx, sy, r.id)
                                            && sx >= inter.0 && sy >= inter.1 && sx < inter.2 && sy < inter.3 {
                                            shown = true;
                                        }
                                    }
                                    if shown {
                                        if let Some(v) = &r.vis {
                                            let (vr, vm) = &**v;
                                            if sx >= vr.0 && sx < vr.2 && sy >= vr.1 && sy < vr.3 {
                                                shown = vm[((sy - vr.1) * (vr.2 - vr.0) + (sx - vr.0)) as usize] != 0;
                                            }
                                        }
                                    }
                                }
                                if !shown {
                                    any_hidden = true;
                                    m[((ty - cl.1) * (cl.2 - cl.0) + (tx - cl.0)) as usize] = 0;
                                }
                            }
                        }
                        if any_hidden { Some(std::sync::Arc::new((cl, m))) } else { None }
                    } else {
                        None
                    };
                    let (rx0, rx1) = if mirror { (r.dr.2, r.dr.0) } else { (r.dr.0, r.dr.2) };
                    dst.push_rec(Rec { dr: (mx(rx0), my(r.dr.1), mx(rx1), my(r.dr.3)), clip: cl, id: nid, vis, flip: r.flip ^ mirror, ..r.clone() });
                }
            }
        }
    }
    // A scope or the binoculars with lens circles set in the pack (aim/<SPRITE>.txt),
    // composed into a scratch surface: the magnified view shows inside the circles, the
    // art covers it where it is solid, and the rest shows what is behind, whatever the
    // original sprite's outline was.
    let lens = if key.is_some() && src.atlas && !is_screen(dst as *const Surface) {
        crate::art::aim(src.width, src.height, ((sr.0 + sr.2) / 2).max(0) as u32, ((sr.1 + sr.3) / 2).max(0) as u32)
            .filter(|(a, _)| !a.lenses.is_empty())
    } else {
        None
    };
    if lens.is_some() {
        dst.lens.set(true);
    }
    // The scope's edge comes along even when there are sprites in its glass.
    let lens_spill = key.is_some() && !same && src.lens.take();
    // The magnified view itself: it replaces the hunt view behind it, HD art included. With
    // new trees but no picture for the view in the pack, it has no HD art behind its trees,
    // and the hunt view's own trees showed in the glass there.
    let zoomed = !same && !src.atlas && src.zoomed.get();
    if zoomed {
        if key.is_none() {
            dst.zoomed.set(true);
        } else {
            src.zoomed.set(false);
        }
    }
    let map = if src_hd.is_some() { HdMap::new(k, hsr, dw, dh, src.width as usize, src.height as usize) } else { HdMap { k, cols: vec![], rows: vec![] } };
    let is_key = |p: u8| key.is_some_and(|(lo, hi)| p >= lo && p <= hi);
    // The sprite's mask colour (what the next copy treats as see-through): its corners.
    let lens_mask: Option<u8> = lens.as_ref().and_then(|(_, r)| {
        let (x0, y0, x1, y1) = (r.0 as i32, r.1 as i32, (r.0 + r.2) as i32 - 1, (r.1 + r.3) as i32 - 1);
        [(x0, y0), (x1, y0), (x0, y1), (x1, y1)].into_iter()
            .map(|(x, y)| unsafe { *sbits.add((y * spitch + x) as usize) })
            .find(|&p| !is_key(p))
    });
    let lens_fill: u8 = (0..=255u8).find(|&p| !is_key(p) && Some(p) != lens_mask).unwrap_or(0);
    let plain_no = if record { 0 } else if carry { carry_base } else { next_draw() };
    let dst_w = dst.width as usize;
    let mut stamp = if plain_no != 0 && (!dst.recs.is_empty() || dst.stamp.is_some()) { Some(core::mem::take(dst.stamp_buf())) } else { None };
    // Every row by itself: big copies are shared out over the processor's cores.
    let (dst_bits, dst_pitch, dst_height) = (dst.bits, dst.pitch as i32, dst.height as i32);
    let (dst_wd, src_atlas) = (dst.width as i32, src.atlas);
    let stamp_at = stamp.as_mut().map(|s| s.as_mut_ptr());
    let hd_at = dst_hd.as_mut().map(|h| h.as_mut_ptr());
    let hd_row = dst_w * k * k;
    let copy_row = |y: i32| {
        let ty = dr.1 + y;
        if ty < 0 || ty >= dst_height {
            return;
        }
        let sy = sr.1 + (y as i64 * sh as i64 / dh as i64) as i32;
        if sy < 0 || sy >= src.height as i32 {
            return;
        }
        let drow = unsafe { dst_bits.add((ty * dst_pitch) as usize) };
        let srow = unsafe { sbits.add((sy * spitch) as usize) };
        // This row of the stamps and of the HD layer; no other thread touches it.
        let mut stamp = stamp_at.map(|p| unsafe { std::slice::from_raw_parts_mut(p.add(ty as usize * dst_w), dst_w) });
        let mut dst_hd = hd_at.map(|p| unsafe { std::slice::from_raw_parts_mut(p.add(ty as usize * hd_row), hd_row) });
        for x in 0..dw {
            let tx = dr.0 + x;
            if tx < 0 || tx >= dst_wd {
                continue;
            }
            if !clip.is_empty() && !clip.iter().any(|c| tx >= c.0 && tx < c.2 && ty >= c.1 && ty < c.3) {
                continue;
            }
            let sx = src_x(x);
            if sx < 0 || sx >= src.width as i32 {
                continue;
            }
            let mut px = unsafe { *srow.add(sx as usize) };
            if let Some((r, low, own)) = &coat {
                let (cx, cy) = (sx - r.0 as i32, sy - r.1 as i32);
                if cx >= 0 && cy >= 0 && cx < r.2 as i32 && cy < r.3 as i32 {
                    if px != 1 || *own {
                        px = low[cy as usize * r.2 as usize + cx as usize];
                    }
                } else if *own {
                    px = 1;
                }
            }
            // Outside the lens circles and the solid art: hidden on purpose, sprites
            // magnified into the scratch surface included (they must not show past the
            // circle when it is copied, keyed, over the hunt view).
            let mut lens_hide = false;
            let mut lens_out = false;
            if let Some((aim, r)) = &lens {
                let (lx, ly) = ((sx - r.0 as i32) as f32 + 0.5, (sy - r.1 as i32) as f32 + 0.5);
                let in_lens = aim.lenses.iter().any(|&(cx, cy, rr)| (lx - cx).powi(2) + (ly - cy).powi(2) <= rr * rr);
                lens_out = !in_lens;
                let art = src_hd.as_deref().map_or(0, |b| {
                    let i = (sy as usize * k + k / 2) * src.width as usize * k + sx as usize * k + k / 2;
                    b.get(i).copied().unwrap_or(0)
                });
                let is_solid = |v: u32| v != 0 && v != HD_CLEAR && v >> 24 >= 0x80;
                // The binoculars (several circles): a pixel their rim only touches is rim too.
                // Trees and deer are drawn later, in whole pixels, and would lie over its
                // smooth edge in steps. Not for a scope: its thin reticle would get wider.
                let touched = |b: &[u32]| {
                    let (x, y, w) = (sx as usize * k, sy as usize * k, src.width as usize * k);
                    [(0, 0), (k - 1, 0), (0, k - 1), (k - 1, k - 1)].iter().any(|&(i, j)| b.get((y + j) * w + x + i).is_some_and(|&v| is_solid(v)))
                };
                let solid = is_solid(art) || (in_lens && aim.lenses.len() > 1 && src_hd.as_deref().is_some_and(touched));
                // Solid art inside the circle (the reticle drawn on the glass) is a real
                // pixel too, so sprites drawn later at present() (targets, deer) go behind it.
                px = if in_lens && !solid {
                    match key { Some((lo, _)) => lo, None => px }
                } else if solid {
                    if is_key(px) || Some(px) == lens_mask { lens_fill } else { px }
                } else {
                    lens_hide = true;
                    lens_mask.unwrap_or(match key { Some((lo, _)) => lo, None => px })
                };
            }
            // Beside the glass the magnified scene in the scratch surface is never shown, so the
            // art's soft edge must not be blended over it: it keeps its own alpha, and is
            // blended over the hunt view when the scratch surface is copied there.
            if lens_out && !skip_hd {
                if let Some(d) = dst_hd.as_deref_mut() {
                    for j in 0..k {
                        let at = (j * dst_w + tx as usize) * k;
                        d[at..at + k].fill(HD_CLEAR);
                    }
                }
            }
            let old = unsafe { *drow.add(tx as usize) };
            let keyed = key.is_some_and(|(lo, hi)| px >= lo && px <= hi);
            if lens_hide {
                if let Some(st) = stamp.as_mut() {
                    st[tx as usize] = plain_no;
                }
            }
            if keyed {
                // Transparent in the 8-bit sprite: the HD art may still reach past its
                // outline. Drawn as "spill" (alpha byte 0xFE), which the next direct
                // redraw of that area clears (hd_sync), as the 8-bit pixel underneath
                // never changed.
                if skip_hd && !lens_spill {
                    continue;
                }
                if let (Some(dh_buf), Some(b)) = (dst_hd.as_deref_mut(), src_hd.as_deref()) {
                    hd_block(dh_buf, dst_w, tx, 0, Some(b), &map, x, y, old, dst_key, &pal, if src_atlas { 2 } else { 1 });
                    // Solid HD art past the 8-bit outline (a weapon whose art is moved to
                    // its sight, or bigger than the old sprite) is drawn now, over the
                    // sprites recorded earlier: they must not be composed over it at
                    // present(). The shotgun's barrel went behind the targets.
                    if src_atlas {
                        let i = (sy as usize * k + k / 2) * src.width as usize * k + sx as usize * k + k / 2;
                        let solid = b.get(i).is_some_and(|&v| v != 0 && v != HD_CLEAR && v >> 24 >= 0x80);
                        if let (Some(st), true) = (stamp.as_mut(), solid) {
                            st[tx as usize] = plain_no;
                        }
                    }
                }
                continue;
            }
            unsafe { *drow.add(tx as usize) = px };
            // Where a sprite's HD art is see-through (the new art is narrower than the old
            // sprite), what is behind it must keep showing: no stamp there.
            let art_clear = src_atlas && src_hd.as_deref().is_some_and(|b| {
                let i = (sy as usize * k + k / 2) * src.width as usize * k + sx as usize * k + k / 2;
                b.get(i) == Some(&HD_CLEAR)
            });
            if let (Some(st), false) = (stamp.as_mut(), art_clear && !lens_hide) {
                st[tx as usize] = plain_no;
            }
            if skip_hd && !zoomed && (record || carried.iter().any(|c| sx >= c.0 && sx < c.2 && sy >= c.1 && sy < c.3 && !src_covered(sx, sy, c.4) && !src_has_hd(sx, sy))) {
                // The sprite itself is drawn at present(); the HD background stays.
                continue;
            }
            if let Some(dh_buf) = dst_hd.as_deref_mut() {
                // Past the scope's low-res outline its art is spill: marked as opaque, the
                // next copy leaves it out, and the outline gets steps and bright specks.
                hd_block(dh_buf, dst_w, tx, 0, src_hd.as_deref(), &map, x, y, old, dst_key, &pal, if lens_hide { 2 } else { 0 });
            }
        }
    };
    let pixels = dw as usize * dh as usize * if dst_hd.is_some() { k * k } else { 1 };
    in_rows(dh, pixels, &copy_row);
    if let Some(st) = stamp {
        dst.stamp = Some(st);
    }
    if !occlusion.is_empty() {
        // Where the source drew over a carried sprite after it, the sprite stays hidden here.
        if let Some(sst) = &src.stamp {
            let (sw_px, dw_px) = (src.width as i32, dst.width as usize);
            let dstamp = dst.stamp_buf();
            for (rid, nid, cl) in &occlusion {
                for ty in cl.1..cl.3 {
                    let sy = sr.1 + ((ty - dr.1) as i64 * sh as i64 / dh as i64) as i32;
                    if sy < 0 || sy >= src.height as i32 {
                        continue;
                    }
                    for tx in cl.0..cl.2 {
                        let sx = src_x(tx - dr.0);
                        if sx < 0 || sx >= sw_px {
                            continue;
                        }
                        // A keyed copy never wrote its see-through pixels.
                        if let Some((lo, hi)) = key {
                            let px = unsafe { *sbits.add((sy * spitch + sx) as usize) };
                            if px >= lo && px <= hi {
                                continue;
                            }
                        }
                        if sst[(sy * sw_px + sx) as usize] >= *rid {
                            let d = &mut dstamp[ty as usize * dw_px + tx as usize];
                            *d = (*d).max(*nid);
                        }
                    }
                }
            }
        }
    }
    if let Some(h) = dst_hd {
        dst.hd = Some(h);
    }
}

/// Clears the HD layer under an 8-bit rectangle (the game filled it with a colour).
fn hd_clear_rect(s: &mut Surface, r: (i32, i32, i32, i32)) {
    let k = scale();
    let (w, h) = (s.width as i32, s.height as i32);
    let _g = hd_lock();
    let Some(hd) = s.hd.as_mut() else { return };
    let (l, rr) = (r.0.clamp(0, w) as usize * k, r.2.clamp(0, w) as usize * k);
    for y in r.1.clamp(0, h) as usize * k..r.3.clamp(0, h) as usize * k {
        hd[y * w as usize * k + l..y * w as usize * k + rr].fill(0);
    }
}

/// A picture with HD art (the hunt panorama, the toolbar, the options board): its 8-bit
/// pixels as they were when the art was found, and the art. The game copies pieces of
/// these into other surfaces pixel by pixel (the binocular and scope view, the toolbar
/// strip, the options board), which loses the HD layer; such a piece is found here again
/// by its pixels and gets the picture's HD art.
struct TexSrc {
    w: usize,
    h: usize,
    px: Vec<u8>,
    hd: Vec<u32>,
}
static TEX_SRCS: Mutex<Vec<TexSrc>> = Mutex::new(Vec::new());

fn register_tex_src(s: &Surface) {
    let (w, h, pitch) = (s.width as usize, s.height as usize, s.pitch as usize);
    if w * h < 64 * 64 {
        return;
    }
    let Some(hd) = s.hd.clone() else { return };
    let src = unsafe { std::slice::from_raw_parts(s.bits, pitch * h) };
    let px: Vec<u8> = (0..h).flat_map(|y| src[y * pitch..y * pitch + w].iter().copied()).collect();
    let mut t = TEX_SRCS.lock().unwrap();
    t.retain(|x| !(x.w == w && x.h == h));
    if t.len() >= 16 {
        t.remove(0);
    }
    t.push(TexSrc { w, h, px, hd });
}

/// Surfaces whose direct writes are checked against TEX_SRCS: any the game builds itself
/// (the toolbar and the options board are copied from their pictures this way too), not
/// the screen and not sprite atlases.
fn tex_match_target(s: &Surface) -> bool {
    !s.atlas && !crate::art::is_atlas_size(s.width, s.height) && s.width * s.height >= 64 * 64 && !is_screen(s) && !TEX_SRCS.lock().unwrap().is_empty()
}

/// The game wrote bb (8-bit pixels) of `s` directly: where those pixels are a copy of a
/// registered panorama, give them its HD art.
fn tex_match(s: &mut Surface, bb: (usize, usize, usize, usize)) {
    let k = scale();
    let (w, pitch) = (s.width as usize, s.pitch as usize);
    let (bx0, by0, bx1, by1) = bb;
    let rows = by1 - by0;
    if bx1 - bx0 < 16 || rows < 4 {
        return;
    }
    let now = unsafe { std::slice::from_raw_parts(s.bits, pitch * s.height as usize) };
    let srcs = TEX_SRCS.lock().unwrap();
    let probe_y = by0 + rows / 2;
    let mut col = bx0;
    let mut hits = 0usize;
    // Share of the rows of columns [c, c+n) that equal the texture there.
    let band = |t: &TexSrc, sx: usize, sy0: usize, c: usize, n: usize| -> f32 {
        let mut eq = 0usize;
        for y in 0..rows {
            let a = &now[(by0 + y) * pitch + c..(by0 + y) * pitch + c + n];
            let b = &t.px[(sy0 + y) * t.w + sx..(sy0 + y) * t.w + sx + n];
            eq += a.iter().zip(b).filter(|(p, q)| p == q).count();
        }
        eq as f32 / (rows * n) as f32
    };
    // Share of the redrawn pixels that equal the picture at an offset.
    let score = |tw: usize, th: usize, dx: i32, dy: i32| -> f32 {
        let Some(t) = srcs.iter().find(|t| t.w == tw && t.h == th) else { return 0.0 };
        let (x0, x1) = ((bx0 as i32).max(-dx), (bx1 as i32).min(tw as i32 - dx));
        let (y0, y1) = ((by0 as i32).max(-dy), (by1 as i32).min(th as i32 - dy));
        if x0 >= x1 || y0 >= y1 {
            return 0.0;
        }
        let n = (x1 - x0) as usize;
        let eq: usize = (y0..y1).map(|y| {
            let a = &now[y as usize * pitch + x0 as usize..][..n];
            let b = &t.px[(y + dy) as usize * tw + (x0 + dx) as usize..][..n];
            a.iter().zip(b).filter(|(p, q)| p == q).count()
        }).sum();
        eq as f32 / (n * (y1 - y0) as usize) as f32
    };
    // Gives the pixels that equal the picture at an offset its art.
    let give = |s: &mut Surface, tw: usize, th: usize, dx: i32, dy: i32| {
        let Some(t) = srcs.iter().find(|t| t.w == tw && t.h == th) else { return };
        let _g = hd_lock();
        let hd = s.hd.get_or_insert_with(|| vec![0u32; w * k * s.height as usize * k]);
        for y in by0..by1 {
            let ty = y as i32 + dy;
            if ty < 0 || ty >= t.h as i32 {
                continue;
            }
            for x in bx0..bx1 {
                let tx = x as i32 + dx;
                if tx < 0 || tx >= t.w as i32 || now[y * pitch + x] != t.px[ty as usize * t.w + tx as usize] {
                    continue;
                }
                for j in 0..k {
                    let d = (y * k + j) * w * k + x * k;
                    let o = (ty as usize * k + j) * t.w * k + tx as usize * k;
                    hd[d..d + k].copy_from_slice(&t.hd[o..o + k]);
                }
            }
        }
        s.live_asked = true;
    };
    // The same piece as in an earlier redraw: pixels of this redraw that equal the picture
    // at a known offset get its art (a redraw of only part of the piece cannot be found
    // again by searching, and its neighbours kept their art). It must fit as well as when
    // it was found: snow and grass look much alike everywhere, and an old offset fits
    // most of their pixels by chance. The others would show the 8-bit picture, in blocks.
    let fits = s.tex_offsets.iter().enumerate()
        .map(|(i, &(tw, th, dx, dy, was))| (i, score(tw, th, dx, dy), was))
        .max_by(|a, b| a.1.total_cmp(&b.1));
    if let Some((i, sc, was)) = fits {
        if sc >= 0.97 || (sc >= 0.6 && sc >= was - 0.03) {
            let (tw, th, dx, dy, _) = s.tex_offsets[i];
            give(s, tw, th, dx, dy);
            if TRACE_NOW.load(std::sync::atomic::Ordering::Relaxed) {
                log::line(&format!("picture piece (known offset {dx},{dy}) in {}x{} at {bx0},{by0}-{bx1},{by1}: {sc:.2} equal", s.width, s.height));
            }
            return;
        }
    }
    while col < bx1 {
        let n = (bx1 - col).min(32);
        if n < 8 {
            break;
        }
        let probe = &now[probe_y * pitch + col..probe_y * pitch + col + n];
        // The piece may have sprites drawn over it (trees in the binocular view): the best
        // place where most of the pixels equal the picture's wins, not only a perfect one.
        let mut best: Option<(usize, usize, usize, f32)> = None; // (src index, sx, sy0, score)
        'srcs: for (si, t) in srcs.iter().enumerate() {
            for py in (probe_y - by0)..t.h.saturating_sub(by1 - probe_y - 1) {
                let row = &t.px[py * t.w..(py + 1) * t.w];
                let mut start = 0;
                while let Some(p) = row[start..].windows(n).position(|win| win == probe) {
                    let sx = start + p;
                    start = sx + 1;
                    if sx + n > t.w {
                        continue;
                    }
                    let sy0 = py - (probe_y - by0);
                    let sc = band(t, sx, sy0, col, n);
                    if sc >= 0.55 && best.is_none_or(|b| sc > b.3) {
                        best = Some((si, sx, sy0, sc));
                        if sc >= 0.97 {
                            break 'srcs;
                        }
                    }
                }
            }
        }
        let Some((si, sx, sy0, _)) = best else {
            if TRACE_NOW.load(std::sync::atomic::Ordering::Relaxed) {
                log::line(&format!("picture piece NOT found in {}x{} at col {col} of {bx0},{by0}-{bx1},{by1}", s.width, s.height));
            }
            col += 16;
            continue;
        };
        let t = &srcs[si];
        // How far right the piece goes: until 16 columns in a row are mostly different.
        let maxw = (bx1 - col).min(t.w - sx);
        let mut wm = n;
        let mut bad = 0usize;
        let mut x = n;
        while x < maxw {
            if band(t, sx + x, sy0, col + x, 1) < 0.35 {
                bad += 1;
                if bad >= 16 {
                    break;
                }
            } else {
                bad = 0;
                wm = x + 1;
            }
            x += 1;
        }
        let (dx, dy) = (sx as i32 - col as i32, sy0 as i32 - by0 as i32);
        s.tex_offsets.retain(|o| (o.0, o.1, o.2, o.3) != (t.w, t.h, dx, dy));
        s.tex_offsets.insert(0, (t.w, t.h, dx, dy, score(t.w, t.h, dx, dy)));
        s.tex_offsets.truncate(4);
        let _g = hd_lock();
        let hd = s.hd.get_or_insert_with(|| vec![0u32; w * k * s.height as usize * k]);
        // Only the pixels that really are the picture get its art; sprites drawn over it
        // keep theirs (a carried sprite is drawn at present, or the 8-bit pixel shows).
        for y in 0..rows {
            for x in 0..wm {
                if now[(by0 + y) * pitch + col + x] != t.px[(sy0 + y) * t.w + sx + x] {
                    continue;
                }
                for j in 0..k {
                    let d = ((by0 + y) * k + j) * w * k + (col + x) * k;
                    let o = ((sy0 + y) * k + j) * t.w * k + (sx + x) * k;
                    hd[d..d + k].copy_from_slice(&t.hd[o..o + k]);
                }
            }
        }
        hits += wm;
        col += wm;
    }
    // Nothing found by searching: the known offset that fits best, if it fits well enough.
    if let (0, Some((i, sc, _))) = (hits, fits) {
        if sc >= 0.6 {
            let o = &mut s.tex_offsets[i];
            o.4 = sc;
            let (tw, th, dx, dy, _) = *o;
            give(s, tw, th, dx, dy);
        }
    }
    if hits > 0 {
        // It has its art: no live upscale of the 8-bit copy over it.
        s.live_asked = true;
    }
    if hits > 0 && (TRACE_NOW.load(std::sync::atomic::Ordering::Relaxed) || std::env::var_os("DH_TRACE").is_some()) {
        log::line(&format!("picture piece in {}x{} at {bx0},{by0}-{bx1},{by1}: HD art for {hits} columns", s.width, s.height));
    }
}

/// For render_scope (dh-game SCOPE_PIECE_HOOK): it copies a piece of the panorama (left,
/// top, right, bottom there) into the corner of surface `dds`; called before and after.
/// The place is known, so the piece gets its art from there. Searching for it by its pixels
/// went wrong where the panorama's ends meet: the view is two pieces then, copied to the
/// same corner in turn, and the second was taken for the first, or was too narrow to find.
/// Part of the view showed the 8-bit picture until the binoculars had moved on.
/// A null `piece`: no more pieces, sprites come next.
pub unsafe fn scope_piece(dds: *mut u8, piece: *const i32, start: bool) {
    if dds.is_null() {
        return;
    }
    let s = unsafe { &mut *(dds as *mut Surface) };
    s.placed = start;
    if start {
        return;
    }
    if piece.is_null() {
        // The game composes the magnified trees and deer here next. Where a sprite's 8-bit
        // outline is wider than its HD art, what is left of the panorama's art would come
        // along as the background: light and dark specks round every tree.
        s.zoomed.set(false);
        let (w, h) = core::mem::take(&mut s.pieces);
        hd_clear_rect(s, (0, 0, w, h));
        return;
    }
    let r = unsafe { core::slice::from_raw_parts(piece, 4) };
    let (w, h) = (r[2] - r[0], r[3] - r[1]);
    if s.atlas || r[0] < 0 || r[1] < 0 || w <= 0 || h <= 0 || w > s.width as i32 || h > s.height as i32 {
        return;
    }
    s.pieces = (s.pieces.0.max(w), s.pieces.1.max(h));
    s.zoomed.set(true);
    if !place_piece(s, (r[0] as usize, r[1] as usize), (w as usize, h as usize)) && tex_match_target(s) {
        tex_match(s, (0, 0, w as usize, h as usize));
    }
}

/// Gives the piece of a registered picture at `at`, now in the corner of `s`, its art.
/// False if no picture has these pixels there.
fn place_piece(s: &mut Surface, at: (usize, usize), size: (usize, usize)) -> bool {
    let (k, w, pitch) = (scale(), s.width as usize, s.pitch as usize);
    let now = unsafe { std::slice::from_raw_parts(s.bits, pitch * s.height as usize) };
    let srcs = TEX_SRCS.lock().unwrap();
    let Some(t) = srcs.iter().find(|t| {
        at.0 + size.0 <= t.w && at.1 + size.1 <= t.h && {
            let eq: usize = (0..size.1).map(|y| {
                let (a, b) = (&now[y * pitch..][..size.0], &t.px[(at.1 + y) * t.w + at.0..][..size.0]);
                a.iter().zip(b).filter(|(p, q)| p == q).count()
            }).sum();
            eq * 10 >= size.0 * size.1 * 6
        }
    }) else { return false };
    let _g = hd_lock();
    let hd = s.hd.get_or_insert_with(|| vec![0u32; w * k * s.height as usize * k]);
    for y in 0..size.1 {
        for x in 0..size.0 {
            let same = now[y * pitch + x] == t.px[(at.1 + y) * t.w + at.0 + x];
            for j in 0..k {
                let d = (y * k + j) * w * k + x * k;
                let o = ((at.1 + y) * k + j) * t.w * k + (at.0 + x) * k;
                if same {
                    hd[d..d + k].copy_from_slice(&t.hd[o..o + k]);
                } else {
                    hd[d..d + k].fill(0);
                }
            }
        }
    }
    s.live_asked = true; // has its art
    true
}

/// Before the game draws into a surface's memory or DC: remember its pixels.
fn hd_snapshot(s: &mut Surface) {
    if (s.hd.is_some() || !s.recs.is_empty() || tex_match_target(s)) && !s.hd_checked_atlas() {
        let n = (s.pitch * s.height) as usize;
        s.snap = Some(unsafe { std::slice::from_raw_parts(s.bits, n) }.to_vec());
    }
}

/// After it: every 8-bit pixel the game changed shows through the HD layer again.
fn hd_sync(s: &mut Surface) {
    let Some(snap) = s.snap.take() else { return };
    let k = scale();
    let (w, pitch) = (s.width as usize, s.pitch as usize);
    let now = unsafe { std::slice::from_raw_parts(s.bits, snap.len()) };
    // Pixels the game wrote directly cover recorded sprites under them.
    if !s.recs.is_empty() || s.stamp.is_some() {
        let _g = hd_lock();
        let no = next_draw();
        let h = s.height as usize;
        let mut st = core::mem::take(s.stamp_buf());
        let (mut bx0, mut by0, mut bx1, mut by1) = (usize::MAX, usize::MAX, 0, 0);
        for y in 0..h {
            for x in 0..w {
                if now[y * pitch + x] != snap[y * pitch + x] {
                    st[y * w + x] = no;
                    (bx0, by0, bx1, by1) = (bx0.min(x), by0.min(y), bx1.max(x + 1), by1.max(y + 1));
                }
            }
        }
        s.stamp = Some(st);
        if bx0 < bx1 {
            // Sprites the game wholly painted over are gone.
            let bb = (bx0 as i32, by0 as i32, bx1 as i32, by1 as i32);
            let recs = core::mem::take(&mut s.recs);
            s.recs = recs.into_iter().filter(|r| empty(isect(r.clip, bb)) || s.covered_part(r) < 0.3).collect();
        }
    }
    let target = tex_match_target(s);
    let g = hd_lock();
    let Some(hd) = s.hd.as_mut() else {
        drop(g);
        if target {
            let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
            for y in 0..s.height as usize {
                let (a, b) = (&now[y * pitch..y * pitch + w], &snap[y * pitch..y * pitch + w]);
                if let Some(f) = a.iter().zip(b).position(|(p, q)| p != q) {
                    let l = a.iter().zip(b).rposition(|(p, q)| p != q).unwrap_or(f);
                    (x0, y0, x1, y1) = (x0.min(f), y0.min(y), x1.max(l + 1), y1.max(y + 1));
                }
            }
            if x0 < x1 && !s.placed {
                tex_match(s, (x0, y0, x1, y1));
            }
        }
        return;
    };
    let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
    for y in 0..s.height as usize {
        for x in 0..w {
            if now[y * pitch + x] != snap[y * pitch + x] {
                for j in 0..k {
                    let row = (y * k + j) * w * k + x * k;
                    hd[row..row + k].fill(0);
                }
                (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
            }
        }
    }
    // HD art that spilled past a sprite's 8-bit outline is redrawn by whatever the game
    // draws there next: in the area the game just redrew, drop it.
    static KEEP: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var_os("DH_KEEP_SPILL").is_some());
    if x0 < x1 && !*KEEP {
        for y in y0 * k..y1 * k {
            for v in &mut hd[y * w * k + x0 * k..y * w * k + x1 * k] {
                if *v >> 24 != 0xFF {
                    *v = 0;
                }
            }
        }
    }
    drop(g);
    if target && !s.placed && x0 < x1 {
        tex_match(s, (x0, y0, x1, y1));
    }
}

impl Surface {
    /// Sprite atlases keep their HD art whatever the game writes into them.
    fn hd_checked_atlas(&self) -> bool {
        self.atlas
    }
}

/// The first time a surface is drawn from: if it is a sprite atlas with HD art in the
/// mods folder, give it its HD layer.
unsafe fn ensure_atlas_hd(s: *mut Surface) {
    unsafe {
        if !(*s).hd_checked {
            (*s).hd_checked = true;
            if (*s).hd.is_none() {
                let hd = crate::art::atlas_hd((*s).width, (*s).height, scale());
                let _g = hd_lock();
                (*s).hd = hd;
                (*s).atlas = (*s).hd.is_some();
            }
        }
        live_upscale(&mut *s);
    }
}

/// Pictures the atlas has no place for go into its HD layer just before they are drawn: a
/// trophy mount in its coat (coats.rs), a button in its third state (buttons.rs).
unsafe fn dress(s: *mut Surface, sr: (i32, i32, i32, i32)) {
    let s = unsafe { &mut *s };
    let k = scale();
    let (w, h) = (s.width as usize * k, s.height as usize * k);
    if !s.atlas {
        return;
    }
    let (cx, cy) = (((sr.0 + sr.2) / 2).max(0) as u32, ((sr.1 + sr.3) / 2).max(0) as u32);
    let Some((r, tile)) = crate::coats::mount_tile(s.width, s.height, cx, cy, k).or_else(|| crate::buttons::tile(&mut s.faces, s.width, s.height, cx, cy, k)) else { return };
    let _g = hd_lock();
    let Some(hd) = s.hd.as_mut() else { return };
    let (x, y, tw) = (r.0 as usize * k, r.1 as usize * k, r.2 as usize * k);
    if x + tw > w || hd.len() < w * h {
        return;
    }
    for (row, line) in tile.chunks_exact(tw).enumerate().take_while(|(row, _)| y + row < h) {
        let at = (y + row) * w + x;
        hd[at..at + tw].copy_from_slice(line);
    }
}

/// A game-built picture that stays the same while it is drawn from: upscale it live.
fn live_upscale(s: &mut Surface) {
    if s.atlas || s.content_hash == 0 || s.content_changes > 4 || !crate::live::enabled() {
        return;
    }
    let key = (s as *mut Surface as usize, s.content_hash);
    if s.live_asked {
        if let Some(hd) = crate::live::take(key) {
            let _g = hd_lock();
            s.hd = Some(hd);
        }
        return;
    }
    s.stable_uses += 1;
    if s.stable_uses < 20 || s.width < 256 || s.height < 256 {
        return;
    }
    s.live_asked = true;
    let (w, h, pitch) = (s.width as usize, s.height as usize, s.pitch as usize);
    let q = palette_rgbquads(effective_palette(s));
    let px = unsafe { std::slice::from_raw_parts(s.bits, pitch * h) };
    let mut rgb = Vec::with_capacity(w * h * 3);
    for y in 0..h {
        for &i in &px[y * pitch..y * pitch + w] {
            let c = q[i as usize];
            rgb.extend_from_slice(&[c.rgbRed, c.rgbGreen, c.rgbBlue]);
        }
    }
    crate::log::line(&format!("live upscale {w}x{h} started"));
    crate::live::request(key, w, h, scale(), rgb);
}

/// After the game wrote into a surface's memory or DC (Unlock, ReleaseDC).
fn texture_check(s: *mut Surface) {
    if is_screen(s) {
        return;
    }
    let s = unsafe { &mut *s };
    if s.atlas || s.content_changes > 4 || crate::art::is_atlas_size(s.width, s.height) {
        return;
    }
    texture_hd(s);
}

fn is_screen(s: *const Surface) -> bool {
    let f = SCREEN.lock().unwrap().front as *const Surface;
    !f.is_null() && (core::ptr::eq(s, f) || core::ptr::eq(s, unsafe { (*f).back }) || is_side(s))
}

/// The hunt's scene, all the way round, holds hundreds of trees in full detail. Drawing the
/// ones in view for every picture made dense woods too slow, so they are painted into the
/// scene's HD layer once, exactly as present() would, when it is first shown.
unsafe fn settle_scene(src: *mut Surface) {
    let s = unsafe { &mut *src };
    let k = scale();
    if s.width != 2560 || s.recs.is_empty() || k < 2 || is_screen(src) {
        return;
    }
    let pal32 = screen_pal32();
    let _g = hd_lock();
    let (fw, fh) = (s.width as usize * k, s.height as usize * k);
    let Some(mut hd) = s.hd.take().filter(|h| h.len() == fw * fh) else { return };
    let t = Instant::now();
    {
        let (s, at) = (&*s, hd.as_mut_ptr() as usize);
        let row = |y: i32| unsafe {
            let y = y as usize;
            // This row belongs to this thread alone.
            let line = core::slice::from_raw_parts_mut((at as *mut u32).add(y * fw), fw);
            let old = line.to_vec();
            compose_line(s, Some(&old), None, &pal32, k, y, 0, fw, line);
        };
        in_rows(fh as i32, fw * fh, &row);
    }
    unsafe { draw_recs(s, &mut hd, fw, fh, k, &pal32) };
    for p in hd.iter_mut() {
        *p |= 0xFF00_0000;
    }
    s.hd = Some(hd);
    let n = s.recs.len();
    s.recs.clear();
    s.ghosts.clear();
    s.stamp = None;
    crate::log::line(&format!("scene: {n} trees painted in, {} ms", t.elapsed().as_millis()));
}

/// The surfaces for what is beside the hunt view (sides.rs): as large as the screen.
static SIDES: [std::sync::atomic::AtomicUsize; 2] = [const { std::sync::atomic::AtomicUsize::new(0) }; 2];

fn is_side(s: *const Surface) -> bool {
    SIDES.iter().any(|a| a.load(std::sync::atomic::Ordering::Relaxed) == s as usize)
}

/// The left (0) or right (1) one, empty.
pub fn side_surface(i: usize) -> *mut u8 {
    use std::sync::atomic::Ordering::Relaxed;
    if SIDES[i].load(Relaxed) == 0 {
        let s = unsafe { new_surface(crate::view::GW as u32, crate::view::GH as u32, CAPS_BACKBUFFER) };
        SIDES[i].store(s as usize, Relaxed);
    }
    let p = SIDES[i].load(Relaxed) as *mut Surface;
    let s = unsafe { &mut *p };
    s.recs.clear();
    s.ghosts.clear();
    s.stamp = None;
    p as *mut u8
}

/// Composes the columns x0..x1 (game pixels) of a side at the frame's scale, as present()
/// does the view. `out` is a whole frame.
pub fn compose_side(i: usize, x0: usize, x1: usize, out: &mut Vec<u32>) {
    let p = SIDES[i].load(std::sync::atomic::Ordering::Relaxed) as *const Surface;
    let s = unsafe { &*p };
    let k = scale();
    let (fw, fh) = (s.width as usize * k, s.height as usize * k);
    out.resize(fw * fh, 0);
    let pal32 = screen_pal32();
    let _g = hd_lock();
    let hd = s.hd.as_deref().filter(|h| h.len() >= fw * fh);
    for (y, row) in out.chunks_exact_mut(fw).enumerate() {
        unsafe { compose_row(s, hd, None, &pal32, k, y, x0 * k, x1 * k, row) };
    }
    unsafe { draw_recs(s, out, fw, fh, k, &pal32) };
}

/// A surface the game filled itself (a background, the ground texture): look up HD art
/// for these exact pixels in `<mods>/textures/<w>x<h>_<hash>.png`, or dump them for
/// upscaling (DH_DUMP=<folder>).
fn texture_hd(s: &mut Surface) {
    let (w, h, pitch) = (s.width as usize, s.height as usize, s.pitch as usize);
    if w * h < 64 * 64 {
        return;
    }
    let px = unsafe { std::slice::from_raw_parts(s.bits, pitch * h) };
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for y in 0..h {
        for &b in &px[y * pitch..y * pitch + w] {
            hash = (hash ^ b as u64).wrapping_mul(0x0100_0000_01b3);
        }
    }
    if hash == s.content_hash {
        return;
    }
    s.content_hash = hash;
    s.content_changes += 1;
    s.stable_uses = 0;
    s.live_asked = false;
    if s.content_changes > 4 {
        return;
    }
    let name = format!("{w}x{h}_{hash:016x}");
    let t0 = std::time::Instant::now();
    if let Some(hd) = crate::art::texture_hd(&name, w, h, scale()) {
        let _g = hd_lock();
        s.hd = Some(hd);
        s.live_asked = true; // has its art
        crate::log::line(&format!("texture {name}: HD art loaded in {} ms", t0.elapsed().as_millis()));
        register_tex_src(s);
    } else if let Some(dir) = std::env::var_os("DH_DUMP") {
        let q = palette_rgbquads(effective_palette(s));
        let pal: Vec<[u8; 3]> = q.iter().map(|c| [c.rgbRed, c.rgbGreen, c.rgbBlue]).collect();
        let rows: Vec<u8> = (0..h).flat_map(|y| px[y * pitch..y * pitch + w].iter().copied()).collect();
        crate::art::dump_texture(std::path::Path::new(&dir), &name, w, h, &rows, &pal);
    }
}
/// Held while an HD layer is read or changed: present() runs on the watchdog thread too.
static HD_LOCK: Mutex<()> = Mutex::new(());
fn hd_lock() -> std::sync::MutexGuard<'static, ()> {
    HD_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

/// HD layer value: transparent. In sprite atlases an HD art pixel that is see-through;
/// elsewhere a pixel of a scratch surface no art has covered yet. Atlases also keep soft
/// edges: alpha 2..254 in the top byte, blended when drawn.
pub const HD_CLEAR: u32 = 0x0100_0000;

/// The current screen palette as 0xRRGGBB.
fn screen_pal32() -> [u32; 256] {
    let f = SCREEN.lock().unwrap().front as *const Surface;
    let p = if f.is_null() { core::ptr::null() } else { unsafe { (*f).palette as *const Palette } };
    let q = palette_rgbquads(p);
    core::array::from_fn(|i| (q[i].rgbRed as u32) << 16 | (q[i].rgbGreen as u32) << 8 | q[i].rgbBlue as u32)
}

/// Where the HD pixels of a blit come from, worked out once per column and row.
struct HdMap {
    k: usize,
    cols: Vec<HdStep>,
    /// Offsets of whole rows.
    rows: Vec<HdStep>,
}
struct HdStep {
    /// The source pixel nearest to the middle.
    near: usize,
    /// The two source pixels that are mixed, and the second one's share (of 256).
    a: usize,
    b: usize,
    w: u32,
}

impl HdMap {
    /// A copy of `sr` (its sides swapped for a mirrored one) from a surface s_w x s_h to
    /// a dw x dh rectangle.
    fn new(k: usize, sr: (i32, i32, i32, i32), dw: i32, dh: i32, s_w: usize, s_h: usize) -> HdMap {
        let shrink = (sr.2 - sr.0).abs() as i64 > dw as i64 * 3 / 2 || (sr.3 - sr.1).abs() as i64 > dh as i64 * 3 / 2;
        let line = |s0: i32, s1: i32, d: i32, size: usize, stride: usize| -> Vec<HdStep> {
            let (kk, d) = (k as i64, d as i64);
            let (len, start) = ((s1 - s0) as i64, s0 as i64 * kk);
            let last = (size * k) as i64 - 1;
            // Stay inside this sprite's own rectangle: past it lies the next sprite.
            let (lo, hi) = ((s0.min(s1) as i64 * kk).max(0), (s0.max(s1) as i64 * kk - 1).min(last));
            let inside = |v: i64| v.clamp(lo, hi.max(lo)).clamp(0, last.max(0)) as usize * stride;
            (0..d * kk)
                .map(|i| {
                    // f in half destination pixels.
                    let at = |f: i64| inside((start * 2 + (i * 2 + f) * len / d) / 2);
                    if shrink {
                        // So far-away art doesn't sparkle.
                        return HdStep { near: at(1), a: at(0), b: at(2), w: 128 };
                    }
                    // Position in 1/256 source pixels, pixel centres at +128.
                    let p = start * 256 + (i * 256 + 128) * len / d - 128;
                    let p0 = p.div_euclid(256);
                    HdStep { near: at(1), a: inside(p0), b: inside(p0 + 1), w: p.rem_euclid(256) as u32 }
                })
                .collect()
        };
        HdMap { k, cols: line(sr.0, sr.2, dw, s_w, 1), rows: line(sr.1, sr.3, dh, s_h, s_w * k) }
    }
}

/// Writes the k x k HD pixels behind the 8-bit pixel (tx, ty) that a blit just wrote.
/// (x, y) is the pixel's place in the blit; `map` says where its HD pixels come from.
///
/// HD art is composited with its own per-pixel alpha ("over"), whatever the 8-bit
/// sprite's outline says: the 8-bit pixel only decides whether the game wrote there.
/// Layer values: 0 = no HD (the 8-bit pixel shows), HD_CLEAR = see-through, otherwise
/// alpha in the top byte (0xFF opaque, 0xFE opaque spill past the 8-bit outline,
/// 2..0xFD partly see-through) over straight RGB.
#[allow(clippy::too_many_arguments)]
fn hd_block(
    dst: &mut [u32], dst_w: usize, tx: i32, ty: i32, src: Option<&[u32]>, map: &HdMap, x: i32, y: i32, old: u8,
    dst_key: Option<(u8, u8)>, pal: &[u32; 256], keyed: u8,
) {
    let k = map.k;
    let dwk = dst_w * k;
    let Some(sbuf) = src else {
        if keyed == 0 {
            for j in 0..k {
                let row = (ty as usize * k + j) * dwk + tx as usize * k;
                dst[row..row + k].fill(0);
            }
        }
        return;
    };
    let cols = &map.cols[x as usize * k..(x as usize + 1) * k];
    for j in 0..k {
        let row = (ty as usize * k + j) * dwk + tx as usize * k;
        let r = &map.rows[y as usize * k + j];
        for (i, c) in cols.iter().enumerate() {
            let di = row + i;
            let v = sbuf[r.near + c.near];
            if v == 0 {
                // No HD art here: the 8-bit pixel shows (or, keyed, nothing was drawn).
                if keyed == 0 {
                    dst[di] = 0;
                }
                continue;
            }
            // Over a see-through 8-bit pixel: HD art from an atlas, or art carried along
            // from a surface it was drawn into (anything there is spill).
            if keyed != 0 && (v == HD_CLEAR || (keyed == 1 && v >> 24 == 0xFF)) {
                continue;
            }
            let solid = if keyed != 0 { 0xFE00_0000 } else { 0xFF00_0000 };
            // One source pixel, opaque (most of the scenery): it is the result.
            if c.w | r.w == 0 && v >> 24 >= 0xFE {
                dst[di] = solid | v & 0xFF_FFFF;
                continue;
            }
            // Source colour and alpha: bilinear when enlarging, so close-up art is smooth
            // instead of blocky; the average of 4 samples when shrinking.
            let (mut sa, mut sr_, mut sg, mut sb) = (0u32, 0u32, 0u32, 0u32);
            let taps = [
                (sbuf[r.a + c.a], (256 - c.w) * (256 - r.w) / 256),
                (sbuf[r.a + c.b], c.w * (256 - r.w) / 256),
                (sbuf[r.b + c.a], (256 - c.w) * r.w / 256),
                (sbuf[r.b + c.b], c.w * r.w / 256),
            ];
            let mut wsum = 0u32;
            for &(p, w) in &taps {
                // Nearly clear pixels are dropped: faint keying leftovers otherwise
                // pile up into grey lines where sprites are composed.
                let a = match p { 0 | HD_CLEAR => 0, _ if p >> 24 < 24 => 0, _ => (p >> 24).min(0xFF) };
                let a = if a >= 0xFE { 0xFF } else { a };
                wsum += w;
                sa += a * w;
                sr_ += ((p >> 16) & 0xFF) * a * w;
                sg += ((p >> 8) & 0xFF) * a * w;
                sb += (p & 0xFF) * a * w;
            }
            let n = wsum.max(1);
            let a = sa / n;
            // What is under it.
            let d = dst[di];
            let (ua, ur, ug, ub) = if d == HD_CLEAR {
                (0, 0, 0, 0)
            } else if d == 0 {
                // No HD under it, only an 8-bit pixel: often a scratch surface's fill
                // colour (black), which must not darken the edges. Keep the art's own
                // alpha; it is blended when that surface is drawn out, or at present.
                // Pure black is the fill of the scratch surfaces the game composes
                // sprites in: treat it as nothing.
                if keyed != 0 || dst_key.is_some_and(|(lo, hi)| old >= lo && old <= hi) || pal[old as usize] & 0xFF_FFFF == 0 {
                    (0, 0, 0, 0)
                } else {
                    let c = pal[old as usize];
                    (0xFF, (c >> 16) & 0xFF, (c >> 8) & 0xFF, c & 0xFF)
                }
            } else {
                let da = d >> 24;
                (if da >= 0xFE { 0xFF } else { da }, (d >> 16) & 0xFF, (d >> 8) & 0xFF, d & 0xFF)
            };
            if a == 0 {
                // See-through art: what was there stays (the 8-bit pixel under changed,
                // so pin it down as HD).
                if keyed == 0 {
                    dst[di] = if ua == 0 || d == 0 { HD_CLEAR } else { (ua.min(0xFF) << 24) | (ur << 16) | (ug << 8) | ub };
                    if d != 0 && ua >= 0xFE { dst[di] |= 0xFF00_0000; }
                }
                continue;
            }
            // Straight-alpha "over".
            let inv = 255 - a;
            let oa = a + (ua * inv + 127) / 255;
            let mix = |s_pm: u32, u: u32| -> u32 {
                let num = s_pm / n + (u * ua * inv + 127) / 255;
                (num / oa.max(1)).min(255)
            };
            let c = (mix(sr_, ur) << 16) | (mix(sg, ug) << 8) | mix(sb, ub);
            dst[di] = if oa >= 0xFE {
                solid | c
            } else if oa < 2 {
                HD_CLEAR
            } else {
                (oa << 24) | c
            };
        }
    }
}

unsafe fn fill_rect(dst: &mut Surface, r: (i32, i32, i32, i32), color: u8) {
    hd_clear_rect(dst, r);
    let b = isect(r, (0, 0, dst.width as i32, dst.height as i32));
    let _g = hd_lock();
    dst.cover(b);
    if !empty(b) && (!dst.recs.is_empty() || dst.stamp.is_some()) {
        let (no, w) = (next_draw(), dst.width as usize);
        let st = dst.stamp_buf();
        for y in b.1 as usize..b.3 as usize {
            st[y * w + b.0 as usize..y * w + b.2 as usize].fill(no);
        }
    }
    let l = r.0.clamp(0, dst.width as i32);
    let rr = r.2.clamp(0, dst.width as i32);
    for y in r.1.clamp(0, dst.height as i32)..r.3.clamp(0, dst.height as i32) {
        if rr > l {
            unsafe { core::ptr::write_bytes(dst.bits.add((y as u32 * dst.pitch + l as u32) as usize), color, (rr - l) as usize) };
        }
    }
}

unsafe extern "system" fn s_blt(this: P, dr: *const RECT, src: P, sr: *const RECT, flags: u32, fx: *const u32) -> i32 {
    trace(|| format!("Blt {} {:?} <- {} {:?} flags {:x}", surf_name(this), clip_rect(dr, 0, 0), surf_name(src), clip_rect(sr, 0, 0), flags));
    unsafe {
        let d = surf(this);
        let drect = clip_rect(dr, d.width, d.height);
        if flags & DDBLT_COLORFILL != 0 {
            let color = if fx.is_null() { 0 } else { *fx.add(20) as u8 }; // DDBLTFX.dwFillColor
            fill_rect(d, drect, color);
        } else if !src.is_null() {
            ensure_atlas_hd(src as *mut Surface);
            let s = surf(src);
            let key = if flags & DDBLT_KEYSRCOVERRIDE != 0 && !fx.is_null() {
                Some((*fx.add(23) as u8, *fx.add(24) as u8)) // DDBLTFX.ddckSrcColorkey
            } else if flags & DDBLT_KEYSRC != 0 {
                s.src_key
            } else {
                None
            };
            let srect = clip_rect(sr, s.width, s.height);
            dress(src as *mut Surface, srect);
            let clip: &[(i32, i32, i32, i32)] = if d.clipper.is_null() { &[] } else { &(*d.clipper).rects };
            // DDBLT_DDFX with DDBLTFX.dwDDFX & DDBLTFX_MIRRORLEFTRIGHT.
            let mirror = flags & 0x800 != 0 && !fx.is_null() && *fx.add(1) & 2 != 0;
            copy_rect_clipped(d, drect, s, srect, key, clip, mirror);
        } else {
            return unsupported("Blt without source or colour fill");
        }
    }
    if is_front(this) {
        damage(clip_rect(dr, surf(this).width, surf(this).height));
        mark_dirty(false);
    }
    DD_OK
}
unsafe extern "system" fn s_blt_batch(_this: P, _a: P, _n: u32, _f: u32) -> i32 {
    unsupported("BltBatch")
}
/// The hunt view's left edge in the 2560-wide panorama, from its last copy to the screen.
pub static VIEW_X: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(-1);

unsafe extern "system" fn s_blt_fast(this: P, x: u32, y: u32, src: P, sr: *const RECT, trans: u32) -> i32 {
    trace(|| format!("BltFast {} {x},{y} <- {} {:?} {trans:x}", surf_name(this), surf_name(src), clip_rect(sr, 0, 0)));
    if src.is_null() {
        return DDERR_INVALIDPARAMS;
    }
    unsafe {
        ensure_atlas_hd(src as *mut Surface);
        settle_scene(src as *mut Surface);
        let d = surf(this);
        let s = surf(src);
        let srect = clip_rect(sr, s.width, s.height);
        dress(src as *mut Surface, srect);
        let (x, y) = (x as i32, y as i32);
        let drect = (x, y, x + srect.2 - srect.0, y + srect.3 - srect.1);
        let key = if trans & DDBLTFAST_SRCCOLORKEY != 0 { s.src_key } else { None };
        if s.width == 2560 && is_screen(d) && !is_side(d) {
            // Often only the part around a moving deer is copied: count back to the view's edge.
            VIEW_X.store((srect.0 - x).rem_euclid(2560), std::sync::atomic::Ordering::Relaxed);
        }
        copy_rect(d, drect, s, srect, key);
    }
    if is_front(this) {
        let r = clip_rect(sr, surf(src).width, surf(src).height);
        damage((x as i32, y as i32, x as i32 + r.2 - r.0, y as i32 + r.3 - r.1));
        mark_dirty(false);
    }
    DD_OK
}
unsafe extern "system" fn s_delete_attached(_this: P, _f: u32, _s: P) -> i32 {
    unsupported("DeleteAttachedSurface")
}
type EnumSurfCb = unsafe extern "system" fn(P, *mut SurfaceDesc, P) -> i32;
unsafe extern "system" fn s_enum_attached(this: P, ctx: P, cb: Option<EnumSurfCb>) -> i32 {
    let back = surf(this).back;
    if let (Some(cb), false) = (cb, back.is_null()) {
        unsafe {
            (*back).refs += 1;
            let mut d = desc_of(&*back, false);
            cb(back as P, &mut d, ctx);
        }
    }
    DD_OK
}
unsafe extern "system" fn s_enum_overlay_z(_this: P, _f: u32, _c: P, _cb: P) -> i32 {
    unsupported("EnumOverlayZOrders")
}
unsafe extern "system" fn s_flip(this: P, _target: P, _flags: u32) -> i32 {
    trace(|| format!("Flip {}", surf_name(this)));
    // A fullscreen flip shows the new frame at the next vertical blank, so the game
    // never draws more than one frame per refresh.
    // When drawing takes longer than the game's step, some pictures are left out instead,
    // so the game keeps its speed; at least every sixth one is shown.
    static LEFT_OUT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let skip = dh_game::engine::small::step_is_late() && LEFT_OUT.load(std::sync::atomic::Ordering::Relaxed) < 5;
    LEFT_OUT.store(if skip { LEFT_OUT.load(std::sync::atomic::Ordering::Relaxed) + 1 } else { 0 }, std::sync::atomic::Ordering::Relaxed);
    if !skip {
        wait_vblank();
    }
    let front = this as *mut Surface;
    let back = surf(this).back;
    // Copy instead of swap: the front buffer gets the new frame (the game later draws
    // small updates straight onto it, so it must hold the whole picture), and the back
    // buffer keeps it too, a superset of what a real flip leaves there.
    if !back.is_null() {
        unsafe {
            let (f, b) = (&*front, &*back);
            let n = (f.pitch as usize * f.height as usize).min(b.pitch as usize * b.height as usize);
            core::ptr::copy_nonoverlapping(b.bits, f.bits, n);
            let _g = hd_lock();
            match (&mut (*front).hd, &(*back).hd) {
                (Some(fh), Some(bh)) if fh.len() == bh.len() => fh.copy_from_slice(bh),
                (fh, bh) => *fh = bh.clone(),
            }
            (*front).recs = (*back).recs.clone();
            (*front).ghosts = (*back).ghosts.clone();
            (*front).stamp = (*back).stamp.clone();
        }
    }
    if skip {
        crate::stats::LEFT_OUT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        crate::sides::left_out();
        return DD_OK;
    }
    damage((0, 0, surf(this).width as i32, surf(this).height as i32));
    crate::sides::refresh();
    present(front);
    DD_OK
}
unsafe extern "system" fn s_get_attached(this: P, caps: *const u32, out: *mut P) -> i32 {
    let back = surf(this).back;
    unsafe {
        if !back.is_null() && *caps & (CAPS_BACKBUFFER | CAPS_FLIP) != 0 {
            (*back).refs += 1;
            *out = back as P;
            return DD_OK;
        }
        *out = core::ptr::null_mut();
    }
    DDERR_NOTFOUND
}
unsafe extern "system" fn s_get_blt_status(_this: P, _f: u32) -> i32 {
    DD_OK
}
unsafe extern "system" fn s_get_caps(this: P, caps: *mut u32) -> i32 {
    unsafe { *caps = surf(this).caps };
    DD_OK
}
unsafe extern "system" fn s_get_clipper(_this: P, out: *mut P) -> i32 {
    unsafe { *out = core::ptr::null_mut() };
    DDERR_NOTFOUND
}
unsafe extern "system" fn s_get_color_key(this: P, flags: u32, key: *mut u32) -> i32 {
    match (flags & DDCKEY_SRCBLT != 0, surf(this).src_key) {
        (true, Some((lo, hi))) => {
            unsafe {
                *key = lo as u32;
                *key.add(1) = hi as u32;
            }
            DD_OK
        }
        _ => DDERR_NOTFOUND,
    }
}

fn palette_rgbquads(p: *const Palette) -> [RGBQUAD; 256] {
    let mut q = [RGBQUAD { rgbBlue: 0, rgbGreen: 0, rgbRed: 0, rgbReserved: 0 }; 256];
    for (i, c) in q.iter_mut().enumerate() {
        let e = if p.is_null() { (i as u32) * 0x010101 } else { unsafe { (*p).entries[i] } };
        *c = RGBQUAD { rgbRed: e as u8, rgbGreen: (e >> 8) as u8, rgbBlue: (e >> 16) as u8, rgbReserved: 0 };
    }
    q
}

/// The palette a surface's pixels mean: its own, or the screen's.
fn effective_palette(s: &Surface) -> *const Palette {
    if !s.palette.is_null() {
        return s.palette;
    }
    let front = SCREEN.lock().unwrap().front as *const Surface;
    if front.is_null() { core::ptr::null() } else { unsafe { (*front).palette } }
}

unsafe extern "system" fn s_get_dc(this: P, out: *mut HDC) -> i32 {
    trace(|| format!("GetDC {}", surf_name(this)));
    let s = surf(this);
    hd_snapshot(s);
    unsafe {
        if s.dc.is_null() {
            s.dc = CreateCompatibleDC(core::ptr::null_mut());
            SelectObject(s.dc, s.hbm);
        }
        let stamp = PALETTE_STAMP.load(std::sync::atomic::Ordering::Relaxed);
        if s.dc_palette_stamp != stamp {
            let q = palette_rgbquads(effective_palette(s));
            SetDIBColorTable(s.dc, 0, 256, q.as_ptr());
            s.dc_palette_stamp = stamp;
        }
        *out = s.dc;
    }
    DD_OK
}
unsafe extern "system" fn s_get_flip_status(_this: P, _f: u32) -> i32 {
    DD_OK
}
unsafe extern "system" fn s_get_overlay_pos(_this: P, _x: P, _y: P) -> i32 {
    unsupported("GetOverlayPosition")
}
unsafe extern "system" fn s_get_palette(this: P, out: *mut P) -> i32 {
    let p = surf(this).palette;
    unsafe {
        *out = p as P;
        if p.is_null() {
            return DDERR_NOTFOUND;
        }
        (*p).refs += 1;
    }
    DD_OK
}
unsafe extern "system" fn s_get_pixel_format(_this: P, pf: *mut PixelFormat) -> i32 {
    unsafe { *pf = PF_8BIT };
    DD_OK
}

fn desc_of(s: &Surface, with_ptr: bool) -> SurfaceDesc {
    let mut d: SurfaceDesc = unsafe { core::mem::zeroed() };
    d.size = 108;
    d.flags = DDSD_CAPS | DDSD_WIDTH | DDSD_HEIGHT | DDSD_PITCH | DDSD_PIXELFORMAT;
    d.width = s.width;
    d.height = s.height;
    d.pitch = s.pitch as i32;
    d.pf = PF_8BIT;
    d.caps = s.caps;
    if let Some((lo, hi)) = s.src_key {
        d.flags |= DDSD_CKSRCBLT;
        d.ck_src_blt = [lo as u32, hi as u32];
    }
    if with_ptr {
        d.flags |= DDSD_LPSURFACE;
        d.surface = s.bits;
    }
    d
}

unsafe extern "system" fn s_get_surface_desc(this: P, d: *mut SurfaceDesc) -> i32 {
    unsafe { *d = desc_of(surf(this), false) };
    DD_OK
}
unsafe extern "system" fn s_initialize(_this: P, _dd: P, _d: P) -> i32 {
    DD_OK
}
unsafe extern "system" fn s_is_lost(_this: P) -> i32 {
    DD_OK
}
unsafe extern "system" fn s_lock(this: P, r: *const RECT, d: *mut SurfaceDesc, _flags: u32, _ev: P) -> i32 {
    let s = surf(this);
    hd_snapshot(s);
    unsafe {
        let mut desc = desc_of(s, true);
        if !r.is_null() {
            let off = (*r).top.max(0) as u32 * s.pitch + (*r).left.max(0) as u32;
            desc.surface = s.bits.add(off as usize);
        }
        *d = desc;
    }
    DD_OK
}
/// The trophy room's text goes into the HD layer of the surface the game writes it on.
fn trophy_text(s: &mut Surface, dc: HDC) {
    let k = scale();
    let (w, h, pitch) = (s.width as usize, s.height as usize, s.pitch as usize);
    let q = palette_rgbquads(effective_palette(s));
    let px = unsafe { std::slice::from_raw_parts(s.bits, pitch * h) };
    let _g = hd_lock();
    let hd = s.hd.get_or_insert_with(|| vec![0; w * k * h * k]);
    crate::trophy_text::draw(dc as usize as u32, hd, w, h, k, |x, y| {
        let c = q[px[y * pitch + x] as usize];
        (c.rgbRed as u32) << 16 | (c.rgbGreen as u32) << 8 | c.rgbBlue as u32
    });
}
unsafe extern "system" fn s_release_dc(this: P, dc: HDC) -> i32 {
    hd_sync(surf(this));
    if crate::trophy_text::waiting(dc as usize as u32) {
        trophy_text(surf(this), dc);
    }
    texture_check(this as *mut Surface);
    if is_front(this) {
        damage((0, 0, surf(this).width as i32, surf(this).height as i32));
        mark_dirty(false);
    }
    DD_OK
}
unsafe extern "system" fn s_restore(_this: P) -> i32 {
    DD_OK
}
unsafe extern "system" fn s_set_clipper(this: P, c: P) -> i32 {
    surf(this).clipper = c as *mut Clipper;
    DD_OK
}
unsafe extern "system" fn s_set_color_key(this: P, flags: u32, key: *const u32) -> i32 {
    if flags & DDCKEY_SRCBLT != 0 {
        surf(this).src_key = if key.is_null() { None } else { unsafe { Some((*key as u8, *key.add(1) as u8)) } };
    }
    DD_OK
}
unsafe extern "system" fn s_set_overlay_pos(_this: P, _x: i32, _y: i32) -> i32 {
    unsupported("SetOverlayPosition")
}
unsafe extern "system" fn s_set_palette(this: P, pal: P) -> i32 {
    let s = surf(this);
    s.palette = pal as *mut Palette;
    if !pal.is_null() {
        unsafe { (*(pal as *mut Palette)).refs += 1 };
    }
    PALETTE_STAMP.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    if is_front(this) {
        // The back buffer shares the screen palette.
        if !s.back.is_null() {
            unsafe { (*s.back).palette = pal as *mut Palette };
        }
        mark_dirty(true);
    }
    DD_OK
}
unsafe extern "system" fn s_unlock(this: P, _p: P) -> i32 {
    hd_sync(surf(this));
    texture_check(this as *mut Surface);
    if is_front(this) {
        damage((0, 0, surf(this).width as i32, surf(this).height as i32));
        mark_dirty(false);
    }
    DD_OK
}
unsafe extern "system" fn s_update_overlay(_this: P, _a: P, _b: P, _c: P, _f: u32, _fx: P) -> i32 {
    unsupported("UpdateOverlay")
}
unsafe extern "system" fn s_update_overlay_display(_this: P, _f: u32) -> i32 {
    unsupported("UpdateOverlayDisplay")
}
unsafe extern "system" fn s_update_overlay_z(_this: P, _f: u32, _s: P) -> i32 {
    unsupported("UpdateOverlayZOrder")
}
unsafe extern "system" fn s_get_dd_interface(_this: P, out: *mut P) -> i32 {
    unsafe {
        let dd = (*IFACES.0.get()).dd1;
        (*dd).refs += 1;
        *out = dd as P;
    }
    DD_OK
}
unsafe extern "system" fn s_page_lock(_this: P, _f: u32) -> i32 {
    DD_OK
}
unsafe extern "system" fn s_set_surface_desc(_this: P, _d: P, _f: u32) -> i32 {
    unsupported("SetSurfaceDesc")
}

// ------------------------------------------------------------------ presenting

/// Something changed on the visible surface. Present now if it's been a frame since the
/// last present (or `force`), otherwise leave it for the watchdog tick.
fn mark_dirty(force: bool) {
    if force {
        MENU.lock().unwrap().valid = false;
    }
    let due = {
        let mut s = SCREEN.lock().unwrap();
        if !s.dirty {
            s.dirty_since = Some(Instant::now());
        }
        s.dirty = true;
        s.last_dirty = Some(Instant::now());
        // Not mid-way through the game's drawing (a toolbar redrawn icon by icon would
        // flash empty): the watchdog presents once drawing pauses.
        force
    };
    if due {
        let f = SCREEN.lock().unwrap().front as *mut Surface;
        present(f);
    }
}

// The main menu and the panels it opens, with a texture pack in a scaled window: the
// finished picture is kept, the game's drawing only marks the parts it touched, and only
// those are composed again. What comes out the same is not drawn on the window. The game
// repaints a whole panel often (its board first, then every button), so a frame waits
// until it has finished drawing: otherwise the buttons vanish and come back one by one.

struct MenuFrame {
    /// FRAME holds the menu as it is on the window, but for `damage`.
    valid: bool,
    /// Parts of the screen drawn since, in game pixels.
    damage: Vec<(i32, i32, i32, i32)>,
    /// Windows lost part of the window's picture: draw all of it.
    push: bool,
}
static MENU: Mutex<MenuFrame> = Mutex::new(MenuFrame { valid: false, damage: Vec::new(), push: false });

/// Whether the menu is kept and drawn in parts now. Not with the original art, whose
/// menus stay as they were.
pub fn menu_kept() -> bool {
    static PACK: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| crate::art::pack_dir().is_some());
    *PACK && dh_game::engine::small::screen_state().0 == 4
}

/// The game drew on this part of the screen.
fn damage(r: (i32, i32, i32, i32)) {
    let kept = menu_kept();
    let mut m = MENU.lock().unwrap();
    if !kept {
        m.valid = false;
        return;
    }
    if !m.valid || m.damage.iter().any(|d| contains(*d, r)) {
        return;
    }
    m.damage.retain(|d| !contains(r, *d));
    m.damage.push(r);
    if m.damage.len() > 32 {
        let all = m.damage.drain(..).reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3)));
        m.damage.extend(all);
    }
}

/// Main thread, when the game has no message waiting (it finished drawing) or is about to
/// get one: the name box is brought up to date and, when `idle`, what changed is shown.
/// True when something is still waiting to be shown.
pub fn menu_step(idle: bool) -> bool {
    if !menu_kept() || !is_main_thread() {
        return false;
    }
    let hwnd = game_hwnd();
    if hwnd.is_null() {
        return false;
    }
    let changed = crate::name_box::sync(hwnd, scale() as i32);
    if !changed.is_empty() {
        changed.into_iter().for_each(damage);
        mark_dirty(false);
    }
    if idle {
        // A lit button or a typed letter shows at once. After more than that (a panel's
        // whole board) its buttons may still be to come: a moment's calm first.
        let large = {
            let m = MENU.lock().unwrap();
            !m.valid || m.damage.iter().map(|r| (r.2 - r.0) * (r.3 - r.1)).sum::<i32>() > 640 * 480 / 8
        };
        let (dirty, f) = {
            let s = SCREEN.lock().unwrap();
            let calm = !large || s.last_dirty.is_none_or(|t| t.elapsed() >= Duration::from_millis(12));
            (s.dirty && calm, s.front)
        };
        if dirty {
            present(f as *mut Surface);
        }
    }
    SCREEN.lock().unwrap().dirty
}

/// The window lost its picture (Windows asks for it to be painted): it goes out whole again.
pub fn uncovered() {
    if SCREEN.lock().unwrap().front != 0 {
        MENU.lock().unwrap().push = true;
        mark_dirty(false);
    }
}

/// The window has a new size: the picture is shown at once, in time with its edges.
pub fn resized() {
    uncovered();
    let f = SCREEN.lock().unwrap().front;
    present(f as *mut Surface);
}

/// Composes and shows what changed in the menu.
unsafe fn present_menu(s: &Surface, hwnd: HWND, pal32: &[u32; 256], k: usize) {
    let (w, h) = (s.width as i32, s.height as i32);
    let (fw, fh) = (w as usize * k, h as usize * k);
    let mut frame = FRAME.lock().unwrap();
    let (rects, all) = {
        let mut m = MENU.lock().unwrap();
        let all = !m.valid || frame.len() != fw * fh;
        let push = core::mem::take(&mut m.push);
        let d = core::mem::take(&mut m.damage);
        m.valid = true;
        (if all { vec![(0, 0, w, h)] } else { d }, all || push)
    };
    frame.resize(fw * fh, 0);
    // A few pixels more: the upscaler looks at a pixel's neighbours.
    let rects: Vec<_> = rects.iter().map(|r| isect((r.0 - 4, r.1 - 4, r.2 + 4, r.3 + 4), (0, 0, w, h))).filter(|r| !empty(*r)).collect();
    // The upscaler is needed only where some 8-bit pixel shows through the HD art.
    let bare = {
        let _g = hd_lock();
        match s.hd.as_deref().filter(|hd| hd.len() >= fw * fh) {
            None => true,
            Some(hd) => rects.iter().any(|r| {
                (r.1 as usize * k..r.3 as usize * k).any(|y| hd[y * fw + r.0 as usize * k..y * fw + r.2 as usize * k].iter().any(|v| v >> 24 < 0xFE))
            }),
        }
    };
    let mut base_buf = BASE.lock().unwrap();
    let base = if bare && vsr_base(s, pal32, k, &mut base_buf, true) { Some(&base_buf[..]) } else { None };
    // The parts of the window to draw, in its own pixels.
    let mut out: Vec<(usize, usize, usize, usize)> = Vec::new();
    {
        let _g = hd_lock();
        let hd = s.hd.as_deref().filter(|hd| hd.len() >= fw * fh);
        let tile = crate::name_box::tile();
        let mut row = vec![0u32; fw];
        for r in &rects {
            let (x0, x1) = (r.0 as usize * k, r.2 as usize * k);
            let mut bb = (usize::MAX, usize::MAX, 0, 0);
            for y in r.1 as usize * k..r.3 as usize * k {
                unsafe { compose_row(s, hd, base, pal32, k, y, x0, x1, &mut row) };
                if let Some(t) = tile.as_ref().filter(|t| (t.y..t.y + t.h).contains(&(y as i32))) {
                    for x in x0.max(t.x as usize)..x1.min((t.x + t.w) as usize) {
                        let v = t.px[(y - t.y as usize) * t.w as usize + x - t.x as usize];
                        row[x] = over(v, v >> 24, row[x]);
                    }
                }
                let old = &mut frame[y * fw + x0..y * fw + x1];
                let new = &row[x0..x1];
                if let Some(a) = old.iter().zip(new).position(|(p, q)| p != q) {
                    let b = old.iter().zip(new).rposition(|(p, q)| p != q).unwrap_or(a);
                    old.copy_from_slice(new);
                    bb = (bb.0.min(x0 + a), bb.1.min(y), bb.2.max(x0 + b + 1), y + 1);
                }
            }
            if bb.2 > 0 {
                out.push(bb);
            }
        }
    }
    let overlay = crate::settings::overlay_open() || crate::debug_menu::visible();
    if all || overlay {
        out = vec![(0, 0, fw, fh)];
    }
    if overlay {
        // It lies over the picture on the window: draw everything when it is gone.
        MENU.lock().unwrap().push = true;
    }
    if !out.is_empty() {
        let parts = if all || overlay { None } else { Some(&out[..]) };
        crate::stats::frame(show_frame(hwnd, &frame, fw, fh, k, parts));
    }
}

/// Puts the frame on the window, with the mod's own menus over it if one is showing.
fn show_frame(hwnd: HWND, frame: &[u32], fw: usize, fh: usize, k: usize, parts: Option<&[(usize, usize, usize, usize)]>) -> usize {
    if !crate::settings::overlay_open() && !crate::debug_menu::visible() {
        return crate::view::show(hwnd, frame, fw, fh, parts);
    }
    let menus = |dc: HDC| unsafe {
        crate::debug_menu::draw(dc, k as i32);
        crate::settings::draw(dc, k as i32);
    };
    crate::view::drawn_over(frame, fw, fh, menus, |px| crate::view::show(hwnd, px, fw, fh, None))
}

/// `v` with alpha `a` (0..255) over `b`.
fn over(v: u32, a: u32, b: u32) -> u32 {
    let mix = |sh: u32| (((v >> sh) & 0xFF) * a + ((b >> sh) & 0xFF) * (255 - a) + 127) / 255 << sh;
    mix(16) | mix(8) | mix(0)
}

/// One row of the window's picture, from column x0 to x1: the HD layer's colour where it
/// has one, else the upscaled (`base`) or the 8-bit pixel through the palette.
#[allow(clippy::too_many_arguments)]
unsafe fn compose_row(s: &Surface, hd: Option<&[u32]>, base: Option<&[u32]>, pal32: &[u32; 256], k: usize, y: usize, x0: usize, x1: usize, row: &mut [u32]) {
    let fw = s.width as usize * k;
    unsafe { compose_line(s, hd.map(|h| &h[y * fw..(y + 1) * fw]), base, pal32, k, y, x0, x1, row) }
}

/// The same with only this row of the HD layer.
#[allow(clippy::too_many_arguments)]
unsafe fn compose_line(s: &Surface, hrow: Option<&[u32]>, base: Option<&[u32]>, pal32: &[u32; 256], k: usize, y: usize, x0: usize, x1: usize, row: &mut [u32]) {
    static DBG: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var_os("DH_HD_DEBUG").is_some());
    let fw = s.width as usize * k;
    let low = unsafe { core::slice::from_raw_parts(s.bits.add((y / k) * s.pitch as usize), s.width as usize) };
    let under = |x: usize| match base {
        Some(b) => b[y * fw + x] & 0xFF_FFFF,
        None => pal32[low[x / k] as usize],
    };
    let Some(hrow) = hrow else {
        for x in x0..x1 {
            row[x] = under(x);
        }
        return;
    };
    let dbg = *DBG;
    for x in x0..x1 {
        let v = hrow[x];
        let a = v >> 24;
        row[x] = if a >= 0xFE {
            v & 0xFF_FFFF
        } else if dbg && v != 0 {
            if v == HD_CLEAR { 0x0000FF } else if a >= 2 { 0xFF00FF } else { 0xFFFF00 }
        } else if a >= 2 {
            // A soft edge of HD art: blend it over the background.
            over(v, a, under(x))
        } else {
            under(x)
        };
    }
}

/// Presents the current frame now (the F9 overlay changed).
pub fn redraw() {
    mark_dirty(true);
}

/// The same with the game's next picture, or a moment later when none comes.
pub fn redraw_soon() {
    mark_dirty(false);
}

/// Called from the watchdog thread every few ms.
pub fn tick() {
    crate::stats::report();
    // The menu is shown by the main thread when it is done drawing (menu_step); from here
    // only if that does not come.
    let kept = menu_kept();
    let calm = if kept { 150 } else { 3 };
    let (dirty, f) = {
        let s = SCREEN.lock().unwrap();
        let quiet = s.last_dirty.is_none_or(|t| t.elapsed() >= Duration::from_millis(calm));
        let late = if kept {
            s.dirty_since.is_none_or(|t| t.elapsed() >= Duration::from_millis(400))
        } else {
            s.last_present.is_none_or(|t| t.elapsed() >= Duration::from_millis(40))
        };
        (s.dirty && s.last_present.is_none_or(|t| t.elapsed() >= Duration::from_millis(12)) && (quiet || late), s.front)
    };
    if dirty {
        present(f as *mut Surface);
    }
    // Debug: `dh_snap.req` in the game folder asks for the frame as dh_snap.bmp.
    // This captures what the game drew, whatever window covers it on screen.
    // Debug: `dh_trace.req` turns on call tracing from now on (as DH_TRACE=1 would).
    if std::fs::remove_file("dh_trace.req").is_ok() {
        log::line("--- trace on");
        TRACE_NOW.store(true, std::sync::atomic::Ordering::Relaxed);
        TRACE_N.store(0, std::sync::atomic::Ordering::Relaxed);
    }
    if f != 0 && std::fs::remove_file("dh_snap.req").is_ok() {
        let _ = snapshot(f as *const Surface, "dh_snap.bmp");
    }
    // `dh_frame.req`: the last composed (scaled) frame as dh_frame.bmp, and the next picture
    // on the window, black edges and mod menus included, as dh_window.bmp.
    if std::fs::remove_file("dh_frame.req").is_ok() {
        let _ = frame_snapshot("dh_frame.bmp");
        crate::view::SAVE.store(true, std::sync::atomic::Ordering::Relaxed);
        uncovered();
    }
}

fn frame_snapshot(path: &str) -> std::io::Result<()> {
    let k = scale();
    let (w, h) = {
        let s = SCREEN.lock().unwrap();
        if s.front == 0 {
            return Ok(());
        }
        let f = unsafe { &*(s.front as *const Surface) };
        (f.width as usize * k, f.height as usize * k)
    };
    let frame = FRAME.lock().unwrap();
    if frame.len() < w * h {
        return Ok(());
    }
    write_bmp(path, w, h, &frame[..w * h])
}

pub fn write_bmp(path: &str, w: usize, h: usize, px: &[u32]) -> std::io::Result<()> {
    let mut b = Vec::with_capacity(54 + w * h * 4);
    b.extend_from_slice(b"BM");
    b.extend_from_slice(&((54 + w * h * 4) as u32).to_le_bytes());
    b.extend_from_slice(&0u32.to_le_bytes());
    b.extend_from_slice(&54u32.to_le_bytes());
    for v in [40u32, w as u32, (-(h as i32)) as u32] {
        b.extend_from_slice(&v.to_le_bytes());
    }
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&32u16.to_le_bytes());
    for v in [0u32, (w * h * 4) as u32, 0, 0, 0, 0] {
        b.extend_from_slice(&v.to_le_bytes());
    }
    for v in px {
        b.extend_from_slice(&v.to_le_bytes());
    }
    std::fs::write(path, b)
}

fn snapshot(src: *const Surface, path: &str) -> std::io::Result<()> {
    let s = unsafe { &*src };
    let pal = palette_rgbquads(s.palette as *const Palette);
    let (w, h, pitch) = (s.width as usize, s.height as usize, s.pitch as usize);
    let row = (w + 3) & !3;
    let off = 14 + 40 + 1024;
    let mut b = Vec::with_capacity(off + row * h);
    b.extend_from_slice(b"BM");
    b.extend_from_slice(&((off + row * h) as u32).to_le_bytes());
    b.extend_from_slice(&0u32.to_le_bytes());
    b.extend_from_slice(&(off as u32).to_le_bytes());
    for v in [40u32, w as u32, (-(h as i32)) as u32] {
        b.extend_from_slice(&v.to_le_bytes());
    }
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&8u16.to_le_bytes());
    for v in [0u32, (row * h) as u32, 0, 0, 256, 0] {
        b.extend_from_slice(&v.to_le_bytes());
    }
    for q in pal.iter() {
        b.extend_from_slice(&[q.rgbBlue, q.rgbGreen, q.rgbRed, 0]);
    }
    for y in 0..h {
        let line = unsafe { std::slice::from_raw_parts(s.bits.add(y * pitch), w) };
        b.extend_from_slice(line);
        b.resize(b.len() + (row - w), 0);
    }
    std::fs::write(path, b)
}

/// Draws the recorded sprites over the frame at full resolution: each one's own PNG,
/// mipmapped and bilinear filtered, alpha blended over whatever is under it. Pixels the
/// game later covered with something else are left alone.
/// Per animation: the frame the game shows now (its atlas rectangle), since when, and how
/// long the game usually shows a frame of it (seconds, smoothed).
static ANIM_CLOCKS: Mutex<Option<std::collections::HashMap<String, ((u32, u32, u32, u32), std::time::Instant, f32)>>> = Mutex::new(None);

/// The picture to show for a sprite's art now: the frame itself, or one of its in-between
/// pictures, spread evenly over the time the game usually shows a frame of that animation.
/// A frame shown longer than usual (a pause) stays on its last in-between.
fn pick_art(a: &std::sync::Arc<crate::art::SpriteArt>) -> std::sync::Arc<crate::art::SpriteArt> {
    if a.anim.is_empty() {
        return a.clone();
    }
    let now = std::time::Instant::now();
    let mut g = ANIM_CLOCKS.lock().unwrap();
    let m = g.get_or_insert_with(Default::default);
    let e = m.entry(a.anim.clone()).or_insert((a.rect, now, 0.12));
    if e.0 != a.rect {
        let dt = now.duration_since(e.1).as_secs_f32();
        if dt > 0.01 && dt < 1.0 {
            e.2 = e.2 * 0.7 + dt * 0.3;
        }
        e.0 = a.rect;
        e.1 = now;
    }
    if a.extra.is_empty() {
        return a.clone();
    }
    let t = now.duration_since(e.1).as_secs_f32() / e.2.max(0.02);
    let i = ((t * (a.extra.len() + 1) as f32) as usize).min(a.extra.len());
    if i == 0 { a.clone() } else { a.extra[i - 1].clone() }
}

/// A deer moves on or changes its pose every time it is drawn: kept as a ghost it would
/// trail its last pictures behind it.
fn is_deer(r: &Rec) -> bool {
    let a = unsafe { &*r.src };
    crate::art::is_atlas("DEER", a.width, a.height)
}

const GHOST_LIFE: Duration = Duration::from_millis(300);

unsafe fn draw_recs(s: &Surface, frame: &mut [u32], fw: usize, fh: usize, k: usize, pal32: &[u32; 256]) {
    let kf = k as f32;
    let sw_ = s.width as usize;
    let ghosts = s.ghosts.iter().filter(|(_, t)| t.elapsed() < GHOST_LIFE).map(|(r, _)| (r, true));
    for (r, ghost) in ghosts.chain(s.recs.iter().map(|r| (r, false))) {
        let a = unsafe { &*r.src };
        let (dw, dh) = (r.dr.2 - r.dr.0, r.dr.3 - r.dr.1);
        let (sw, sh) = ((r.sr.2 - r.sr.0) as f32, (r.sr.3 - r.sr.1) as f32);
        if dw <= 0.0 || dh <= 0.0 || sw <= 0.0 || sh <= 0.0 {
            continue;
        }
        let picked = r.art.as_ref().map(pick_art);
        let art = &picked;
        let (cx0, cy0) = (r.clip.0.max(0) as usize * k, r.clip.1.max(0) as usize * k);
        let (cx1, cy1) = ((r.clip.2.max(0) as usize * k).min(fw), (r.clip.3.max(0) as usize * k).min(fh));
        // Atlas pixels per output pixel.
        let (ux, uy) = (sw / dw / kf, sh / dh / kf);
        let lvl_info = art.as_ref().map(|art| {
            let (w0, h0) = (art.mips[0].0 as f32, art.mips[0].1 as f32);
            let (ix, iy) = (w0 / art.rect.2 as f32, h0 / art.rect.3 as f32); // image px per atlas px
            let foot = (ux * ix).max(uy * iy);
            let lvl = if foot > 1.0 { (foot.log2().floor() as usize).min(art.mips.len() - 1) } else { 0 };
            (ix, iy, lvl)
        });
        let frame_at = frame.as_mut_ptr();
        assert!(cy1 * fw <= frame.len());
        let draw_row = |oy: i32| {
            let oy = cy0 + oy as usize;
            let v = r.sr.1 as f32 + ((oy as f32 + 0.5) / kf - r.dr.1) / dh * sh;
            let srow = oy / k * sw_;
            // This row belongs to this thread alone.
            let row = unsafe { std::slice::from_raw_parts_mut(frame_at.add(oy * fw), fw) };
            for ox in cx0..cx1 {
                if let (Some(st), false) = (&s.stamp, ghost) {
                    if st[srow + ox / k] >= r.id {
                        continue;
                    }
                }
                if let Some(v) = &r.vis {
                    let (vr, vm) = &**v;
                    let (px, py) = ((ox / k) as i32, (oy / k) as i32);
                    if px >= vr.0 && px < vr.2 && py >= vr.1 && py < vr.3 && vm[((py - vr.1) * (vr.2 - vr.0) + (px - vr.0)) as usize] == 0 {
                        continue;
                    }
                }
                let t = (ox as f32 + 0.5) / kf - r.dr.0;
                let u = r.sr.0 as f32 + (if r.flip { dw - t } else { t }) / dw * sw;
                // Premultiplied colour of the sprite here.
                let p: [u32; 4] = match (art, lvl_info) {
                    (Some(art), Some((ix, iy, lvl))) => {
                        let (mw, mh, px) = (&art.mips[lvl].0, &art.mips[lvl].1, &art.mips[lvl].2);
                        let sc = (1u32 << lvl) as f32;
                        let fx = (u - art.rect.0 as f32) * ix / sc - 0.5;
                        let fy = (v - art.rect.1 as f32) * iy / sc - 0.5;
                        let (x0, y0) = (fx.floor(), fy.floor());
                        let (ax, ay) = (fx - x0, fy - y0);
                        let mut acc = [0f32; 4];
                        for (dx, dy, wgt) in [(0, 0, (1.0 - ax) * (1.0 - ay)), (1, 0, ax * (1.0 - ay)), (0, 1, (1.0 - ax) * ay), (1, 1, ax * ay)] {
                            let (xx, yy) = (x0 as i64 + dx, y0 as i64 + dy);
                            if xx < 0 || yy < 0 || xx >= *mw as i64 || yy >= *mh as i64 {
                                continue;
                            }
                            let q = px[yy as usize * mw + xx as usize];
                            for c in 0..4 {
                                acc[c] += q[c] as f32 * wgt;
                            }
                        }
                        [acc[0] as u32, acc[1] as u32, acc[2] as u32, acc[3] as u32]
                    }
                    _ => {
                        // No PNG for this sprite: its 8-bit pixels, enlarged.
                        let (xi, yi) = (u.floor() as i32, v.floor() as i32);
                        if xi < 0 || yi < 0 || xi >= a.width as i32 || yi >= a.height as i32 {
                            continue;
                        }
                        let c = unsafe { *a.bits.add(yi as usize * a.pitch as usize + xi as usize) };
                        if r.key.is_some_and(|(lo, hi)| c >= lo && c <= hi) {
                            continue;
                        }
                        let q = pal32[c as usize];
                        [(q >> 16) & 0xFF, (q >> 8) & 0xFF, q & 0xFF, 255]
                    }
                };
                let al = p[3].min(255);
                if al == 0 {
                    continue;
                }
                let d = row[ox];
                let inv = 255 - al;
                let ch = |sh: u32, pc: u32| (pc + (((d >> sh) & 0xFF) * inv + 127) / 255).min(255) << sh;
                row[ox] = ch(16, p[0]) | ch(8, p[1]) | ch(0, p[2]);
            }
        };
        if cy0 < cy1 && cx0 < cx1 {
            // Each pixel takes a few times longer than one of a plain copy.
            in_rows((cy1 - cy0) as i32, (cy1 - cy0) * (cx1 - cx0) * 4, &draw_row);
        }
    }
}

fn present(src: *mut Surface) {
    if src.is_null() {
        return;
    }
    let _time = crate::stats::timer();
    let (hwnd, front) = {
        let mut s = SCREEN.lock().unwrap();
        s.dirty = false;
        s.last_present = Some(Instant::now());
        (s.hwnd as HWND, s.front as *const Surface)
    };
    if hwnd.is_null() {
        return;
    }
    let k = scale();
    unsafe {
        let s = &*src;
        let pal = if front.is_null() { s.palette as *const Palette } else { (*front).palette as *const Palette };
        let quads = palette_rgbquads(pal);
        // Scaled: compose a 32-bit frame k times the size. Each pixel is the HD layer's
        // colour where it has one, else the 8-bit pixel through the palette.
        let pal32: [u32; 256] = core::array::from_fn(|i| {
            let q = quads[i];
            (q.rgbRed as u32) << 16 | (q.rgbGreen as u32) << 8 | q.rgbBlue as u32
        });
        let (fw, fh) = (s.width as usize * k, s.height as usize * k);
        if menu_kept() && s.recs.is_empty() && s.ghosts.is_empty() {
            present_menu(s, hwnd, &pal32, k);
            crate::window::zorder(hwnd);
            return;
        }
        if is_main_thread() {
            read_controls(hwnd);
        }
        MENU.lock().unwrap().valid = false;
        let mut frame = FRAME.lock().unwrap();
        frame.resize(fw * fh, 0);
        let mut base_buf = BASE.lock().unwrap();
        let base = if vsr_base(s, &pal32, k, &mut base_buf, false) { Some(&base_buf[..]) } else { None };
        let _hd_guard = hd_lock();
        let hd = s.hd.as_deref().filter(|h| h.len() >= fw * fh);
        for y in 0..fh {
            compose_row(s, hd, base, &pal32, k, y, 0, fw, &mut frame[y * fw..(y + 1) * fw]);
        }
        if std::env::var_os("DH_NO_RECS").is_none() {
            draw_recs(s, &mut frame, fw, fh, k, &pal32);
        }
        drop(_hd_guard);
        lay_control(&mut frame, fw, fh, k);
        crate::stats::frame(show_frame(hwnd, &frame, fw, fh, k, None));
    }
    crate::window::zorder(hwnd);
}

/// RTX Video Super Resolution: the 640x480 frame goes to the GPU, which scales it k
/// times into BASE. False if it is off or not available.
/// `keep`: when the frame is the one scaled last, BASE is still good.
fn vsr_base(s: &Surface, pal32: &[u32; 256], k: usize, base: &mut Vec<u32>, keep: bool) -> bool {
    static DONE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if !crate::settings::rtx_vsr() {
        return false;
    }
    let (w, h) = (s.width as usize, s.height as usize);
    let mut small = SMALL.lock().unwrap();
    let mut same = keep && small.len() == w * h && base.len() == w * k * h * k && DONE.load(std::sync::atomic::Ordering::Relaxed);
    small.resize(w * h, 0);
    for y in 0..h {
        let low = unsafe { core::slice::from_raw_parts(s.bits.add(y * s.pitch as usize), w) };
        for x in 0..w {
            let v = pal32[low[x] as usize];
            same &= small[y * w + x] == v;
            small[y * w + x] = v;
        }
    }
    if same {
        return true;
    }
    base.resize(w * k * h * k, 0);
    let ok = crate::vsr::upscale(&small, w as u32, h as u32, (w * k) as u32, (h * k) as u32, base);
    DONE.store(ok, std::sync::atomic::Ordering::Relaxed);
    ok
}
static SMALL: Mutex<Vec<u32>> = Mutex::new(Vec::new());
static BASE: Mutex<Vec<u32>> = Mutex::new(Vec::new());
static FRAME: Mutex<Vec<u32>> = Mutex::new(Vec::new());

pub fn is_main_thread() -> bool {
    let me = unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadId() };
    me == crate::input::MAIN_TID.load(std::sync::atomic::Ordering::Relaxed)
}

/// Brings the picture of the standard controls (the name box) up to date. Main thread only.
pub fn overlay_controls() {
    let hwnd = game_hwnd();
    // With a texture pack the name box is part of the menu's picture (menu_step).
    if hwnd.is_null() || !is_main_thread() || menu_kept() {
        return;
    }
    let _time = crate::stats::timer();
    if unsafe { read_controls(hwnd) } {
        mark_dirty(false);
    }
}

/// How many times the game's 640x480 the frame is composed at, with HD art where a mod
/// provides it (2 to 4). The window can have any size: view.rs resizes the frame to it.
pub fn scale() -> usize {
    static S: std::sync::LazyLock<usize> = std::sync::LazyLock::new(crate::settings::scale);
    *S
}

/// The name box as it last painted itself, in game pixels (0x00RRGGBB).
#[derive(PartialEq)]
struct ControlPic {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    px: Vec<u32>,
}
static CONTROL_PIC: Mutex<Option<ControlPic>> = Mutex::new(None);

/// Lays the name box over the frame, enlarged.
fn lay_control(frame: &mut [u32], fw: usize, fh: usize, k: usize) {
    let g = CONTROL_PIC.lock().unwrap();
    let Some(c) = g.as_ref() else { return };
    let (l, t) = (c.x.max(0) as usize * k, c.y.max(0) as usize * k);
    let (r, b) = ((c.x + c.w).max(0) as usize * k, (c.y + c.h).max(0) as usize * k);
    for y in t..b.min(fh) {
        let row = (y / k) as i32 - c.y;
        for x in l..r.min(fw) {
            frame[y * fw + x] = c.px[(row * c.w + (x / k) as i32 - c.x) as usize];
        }
    }
}

/// Gives the real, unscaled Edit control an empty window region, once: its enlarged copy
/// is shown instead.
pub unsafe fn hide_control(child: HWND) {
    unsafe {
        let mut rg = [0u8; 64];
        if GetWindowRgnBox(child, rg.as_mut_ptr() as *mut RECT) == 0 {
            // No redraw (last argument 0): redrawing made the game repaint the options board
            // background, wiping the buttons it had just drawn on it.
            SetWindowRgn(child, CreateRectRgn(0, 0, 0, 0), 0);
            // Edit controls draw with their parent's DC (CS_PARENTDC), which ignores the
            // region: give the class its own DCs so typing and the caret stay hidden too.
            let st = windows_sys::Win32::UI::WindowsAndMessaging::GetClassLongA(child, -26);
            windows_sys::Win32::UI::WindowsAndMessaging::SetClassLongA(child, -26, (st & !0x80) as i32);
            // It may already have painted itself unscaled: draw the frame over that again.
            if IsWindowVisible(child) != 0 {
                MENU.lock().unwrap().push = true;
                SCREEN.lock().unwrap().dirty = true;
            }
        }
    }
}

/// The game's real child windows stay at their unscaled positions (input is remapped, see
/// input.rs). Standard controls paint themselves there, so their picture is read here and
/// laid over the frame. True if it changed. Main thread only.
unsafe fn read_controls(hwnd: HWND) -> bool {
    unsafe extern "system" fn each(child: HWND, l: isize) -> i32 {
        unsafe {
            let (main, pic) = &mut *(l as *mut (HWND, Option<ControlPic>));
            let mut name = [0u8; 32];
            let n = GetClassNameA(child, name.as_mut_ptr(), name.len() as i32) as usize;
            if !name[..n].eq_ignore_ascii_case(b"Edit") || IsWindowVisible(child) == 0 {
                return 1;
            }
            let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
            GetWindowRect(child, &mut r);
            MapWindowPoints(core::ptr::null_mut(), *main, &mut r as *mut RECT as *mut POINT, 2);
            let (w, h) = (r.right - r.left, r.bottom - r.top);
            if w <= 0 || h <= 0 {
                return 1;
            }
            crate::stats::name_box();
            hide_control(child);
            let mut bi: BITMAPINFO = core::mem::zeroed();
            bi.bmiHeader.biSize = core::mem::size_of::<BITMAPINFOHEADER>() as u32;
            bi.bmiHeader.biWidth = w;
            bi.bmiHeader.biHeight = -h;
            bi.bmiHeader.biPlanes = 1;
            bi.bmiHeader.biBitCount = 32;
            let mem = CreateCompatibleDC(core::ptr::null_mut());
            let mut bits: *mut c_void = core::ptr::null_mut();
            let bm = CreateDIBSection(mem, &bi, DIB_RGB_COLORS, &mut bits, core::ptr::null_mut(), 0);
            if !bits.is_null() {
                let old = SelectObject(mem, bm as _);
                // WM_PRINT: the control paints itself into our DC (its window region is empty).
                windows_sys::Win32::UI::WindowsAndMessaging::SendMessageA(child, 0x317, mem as usize, 0x2 | 0x4 | 0x8);
                GdiFlush();
                let mut px: Vec<u32> = core::slice::from_raw_parts(bits as *const u32, (w * h) as usize).iter().map(|v| v & 0xFF_FFFF).collect();
                crate::colors::game_selection(&mut px, w as usize);
                *pic = Some(ControlPic { x: r.left, y: r.top, w, h, px });
                SelectObject(mem, old);
                DeleteObject(bm as _);
            }
            DeleteDC(mem);
        }
        1
    }
    let mut found: (HWND, Option<ControlPic>) = (hwnd, None);
    unsafe { EnumChildWindows(hwnd, Some(each), &mut found as *mut _ as isize) };
    let mut last = CONTROL_PIC.lock().unwrap();
    let changed = *last != found.1;
    *last = found.1;
    changed
}

// ------------------------------------------------------------------ vtables

macro_rules! f {
    ($e:expr) => {
        $e as *const () as usize
    };
}

struct Vt<const N: usize>([usize; N]);
impl<const N: usize> Vt<N> {
    fn as_ptr(&'static self) -> *const usize {
        self.0.as_ptr()
    }
}

static DD1_VTBL: std::sync::LazyLock<Vt<24>> = std::sync::LazyLock::new(|| Vt(dd_vtbl(f!(dd1_set_display_mode))));
static DD2_VTBL: std::sync::LazyLock<Vt<24>> = std::sync::LazyLock::new(|| Vt(dd_vtbl(f!(dd2_set_display_mode))));

fn dd_vtbl(set_mode: usize) -> [usize; 24] {
    [
        f!(dd_qi), f!(dd_addref), f!(dd_release), f!(dd_compact), f!(dd_create_clipper),
        f!(dd_create_palette), f!(dd_create_surface), f!(dd_duplicate_surface),
        f!(dd_enum_display_modes), f!(dd_enum_surfaces), f!(dd_flip_to_gdi), f!(dd_get_caps),
        f!(dd_get_display_mode), f!(dd_get_fourcc), f!(dd_get_gdi_surface),
        f!(dd_get_monitor_frequency), f!(dd_get_scan_line), f!(dd_get_vb_status),
        f!(dd_initialize), f!(dd_restore_display_mode), f!(dd_set_cooperative_level), set_mode,
        f!(dd_wait_for_vblank), f!(dd_get_available_vidmem),
    ]
}

static PALETTE_VTBL: std::sync::LazyLock<Vt<7>> = std::sync::LazyLock::new(|| {
    Vt([f!(pal_qi), f!(pal_addref), f!(pal_release), f!(pal_get_caps), f!(pal_get_entries), f!(pal_initialize), f!(pal_set_entries)])
});

static CLIPPER_VTBL: std::sync::LazyLock<Vt<9>> = std::sync::LazyLock::new(|| {
    Vt([
        f!(clip_qi), f!(clip_addref), f!(clip_release), f!(clip_get_clip_list), f!(clip_get_hwnd),
        f!(clip_initialize), f!(clip_is_changed), f!(clip_set_clip_list), f!(clip_set_hwnd),
    ])
});

/// IDirectDrawSurface3 layout; versions 1 and 2 are prefixes of it.
static SURF_VTBL: std::sync::LazyLock<Vt<40>> = std::sync::LazyLock::new(|| {
    Vt([
        f!(s_qi), f!(s_addref), f!(s_release), f!(s_add_attached), f!(s_add_overlay_dirty),
        f!(s_blt), f!(s_blt_batch), f!(s_blt_fast), f!(s_delete_attached), f!(s_enum_attached),
        f!(s_enum_overlay_z), f!(s_flip), f!(s_get_attached), f!(s_get_blt_status), f!(s_get_caps),
        f!(s_get_clipper), f!(s_get_color_key), f!(s_get_dc), f!(s_get_flip_status),
        f!(s_get_overlay_pos), f!(s_get_palette), f!(s_get_pixel_format), f!(s_get_surface_desc),
        f!(s_initialize), f!(s_is_lost), f!(s_lock), f!(s_release_dc), f!(s_restore),
        f!(s_set_clipper), f!(s_set_color_key), f!(s_set_overlay_pos), f!(s_set_palette),
        f!(s_unlock), f!(s_update_overlay), f!(s_update_overlay_display), f!(s_update_overlay_z),
        f!(s_get_dd_interface), f!(s_page_lock), f!(s_page_lock), f!(s_set_surface_desc),
    ])
});

#[allow(dead_code)]
const _UNUSED: (u32, u32) = (CAPS_COMPLEX, DDSD_LPSURFACE);
