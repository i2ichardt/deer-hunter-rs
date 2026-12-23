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
    /// (module, DLL name) -> the patched copy we hand out (kept for the life of the
    /// process). The name is part of the key because the game frees an art DLL and the
    /// next one can load at the same address (CTRLS, then a map's DLL).
    patched: HashMap<(usize, String), &'static [u8]>,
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
    let stem = module_stem(m);
    let size = unsafe { SizeofResource(m as _, r as _) } as usize;
    let data = unsafe { std::slice::from_raw_parts(orig, size) };
    remember_layout(&stem, data);
    if let Some(p) = with(|s| s.patched.get(&(m, stem.clone())).copied()) {
        return p.as_ptr();
    }
    let out = match patch(&stem, data) {
        Some(copy) => {
            let leaked: &'static [u8] = Box::leak(copy.into_boxed_slice());
            with(|s| s.patched.insert((m, stem.clone()), leaked));
            leaked.as_ptr()
        }
        None => orig,
    };
    out
}

fn module_stem(m: usize) -> String {
    let mut buf = [0u8; 260];
    let n = unsafe { GetModuleFileNameA(m as _, buf.as_mut_ptr(), buf.len() as u32) } as usize;
    let path = String::from_utf8_lossy(&buf[..n]).into_owned();
    let file = path.rsplit(['\\', '/']).next().unwrap_or("").to_string();
    file.split('.').next().unwrap_or("").to_ascii_uppercase()
}

/// The art of the texture pack chosen in the settings (F9): mods/packs/<name>. None for
/// the original art.
pub fn pack_dir() -> Option<PathBuf> {
    static DIR: std::sync::OnceLock<Option<PathBuf>> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        let name = crate::settings::pack();
        if name.is_empty() || name.eq_ignore_ascii_case("original") {
            log::line("art: original (no texture pack)");
            return None;
        }
        let d = mods_dir().join("packs").join(&name);
        if d.is_dir() {
            log::line(&format!("art: texture pack {name}"));
            Some(d)
        } else {
            log::line(&format!("art: texture pack {name} not found in {}; using the original art", d.display()));
            None
        }
    })
    .clone()
}

/// DH_MODS, or else the `mods` folder next to DEERHUNT.EXE (an installed copy started
/// from a shortcut).
pub fn mods_dir() -> PathBuf {
    std::env::var_os("DH_MODS").map(PathBuf::from).unwrap_or_else(|| game_dir().join("mods"))
}

/// The folder DEERHUNT.EXE is in.
pub fn game_dir() -> PathBuf {
    std::env::current_exe().ok().and_then(|e| e.parent().map(PathBuf::from)).unwrap_or_else(|| PathBuf::from("."))
}

fn u32le(d: &[u8], o: usize) -> u32 {
    u32::from_le_bytes(d[o..o + 4].try_into().unwrap())
}

