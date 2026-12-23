//! Art packs can give every button three pictures: normal, under the mouse and pressed.
//!
//! The game has two for most of them. The main menu's buttons have no pressed picture (the
//! mouse-over one stays), and the weapons and extras in the hunting options don't react to
//! the mouse. A pack can add the missing one to `<pack>/CTRLS/hd/`, named like the buttons
//! that have all three:
//!
//! | The game has | The pack adds |
//! |---|---|
//! | `SNH2` normal, `SNH1` mouse over | `SNH3` pressed |
//! | `CREDITS_N` normal, `CREDITS_I` mouse over | `CREDITS_P` pressed |
//! | `RIFLE_N` normal, `RIFLE_P` pressed (chosen) | `RIFLE_I` mouse over |
//!
//! The atlas has no place for a third picture, so it goes over the frame the game shows in
//! that state, in the atlas's HD layer, just before the button is drawn; the usual picture
//! goes back the same way. Without such files, and with the original art, nothing changes.

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

const STEM: &str = "CTRLS";
const HOVER: u32 = 4;
const PRESSED: u32 = 8;

/// Which added picture each frame of an atlas should show, or does show: frame name -> file
/// name. A frame that is missing here has its usual picture.
pub type Faces = HashMap<String, String>;

static WANT: Mutex<Option<Faces>> = Mutex::new(None);
/// Set once any button got an added picture: until then drawing has nothing to look up.
static ANY: AtomicBool = AtomicBool::new(false);

pub fn install() {
    dh_game::engine::small::BUTTON_HOOK.store(state as unsafe fn(*const i32, u32) -> bool as usize, Ordering::Relaxed);
}

/// The added picture for a frame in this state, going by the names only.
fn third(frame: &str, state: u32) -> Option<String> {
    match state {
        // The game shows the mouse-over frame for a button without a pressed one.
        PRESSED => {
            if let Some(b) = frame.strip_suffix("_I") {
                Some(format!("{b}_P"))
            } else {
                frame.strip_suffix('1').map(|b| format!("{b}3"))
            }
        }
        // And the normal frame for a button without a mouse-over one.
        HOVER => frame.strip_suffix("_N").map(|b| format!("{b}_I")),
        _ => None,
    }
}

/// A button shows the frame at this place of the atlas and got this state (dh-game
/// BUTTON_HOOK). True when the frame's picture is another one now.
unsafe fn state(frame: *const i32, state: u32) -> bool {
    let Some(pack) = crate::art::pack_dir() else { return false };
    let (x, y) = unsafe { (*frame, *frame.add(1)) };
    let Some(name) = crate::art::name_at(STEM, x as u32, y as u32) else { return false };
    let face = third(&name, state).filter(|f| pack.join(STEM).join("hd").join(format!("{f}.png")).is_file());
    let mut want = WANT.lock().unwrap();
    let want = want.get_or_insert_with(Default::default);
    let changed = want.get(&name) != face.as_ref();
    match face {
        Some(f) => {
            want.insert(name, f);
            ANY.store(true, Ordering::Relaxed);
        }
        None => {
            want.remove(&name);
        }
    }
    changed
}

/// The picture to put into an atlas's HD layer before the sprite at (x, y) is drawn from it,
/// with its place, when the layer (`has`) holds another one than the button's state asks for.
pub fn tile(has: &mut Faces, w: u32, h: u32, x: u32, y: u32, k: usize) -> Option<((u32, u32, u32, u32), Vec<u32>)> {
    if !ANY.load(Ordering::Relaxed) {
        return None;
    }
    let (stem, name, rect) = crate::art::locate(w, h, x, y)?;
    if stem != STEM {
        return None;
    }
    let face = WANT.lock().unwrap().as_ref().and_then(|f| f.get(&name).cloned());
    if has.get(&name) == face.as_ref() {
        return None;
    }
    let hd = crate::art::pack_dir()?.join(STEM).join("hd");
    let file = hd.join(format!("{}.png", face.as_ref().unwrap_or(&name)));
    // Remembered also when it can't be read, so a broken file is not tried at every draw.
    match face {
        Some(f) => has.insert(name, f),
        None => has.remove(&name),
    };
    match crate::art::sprite_tile(&file, rect.2 as usize, rect.3 as usize, k, (0.0, 0.0)) {
        Ok(t) => Some((rect, t)),
        Err(e) => {
            crate::log::line(&format!("mods: {}: {e}", file.display()));
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_missing_state_gets_an_added_picture() {
        assert_eq!(third("SNH1", PRESSED).as_deref(), Some("SNH3"));
        assert_eq!(third("CREDITS_I", PRESSED).as_deref(), Some("CREDITS_P"));
        assert_eq!(third("RIFLE_N", HOVER).as_deref(), Some("RIFLE_I"));
        // Frames the game has for the state itself.
        assert_eq!(third("RIFLE_P", PRESSED), None);
        assert_eq!(third("OK3", PRESSED), None);
        assert_eq!(third("SNH1", HOVER), None);
        assert_eq!(third("CREDITS_I", HOVER), None);
        assert_eq!(third("SNH2", 2), None);
        assert_eq!(third("RIFLE_N", 2), None);
    }
}
