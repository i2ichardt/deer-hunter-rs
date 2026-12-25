//! A pack's own voice for the hunting guide.
//!
//! The guide's lines are WAVE resources of DEERHUNT.EXE. A pack can bring its own as
//! `<pack>/voice/<ID>.wav`, with the resource's number: 190 to 223 and 241 (docs/MODDING.md
//! lists what each one says). A line the pack doesn't have, or that can't be used, stays
//! the game's. `doe1.wav` to `doe9.wav` are lines the game never had: with them, looking at
//! a doe through the binoculars and clicking no longer gives a line about a buck's points.
//! `breath-in.wav` and `breath-out.wav` are heard when the breath is held and let go (breath.rs).
//!
//! A pack can have several guides to choose from in the F9 menu, each in a folder of its
//! own: `<pack>/voice/<Guide>/<ID>.wav`. The first is the one you get without choosing.
//!
//! The original art has no pack folder, so it keeps the voice of 1997.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};

use dh_game::engine::small as game;

use crate::log;

/// The guide's lines in the game's sound list.
fn is_guide(id: u32) -> bool {
    (0xbe..=0xdf).contains(&id) || id == 0xf1
}

pub fn install() {
    game::VOICE_HOOK.store(line as unsafe fn(u32, *mut u32) -> *const u8 as usize, Ordering::Relaxed);
    game::DOE_LINE_HOOK.store(doe_line as unsafe fn(*const u8) -> u32 as usize, Ordering::Relaxed);
}

/// The pack's lines by sound id, ready for the game to read. Never freed: the game keeps
/// pointers into them.
fn lines() -> &'static HashMap<u32, Vec<u8>> {
    static L: OnceLock<HashMap<u32, Vec<u8>>> = OnceLock::new();
    L.get_or_init(|| {
        let Some(voice) = crate::art::pack_dir().map(|d| d.join("voice")) else { return HashMap::new() };
        let Some(guide) = pick(guides(&voice), &crate::settings::guide()) else { return HashMap::new() };
        log::line(&format!("voice: the guide is {guide}"));
        load(&folder(&voice, &guide))
    })
}

/// Whether the pack's guide has this sound.
pub fn has(id: u32) -> bool {
    lines().contains_key(&id)
}

/// What the files' names are, by sound id.
fn names() -> impl Iterator<Item = (u32, String)> {
    let guide = (0..0x100).filter(|id| is_guide(*id)).map(|id| (id, id.to_string()));
    let does = (0..game::DOE_LINES).map(|n| (game::DOE_LINE + n, format!("doe{}", n + 1)));
    guide.chain(does).chain([(game::BREATH_IN, "breath-in".into()), (game::BREATH_OUT, "breath-out".into())])
}

fn is_doe_line(id: u32) -> bool {
    (game::DOE_LINE..game::DOE_LINE + game::DOE_LINES).contains(&id)
}

/// The guide whose files are in `voice` itself, not in a folder with a name.
const STANDARD: &str = "Standard";

fn has_lines(dir: &Path) -> bool {
    let known: Vec<String> = names().map(|(_, n)| n + ".wav").collect();
    let files = std::fs::read_dir(dir).into_iter().flatten().flatten();
    files.into_iter().any(|e| known.iter().any(|n| e.file_name().eq_ignore_ascii_case(n)))
}

/// The guides in a pack's `voice` folder, the one to use without a choice first.
fn guides(voice: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(voice)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| has_lines(&e.path()))
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    v.sort_by_key(|n| n.to_lowercase());
    if has_lines(voice) {
        v.retain(|n| !n.eq_ignore_ascii_case(STANDARD));
        v.insert(0, STANDARD.into());
    }
    v
}

/// The guides of the pack called `pack`; none for the original art.
pub fn pack_guides(pack: &str) -> Vec<String> {
    if pack.is_empty() || pack.eq_ignore_ascii_case("original") {
        return Vec::new();
    }
    guides(&crate::art::mods_dir().join("packs").join(pack).join("voice"))
}

/// The guide called `wanted`, or the first when there is none of that name.
pub fn pick(guides: Vec<String>, wanted: &str) -> Option<String> {
    let i = guides.iter().position(|g| g.eq_ignore_ascii_case(wanted)).unwrap_or(0);
    guides.into_iter().nth(i)
}