/// A copy of the SPRITEMAP with every sprite that has a PNG replaced, or None if no
/// sprite of this map is replaced.
fn patch(stem: &str, data: &[u8]) -> Option<Vec<u8>> {
    let dir = pack_dir()?.join(stem);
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

/// The art DLL that has a sprite with this name and size; among several, the one with
/// `count` sprites.
pub fn stem_for_sprite(name: &str, w: u32, h: u32, count: usize) -> Option<String> {
    let l = LAYOUTS.lock().unwrap();
    let mut found = l.iter().filter(|l| l.sprites.iter().any(|s| s.0 == name && s.3 == w && s.4 == h));
    let first = found.next()?;
    let rest: Vec<_> = found.collect();
    if rest.is_empty() || first.sprites.len() == count {
        return Some(first.stem.clone());
    }
    rest.iter().find(|l| l.sprites.len() == count).map(|l| l.stem.clone()).or(Some(first.stem.clone()))
}

/// Where each sprite sits in a sprite map's atlas surface.
struct Layout {
    stem: String,
    atlas: (u32, u32),
    sprites: Vec<(String, u32, u32, u32, u32)>, // name, x, y, w, h
}

static LAYOUTS: Mutex<Vec<Layout>> = Mutex::new(Vec::new());

fn remember_layout(stem: &str, data: &[u8]) {
    if data.len() < HEADER {
        return;
    }
    let count = u32le(data, 12) as usize;
    if HEADER + count * ENTRY > data.len() {
        return;
    }
    let sprites = (0..count)
        .map(|k| {
            let e = HEADER + k * ENTRY;
            let n = |o: usize| u32le(data, e + o);
            (cstr(&data[e + 4 + 64..e + 4 + 96]), n(0xF8), n(0xFC), n(0x100), n(0x104))
        })
        .collect();
    let atlas = (u32le(data, 0x20), u32le(data, 0x24));
    let mut l = LAYOUTS.lock().unwrap();
    l.retain(|x| x.stem != stem);
    l.push(Layout { stem: stem.to_string(), atlas, sprites });
}

/// The HD layer for a surface of this size, if it is a sprite atlas and the mods
/// folder has HD art (`<mods>/<DLL>/hd/<SPRITE>.png`, any size, full colour) for any
/// of its sprites. Each picture is resized to k times the sprite's size.
pub fn atlas_hd(w: u32, h: u32, k: usize) -> Option<Vec<u32>> {
    let t0 = std::time::Instant::now();
    let layouts = LAYOUTS.lock().unwrap();
    let l = layouts.iter().rev().find(|l| l.atlas == (w, h))?;
    let dir = pack_dir()?.join(&l.stem).join("hd");
    if !dir.is_dir() {
        return None;
    }
    let stem = l.stem.clone();
    // The sprites that have art: name, place, size, file, and the shift to its sight.
    let jobs: Vec<(String, usize, usize, usize, usize, PathBuf, (f32, f32))> = l
        .sprites
        .iter()
        .filter_map(|(name, x, y, sw, sh)| {
            let file = dir.join(format!("{name}.png"));
            file.is_file().then(|| {
                // Moved so its sight sits where the original sprite's is (aim/<SPRITE>.txt).
                let shift = aim_file(&l.stem, name, *sw as f32, *sh as f32).map_or((0.0, 0.0), |a| a.shift);
                (name.clone(), *x as usize, *y as usize, *sw as usize, *sh as usize, file, shift)
            })
        })
        .collect();
    drop(layouts);
    if jobs.is_empty() {
        log::line(&format!("mods: {stem}: 0 HD sprite(s) at {k}x"));
        return None;
    }
    let aw = w as usize * k;
    let ah = h as usize * k;
    // The finished layer is kept on disk: decoding a hundred big pictures takes seconds,
    // reading it back a blink. Any change to the art, its aim files or the layout makes
    // a new key.
    let key = {
        let mut hsh = Fnv::new();
        hsh.bytes(CACHE_VERSION.as_bytes());
        hsh.bytes(stem.as_bytes());
        hsh.u64(w as u64);
        hsh.u64(h as u64);
        hsh.u64(k as u64);
        for (name, x, y, sw, sh, file, shift) in &jobs {
            hsh.bytes(name.as_bytes());
            for v in [*x, *y, *sw, *sh] {
                hsh.u64(v as u64);
            }
            hsh.u64(shift.0.to_bits() as u64);
            hsh.u64(shift.1.to_bits() as u64);
            let md = std::fs::metadata(file).ok();
            hsh.u64(md.as_ref().map_or(0, |m| m.len()));
            let mt = md.and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
            hsh.u64(mt.map_or(0, |d| d.as_nanos() as u64));
        }
        hsh.0
    };
    let cache = cache_dir().map(|d| d.join(format!("{stem}_{w}x{h}_{k}x.bin")));
    if let Some(c) = &cache {
        if let Some(hd) = read_cache(c, key, aw * ah) {
            log::line(&format!("mods: {stem}: {} HD sprite(s) at {k}x, from the cache in {} ms", jobs.len(), t0.elapsed().as_millis()));
            return Some(hd);
        }
    }
    let hd = Mutex::new(vec![0u32; aw * ah]);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done = std::sync::atomic::AtomicUsize::new(0);
    // A few workers: each big picture needs tens of MB while it is decoded, and the game
    // is a 32-bit program.
    let workers = std::thread::available_parallelism().map_or(2, |n| n.get()).clamp(1, 4);
    std::thread::scope(|sc| {
        for _ in 0..workers {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some((_, x, y, sw, sh, file, shift)) = jobs.get(i) else { break };
                let (tw, th) = (sw * k, sh * k);
                let tile = match sprite_tile(file, *sw, *sh, k, *shift) {
                    Ok(v) => v,
                    Err(e) => {
                        log::line(&format!("mods: {}: {e}", file.display()));
                        continue;
                    }
                };
                let mut out = hd.lock().unwrap();
                for ty in 0..th {
                    let ay = y * k + ty;
                    if ay >= ah {
                        break;
                    }
                    let ax = x * k;
                    if ax >= aw {
                        break;
                    }
                    let n = tw.min(aw - ax);
                    out[ay * aw + ax..ay * aw + ax + n].copy_from_slice(&tile[ty * tw..ty * tw + n]);
                }
                done.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            });
        }
    });
    let hd = hd.into_inner().unwrap();
    let n = done.into_inner();
    log::line(&format!("mods: {stem}: {n} HD sprite(s) at {k}x in {} ms", t0.elapsed().as_millis()));
    if n == jobs.len() {
        if let Some(c) = &cache {
            write_cache(c, key, &hd);
        }
    }
    (n > 0).then_some(hd)
}

