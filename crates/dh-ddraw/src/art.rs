//! Replacement art: sprites from PNG files override the game's SPRITEMAP sprites.
//!
//! The game reads each art DLL's SPRITEMAP with FindResourceA / LoadResource /
//! LockResource. Those imports are patched: when a SPRITEMAP is locked we hand the game
//! a copy in which every sprite that has a file `<mods>/<DLL>/<NAME>.png` (for example
//! `mods/DEER/DEADE01.png`) is replaced. The format is in docs/SPRITEMAP.md.
//!
//! The PNG must be the sprite's size. An indexed PNG with the game's palette (what
//! dh-sprites exports) is used as is; any other PNG is matched to the nearest palette
//! colour, and pixels with alpha below 128 become the transparent key (index 1).
//!
//! The mods folder is DH_MODS, or `mods` next to the game.

use crate::log;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use windows_sys::Win32::Foundation::HMODULE;
use windows_sys::Win32::System::LibraryLoader::{
    FindResourceA, GetModuleFileNameA, LoadResource, LockResource, SizeofResource,
};

const IAT_FINDRESOURCEA: u32 = 0x00453878;
const IAT_LOADRESOURCE: u32 = 0x00453874;
const IAT_LOCKRESOURCE: u32 = 0x00453860;

const HEADER: usize = 0x30;
const ENTRY: usize = 272;
const KEY: u8 = 1;

struct State {
    /// HRSRC of a SPRITEMAP -> the module it is in.
    sprite_maps: HashMap<usize, usize>,
    /// HGLOBAL from LoadResource -> (module, HRSRC).
    loaded: HashMap<usize, (usize, usize)>,
    /// Module -> the patched copy we hand out (kept for the life of the process).
    patched: HashMap<usize, &'static [u8]>,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    let mut g = STATE.lock().unwrap();
    f(g.get_or_insert_with(|| State { sprite_maps: HashMap::new(), loaded: HashMap::new(), patched: HashMap::new() }))
}

pub fn install_iat() {
    unsafe {
        crate::input::patch_iat(IAT_FINDRESOURCEA, find_resource as *const () as usize);
        crate::input::patch_iat(IAT_LOADRESOURCE, load_resource as *const () as usize);
        crate::input::patch_iat(IAT_LOCKRESOURCE, lock_resource as *const () as usize);
    }
}

unsafe fn is_name(p: *const u8, name: &[u8]) -> bool {
    if (p as usize) < 0x10000 {
        return false; // MAKEINTRESOURCE id
    }
    unsafe { std::ffi::CStr::from_ptr(p as *const i8).to_bytes().eq_ignore_ascii_case(name) }
}

unsafe extern "system" fn find_resource(m: HMODULE, name: *const u8, kind: *const u8) -> usize {
    let r = unsafe { FindResourceA(m, name, kind) } as usize;
    if r != 0 && unsafe { is_name(kind, b"SPRITEMAP") } {
        with(|s| s.sprite_maps.insert(r, m as usize));
    }
    r
}

unsafe extern "system" fn load_resource(m: HMODULE, r: usize) -> usize {
    let h = unsafe { LoadResource(m, r as _) } as usize;
    if h != 0 {
        with(|s| {
            if s.sprite_maps.contains_key(&r) {
                s.loaded.insert(h, (m as usize, r));
            }
        });
    }
    h
}

unsafe extern "system" fn lock_resource(h: usize) -> *const u8 {
    let orig = unsafe { LockResource(h as _) } as *const u8;
    let Some((m, r)) = with(|s| s.loaded.get(&h).copied()) else { return orig };
    if orig.is_null() {
        return orig;
    }
    if let Some(p) = with(|s| s.patched.get(&m).copied()) {
        return p.as_ptr();
    }
    let size = unsafe { SizeofResource(m as _, r as _) } as usize;
    let data = unsafe { std::slice::from_raw_parts(orig, size) };
    let stem = module_stem(m);
    match patch(&stem, data) {
        Some(copy) => {
            let leaked: &'static [u8] = Box::leak(copy.into_boxed_slice());
            with(|s| s.patched.insert(m, leaked));
            leaked.as_ptr()
        }
        None => orig,
    }
}

fn module_stem(m: usize) -> String {
    let mut buf = [0u8; 260];
    let n = unsafe { GetModuleFileNameA(m as _, buf.as_mut_ptr(), buf.len() as u32) } as usize;
    let path = String::from_utf8_lossy(&buf[..n]).into_owned();
    let file = path.rsplit(['\\', '/']).next().unwrap_or("").to_string();
    file.split('.').next().unwrap_or("").to_ascii_uppercase()
}

fn mods_dir() -> PathBuf {
    std::env::var_os("DH_MODS").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("mods"))
}

fn u32le(d: &[u8], o: usize) -> u32 {
    u32::from_le_bytes(d[o..o + 4].try_into().unwrap())
}

