//! Our own pictures of the deer, instead of the ones shaped after the game's: every pose
//! seen from every side, with more pictures a second, and in several kinds (does, young
//! bucks, bigger and bigger racks), each in every coat.
//!
//! A texture pack has them as `<pack>/DEER/looks/<kind>/<coat>/<POSE><SIDE><nn>.webp` (or
//! `.png`) with `<pack>/DEER/looks/<kind>/poses.txt`:
//!
//! ```text
//! canvas=W,H,D               size in the game's pixels; the deer stands D above the bottom
//! pose=RUN,12,540,loop       pictures, milliseconds for all of them, loop or once
//! RUNE00 x,y,w,h x,y x,y ... where the picture sits in the canvas; outline of the kill zone
//! ```
//!
//! The poses are STAND, EAT, SCRAPE, WALK, RUN and DEAD, the sides E, SE, S, NE and N; the
//! west ones are mirrored. The kinds are `doe`, `young` (up to 6 points), `mid` (up to 10),
//! `big` (up to 16) and `giant`; `<pack>/DEER/looks/kinds.txt` says `doe=<percent>`.
//!
//! The game keeps doing what it did: it picks its own animation, and every frame of that
//! sprite is given the canvas for its rectangle, so placing, redrawing and clipping work.
//! What is drawn there, what a shot hits and what kills come from here. A pack without the
//! folder and the original art never get this far (`install` sets no hook for them... the
//! hooks answer "not mine").
//!
//! DH_KIND=<kind> makes every deer one of that kind (for tests); the F10 menu changes it.

use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::Instant;

use crate::coats::Picture;
use crate::log;

const POSES: [&str; 6] = ["STAND", "EAT", "SCRAPE", "WALK", "RUN", "DEAD"];
const SIDES: [&str; 5] = ["E", "SE", "S", "NE", "N"];
const KINDS: [&str; 5] = ["doe", "young", "mid", "big", "giant"];

#[derive(Default, Debug)]
struct Pic {
    name: String,
    rect: (u32, u32, u32, u32),
    kill: Vec<(i32, i32)>,
}
#[derive(Default, Debug)]
struct Kind {
    /// Its place in KINDS.
    id: usize,
    dir: PathBuf,
    canvas: (i32, i32, i32),
    /// Milliseconds and whether it goes round, per pose.
    timing: [(f64, bool); POSES.len()],
    /// The pictures of a pose from a side: first number and how many.
    range: [[(usize, usize); SIDES.len()]; POSES.len()],
    pics: Vec<Pic>,
}

/// The kinds the pack has, smallest antlers first; empty when it has none.
fn kinds() -> &'static [Kind] {
    static K: OnceLock<Vec<Kind>> = OnceLock::new();
    K.get_or_init(|| {
        let Some(dir) = dir() else { return Vec::new() };
        let v: Vec<Kind> = KINDS
            .iter()
            .enumerate()
            .filter_map(|(id, n)| {
                let d = dir.join(n);
                let text = std::fs::read_to_string(d.join("poses.txt")).ok()?;
                let k = parse(&text).map(|k| Kind { id, dir: d, ..k });
                if k.is_none() {
                    log::line(&format!("deer looks: {n}/poses.txt is not complete: not used"));
                }
                k
            })
            .collect();
        log::line(&format!("deer looks: {}", v.iter().map(|k| format!("{} ({} pictures a coat)", KINDS[k.id], k.pics.len())).collect::<Vec<_>>().join(", ")));
        v
    })
}

/// `<pack>/DEER/looks`, if the pack chosen has it. None for the original art.
pub fn dir() -> Option<PathBuf> {
    static D: OnceLock<Option<PathBuf>> = OnceLock::new();
    D.get_or_init(|| crate::art::pack_dir().map(|d| d.join("DEER").join("looks")).filter(|d| d.is_dir())).clone()
}

/// The coats any kind has pictures of, besides brown.
pub fn coat_names() -> Vec<String> {
    let mut v: Vec<String> = kinds()
        .iter()
        .flat_map(|k| std::fs::read_dir(&k.dir).into_iter().flatten().flatten())
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().to_ascii_lowercase())
        .filter(|n| n != "brown")
        .collect();
    v.sort();
    v.dedup();
    v
}