/// One HD picture as it goes into the atlas layer: k times the sprite's size, moved by
/// `shift` sprite pixels, HD_CLEAR where it is see-through.
pub fn sprite_tile(file: &std::path::Path, sw: usize, sh: usize, k: usize, shift: (f32, f32)) -> Result<Vec<u32>, String> {
    let (tw, th) = (sw * k, sh * k);
    let (du, dv) = (shift.0 / sw as f32, shift.1 / sh as f32);
    let (iw, ih, px) = load_rgba(file).map_err(|e| e.to_string())?;
    // Shrink big art with an area average first: one bilinear tap per pixel
    // of a picture ten times larger skips most of it and makes jagged edges.
    let (iw, ih, px) = if iw > tw * 2 || ih > th * 2 { (tw, th, area_resize(&px, iw, ih, tw, th)) } else { (iw, ih, px) };
    let mut tile = vec![0u32; tw * th];
    for ty in 0..th {
        for tx in 0..tw {
            let (u, v) = ((tx as f32 + 0.5) / tw as f32 - du, (ty as f32 + 0.5) / th as f32 - dv);
            let c = if (0.0..1.0).contains(&u) && (0.0..1.0).contains(&v) { sample(&px, iw, ih, u, v) } else { [0; 4] };
            let a = match c[3] {
                0..=7 => 0,
                248..=255 => 0xFF,
                a => a as u32,
            };
            tile[ty * tw + tx] = if a == 0 {
                crate::fake::HD_CLEAR
            } else {
                a << 24 | (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32
            };
        }
    }
    Ok(tile)
}

/// Bump when what atlas_hd makes from the same art changes, so old caches are not used.
const CACHE_VERSION: &str = "atlas-1";

struct Fnv(u64);
impl Fnv {
    fn new() -> Self {
        Fnv(0xcbf2_9ce4_8422_2325)
    }
    fn bytes(&mut self, b: &[u8]) {
        for &c in b {
            self.0 = (self.0 ^ c as u64).wrapping_mul(0x0100_0000_01b3);
        }
        self.0 = (self.0 ^ 0xff).wrapping_mul(0x0100_0000_01b3);
    }
    fn u64(&mut self, v: u64) {
        self.bytes(&v.to_le_bytes());
    }
}

/// `<mods>/cache/<pack>`: finished HD layers, made again whenever they are missing.
fn cache_dir() -> Option<PathBuf> {
    let pack = pack_dir()?;
    let name = pack.file_name()?.to_owned();
    Some(mods_dir().join("cache").join(name))
}

const CACHE_MAGIC: &[u8; 8] = b"DHHDC001";

fn read_cache(file: &std::path::Path, key: u64, len: usize) -> Option<Vec<u32>> {
    use std::io::Read;
    let mut f = std::fs::File::open(file).ok()?;
    let mut head = [0u8; 24];
    f.read_exact(&mut head).ok()?;
    if &head[..8] != CACHE_MAGIC
        || u64::from_le_bytes(head[8..16].try_into().ok()?) != key
        || u64::from_le_bytes(head[16..24].try_into().ok()?) != len as u64
    {
        return None;
    }
    let mut v = vec![0u32; len];
    // SAFETY: u32 has no invalid bit patterns; the slice covers exactly the vector.
    let bytes = unsafe { std::slice::from_raw_parts_mut(v.as_mut_ptr() as *mut u8, len * 4) };
    f.read_exact(bytes).ok()?;
    Some(v)
}

fn write_cache(file: &std::path::Path, key: u64, hd: &[u32]) {
    use std::io::Write;
    let Some(dir) = file.parent() else { return };
    let _ = std::fs::create_dir_all(dir);
    let tmp = file.with_extension("tmp");
    let res = (|| -> std::io::Result<()> {
        let mut f = std::io::BufWriter::new(std::fs::File::create(&tmp)?);
        f.write_all(CACHE_MAGIC)?;
        f.write_all(&key.to_le_bytes())?;
        f.write_all(&(hd.len() as u64).to_le_bytes())?;
        // SAFETY: plain u32 data viewed as bytes (little-endian on x86).
        f.write_all(unsafe { std::slice::from_raw_parts(hd.as_ptr() as *const u8, hd.len() * 4) })?;
        f.flush()?;
        drop(f);
        let _ = std::fs::remove_file(file);
        std::fs::rename(&tmp, file)
    })();
    if let Err(e) = res {
        log::line(&format!("cache {}: {e}", file.display()));
        let _ = std::fs::remove_file(&tmp);
    }
}

/// HD art for a whole surface the game filled itself: `<mods>/textures/<name>.png`, any
/// size, resized to k times the surface. Alpha below 128 shows the 8-bit pixel.
pub fn texture_hd(name: &str, w: usize, h: usize, k: usize) -> Option<Vec<u32>> {
    let pack = pack_dir()?;
    let mut file = pack.join("textures").join(format!("{name}.png"));
    if !file.is_file() {
        // A picture resource by name: mods/pictures/<FILE>/<ID>.png, found through the
        // index tools/extract_pictures.py writes.
        let pic = picture_index().get(name)?;
        file = picture_file(&pack, pic)?;
    }
    // Kept on disk once made, like the sprite atlases: a big picture takes a tenth of a
    // second or more to decode each time the game shows that screen.
    let key = {
        let mut hsh = Fnv::new();
        hsh.bytes(CACHE_VERSION.as_bytes());
        hsh.bytes(file.to_string_lossy().as_bytes());
        for v in [w, h, k] {
            hsh.u64(v as u64);
        }
        let md = std::fs::metadata(&file).ok();
        hsh.u64(md.as_ref().map_or(0, |m| m.len()));
        let mt = md.and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
        hsh.u64(mt.map_or(0, |d| d.as_nanos() as u64));
        hsh.0
    };
    let cache = cache_dir().map(|d| d.join("textures").join(format!("{name}_{k}x.bin")));
    if let Some(hd) = cache.as_ref().and_then(|c| read_cache(c, key, w * k * h * k)) {
        return Some(hd);
    }
    let (iw, ih, px) = match load_rgba(&file) {
        Ok(v) => v,
        Err(e) => {
            log::line(&format!("texture {}: {e}", file.display()));
            return None;
        }
    };
    let hd = resize_hd(&px, iw, ih, w * k, h * k);
    if let Some(c) = &cache {
        write_cache(c, key, &hd);
    }
    Some(hd)
}

/// pictures/<FILE>/<ID>.png in the pack, or a file named with the ID and then words,
/// such as "157 hunt toolbar.png", so the pictures can say what they are.
fn picture_file(pack: &std::path::Path, pic: &str) -> Option<PathBuf> {
    let (dll, id) = pic.split_once('/')?;
    let dir = pack.join("pictures").join(dll);
    let plain = dir.join(format!("{id}.png"));
    if plain.is_file() {
        return Some(plain);
    }
    let mut named: Vec<PathBuf> = std::fs::read_dir(&dir)
        .ok()?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            let ext_ok = p.extension().is_some_and(|e| e.eq_ignore_ascii_case("png"));
            let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            ext_ok && stem.strip_prefix(id).is_some_and(|rest| rest.starts_with([' ', '_', '-']))
        })
        .collect();
    named.sort();
    named.into_iter().next()
}

