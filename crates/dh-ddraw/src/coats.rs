//! Deer in different coats: each deer of a hunt gets one when it is made, the rare ones
//! seldom, and is drawn with that coat's pictures from then on.
//!
//! A texture pack has the coats: `<pack>/DEER/coats/<coat>/hd/<SPRITE>.png` (and the
//! in-betweens `_1`, `_2`), the same pictures as `<pack>/DEER/hd` with other fur, and
//! `<pack>/DEER/coats/coats.txt` with the odds, one `<coat>=<weight>` a line; `brown` is
//! the pack's usual deer. A pack without the folder, and the original art, stay as they
//! are, and so do the hits: the game keeps testing shots against the usual sprite. A
//! picture a coat lacks is drawn from the usual art.
//!
//! In the trophy room a deer's mount has its coat too: `<pack>/CTRLS/coats/<coat>/hd/`
//! `DEER1.png` to `DEER4.png` (dh-game keeps the coat's name with the trophy).
//!
//! The game's own random numbers are not touched. DH_COAT=<coat> gives every deer that
//! coat (for tests); the F10 menu changes the coat of a deer in the hunt.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use crate::art::SpriteArt;
use crate::log;

/// Number of the coat of the deer being drawn (0: the usual art).
static CURRENT: AtomicU32 = AtomicU32::new(0);
/// The sprite being drawn is a mount in the trophy room.
static MOUNT: AtomicBool = AtomicBool::new(false);
/// It is a doe's.
static MOUNT_DOE: AtomicBool = AtomicBool::new(false);

struct Coat {
    name: String,
    /// The pictures; none for the usual deer.
    hd: PathBuf,
    weight: f64,
}

#[derive(Default)]
struct State {
    /// Deer object -> coat number, set anew for each deer made.
    deer: HashMap<usize, u32>,
    /// Deer sprite object -> coat number; a deer gets a new sprite with every animation.
    sprites: HashMap<usize, u32>,
    /// Which of them are mounts in the trophy room, and whether it is a doe's.
    mounts: HashMap<usize, bool>,
}
static STATE: Mutex<Option<State>> = Mutex::new(None);

pub fn install() {
    use dh_game::engine::small as g;
    g::COAT_HOOK.store(hook as unsafe fn(u32, *mut u8, *mut u8) as usize, Ordering::Relaxed);
}

/// The coats of the pack: number 0 is the usual deer.
fn coats() -> &'static [Coat] {
    static COATS: OnceLock<Vec<Coat>> = OnceLock::new();
    COATS.get_or_init(|| {
        // The deer of looks.rs have coats too; their list wins when a pack has both.
        let looks = crate::looks::dir();
        let old = crate::art::pack_dir().map(|d| d.join("DEER").join("coats")).filter(|d| d.is_dir());
        let Some(dir) = old.clone().or(looks.clone()) else {
            return Vec::new();
        };
        let odds = [looks, old].into_iter().flatten().find_map(|d| std::fs::read_to_string(d.join("coats.txt")).ok()).unwrap_or_default();
        let odds: HashMap<String, f64> = parse_odds(&odds);
        let weight = |n: &str| odds.get(n).copied().unwrap_or(1.0);
        let mut v = vec![Coat { name: "brown".into(), hd: PathBuf::new(), weight: weight("brown") }];
        let mut names: Vec<String> = std::fs::read_dir(&dir)
            .into_iter()
            .flatten()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().join("hd").is_dir())
            .map(|e| e.file_name().to_string_lossy().to_ascii_lowercase())
            .filter(|n| n != "brown")
            .chain(crate::looks::coat_names())
            .collect();
        names.sort();
        names.dedup();
        // Common ones first, so the F10 button goes from common to rare.
        names.sort_by(|a, b| weight(b).total_cmp(&weight(a)).then(a.cmp(b)));
        v.extend(names.into_iter().map(|n| Coat { hd: dir.join(&n).join("hd"), weight: weight(&n), name: n }));
        log::line(&format!("deer coats: {}", v.iter().map(|c| format!("{}={}", c.name, c.weight)).collect::<Vec<_>>().join(" ")));
        v
    })
}