/// A copy of the SPRITEMAP with every sprite that has a PNG replaced, or None if no
/// sprite of this map is replaced.
fn patch(stem: &str, data: &[u8]) -> Option<Vec<u8>> {
    let dir = mods_dir().join(stem);
    if !dir.is_dir() || data.len() < HEADER {
        return None;
    }
    let count = u32le(data, 12) as usize;
    let pal_at = HEADER + count * ENTRY;
    let px_at = pal_at + 1024;
    if px_at > data.len() {
        return None;
    }
    let palette: Vec<[u8; 3]> =
        (0..256).map(|i| [data[pal_at + 4 * i + 2], data[pal_at + 4 * i + 1], data[pal_at + 4 * i]]).collect();
    let mut out = data.to_vec();
    let mut replaced = 0;
    for k in 0..count {
        let e = HEADER + k * ENTRY;
        let name = cstr(&data[e + 4 + 64..e + 4 + 96]);
        let file = dir.join(format!("{name}.png"));
        if !file.is_file() {
            continue;
        }
        let (off, w, h) = (u32le(data, e + 0xF4) as usize, u32le(data, e + 0x100) as usize, u32le(data, e + 0x104) as usize);
        let stride = (w + 3) & !3;
        match load_indexed(&file, w, h, &palette) {
            Ok(px) => {
                // Stored bottom row first, rows padded to 4 bytes.
                for y in 0..h {
                    let dst = px_at + off + (h - 1 - y) * stride;
                    if dst + w <= out.len() {
                        out[dst..dst + w].copy_from_slice(&px[y * w..(y + 1) * w]);
                    }
                }
                replaced += 1;
            }
            Err(err) => log::line(&format!("mods: {}: {err}", file.display())),
        }
    }
    log::line(&format!("mods: {stem}: {replaced} sprite(s) replaced from {}", dir.display()));
    (replaced > 0).then_some(out)
}

fn cstr(b: &[u8]) -> String {
    let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    String::from_utf8_lossy(&b[..end]).into_owned()
}

/// The PNG as palette indices, top row first.
fn load_indexed(path: &std::path::Path, w: usize, h: usize, pal: &[[u8; 3]]) -> Result<Vec<u8>, String> {
    let f = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut dec = png::Decoder::new(std::io::BufReader::new(f));
    // Keep indexed images as indices; expand everything else to 8-bit RGB(A).
    dec.set_transformations(png::Transformations::STRIP_16);
    let mut rd = dec.read_info().map_err(|e| e.to_string())?;
    let info = rd.info();
    if (info.width as usize, info.height as usize) != (w, h) {
        return Err(format!("is {}x{}, the sprite is {w}x{h}", info.width, info.height));
    }
    let indexed = info.color_type == png::ColorType::Indexed && info.bit_depth == png::BitDepth::Eight;
    let own_pal = info.palette.as_ref().map(|p| p.to_vec());
    let trns = info.trns.as_ref().map(|t| t.to_vec());
    let mut buf = vec![0u8; rd.output_buffer_size()];
    let frame = rd.next_frame(&mut buf).map_err(|e| e.to_string())?;
    let buf = &buf[..frame.buffer_size()];
    let same_palette = own_pal.as_deref().is_some_and(|p| {
        p.chunks(3).zip(pal).all(|(a, b)| a == b)
    });
    if indexed && same_palette {
        return Ok(buf.to_vec());
    }
    // Everything else: to RGBA, then nearest palette colour.
    let mut cache: HashMap<[u8; 3], u8> = HashMap::new();
    let mut nearest = |c: [u8; 3]| -> u8 {
        *cache.entry(c).or_insert_with(|| {
            (2..256) // 0 is unused black in the maps, 1 is the key
                .min_by_key(|&i| {
                    let p = pal[i];
                    let d = |a: u8, b: u8| (a as i32 - b as i32).pow(2);
                    d(p[0], c[0]) * 3 + d(p[1], c[1]) * 4 + d(p[2], c[2]) * 2
                })
                .unwrap() as u8
        })
    };
    let px = |i: usize| -> [u8; 4] {
        match (frame.color_type, frame.bit_depth) {
            (png::ColorType::Rgba, _) => [buf[4 * i], buf[4 * i + 1], buf[4 * i + 2], buf[4 * i + 3]],
            (png::ColorType::Rgb, _) => [buf[3 * i], buf[3 * i + 1], buf[3 * i + 2], 255],
            (png::ColorType::GrayscaleAlpha, _) => [buf[2 * i], buf[2 * i], buf[2 * i], buf[2 * i + 1]],
            (png::ColorType::Grayscale, png::BitDepth::Eight) => [buf[i], buf[i], buf[i], 255],
            (png::ColorType::Indexed, png::BitDepth::Eight) => {
                let j = buf[i] as usize;
                let p = own_pal.as_deref().unwrap_or(&[]);
                let a = trns.as_deref().and_then(|t| t.get(j).copied()).unwrap_or(255);
                [p.get(3 * j).copied().unwrap_or(0), p.get(3 * j + 1).copied().unwrap_or(0), p.get(3 * j + 2).copied().unwrap_or(0), a]
            }
            _ => [0, 0, 0, 255],
        }
    };
    if matches!(frame.color_type, png::ColorType::Grayscale | png::ColorType::Indexed) && frame.bit_depth != png::BitDepth::Eight {
        return Err("use 8-bit colour".into());
    }
    Ok((0..w * h).map(|i| { let c = px(i); if c[3] < 128 { KEY } else { nearest([c[0], c[1], c[2]]) } }).collect())
}