/// mods/pictures/index.txt: "<WxH_hash> <FILE>/<ID>" lines.
fn picture_index() -> &'static std::collections::HashMap<String, String> {
    static IDX: std::sync::OnceLock<std::collections::HashMap<String, String>> = std::sync::OnceLock::new();
    IDX.get_or_init(|| {
        let text = std::fs::read_to_string(mods_dir().join("pictures").join("index.txt")).unwrap_or_default();
        text.lines().filter_map(|l| l.split_once(' ')).map(|(h, p)| (h.to_string(), p.trim().to_string())).collect()
    })
}

/// RGBA picture to an HD layer of tw x th (alpha below 128 shows the 8-bit pixel).
pub fn resize_hd(px: &[[u8; 4]], iw: usize, ih: usize, tw: usize, th: usize) -> Vec<u32> {
    let mut hd = vec![0u32; tw * th];
    for y in 0..th {
        for x in 0..tw {
            let c = sample(px, iw, ih, (x as f32 + 0.5) / tw as f32, (y as f32 + 0.5) / th as f32);
            if c[3] >= 128 {
                hd[y * tw + x] = 0xFF00_0000 | (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32;
            }
        }
    }
    hd
}

/// Writes an RGB picture as PNG.
pub fn save_rgb(file: &std::path::Path, w: usize, h: usize, rgb: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    let f = std::io::BufWriter::new(std::fs::File::create(file)?);
    let mut enc = png::Encoder::new(f, w as u32, h as u32);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()?.write_image_data(rgb)?;
    Ok(())
}

/// Whether a surface of this size is the sprite atlas of this art DLL.
pub fn is_atlas(stem: &str, w: u32, h: u32) -> bool {
    LAYOUTS.lock().unwrap().iter().rev().find(|l| l.atlas == (w, h)).is_some_and(|l| l.stem == stem)
}

/// Whether a surface of this size is a sprite atlas from an art DLL.
pub fn is_atlas_size(w: u32, h: u32) -> bool {
    LAYOUTS.lock().unwrap().iter().any(|l| l.atlas == (w, h))
}

/// Writes an 8-bit picture with its palette as `<dir>/<name>.png` (once).
pub fn dump_texture(dir: &std::path::Path, name: &str, w: usize, h: usize, px: &[u8], pal: &[[u8; 3]]) {
    let file = dir.join(format!("{name}.png"));
    if file.exists() {
        return;
    }
    let _ = std::fs::create_dir_all(dir);
    let res = (|| -> Result<(), Box<dyn std::error::Error>> {
        let f = std::io::BufWriter::new(std::fs::File::create(&file)?);
        let mut enc = png::Encoder::new(f, w as u32, h as u32);
        enc.set_color(png::ColorType::Indexed);
        enc.set_depth(png::BitDepth::Eight);
        enc.set_palette(pal.iter().flatten().copied().collect::<Vec<u8>>());
        enc.write_header()?.write_image_data(px)?;
        Ok(())
    })();
    match res {
        Ok(()) => log::line(&format!("texture dumped: {}", file.display())),
        Err(e) => log::line(&format!("texture dump {}: {e}", file.display())),
    }
}

/// Bilinear sample at (u, v) in 0..1.
/// Alpha-weighted area average down to tw x th.
fn area_resize(px: &[[u8; 4]], w: usize, h: usize, tw: usize, th: usize) -> Vec<[u8; 4]> {
    let mut out = vec![[0u8; 4]; tw * th];
    for ty in 0..th {
        let (y0, y1) = (ty * h / th, ((ty + 1) * h / th).max(ty * h / th + 1).min(h));
        for tx in 0..tw {
            let (x0, x1) = (tx * w / tw, ((tx + 1) * w / tw).max(tx * w / tw + 1).min(w));
            let (mut sum, mut a, mut n) = ([0u64; 3], 0u64, 0u64);
            for y in y0..y1 {
                for p in &px[y * w + x0..y * w + x1] {
                    let pa = p[3] as u64;
                    a += pa;
                    for c in 0..3 {
                        sum[c] += p[c] as u64 * pa;
                    }
                    n += 1;
                }
            }
            if a > 0 {
                out[ty * tw + tx] = [(sum[0] / a) as u8, (sum[1] / a) as u8, (sum[2] / a) as u8, (a / n) as u8];
            }
        }
    }
    out
}

fn sample(px: &[[u8; 4]], w: usize, h: usize, u: f32, v: f32) -> [u8; 4] {
    let fx = (u * w as f32 - 0.5).clamp(0.0, (w - 1) as f32);
    let fy = (v * h as f32 - 0.5).clamp(0.0, (h - 1) as f32);
    let (x0, y0) = (fx as usize, fy as usize);
    let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
    let (ax, ay) = (fx - x0 as f32, fy - y0 as f32);
    // Weighted by alpha, so the colour of see-through pixels does not tint the edges.
    let taps = [(x0, y0, (1.0 - ax) * (1.0 - ay)), (x1, y0, ax * (1.0 - ay)), (x0, y1, (1.0 - ax) * ay), (x1, y1, ax * ay)];
    let (mut sum, mut a) = ([0f32; 3], 0f32);
    for (x, y, wt) in taps {
        let p = px[y * w + x];
        let wa = wt * p[3] as f32;
        a += wa;
        for c in 0..3 {
            sum[c] += p[c] as f32 * wa;
        }
    }
    if a <= 0.0 {
        return [0; 4];
    }
    [(sum[0] / a).round() as u8, (sum[1] / a).round() as u8, (sum[2] / a).round() as u8, a.round().min(255.0) as u8]
}

/// Any PNG or WebP as RGBA.
pub fn load_rgba(path: &std::path::Path) -> Result<(usize, usize, Vec<[u8; 4]>), String> {
    if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("webp")) {
        return load_webp(path);
    }
    let f = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut dec = png::Decoder::new(std::io::BufReader::new(f));
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut rd = dec.read_info().map_err(|e| e.to_string())?;
    let mut buf = vec![0u8; rd.output_buffer_size()];
    let fr = rd.next_frame(&mut buf).map_err(|e| e.to_string())?;
    let (w, h) = (fr.width as usize, fr.height as usize);
    let b = &buf[..fr.buffer_size()];
    let px = (0..w * h)
        .map(|i| match fr.color_type {
            png::ColorType::Rgba => [b[4 * i], b[4 * i + 1], b[4 * i + 2], b[4 * i + 3]],
            png::ColorType::Rgb => [b[3 * i], b[3 * i + 1], b[3 * i + 2], 255],
            png::ColorType::GrayscaleAlpha => [b[2 * i], b[2 * i], b[2 * i], b[2 * i + 1]],
            _ => [b[i], b[i], b[i], 255],
        })
        .collect();
    Ok((w, h, px))
}