/// `name=weight` lines; `#` starts a comment.
pub fn parse_odds(text: &str) -> HashMap<String, f64> {
    text.lines()
        .filter_map(|l| l.split('#').next()?.split_once('='))
        .filter_map(|(n, w)| Some((n.trim().trim_start_matches('\u{feff}').to_ascii_lowercase(), w.trim().parse::<f64>().ok()?)))
        .filter(|(_, w)| w.is_finite() && *w >= 0.0)
        .collect()
}

/// The coat for `u` in 0..1, each as likely as its weight says.
fn pick(weights: &[f64], u: f64) -> usize {
    let mut at = u * weights.iter().sum::<f64>();
    for (i, w) in weights.iter().enumerate() {
        if at < *w {
            return i;
        }
        at -= w;
    }
    0
}

/// A random number in 0..1 of our own (the game's rand() decides what the deer do).
fn random() -> f64 {
    use std::hash::{BuildHasher, Hasher};
    static N: AtomicU32 = AtomicU32::new(0);
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u32(N.fetch_add(1, Ordering::Relaxed));
    if let Ok(t) = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        h.write_u128(t.as_nanos());
    }
    (h.finish() >> 11) as f64 / (1u64 << 53) as f64
}

unsafe fn hook(what: u32, deer: *mut u8, sprite: *mut u8) {
    use dh_game::engine::small as g;
    if what == g::COAT_DRAW {
        unsafe { crate::looks::drawing(sprite) };
        let (c, mount) = match STATE.lock().unwrap().as_ref() {
            Some(s) if !sprite.is_null() => {
                let sprite = sprite as usize;
                (s.sprites.get(&sprite).copied().unwrap_or(0), s.mounts.get(&sprite).copied())
            }
            _ => (0, None),
        };
        CURRENT.store(c, Ordering::Relaxed);
        MOUNT.store(mount.is_some() && !coats().is_empty(), Ordering::Relaxed);
        MOUNT_DOE.store(mount == Some(true), Ordering::Relaxed);
        return;
    }
    let all = coats();
    let mut st = STATE.lock().unwrap();
    let st = st.get_or_insert_with(Default::default);
    if what == g::COAT_MOUNT {
        let name = if deer.is_null() { "".into() } else { unsafe { core::ffi::CStr::from_ptr(deer as *const _) }.to_string_lossy() };
        // "doe", "doe:red" or "red".
        let doe = name.get(..3).is_some_and(|n| n.eq_ignore_ascii_case("doe"));
        let name = if doe { name.get(4..).unwrap_or("").to_string() } else { name.into_owned() };
        // A coat this pack does not have: the usual mount.
        let c = all.iter().position(|c| c.name.eq_ignore_ascii_case(&name)).unwrap_or(0);
        // Always set: the sprite may sit where a deer's was before.
        st.sprites.insert(sprite as usize, c as u32);
        st.mounts.insert(sprite as usize, doe);
        return;
    }
    if deer.is_null() {
        return;
    }
    if what == g::COAT_POINTS {
        if let Some(p) = unsafe { crate::looks::trophy_points(deer as usize) } {
            unsafe { core::ptr::write_unaligned(sprite as *mut u32, p) };
        }
        return;
    }
    if all.is_empty() {
        return;
    }
    if what == g::COAT_BAGGED {
        let c = st.deer.get(&(deer as usize)).copied().unwrap_or(0) as usize;
        let name = trophy_name(if c == 0 { "" } else { &all[c].name }, crate::looks::is_doe(deer as usize));
        log::line(&format!("deer coats: trophy {deer:p} is {}, kept as \"{name}\"", all[c].name));
        let name = name.as_bytes();
        if name.len() < 32 {
            unsafe { core::ptr::copy_nonoverlapping(name.as_ptr(), sprite, name.len()) };
        }
        return;
    }
    if what == g::COAT_SPAWN {
        let forced = std::env::var("DH_COAT").ok().and_then(|n| all.iter().position(|c| c.name.eq_ignore_ascii_case(&n)));
        let weights: Vec<f64> = all.iter().map(|c| c.weight).collect();
        let c = forced.unwrap_or_else(|| pick(&weights, random()));
        st.deer.insert(deer as usize, c as u32);
        log::line(&format!("deer coats: deer {deer:p} is {}", all[c].name));
        crate::looks::spawned(deer as usize, random());
    } else if what == g::COAT_SPRITE {
        let c = st.deer.get(&(deer as usize)).copied().unwrap_or(0);
        if !sprite.is_null() {
            crate::looks::sprite(deer as usize, sprite as usize);
            st.sprites.insert(sprite as usize, c);
            st.mounts.remove(&(sprite as usize));
        }
    }
}