fn folder(voice: &Path, guide: &str) -> PathBuf {
    if guide == STANDARD && has_lines(voice) { voice.into() } else { voice.join(guide) }
}

fn load(dir: &Path) -> HashMap<u32, Vec<u8>> {
    let mut v = HashMap::new();
    for (id, name) in names() {
        let Ok(b) = std::fs::read(dir.join(format!("{name}.wav"))) else { continue };
        match wave(&b) {
            Ok(w) => {
                v.insert(id, w);
            }
            Err(e) => log::line(&format!("voice: {name}.wav not used: {e}")),
        }
    }
    let count = |f: fn(u32) -> bool| v.keys().filter(|id| f(**id)).count();
    let (guide, does) = (count(is_guide), count(is_doe_line));
    let breath = v.len() - guide - does;
    log::line(&format!("voice: {guide} of the guide's lines, {does} for does and {breath} breath sounds from the pack"));
    v
}

/// The sound in a WAV file, in a plain WAV file of our own: only the format and the
/// samples, so nothing else an audio program writes reaches the game's reader.
fn wave(b: &[u8]) -> Result<Vec<u8>, String> {
    if b.len() < 12 || &b[..4] != b"RIFF" || &b[8..12] != b"WAVE" {
        return Err("not a WAV file".into());
    }
    let (mut fmt, mut data) = (None, None);
    let mut at = 12;
    while let Some(h) = b.get(at..at + 8) {
        let n = u32::from_le_bytes(h[4..].try_into().unwrap()) as usize;
        let body = &b[at + 8..at.saturating_add(8).saturating_add(n).min(b.len())];
        match &h[..4] {
            b"fmt " => fmt = Some(body),
            b"data" => data = Some(body),
            _ => {}
        }
        at = at.saturating_add(8).saturating_add(n).saturating_add(n & 1);
    }
    let fmt = fmt.filter(|f| f.len() >= 16).ok_or("no sound format in it")?;
    let word = |i: usize| u16::from_le_bytes([fmt[i], fmt[i + 1]]);
    let rate = u32::from_le_bytes(fmt[4..8].try_into().unwrap());
    let (channels, bits) = (word(2), word(14));
    // 0xfffe is the newer way to write the same thing; the kind is then further on.
    let kind = if word(0) == 0xfffe && fmt.len() >= 26 { word(24) } else { word(0) };
    if kind != 1 || !matches!(channels, 1 | 2) || !matches!(bits, 8 | 16) || !(8000..=48000).contains(&rate) {
        return Err("save it as 16-bit PCM, mono or stereo, at most 48000 Hz".into());
    }
    let frame = channels * bits / 8;
    let data = data.unwrap_or_default();
    let data = &data[..data.len() - data.len() % frame as usize];
    if data.is_empty() {
        return Err("no sound in it".into());
    }
    let mut w = Vec::with_capacity(46 + data.len() + 1);
    w.extend(b"RIFF");
    w.extend((38 + data.len() as u32 + (data.len() as u32 & 1)).to_le_bytes());
    w.extend(b"WAVEfmt ");
    w.extend(18u32.to_le_bytes());
    w.extend(1u16.to_le_bytes());
    w.extend(channels.to_le_bytes());
    w.extend(rate.to_le_bytes());
    w.extend((rate * frame as u32).to_le_bytes());
    w.extend(frame.to_le_bytes());
    w.extend(bits.to_le_bytes());
    w.extend(0u16.to_le_bytes());
    w.extend(b"data");
    w.extend((data.len() as u32).to_le_bytes());
    w.extend(data);
    if data.len() % 2 == 1 {
        w.push(0);
    }
    Ok(w)
}

/// The game is about to load sound `id`: the pack's WAV file and its size, or null.
unsafe fn line(id: u32, size: *mut u32) -> *const u8 {
    let Some(w) = lines().get(&id) else { return core::ptr::null() };
    unsafe { *size = w.len() as u32 };
    w.as_ptr()
}