/// poses.txt. None when a pose, a side or the canvas is missing: such a set cannot be used.
fn parse(text: &str) -> Option<Kind> {
    let nums = |s: &str| -> Vec<i32> { s.split(',').filter_map(|n| n.trim().parse().ok()).collect() };
    let mut k = Kind::default();
    let mut found: HashMap<(usize, usize), Vec<(usize, Pic)>> = HashMap::new();
    for l in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        if let Some(v) = l.strip_prefix("canvas=") {
            let [w, h, d] = nums(v)[..] else { return None };
            if !(1..=330).contains(&w) || !(1..=330).contains(&h) || !(0..h).contains(&d) {
                return None;
            }
            k.canvas = (w, h, d);
        } else if let Some(v) = l.strip_prefix("pose=") {
            let f: Vec<&str> = v.split(',').map(str::trim).collect();
            let p = POSES.iter().position(|p| Some(p) == f.first())?;
            k.timing[p] = (f.get(2)?.parse::<f64>().ok().filter(|t| *t >= 1.0)?, f.get(3) != Some(&"once"));
        } else {
            let mut f = l.split_whitespace();
            let name = f.next()?;
            let stem = name.trim_end_matches(|c: char| c.is_ascii_digit());
            let p = POSES.iter().position(|p| stem.starts_with(p))?;
            let s = SIDES.iter().position(|s| *s == &stem[POSES[p].len()..])?;
            let [x, y, w, h] = nums(f.next()?)[..] else { return None };
            if x < 0 || y < 0 || w < 1 || h < 1 || w > 1000 || h > 1000 {
                return None;
            }
            let kill = f.filter_map(|q| if let [a, b] = nums(q)[..] { Some((a, b)) } else { None }).collect();
            let n: usize = name[stem.len()..].parse().ok()?;
            found.entry((p, s)).or_default().push((n, Pic { name: name.into(), rect: (x as u32, y as u32, w as u32, h as u32), kill }));
        }
    }
    if k.canvas.0 == 0 || k.timing.iter().any(|t| t.0 < 1.0) {
        return None;
    }
    for p in 0..POSES.len() {
        for s in 0..SIDES.len() {
            let mut v = found.remove(&(p, s))?;
            v.sort_by_key(|(n, _)| *n);
            k.range[p][s] = (k.pics.len(), v.len());
            k.pics.extend(v.into_iter().map(|(_, q)| q));
        }
    }
    Some(k)
}

/// The kind for a buck with this many points.
fn kind_for(points: u32) -> usize {
    match points {
        0..=6 => 1,
        7..=10 => 2,
        11..=16 => 3,
        _ => 4,
    }
}

/// The game's side (0 E, 1 SE, 2 S toward the hunter ... 7 NE) as ours, and mirrored or not.
fn side_of(side: u32) -> (usize, bool) {
    [(0, false), (1, false), (2, false), (1, true), (0, true), (3, true), (4, false), (3, false)][side as usize & 7]
}

fn pose_of(mode: u32, anim: u32) -> usize {
    match mode {
        1 => if anim == 4 { 2 } else { 1 },
        2 => 3,
        3 => 4,
        4 => 5,
        _ => 0,
    }
}

/// Which picture of `n` shows after `t` ms.
fn step(t: f64, ms: f64, n: usize, round: bool) -> usize {
    let i = (t / ms * n as f64).max(0.0) as usize;
    if round { i % n } else { i.min(n - 1) }
}

/// Whether (x, y) is inside the outline (either way round).
fn inside(p: &[(i32, i32)], x: i32, y: i32) -> bool {
    let mut c = false;
    let mut j = p.len().wrapping_sub(1);
    for i in 0..p.len() {
        let ((xi, yi), (xj, yj)) = (p[i], p[j]);
        if (yi > y) != (yj > y) && ((x - xi) as f64) < (xj - xi) as f64 * (y - yi) as f64 / (yj - yi) as f64 {
            c = !c;
        }
        j = i;
    }
    c
}