/// What is kept with a trophy: the coat (empty for the usual one), after "doe:" for a doe.
fn trophy_name(coat: &str, doe: bool) -> String {
    match (doe, coat) {
        (false, c) => c.into(),
        (true, "") => "doe".into(),
        (true, c) => format!("doe:{c}"),
    }
}

/// The folder name of a deer's coat.
pub fn coat_of(deer: usize) -> String {
    let c = STATE.lock().unwrap().as_ref().and_then(|s| s.deer.get(&deer).copied()).unwrap_or(0);
    coats().get(c as usize).map_or("brown".into(), |c| c.name.clone())
}

pub fn current() -> u32 {
    CURRENT.load(Ordering::Relaxed)
}

/// The mount being drawn, in its coat: its place in the CTRLS atlas and its HD pixels at k
/// times the size. The trophy room draws from the atlas's own HD layer, which has room for
/// one picture of each mount only, so each is put there just before it is drawn (the usual
/// one too: another trophy may have left its coat there).
pub fn mount_tile(w: u32, h: u32, x: u32, y: u32, k: usize) -> Option<((u32, u32, u32, u32), Vec<u32>)> {
    if !MOUNT.load(Ordering::Relaxed) {
        return None;
    }
    let (stem, name, rect) = crate::art::locate(w, h, x, y)?;
    let dir = crate::art::pack_dir()?.join(&stem);
    // The doe's head goes where a small buck's is.
    let name = if MOUNT_DOE.load(Ordering::Relaxed) && dir.join("hd").join("DOE.png").is_file() { "DOE".to_string() } else { name };
    let usual = dir.join("hd").join(format!("{name}.png"));
    let file = match coats().get(current() as usize).filter(|_| current() != 0) {
        Some(c) => {
            let f = dir.join("coats").join(&c.name).join("hd").join(format!("{name}.png"));
            log::line(&format!("deer coats: mount {name} in {}{}", c.name, if f.is_file() { "" } else { " (no picture)" }));
            if f.is_file() { f } else { usual }
        }
        None => usual,
    };
    let tile = crate::art::sprite_tile(&file, rect.2 as usize, rect.3 as usize, k, (0.0, 0.0)).ok()?;
    Some((rect, tile))
}

/// The name of a deer's coat, for the F10 menu.
pub fn name_of(deer: usize) -> String {
    let c = STATE.lock().unwrap().as_ref().and_then(|s| s.deer.get(&deer).copied()).unwrap_or(0);
    coats().get(c as usize).map_or("brown", |c| &c.name).replace('_', " ")
}

/// Gives a deer of the hunt the next coat (F10 menu). False when the pack has none.
pub fn next(deer: usize) -> bool {
    let all = coats();
    if all.len() < 2 {
        return false;
    }
    let sprite = unsafe { core::ptr::read_unaligned((deer + 0x5c) as *const usize) };
    let mut st = STATE.lock().unwrap();
    let st = st.get_or_insert_with(Default::default);
    let c = st.deer.entry(deer).or_insert(0);
    *c = (*c + 1) % all.len() as u32;
    if sprite != 0 {
        st.sprites.insert(sprite, *c);
    }
    log::line(&format!("deer coats: deer {deer:#x} changed to {}", all[*c as usize].name));
    true
}

/// One pose in one coat.
pub struct Picture {
    pub art: Arc<SpriteArt>,
    /// It has an outline of its own; otherwise the game's sprite says what is solid.
    pub own_shape: bool,
    /// Its colours in the screen's 256-colour palette, and that palette.
    low: Mutex<Option<([u32; 256], Arc<Vec<u8>>)>>,
}

impl Picture {
    /// A picture with its own outline (looks.rs).
    pub fn cut_out(art: Arc<SpriteArt>) -> Picture {
        Picture { art, own_shape: true, low: Mutex::new(None) }
    }

    pub fn bytes(&self) -> usize {
        self.art.mips.iter().map(|m| m.2.len() * 4).sum()
    }

