//! Hold your breath: while Shift is held (with the game in front), the aim sways only a
//! quarter as far, at its usual pace; nothing else in the game changes. A full breath
//! lasts 5 seconds. Running out leaves you winded for 3 seconds, when the sway is twice
//! as fast and holding does nothing. Letting go refills the breath in 4 seconds.
//!
//! The pack's guide is heard taking the breath and letting it out, when it has the sounds
//! (voice.rs). The original art has none.

use std::sync::Mutex;
use std::time::Instant;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_SHIFT};
use windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

use dh_game::engine::small as game;

use crate::{fake as dd, log};

const HOLD_S: f32 = 5.0;
const REFILL_S: f32 = 4.0;
const WINDED_S: f32 = 3.0;

/// Longer than this without a question means the player wasn't aiming.
const AWAY_S: f32 = 0.5;
/// A shorter hold is a tap: no breath out.
const TAP_S: f32 = 0.3;
/// Two breaths in are at least this far apart, however fast Shift is tapped.
const AGAIN_S: f32 = 1.0;

struct Breath {
    /// 1 = full lungs, 0 = none left.
    left: f32,
    last: Option<Instant>,
    winded_until: Option<Instant>,
    holding: bool,
    /// When this hold began.
    since: Option<Instant>,
    /// When the last breath in was heard.
    heard: Option<Instant>,
    /// Shift was down the last time.
    down: bool,
}

static STATE: Mutex<Breath> = Mutex::new(Breath::new());

impl Breath {
    const fn new() -> Self {
        Breath { left: 1.0, last: None, winded_until: None, holding: false, since: None, heard: None, down: false }
    }

    /// The state for the sway (see `state`) and the sound to play, if any.
    fn step(&mut self, shift: bool, now: Instant) -> (u32, Option<u32>) {
        let secs = |t: Instant| now.duration_since(t).as_secs_f32();
        let gone = self.last.map_or(0.0, secs);
        self.last = Some(now);
        if gone > AWAY_S {
            // The aim was lowered in the meantime: nothing to let out now.
            self.holding = false;
            self.down = false;
        }
        let dt = gone.min(AWAY_S);
        let pressed = shift && !self.down;
        self.down = shift;
        if let Some(until) = self.winded_until {
            if now < until {
                return (2, None);
            }
            self.winded_until = None;
        }
        if shift && self.left > 0.0 {
            let mut sound = None;
            if !self.holding {
                self.holding = true;
                self.since = Some(now);
                if pressed && self.heard.is_none_or(|t| secs(t) >= AGAIN_S) {
                    self.heard = Some(now);
                    sound = Some(game::BREATH_IN);
                }
                log::line("breath: holding");
            }
            self.left -= dt / HOLD_S;
            if self.left <= 0.0 {
                self.left = 0.0;
                self.winded_until = Some(now + std::time::Duration::from_secs_f32(WINDED_S));
                log::line("breath: out of breath");
                return (2, self.let_go(now));
            }
            return (1, sound);
        }
        let sound = self.let_go(now);
        self.left = (self.left + dt / REFILL_S).min(1.0);
        (0, sound)
    }

    fn let_go(&mut self, now: Instant) -> Option<u32> {
        let held = std::mem::take(&mut self.holding);
        let long = self.since.is_some_and(|t| now.duration_since(t).as_secs_f32() >= TAP_S);
        (held && long).then_some(game::BREATH_OUT)
    }
}

/// Plays one of the two breaths, cutting off the other. Silent when the pack has none.
fn play(id: u32) {
    let g = game::GAME.load(std::sync::atomic::Ordering::Relaxed) as *mut u8;
    if g.is_null() || !crate::voice::has(id) {
        return;
    }
    log::line(if id == game::BREATH_IN { "breath: in" } else { "breath: out" });
    unsafe {
        // The game's sound bank; `child128_407df0` checks it the same way.
        let bank = *(g.add(0x128) as *const *mut u8);
        if !bank.is_null() {
            game::sound_stop(bank, if id == game::BREATH_IN { game::BREATH_OUT } else { game::BREATH_IN });
            game::child128_407df0(g, id);
        }
    }
}

pub fn install() {
    dh_game::engine::small::BREATH_HOOK.store(state as fn() -> u32 as usize, std::sync::atomic::Ordering::Relaxed);
    log::line("breath: hold Shift while aiming to steady the sway");
}

fn shift_held() -> bool {
    unsafe {
        let h = dd::game_hwnd();
        !h.is_null() && GetForegroundWindow() == h && GetAsyncKeyState(VK_SHIFT as i32) as u16 & 0x8000 != 0
    }
}

/// 0 breathing, 1 holding the breath, 2 winded.
fn state() -> u32 {
    if !crate::settings::hold_breath() {
        return 0;
    }
    let Ok(mut b) = STATE.lock() else { return 0 };
    let (state, sound) = b.step(shift_held(), Instant::now());
    drop(b);
    if let Some(id) = sound {
        play(id);
    }
    state
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    /// Steps every 50 ms for `s` seconds; the last state and the sounds.
    fn run(b: &mut Breath, t: &mut Instant, shift: bool, s: f32) -> (u32, Vec<u32>) {
        let mut state = 0;
        let mut sounds = Vec::new();
        for _ in 0..(s * 20.0).round() as u32 {
            *t += Duration::from_millis(50);
            let (st, sound) = b.step(shift, *t);
            state = st;
            sounds.extend(sound);
        }
        (state, sounds)
    }

    #[test]
    fn a_breath_is_heard_going_in_and_out() {
        let (mut b, mut t) = (Breath::new(), Instant::now());
        assert_eq!(run(&mut b, &mut t, false, 1.0), (0, vec![]));
        assert_eq!(run(&mut b, &mut t, true, 2.0), (1, vec![game::BREATH_IN]));
        assert_eq!(run(&mut b, &mut t, false, 1.0), (0, vec![game::BREATH_OUT]));
    }

    #[test]
    fn running_out_lets_it_out_once_and_shift_kept_down_stays_quiet() {
        let (mut b, mut t) = (Breath::new(), Instant::now());
        assert_eq!(run(&mut b, &mut t, true, 6.0), (2, vec![game::BREATH_IN, game::BREATH_OUT]));
        assert_eq!(run(&mut b, &mut t, true, 20.0).1, []);
        assert_eq!(run(&mut b, &mut t, false, 8.0), (0, vec![]));
        assert_eq!(run(&mut b, &mut t, true, 1.0), (1, vec![game::BREATH_IN]));
    }

    #[test]
    fn taps_do_not_pant() {
        let (mut b, mut t) = (Breath::new(), Instant::now());
        let mut all = Vec::new();
        for _ in 0..5 {
            all.extend(run(&mut b, &mut t, true, 0.1).1);
            all.extend(run(&mut b, &mut t, false, 0.1).1);
        }
        assert_eq!(all, [game::BREATH_IN]);
    }

    #[test]
    fn lowering_the_aim_makes_no_late_sound() {
        let (mut b, mut t) = (Breath::new(), Instant::now());
        run(&mut b, &mut t, true, 1.0);
        t += Duration::from_secs(5);
        assert_eq!(run(&mut b, &mut t, false, 1.0), (0, vec![]));
    }
}
