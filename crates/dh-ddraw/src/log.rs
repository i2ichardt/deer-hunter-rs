//! Tiny append-only log, dh_ddraw.log next to the game.

use std::io::Write;

pub fn line(s: &str) {
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open("dh_ddraw.log") {
        let _ = writeln!(f, "{s}");
    }
}