    /// Whether the picture is solid at this pixel of the sprite (or canvas) it is part of.
    pub fn solid(&self, x: i32, y: i32) -> bool {
        let r = self.art.rect;
        let (x, y) = (x - r.0 as i32, y - r.1 as i32);
        if x < 0 || y < 0 || x >= r.2 as i32 || y >= r.3 as i32 {
            return false;
        }
        let m = fit(&self.art);
        // The middle of the pixel.
        let at = |v: i32, n: u32, size: usize| ((v as usize * 2 + 1) * size / (n as usize * 2)).min(size - 1);
        m.2[at(y, r.3, m.1) * m.0 + at(x, r.2, m.0)][3] >= 128
    }

    /// The coat's colour for every pixel of the sprite's rectangle, as palette numbers
    /// (never 0 or 1: 1 is see-through).
    pub fn low(&self, pal: &[u32; 256]) -> Arc<Vec<u8>> {
        let mut g = self.low.lock().unwrap();
        if let Some((p, v)) = g.as_ref() {
            if p == pal {
                return v.clone();
            }
        }
        let mut v = low_colours(&self.art, pal);
        if self.own_shape {
            let r = self.art.rect;
            for (i, p) in v.iter_mut().enumerate() {
                let (x, y) = (i as u32 % r.2, i as u32 / r.2);
                if !self.solid((r.0 + x) as i32, (r.1 + y) as i32) {
                    *p = 1;
                }
            }
        }
        let v = Arc::new(v);
        *g = Some((*pal, v.clone()));
        v
    }
}

/// The smallest copy that still has a pixel for each of the sprite's.
fn fit(art: &SpriteArt) -> &(usize, usize, Vec<[u8; 4]>) {
    let (w, h) = (art.rect.2 as usize, art.rect.3 as usize);
    &art.mips[art.mips.iter().rposition(|m| m.0 >= w && m.1 >= h).unwrap_or(0)]
}

fn low_colours(art: &SpriteArt, pal: &[u32; 256]) -> Vec<u8> {
    let (w, h) = (art.rect.2 as usize, art.rect.3 as usize);
    // The smallest copy that still has a pixel for each of the sprite's.
    let first = art.mips.iter().rposition(|m| m.0 >= w && m.1 >= h).unwrap_or(0);
    let mut seen: HashMap<u32, u8> = HashMap::new();
    let mut out = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            // Where the art is see-through but the game's sprite is not, the colour next
            // to it, from a coarser copy.
            let c = art.mips[first..].iter().find_map(|(mw, mh, px)| {
                let p = px[(y * mh / h).min(mh - 1) * mw + (x * mw / w).min(mw - 1)];
                (p[3] >= 32).then(|| {
                    let u = |v: u8| (v as u32 * 255 / p[3] as u32).min(255) >> 2 << 2;
                    u(p[0]) << 16 | u(p[1]) << 8 | u(p[2])
                })
            });
            let c = c.unwrap_or(0x60_5040);
            out.push(*seen.entry(c).or_insert_with(|| nearest(c, pal)));
        }
    }
    out
}

fn nearest(c: u32, pal: &[u32; 256]) -> u8 {
    let d = |a: u32, b: u32, s: u32| ((a >> s & 255) as i32 - (b >> s & 255) as i32).pow(2);
    (2..256).min_by_key(|&i| d(pal[i], c, 16) * 3 + d(pal[i], c, 8) * 4 + d(pal[i], c, 0) * 2).unwrap() as u8
}

struct Cached {
    pic: Option<Arc<Picture>>,
    bytes: usize,
    used: u32,
}
#[derive(Default)]
struct Cache {
    all: HashMap<(u32, u32, u32, u32, u32), Cached>,
    bytes: usize,
    clock: u32,
}
static CACHE: Mutex<Option<Cache>> = Mutex::new(None);

/// How much of the coats' pictures is kept in memory: the game is a 32-bit program, and
/// one whole coat takes some 400 MB. Beyond it, the ones drawn longest ago go first.
const KEEP: usize = 256 << 20;