fn load_webp(path: &std::path::Path) -> Result<(usize, usize, Vec<[u8; 4]>), String> {
    let data = std::fs::read(path).map_err(|e| e.to_string())?;
    let mut dec = image_webp::WebPDecoder::new(std::io::Cursor::new(data)).map_err(|e| e.to_string())?;
    let (w, h) = dec.dimensions();
    let mut buf = vec![0u8; dec.output_buffer_size().ok_or("too big")?];
    dec.read_image(&mut buf).map_err(|e| e.to_string())?;
    let px = if dec.has_alpha() {
        buf.chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect()
    } else {
        buf.chunks_exact(3).map(|c| [c[0], c[1], c[2], 255]).collect()
    };
    Ok((w as usize, h as usize, px))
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

/// A sprite's full-resolution HD art for the final composite: premultiplied RGBA with a
/// chain of halved copies (mipmaps), so it can be drawn at any size without jagged or
/// sparkling edges. `rect` is the sprite's place in its 8-bit atlas.
pub struct SpriteArt {
    pub rect: (u32, u32, u32, u32),
    pub mips: Vec<(usize, usize, Vec<[u8; 4]>)>,
    /// In-between pictures (`hd/<SPRITE>_1.png`, `_2`...), shown in turn after this one
    /// while the game still shows this frame, to smooth the animation.
    pub extra: Vec<std::sync::Arc<SpriteArt>>,
    /// The animation's name (the sprite name without its frame number), for timing.
    pub anim: String,
}

type ArtKey = (u32, u32, u32, u32, u32, u32);
static SPRITE_ART: Mutex<Option<std::collections::HashMap<ArtKey, Option<std::sync::Arc<SpriteArt>>>>> = Mutex::new(None);

/// The sprite at atlas pixel (x, y) of an atlas of this size: its art DLL, name and place.
pub fn locate(w: u32, h: u32, x: u32, y: u32) -> Option<(String, String, (u32, u32, u32, u32))> {
    let layouts = LAYOUTS.lock().unwrap();
    let l = layouts.iter().rev().find(|l| l.atlas == (w, h))?;
    let (n, sx, sy, sw, sh) = l.sprites.iter().find(|(_, sx, sy, sw, sh)| x >= *sx && x < sx + sw && y >= *sy && y < sy + sh)?;
    Some((l.stem.clone(), n.clone(), (*sx, *sy, *sw, *sh)))
}

/// The name of the sprite of this art DLL whose place in the atlas starts at (x, y).
pub fn name_at(stem: &str, x: u32, y: u32) -> Option<String> {
    let layouts = LAYOUTS.lock().unwrap();
    let l = layouts.iter().find(|l| l.stem == stem)?;
    l.sprites.iter().find(|s| (s.1, s.2) == (x, y)).map(|s| s.0.clone())
}

/// The HD art of the sprite at atlas pixel (x, y) of an atlas of this size, if the pack has it.
pub fn sprite_art(w: u32, h: u32, x: u32, y: u32) -> Option<std::sync::Arc<SpriteArt>> {
    let (stem, name, rect) = locate(w, h, x, y)?;
    let key = (w, h, rect.0, rect.1, rect.2, rect.3);
    let mut cache = SPRITE_ART.lock().unwrap();
    let cache = cache.get_or_insert_with(Default::default);
    if let Some(v) = cache.get(&key) {
        return v.clone();
    }
    let art = pack_dir().and_then(|d| load_sprite(&d.join(&stem).join("hd"), &stem, &name, rect));
    cache.insert(key, art.clone());
    art
}

/// `<hd>/<name>.png` and its in-between pictures.
pub fn load_sprite(hd: &std::path::Path, stem: &str, name: &str, rect: (u32, u32, u32, u32)) -> Option<std::sync::Arc<SpriteArt>> {
    load_art(&hd.join(format!("{name}.png")), rect, 768).map(|base| {
        let mut extra = Vec::new();
        // In-betweens older than the frame itself were cut for art that has since been
        // replaced: showing them would flash the old picture between the new frames.
        let mtime = |p: &std::path::Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
        let base_time = mtime(&hd.join(format!("{name}.png")));
        for i in 1..8 {
            let path = hd.join(format!("{name}_{i}.png"));
            if let (Some(b), Some(t)) = (base_time, mtime(&path)) {
                if t + std::time::Duration::from_secs(60) < b {
                    log::line(&format!("mods: {stem}\\hd\\{name}_{i}.png is older than {name}.png (left over from older art): not used"));
                    break;
                }
            }
            // Smaller cap: a 32-bit game has little memory, and there can be many.
            match load_art(&path, rect, 512) {
                Some(a) => extra.push(a),
                None => break,
            }
        }
        let anim = name.trim_end_matches(|c: char| c.is_ascii_digit()).to_string();
        match std::sync::Arc::try_unwrap(base) {
            Ok(mut b) => {
                b.extra = extra;
                b.anim = anim;
                std::sync::Arc::new(b)
            }
            Err(b) => b,
        }
    })
}

/// One HD picture, premultiplied and mipmapped, at most `cap` pixels on its long side.
pub fn load_art(f: &std::path::Path, rect: (u32, u32, u32, u32), cap: usize) -> Option<std::sync::Arc<SpriteArt>> {
    if !f.is_file() {
        return None;
    }
    match load_rgba(f) {
        Ok((iw, ih, px)) => {
            // Capped: a 32-bit game has little memory, and the screen is only so big.
            let (iw, ih, px) = if iw.max(ih) > cap {
                let (tw, th) = if iw >= ih { (cap, (ih * cap / iw).max(1)) } else { ((iw * cap / ih).max(1), cap) };
                (tw, th, area_resize(&px, iw, ih, tw, th))
            } else {
                (iw, ih, px)
            };
            let pm: Vec<[u8; 4]> = px.iter().map(|p| {
                let a = p[3] as u32;
                [(p[0] as u32 * a / 255) as u8, (p[1] as u32 * a / 255) as u8, (p[2] as u32 * a / 255) as u8, p[3]]
            }).collect();
            let mut mips = vec![(iw, ih, pm)];
            while let Some((w0, h0, last)) = mips.last().filter(|(w0, h0, _)| *w0 > 1 || *h0 > 1) {
                let (w1, h1) = ((w0 / 2).max(1), (h0 / 2).max(1));
                let mut next = vec![[0u8; 4]; w1 * h1];
                for y1 in 0..h1 {
                    for x1 in 0..w1 {
                        let mut s = [0u32; 4];
                        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                            let p = last[(y1 * 2 + dy).min(h0 - 1) * w0 + (x1 * 2 + dx).min(w0 - 1)];
                            for c in 0..4 {
                                s[c] += p[c] as u32;
                            }
                        }
                        next[y1 * w1 + x1] = [(s[0] / 4) as u8, (s[1] / 4) as u8, (s[2] / 4) as u8, (s[3] / 4) as u8];
                    }
                }
                mips.push((w1, h1, next));
            }
            Some(std::sync::Arc::new(SpriteArt { rect, mips, extra: Vec::new(), anim: String::new() }))
        }
        Err(e) => {
            log::line(&format!("mods: {}: {e}", f.display()));
            None
        }
    }
}