struct Deer {
    doe: bool,
    /// Chosen in the F10 menu or by DH_KIND: a place in KINDS.
    forced: Option<usize>,
    pose: usize,
    side: usize,
    t: f64,
    last: Instant,
    /// What is drawn now: the picture, and its kind and number.
    now: Option<(Arc<Picture>, usize, usize)>,
}
#[derive(Default)]
struct State {
    deer: HashMap<usize, Deer>,
    /// Deer sprite -> deer.
    sprites: HashMap<usize, usize>,
    last_was_doe: bool,
}
static STATE: Mutex<Option<State>> = Mutex::new(None);
/// The picture of the deer whose sprite is being drawn.
static CURRENT: Mutex<Option<Arc<Picture>>> = Mutex::new(None);

fn forced_kind() -> Option<usize> {
    static F: OnceLock<Option<usize>> = OnceLock::new();
    *F.get_or_init(|| std::env::var("DH_KIND").ok().and_then(|n| KINDS.iter().position(|k| k.eq_ignore_ascii_case(&n))))
}

/// How many of a hundred deer are does.
fn doe_share() -> f64 {
    static S: OnceLock<f64> = OnceLock::new();
    *S.get_or_init(|| {
        let has = kinds().iter().any(|k| k.id == 0);
        let t = dir().and_then(|d| std::fs::read_to_string(d.join("kinds.txt")).ok()).unwrap_or_default();
        if has { crate::coats::parse_odds(&t).get("doe").copied().unwrap_or(30.0).min(100.0) } else { 0.0 }
    })
}

/// A deer was made for a hunt. `u`: a random number in 0..1.
pub fn spawned(deer: usize, u: f64) {
    if kinds().is_empty() {
        return;
    }
    let mut g = STATE.lock().unwrap();
    let st = g.get_or_insert_with(Default::default);
    // Never two in a row, so every hunt has a buck.
    let share = doe_share() / 100.0;
    let doe = !st.last_was_doe && u < share / (1.0 - share).max(0.01);
    st.last_was_doe = doe;
    st.deer.insert(deer, Deer { doe, forced: forced_kind(), pose: usize::MAX, side: 0, t: 0.0, last: Instant::now(), now: None });
    st.sprites.retain(|_, d| *d != deer);
}

/// The deer has a new sprite.
pub fn sprite(deer: usize, sprite: usize) {
    if let Some(st) = STATE.lock().unwrap().as_mut() {
        st.sprites.retain(|_, d| *d != deer);
        if st.deer.contains_key(&deer) {
            st.sprites.insert(sprite, deer);
        }
    }
}

unsafe fn points(deer: usize) -> u32 {
    unsafe { core::ptr::read_unaligned((deer + 0x60) as *const u32) }
}

impl Deer {
    /// Its place in KINDS.
    unsafe fn id(&self, deer: usize) -> usize {
        self.forced.unwrap_or_else(|| if self.doe { 0 } else { kind_for(unsafe { points(deer) }) })
    }
}

/// The pack's kind nearest to the one wanted.
fn nearest(id: usize) -> Option<usize> {
    (0..kinds().len()).min_by_key(|&i| kinds()[i].id.abs_diff(id))
}

/// place_deer_sprite (dh-game LOOK_PLACE_HOOK), each time a deer is put on the screen: moves
/// its animation on. `out` gets the canvas (width, height, how far below the feet it goes)
/// and whether the sprite is mirrored; false when the pack has no pictures of ours.
pub unsafe fn place(deer: *mut u8, out: *mut i32) -> bool {
    if kinds().is_empty() {
        return false;
    }
    let rd = |o: usize| unsafe { core::ptr::read_unaligned(deer.add(o) as *const u32) };
    let mut g = STATE.lock().unwrap();
    let Some(d) = g.as_mut().and_then(|s| s.deer.get_mut(&(deer as usize))) else { return false };
    let Some(ki) = nearest(unsafe { d.id(deer as usize) }) else { return false };
    let k = &kinds()[ki];
    let pose = pose_of(rd(0x74), rd(0x84));
    let (side, mirror) = side_of(rd(0x7c));
    let now = Instant::now();
    // Not further than a slow frame: the game may have been paused.
    d.t += now.duration_since(d.last).as_secs_f64().min(0.12) * 1000.0;
    d.last = now;
    let coat = crate::coats::coat_of(deer as usize);
    let fresh = d.pose != pose || d.side != side;
    if d.pose != pose {
        // Deer that stand about do not all do it in step.
        d.t = if pose == 0 { (deer as usize >> 4) as f64 % k.timing[0].0 } else { 0.0 };
    }
    (d.pose, d.side) = (pose, side);
    let (first, n) = k.range[pose][side];
    let i = first + step(d.t, k.timing[pose].0, n, k.timing[pose].1);
    let have = d.now.as_ref().is_some_and(|(_, a, b)| kinds()[*a].id == k.id && *b < k.pics.len());
    if fresh {
        want(ki, &coat, (0..n).map(|j| first + (i - first + j) % n));
    }
    // Until a picture is there the last one stays; the very first is waited for.
    match picture(ki, &coat, i, !have) {
        Some(p) => d.now = Some((p, ki, i)),
        None if !have => return false,
        None => {}
    }
    for (j, v) in [k.canvas.0, k.canvas.1, k.canvas.2, mirror as i32].into_iter().enumerate() {
        unsafe { *out.add(j) = v };
    }
    true
}