/// The current coat's picture of the sprite at atlas pixel (x, y) of an atlas this size;
/// none for the usual coat, other sprites, or a pose the coat lacks.
pub fn picture(w: u32, h: u32, x: u32, y: u32) -> Option<Arc<Picture>> {
    let c = current();
    let coat = coats().get(c as usize).filter(|_| c != 0)?;
    let (stem, name, rect) = crate::art::locate(w, h, x, y)?;
    let mount = stem == "CTRLS" && name.starts_with("DEER");
    if stem != "DEER" && !mount {
        return None;
    }
    // <pack>/DEER/coats/<coat>/hd, or the same in CTRLS.
    let hd = if mount { crate::art::pack_dir()?.join(&stem).join("coats").join(&coat.name).join("hd") } else { coat.hd.clone() };
    let mut g = CACHE.lock().unwrap();
    let g = g.get_or_insert_with(Default::default);
    g.clock += 1;
    let clock = g.clock;
    let key = (c, w, h, rect.0, rect.1);
    if let Some(e) = g.all.get_mut(&key) {
        e.used = clock;
        return e.pic.clone();
    }
    let pic = crate::art::load_sprite(&hd, &stem, &name, rect).map(|mut art| {
        // Its own timing: deer in different coats are seldom in step.
        if let Some(a) = Arc::get_mut(&mut art) {
            a.anim = format!("{}/{}", coat.name, a.anim);
        }
        Arc::new(Picture { art, own_shape: false, low: Mutex::new(None) })
    });
    if pic.is_none() {
        log::line(&format!("deer coats: {} has no picture of {name}", coat.name));
    }
    let size = |a: &SpriteArt| a.mips.iter().map(|m| m.2.len() * 4).sum::<usize>();
    let bytes = pic.as_ref().map_or(0, |p| size(&p.art) + p.art.extra.iter().map(|e| size(e)).sum::<usize>());
    g.bytes += bytes;
    g.all.insert(key, Cached { pic: pic.clone(), bytes, used: clock });
    while g.bytes > KEEP {
        let Some(k) = g.all.iter().filter(|(k, e)| e.bytes > 0 && **k != key).min_by_key(|(_, e)| e.used).map(|(k, _)| *k) else { break };
        g.bytes -= g.all.remove(&k).map_or(0, |e| e.bytes);
    }
    pic
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn odds_file() {
        let o = parse_odds("# odds\nBrown = 40\nalbino=2 # rare\nbad\nx=-1\ny=nan\n");
        assert_eq!(o.len(), 2);
        assert_eq!((o["brown"], o["albino"]), (40.0, 2.0));
    }

    #[test]
    fn trophies_say_doe() {
        assert_eq!([trophy_name("", false), trophy_name("red", false), trophy_name("", true), trophy_name("red", true)], ["", "red", "doe", "doe:red"]);
    }

    #[test]
    fn own_shape_is_see_through() {
        let px = vec![[9, 9, 9, 255], [0, 0, 0, 0]];
        let art = SpriteArt { rect: (5, 5, 2, 1), mips: vec![(2, 1, px)], extra: Vec::new(), anim: String::new() };
        let p = Picture::cut_out(Arc::new(art));
        assert_eq!([p.solid(5, 5), p.solid(6, 5), p.solid(4, 5), p.solid(5, 6)], [true, false, false, false]);
        let low = p.low(&[0; 256]);
        assert!(low[0] > 1 && low[1] == 1);
    }

    #[test]
    fn weights_decide() {
        let w = [40.0, 0.0, 10.0];
        let mut n = [0; 3];
        for i in 0..1000 {
            n[pick(&w, i as f64 / 1000.0)] += 1;
        }
        assert_eq!(n, [800, 0, 200]);
        assert_eq!(pick(&[0.0, 0.0], 0.5), 0);
        for _ in 0..100 {
            assert!((0.0..1.0).contains(&random()));
        }
    }

    #[test]
    fn colours_match_the_palette_and_never_the_key() {
        let mut pal = [0u32; 256];
        pal[1] = 0xffffff; // the see-through colour looks best but must not be used
        pal[7] = 0xf0f0f0;
        pal[9] = 0x201010;
        let px = vec![[240, 240, 240, 255], [30, 16, 16, 255], [0, 0, 0, 0], [240, 240, 240, 255]];
        let art = SpriteArt { rect: (5, 5, 2, 2), mips: vec![(2, 2, px), (1, 1, vec![[127, 124, 124, 191]])], extra: Vec::new(), anim: String::new() };
        let low = low_colours(&art, &pal);
        assert_eq!(low[..2], [7, 9]);
        assert!(low[2] > 1);
    }
}