/// Where a weapon sprite's art puts its sight, and where a scope's or the binoculars'
/// magnified view shows: `<pack>/<DLL>/aim/<SPRITE>.txt` (the hit mask editor writes it).
/// Lines: `size=W,H` (the art's size the numbers are in; else the HD picture's),
/// `reticle=X,Y` (the art moves so this lands on the original sprite's sight) and
/// `lens=X,Y,R` (a circle where the magnified view shows, any number of them). In
/// sprite pixels here, after the move.
pub struct Aim {
    /// The art's offset in sprite pixels.
    pub shift: (f32, f32),
    pub lenses: Vec<(f32, f32, f32)>,
}

/// The original sprites' sights, in sprite pixels.
fn original_reticle(stem: &str, name: &str) -> Option<(f32, f32)> {
    if !stem.eq_ignore_ascii_case("CTRLS") {
        return None;
    }
    match name.to_ascii_uppercase().as_str() {
        "GUN1" | "GUN2" | "GUN3" | "GUN4" => Some((69.0, 3.5)),
        "RIFLE" => Some((51.5, 52.5)),
        // The red sight pin (2x2 at 54,310). Not the arrow tip at the top (78,22.5): that
        // moved the art up 289 px, leaving the sight and a stub of arm at the top.
        "CBOW" | "CBOW1" => Some((55.0, 311.0)),
        _ => None,
    }
}

