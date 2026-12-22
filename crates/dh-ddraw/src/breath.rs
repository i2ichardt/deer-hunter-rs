//! Hold your breath: while Shift is held (with the game in front), the aim sways only a
//! quarter as far, at its usual pace; nothing else in the game changes. A full breath
//! lasts 5 seconds. Running out leaves you winded for 3 seconds, when the sway is twice
//! as fast and holding does nothing. Letting go refills the breath in 4 seconds.

use std::sync::Mutex;
use std::time::Instant;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_SHIFT};
use windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

use crate::{fake as dd, log};

const HOLD_S: f32 = 5.0;
const REFILL_S: f32 = 4.0;
const WINDED_S: f32 = 3.0;

struct Breath {
    /// 1 = full lungs, 0 = none left.
    left: f32,
    last: Option<Instant>,
    winded_until: Option<Instant>,
    holding: bool,
}

static STATE: Mutex<Breath> = Mutex::new(Breath { left: 1.0, last: None, winded_until: None, holding: false });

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
    let now = Instant::now();
    let dt = b.last.map_or(0.0, |t| now.duration_since(t).as_secs_f32()).min(0.5);
    b.last = Some(now);
    if let Some(until) = b.winded_until {
        if now < until {
            return 2;
        }
        b.winded_until = None;
    }
    if shift_held() && b.left > 0.0 {
        if !b.holding {
            b.holding = true;
            log::line("breath: holding");
        }
        b.left -= dt / HOLD_S;
        if b.left <= 0.0 {
            b.left = 0.0;
            b.holding = false;
            b.winded_until = Some(now + std::time::Duration::from_secs_f32(WINDED_S));
            log::line("breath: out of breath");
            return 2;
        }
        return 1;
    }
    b.holding = false;
    b.left = (b.left + dt / REFILL_S).min(1.0);
    0
}