/// The deer this sprite shows, if its frames have our canvas: the memory of a sprite that
/// is gone can be another object's now.
unsafe fn deer_of(st: &State, sprite: usize) -> Option<&Deer> {
    let d = st.deer.get(st.sprites.get(&sprite)?)?;
    let c = kinds()[d.now.as_ref()?.1].canvas;
    let f = unsafe { core::ptr::read_unaligned((sprite + 0x74) as *const *const i32) };
    if f.is_null() {
        return None;
    }
    let r = unsafe { core::ptr::read_unaligned(f.add(1) as *const [i32; 4]) };
    (r == [0, 0, c.0, c.1]).then_some(d)
}

/// A sprite is about to be drawn (null: it is done).
pub unsafe fn drawing(sprite: *const u8) {
    if kinds().is_empty() {
        return;
    }
    let p = if sprite.is_null() {
        None
    } else {
        STATE.lock().unwrap().as_ref().and_then(|s| unsafe { deer_of(s, sprite as usize) }).and_then(|d| d.now.as_ref()).map(|n| n.0.clone())
    };
    *CURRENT.lock().unwrap() = p;
}

/// The picture of the deer being drawn, for a copy from an atlas of this size.
pub fn current(w: u32, h: u32) -> Option<Arc<Picture>> {
    if kinds().is_empty() {
        return None;
    }
    let p = CURRENT.lock().unwrap().clone()?;
    crate::art::is_atlas("DEER", w, h).then_some(p)
}

/// Whether the deer this sprite shows is at (x, y) of its canvas (not mirrored); None when
/// it is not one of ours.
pub unsafe fn solid(sprite: *const u8, x: i32, y: i32) -> Option<bool> {
    if kinds().is_empty() {
        return None;
    }
    let g = STATE.lock().unwrap();
    let d = unsafe { deer_of(g.as_ref()?, sprite as usize)? };
    Some(d.now.as_ref()?.0.solid(x, y))
}

/// deer_shot_hit (dh-game LOOK_KILL_HOOK): 1 when a hit at (x, y) of the canvas is in the
/// heart and lungs, 0 when not, -1 when the deer is not one of ours.
pub unsafe fn kill(deer: *mut u8, x: i32, y: i32) -> i32 {
    if kinds().is_empty() {
        return -1;
    }
    let g = STATE.lock().unwrap();
    let Some(st) = g.as_ref() else { return -1 };
    let sprite = unsafe { core::ptr::read_unaligned(deer.add(0x5c) as *const usize) };
    let Some((_, k, i)) = (unsafe { deer_of(st, sprite) }).and_then(|d| d.now.as_ref()) else { return -1 };
    let p = &kinds()[*k].pics[*i];
    let r = inside(&p.kill, x, y);
    log::line(&format!("deer hit at {x},{y} of {} {}: {}", KINDS[kinds()[*k].id], p.name, if r { "kill zone" } else { "wound" }));
    r as i32
}

/// The points a taken deer counts for: none for a doe, and what fits its antlers when the
/// kind was chosen by hand. The game's own number otherwise.
pub unsafe fn trophy_points(deer: usize) -> Option<u32> {
    let g = STATE.lock().unwrap();
    let d = g.as_ref()?.deer.get(&deer)?;
    let own = unsafe { points(deer) };
    let id = unsafe { d.id(deer) };
    Some(match id {
        0 => 0,
        _ if kind_for(own) == id => own,
        _ => [0, 5, 9, 14, 18][id],
    })
}