/// Width and height of a PNG, from its header.
fn png_size(path: &std::path::Path) -> Option<(f32, f32)> {
    use std::io::Read;
    let mut b = [0u8; 24];
    std::fs::File::open(path).ok()?.read_exact(&mut b).ok()?;
    (&b[12..16] == b"IHDR").then(|| (u32::from_be_bytes([b[16], b[17], b[18], b[19]]) as f32, u32::from_be_bytes([b[20], b[21], b[22], b[23]]) as f32))
}

type AimKey = (u32, u32, u32, u32, u32, u32);
static AIMS: Mutex<Option<std::collections::HashMap<AimKey, Option<(std::sync::Arc<Aim>, (u32, u32, u32, u32))>>>> = Mutex::new(None);

/// The aim settings of the sprite at atlas pixel (x, y) of an atlas of this size, and
/// the sprite's rectangle in the atlas.
pub fn aim(w: u32, h: u32, x: u32, y: u32) -> Option<(std::sync::Arc<Aim>, (u32, u32, u32, u32))> {
    let (stem, name, rect) = {
        let layouts = LAYOUTS.lock().unwrap();
        let l = layouts.iter().rev().find(|l| l.atlas == (w, h))?;
        let (n, sx, sy, sw, sh) = l.sprites.iter().find(|(_, sx, sy, sw, sh)| x >= *sx && x < sx + sw && y >= *sy && y < sy + sh)?;
        (l.stem.clone(), n.clone(), (*sx, *sy, *sw, *sh))
    };
    let key = (w, h, rect.0, rect.1, rect.2, rect.3);
    let mut cache = AIMS.lock().unwrap();
    let cache = cache.get_or_insert_with(Default::default);
    if let Some(v) = cache.get(&key) {
        return v.clone();
    }
    let v = aim_file(&stem, &name, rect.2 as f32, rect.3 as f32).map(|a| (std::sync::Arc::new(a), rect));
    cache.insert(key, v.clone());
    v
}