/// The sound for a click on this deer in the binoculars, or 0 for the game's own choice:
/// one of the pack's lines for does, never the same one twice in a row.
unsafe fn doe_line(deer: *const u8) -> u32 {
    if !crate::looks::is_doe(deer as usize) {
        return 0;
    }
    static LAST: AtomicU32 = AtomicU32::new(0);
    let mut ids: Vec<u32> = lines().keys().copied().filter(|id| is_doe_line(*id)).collect();
    ids.sort_unstable();
    let last = LAST.load(Ordering::Relaxed);
    if ids.len() > 1 {
        ids.retain(|id| *id != last);
    }
    if ids.is_empty() {
        return 0;
    }
    // Not the game's rand(): that would change what happens in the hunt.
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as usize);
    let id = ids[t % ids.len()];
    LAST.store(id, Ordering::Relaxed);
    log::line(&format!("voice: a doe in the binoculars, line doe{}", id - game::DOE_LINE + 1));
    id
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wav(kind: u16, channels: u16, rate: u32, bits: u16, data: &[u8]) -> Vec<u8> {
        let mut w = b"RIFF\0\0\0\0WAVELIST\x03\0\0\0abc\0fmt \x10\0\0\0".to_vec();
        w.extend(kind.to_le_bytes());
        w.extend(channels.to_le_bytes());
        w.extend(rate.to_le_bytes());
        w.extend([0; 6]);
        w.extend(bits.to_le_bytes());
        w.extend(b"data");
        w.extend((data.len() as u32).to_le_bytes());
        w.extend(data);
        w
    }

    #[test]
    fn a_file_with_extras_becomes_a_plain_one() {
        let w = wave(&wav(1, 1, 44100, 16, &[1, 2, 3, 4, 5])).unwrap();
        assert_eq!(&w[..20], b"RIFF\x2a\0\0\0WAVEfmt \x12\0\0\0");
        assert_eq!(&w[28..32], 88200u32.to_le_bytes());
        // Half a sample at the end is dropped.
        assert_eq!(&w[38..], b"data\x04\0\0\0\x01\x02\x03\x04");
        assert_eq!(wave(&w).unwrap(), w);
    }

    #[test]
    fn files_the_game_cannot_play_are_refused() {
        assert!(wave(b"ID3 an mp3").is_err());
        assert!(wave(&wav(3, 1, 44100, 32, &[0; 8])).is_err());
        assert!(wave(&wav(1, 1, 96000, 16, &[0; 8])).is_err());
        assert!(wave(&wav(1, 1, 44100, 16, &[])).is_err());
        assert!(wave(&wav(1, 1, 44100, 16, &[0; 8])[..40]).is_err());
    }

    #[test]
    fn a_pack_brings_the_lines_it_has() {
        let d = std::env::temp_dir().join(format!("dh-voice-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let w = wav(1, 1, 22050, 16, &[0; 8]);
        for n in ["190.wav", "241.wav", "doe2.wav", "breath-out.wav", "136.wav"] {
            std::fs::write(d.join(n), &w).unwrap();
        }
        std::fs::write(d.join("191.wav"), b"nothing").unwrap();
        let mut ids: Vec<u32> = load(&d).into_keys().collect();
        ids.sort();
        std::fs::remove_dir_all(&d).unwrap();
        assert_eq!(ids, [190, 241, game::DOE_LINE + 1, game::BREATH_OUT]);
    }

    #[test]
    fn a_pack_can_have_several_guides() {
        let d = std::env::temp_dir().join(format!("dh-guides-{}", std::process::id()));
        for n in ["Woman/190.wav", "Man/doe1.WAV", "notes/readme.txt", "young man/241.wav"] {
            std::fs::create_dir_all(d.join(n).parent().unwrap()).unwrap();
            std::fs::write(d.join(n), b"").unwrap();
        }
        let named = guides(&d);
        std::fs::write(d.join("190.wav"), b"").unwrap();
        let mixed = guides(&d);
        let folders = [folder(&d, "Standard"), folder(&d, "Woman")];
        std::fs::remove_dir_all(&d).unwrap();
        assert_eq!(named, ["Man", "Woman", "young man"]);
        assert_eq!(mixed, ["Standard", "Man", "Woman", "young man"]);
        assert_eq!(folders, [d.clone(), d.join("Woman")]);
        assert_eq!(guides(&d), [""; 0]);
        assert_eq!(pick(named.clone(), "woman").unwrap(), "Woman");
        assert_eq!(pick(named.clone(), "").unwrap(), "Man");
        assert_eq!(pick(named, "Someone else").unwrap(), "Man");
        assert_eq!(pick(vec![], "Woman"), None);
    }
}