pub fn is_doe(deer: usize) -> bool {
    STATE.lock().unwrap().as_ref().and_then(|s| s.deer.get(&deer)).is_some_and(|d| unsafe { d.id(deer) } == 0)
}

/// For the F10 menu: the kind of a deer, and the picture it shows now.
pub fn describe(deer: usize) -> Option<(&'static str, String)> {
    if kinds().is_empty() {
        return None;
    }
    let g = STATE.lock().unwrap();
    let d = g.as_ref()?.deer.get(&deer)?;
    let pic = d.now.as_ref().map(|(_, k, i)| kinds()[*k].pics[*i].name.clone()).unwrap_or_default();
    Some((["doe", "young buck", "medium buck", "big buck", "giant buck"][unsafe { d.id(deer) }], pic))
}

/// Makes a deer the next kind (F10 menu). False when the pack has no kinds.
pub fn next(deer: usize) -> bool {
    let mut g = STATE.lock().unwrap();
    let Some(d) = g.as_mut().and_then(|s| s.deer.get_mut(&deer)) else { return false };
    let id = unsafe { d.id(deer) };
    let Some(at) = nearest(id) else { return false };
    let to = kinds()[(at + 1) % kinds().len()].id;
    d.forced = Some(to);
    d.pose = usize::MAX;
    log::line(&format!("deer looks: deer {deer:#x} changed to {}", KINDS[to]));
    true
}

// ---- the pictures ----

/// Kind, coat, number.
type Key = (usize, String, usize);
enum Slot {
    Asked,
    Got { pic: Option<Arc<Picture>>, bytes: usize, used: u32 },
}
#[derive(Default)]
struct Cache {
    all: HashMap<Key, Slot>,
    queue: VecDeque<Key>,
    bytes: usize,
    clock: u32,
}
static CACHE: Mutex<Option<Cache>> = Mutex::new(None);
static WORK: Condvar = Condvar::new();

/// How much is kept: the game is a 32-bit program. Beyond it, the pictures drawn longest ago go.
const KEEP: usize = 256 << 20;

/// Asks for these pictures, in this order, before any asked for earlier.
fn want(kind: usize, coat: &str, pics: impl Iterator<Item = usize>) {
    static WORKERS: std::sync::Once = std::sync::Once::new();
    WORKERS.call_once(|| {
        for _ in 0..2 {
            let _ = std::thread::Builder::new().name("deer pictures".into()).spawn(worker);
        }
    });
    let mut g = CACHE.lock().unwrap();
    let c = g.get_or_insert_with(Default::default);
    let keys: Vec<Key> = pics.map(|i| (kind, coat.to_string(), i)).filter(|k| !matches!(c.all.get(k), Some(Slot::Got { .. }))).collect();
    let again: HashSet<&Key> = keys.iter().collect();
    c.queue.retain(|k| !again.contains(k));
    for k in keys.into_iter().rev() {
        c.all.insert(k.clone(), Slot::Asked);
        c.queue.push_front(k);
    }
    // A deer that turns and turns: what it no longer shows is not worth loading.
    while c.queue.len() > 200 {
        if let Some(k) = c.queue.pop_back() {
            c.all.remove(&k);
        }
    }
    WORK.notify_all();
}

fn worker() {
    loop {
        let key = {
            let mut g = CACHE.lock().unwrap();
            loop {
                match g.as_mut().and_then(|c| c.queue.pop_front()) {
                    Some(k) => break k,
                    None => g = WORK.wait(g).unwrap(),
                }
            }
        };
        let pic = load(&key);
        put(key, pic);
    }
}

fn load(k: &Key) -> Option<Arc<Picture>> {
    let kind = &kinds()[k.0];
    let p = &kind.pics[k.2];
    let find = |coat: &str| -> Option<PathBuf> {
        ["webp", "png"].iter().map(|e| kind.dir.join(coat).join(format!("{}.{e}", p.name))).find(|f: &PathBuf| Path::is_file(f))
    };
    // A coat this kind lacks: the usual one.
    let file = find(&k.1).or_else(|| find("brown"));
    let pic = file.and_then(|f| crate::art::load_art(&f, p.rect, 768)).map(|a| Arc::new(Picture::cut_out(a)));
    if pic.is_none() {
        log::line(&format!("deer looks: no picture {} of {} {}", p.name, k.1, KINDS[kind.id]));
    }
    pic
}