fn aim_file(stem: &str, name: &str, sw: f32, sh: f32) -> Option<Aim> {
    let pack = pack_dir()?;
    let text = std::fs::read_to_string(pack.join(stem).join("aim").join(format!("{name}.txt"))).ok()?;
    let nums = |v: &str| -> Vec<f32> { v.split(',').filter_map(|n| n.trim().parse().ok()).collect() };
    let mut size = None;
    let (mut reticle, mut lenses) = (None, Vec::new());
    for l in text.lines() {
        let l = l.trim();
        if let Some(v) = l.strip_prefix("size=") {
            if let [a, b] = nums(v)[..] {
                size = Some((a, b));
            }
        } else if let Some(v) = l.strip_prefix("reticle=") {
            if let [a, b] = nums(v)[..] {
                reticle = Some((a, b));
            }
        } else if let Some(v) = l.strip_prefix("lens=") {
            if let [a, b, r] = nums(v)[..] {
                lenses.push((a, b, r));
            }
        }
    }
    let (aw, ah) = size.or_else(|| png_size(&pack.join(stem).join("hd").join(format!("{name}.png")))).unwrap_or((sw, sh));
    let (fx, fy) = (sw / aw.max(1.0), sh / ah.max(1.0));
    let shift = match (reticle, original_reticle(stem, name)) {
        (Some((rx, ry)), Some((ox, oy))) => (ox - rx * fx, oy - ry * fy),
        _ => (0.0, 0.0),
    };
    let lenses = lenses.into_iter().map(|(x, y, r)| (x * fx + shift.0, y * fy + shift.1, r * (fx + fy) / 2.0)).collect();
    log::line(&format!("aim {stem}/{name}: art moved by {:.1},{:.1} sprite px", shift.0, shift.1));
    Some(Aim { shift, lenses })
}
