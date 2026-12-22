//! Custom hit areas from mask images (docs/HITS.md).
//!
//! `<mods>/<DLL>/hit/<SPRITE>.png`, any size (stretched over the sprite):
//! transparent = not part of the object, red (255,0,0) = a deer's kill zone, any other
//! colour = solid. Sprites without a mask behave as in the original game.
//!
//! Two hooks:
//! - 0x418270, the per-pixel sprite hit test, is replaced (a port that asks the mask
//!   first, then does what the original did).
//! - PtInRect (IAT 0x453A40) answers the deer's kill-zone check at 0x4059a7 from the
//!   mask's red area. The thunk passes the caller's ESI (the deer) and return address.

use crate::log;
use std::collections::HashMap;
use std::sync::Mutex;
use windows_sys::Win32::Foundation::{POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::PtInRect;

const IAT_PTINRECT: u32 = 0x00453A40;
/// Return address of the kill-zone PtInRect call in SDeer's hit handler (0x4057e0).
const RET_KILL_ZONE: u32 = 0x004059ad;
/// The sprite object's screen rectangle (thiscall, RECT* out).
const SPRITE_GET_RECT: u32 = 0x00417ee0;
/// Sprite map: 8-bit pixel of a frame (thiscall on the map; frame, x, y).
const MAP_GET_PIXEL: u32 = 0x0041e5a0;

const NONE: u8 = 0;
const SOLID: u8 = 1;
const KILL: u8 = 2;

struct Mask {
    w: usize,
    h: usize,
    px: Vec<u8>,
}

static MASKS: Mutex<Option<HashMap<(String, String), Option<Mask>>>> = Mutex::new(None);

pub fn install() {
    if std::env::var("DH_HITMASKS").is_ok_and(|v| v == "0") {
        return;
    }
    unsafe {
        crate::hook::patch_jmp(0x0041_8270, sprite_hit_test as *const ());
        crate::input::patch_iat(IAT_PTINRECT, pt_in_rect_thunk as *const () as usize);
    }
    log::line("hit masks: hooks installed (mods/<DLL>/hit/<SPRITE>.png)");
}

/// The sprite map entry for a frame: walks the map's list (CObList at +0x38: node[0] =
/// next, node[2] = data; data +0xe8 = frame id).
unsafe fn frame_entry(map: *const u8, frame: i32) -> Option<*const u8> {
    unsafe {
        let mut node = *(map.add(0x38) as *const *const usize);
        while !node.is_null() {
            let e = *node.add(2) as *const u8;
            if *(e.add(0xe8) as *const i32) == frame {
                return Some(e);
            }
            node = *node as *const usize;
        }
    }
    None
}

/// The mask value at sprite pixel (x, y) of this frame, or None without a mask.
unsafe fn mask_at(map: *const u8, frame: i32, x: i32, y: i32) -> Option<u8> {
    let e = unsafe { frame_entry(map, frame)? };
    let (name, w, h) = unsafe {
        let name = std::ffi::CStr::from_ptr(e.add(0x48) as *const i8).to_string_lossy().into_owned();
        (name, *(e.add(0x104) as *const i32), *(e.add(0x108) as *const i32))
    };
    // The game copies the sprite map, so find the art file by the sprite's name and size
    // (and the map's sprite count, +0x10, when names repeat as in MAP1-3).
    let count = unsafe { *(map.add(0x10) as *const u32) } as usize;
    let stem = crate::art::stem_for_sprite(&name, w as u32, h as u32, count).unwrap_or_default();
    let mut g = MASKS.lock().unwrap();
    let cache = g.get_or_insert_with(HashMap::new);
    let m = cache.entry((stem.clone(), name.clone())).or_insert_with(|| {
        if std::env::var("DH_TRACE").is_ok_and(|v| v == "1") {
            log::line(&format!("hit test on {stem}/{name} ({w}x{h})"));
        }
        load_mask(&stem, &name, w, h)
    });
    let m = m.as_ref()?;
    if x < 0 || y < 0 || x >= w || y >= h {
        return Some(NONE);
    }
    let mx = (x as usize * m.w / w.max(1) as usize).min(m.w - 1);
    let my = (y as usize * m.h / h.max(1) as usize).min(m.h - 1);
    Some(m.px[my * m.w + mx])
}

fn load_mask(stem: &str, name: &str, w: i32, h: i32) -> Option<Mask> {
    let mut dirs = vec![crate::art::mods_dir().join(stem).join("hit")];
    if stem.is_empty() {
        // Unknown art file: any DLL's hit folder.
        if let Ok(rd) = std::fs::read_dir(crate::art::mods_dir()) {
            dirs = rd.flatten().map(|d| d.path().join("hit")).collect();
        }
    }
    let file = dirs.into_iter().map(|d| d.join(format!("{name}.png"))).find(|f| f.is_file())?;
    match crate::art::load_rgba(&file) {
        Ok((mw, mh, px)) => {
            let px = px
                .iter()
                .map(|c| match c {
                    c if c[3] < 128 => NONE,
                    [r, g, b, _] if *r >= 200 && *g < 64 && *b < 64 => KILL,
                    _ => SOLID,
                })
                .collect();
            log::line(&format!("hit mask: {stem}/{name} ({w}x{h} sprite) from {}", file.display()));
            Some(Mask { w: mw, h: mh, px })
        }
        Err(e) => {
            log::line(&format!("hit mask {}: {e}", file.display()));
            None
        }
    }
}

/// Port of 0x418270 (thiscall, x, y; ret 8): is screen point (x, y) on this sprite object?
///
/// Original: in the object's rectangle, then (after undoing mirroring) the sprite's 8-bit
/// pixel is not the colour key. A mask, when there is one, decides instead of the pixel.
unsafe extern "thiscall" fn sprite_hit_test(this: *mut u8, x: i32, y: i32) -> i32 {
    unsafe {
        let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        let get_rect: unsafe extern "thiscall" fn(*mut u8, *mut RECT) = core::mem::transmute(SPRITE_GET_RECT as usize);
        get_rect(this, &mut r);
        if PtInRect(&r, POINT { x, y }) == 0 {
            return 0;
        }
        let frames = *(this.add(0x74) as *const *const u8);
        if frames.is_null() {
            return 0;
        }
        let (mut sx, mut sy) = (x - r.left, y - r.top);
        if *(this.add(0x7c) as *const i32) != 0 {
            sx = r.right - sx - r.left;
        }
        if *(this.add(0x80) as *const i32) != 0 {
            sy = r.bottom - sy - r.top;
        }
        let map = *((*(this.add(0x84) as *const *const u8)).add(0x10) as *const *const u8);
        if map.is_null() {
            return 0;
        }
        if let Some(hit) = crate::looks::solid(this, sx, sy) {
            return hit as i32;
        }
        let frame = *(frames.add(0x14) as *const i32);
        if let Some(v) = mask_at(map, frame, sx, sy) {
            if std::env::var("DH_TRACE").is_ok_and(|t| t == "1") {
                log::line(&format!("hit test at {sx},{sy} of frame {frame}: mask says {}", if v == NONE { "empty" } else { "solid" }));
            }
            return (v != NONE) as i32;
        }
        let get_pixel: unsafe extern "thiscall" fn(*const u8, i32, i32, i32) -> i32 =
            core::mem::transmute(MAP_GET_PIXEL as usize);
        (get_pixel(map, frame, sx, sy) != *(map.add(0x30) as *const i32)) as i32
    }
}

/// PtInRect with the caller's return address and ESI (see the thunk).
unsafe extern "system" fn pt_in_rect_hook(r: *const RECT, x: i32, y: i32, ret: u32, esi: *const u8) -> i32 {
    if ret == RET_KILL_ZONE && !esi.is_null() {
        // ESI is the deer; (x, y) is the hit in its sprite's pixels.
        unsafe {
            let sprite = *(esi.add(0x5c) as *const *const u8);
            if !sprite.is_null() {
                let frames = *(sprite.add(0x74) as *const *const u8);
                let map = *((*(sprite.add(0x84) as *const *const u8)).add(0x10) as *const *const u8);
                if !frames.is_null() && !map.is_null() {
                    if let Some(v) = mask_at(map, *(frames.add(0x14) as *const i32), x, y) {
                        log::line(&format!("deer hit at {x},{y}: {}", if v == KILL { "kill zone" } else { "wound" }));
                        return (v == KILL) as i32;
                    }
                }
            }
        }
    }
    unsafe { PtInRect(r, POINT { x, y }) }
}

// stdcall PtInRect(rect, x, y): call the hook with two more arguments, ret and ESI.
core::arch::global_asm!(
    ".globl _dh_pt_in_rect_thunk",
    "_dh_pt_in_rect_thunk:",
    "push esi",
    "push dword ptr [esp+4]",
    "push dword ptr [esp+20]",
    "push dword ptr [esp+20]",
    "push dword ptr [esp+20]",
    "call {hook}",
    "ret 12",
    hook = sym pt_in_rect_hook,
);

unsafe extern "C" {
    // cdecl names get a leading underscore on x86: this is _dh_pt_in_rect_thunk.
    #[link_name = "dh_pt_in_rect_thunk"]
    fn pt_in_rect_thunk();
}