fn put(key: Key, pic: Option<Arc<Picture>>) {
    let mut g = CACHE.lock().unwrap();
    let c = g.get_or_insert_with(Default::default);
    if matches!(c.all.get(&key), Some(Slot::Got { .. })) {
        return;
    }
    let bytes = pic.as_ref().map_or(0, |p| p.bytes());
    c.bytes += bytes;
    let used = c.clock;
    c.all.insert(key.clone(), Slot::Got { pic, bytes, used });
    while c.bytes > KEEP {
        let old = c.all.iter().filter_map(|(k, s)| match s {
            Slot::Got { bytes, used, .. } if *bytes > 0 && *k != key => Some((*used, k.clone(), *bytes)),
            _ => None,
        });
        let Some((_, k, b)) = old.min_by_key(|o| o.0) else { break };
        c.all.remove(&k);
        c.bytes -= b;
    }
}

/// The picture, if it is there; with `wait`, loaded now if not.
fn picture(kind: usize, coat: &str, i: usize, wait: bool) -> Option<Arc<Picture>> {
    let key: Key = (kind, coat.to_string(), i);
    {
        let mut g = CACHE.lock().unwrap();
        let c = g.get_or_insert_with(Default::default);
        c.clock += 1;
        let now = c.clock;
        if let Some(Slot::Got { pic, used, .. }) = c.all.get_mut(&key) {
            *used = now;
            return pic.clone();
        }
    }
    if wait {
        let p = load(&key);
        put(key, p.clone());
        return p;
    }
    // Dropped since it was asked for.
    want(kind, coat, std::iter::once(i));
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> String {
        let mut t = String::from("# test\ncanvas=300,250,30\n");
        for p in POSES {
            t += &format!("pose={p},2,{},{}\n", if p == "RUN" { 540 } else { 1000 }, if p == "DEAD" { "once" } else { "loop" });
            for s in SIDES {
                t += &format!("{p}{s}01 10,20,100,90 0,0 10,0 10,10 0,10\n{p}{s}00 11,20,100,90 0,0 10,0 10,10 0,10\n");
            }
        }
        t
    }

    #[test]
    fn poses_file() {
        let k = parse(&sample()).unwrap();
        assert_eq!(k.canvas, (300, 250, 30));
        assert_eq!(k.pics.len(), 60);
        assert_eq!((k.timing[4], k.timing[5].1), ((540.0, true), false));
        let (first, n) = k.range[4][2];
        assert_eq!((k.pics[first].name.as_str(), n, k.pics[first].rect.0), ("RUNS00", 2, 11));
        // A pose that is not there, or a canvas too big for the game's scratch picture.
        assert!(parse(&sample().replace("RUNS0", "# ")).is_none());
        assert!(parse(&sample().replace("canvas=300", "canvas=400")).is_none());
        assert!(parse("").is_none());
    }

    #[test]
    fn every_side_has_its_own_view() {
        let v: Vec<(&str, bool)> = (0..8).map(|s| side_of(s)).map(|(s, m)| (SIDES[s], m)).collect();
        assert_eq!(v, [("E", false), ("SE", false), ("S", false), ("SE", true), ("E", true), ("NE", true), ("N", false), ("NE", false)]);
    }

    #[test]
    fn animation_goes_round_or_stops() {
        assert_eq!(step(0.0, 500.0, 10, true), 0);
        assert_eq!(step(499.0, 500.0, 10, true), 9);
        assert_eq!(step(551.0, 500.0, 10, true), 1);
        assert_eq!(step(9000.0, 500.0, 10, false), 9);
    }

    #[test]
    fn kill_outline() {
        let p = [(10, 10), (30, 10), (30, 40), (10, 40)];
        assert!(inside(&p, 20, 20) && !inside(&p, 31, 20) && !inside(&p, 20, 9));
        assert!(!inside(&[], 0, 0));
    }

    #[test]
    fn antlers_match_the_points() {
        let v: Vec<usize> = [1, 6, 7, 10, 11, 16, 17, 20].into_iter().map(kind_for).collect();
        assert_eq!(v, [1, 1, 2, 2, 3, 3, 4, 4]);
    }
}
