//! Live AI upscaling of pictures the game builds while it runs (the hunt panorama is
//! drawn fresh, with trees in random places, for every hunt), so no file in mods/ can
//! match them.
//!
//! When a game-built picture has been drawn from a few times without changing, its
//! pixels go to an upscaler program on a background thread
//! (`DH_UPSCALER=<realesrgan-ncnn-vulkan.exe>`, model `DH_UPSCALE_MODEL`, default the
//! fast realesr-animevideov3 at 2x). The result is picked up on a later Blt from that
//! surface. Until then the 8-bit picture shows, as before.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

use crate::log;

type Key = (usize, u64);

static READY: Mutex<Option<HashMap<Key, Vec<u32>>>> = Mutex::new(None);
static READY_COUNT: AtomicUsize = AtomicUsize::new(0);
/// One upscale at a time: the GPU is shared with the game.
static RUNNING: Mutex<()> = Mutex::new(());

fn exe() -> Option<&'static PathBuf> {
    static EXE: OnceLock<Option<PathBuf>> = OnceLock::new();
    EXE.get_or_init(|| {
        let p = PathBuf::from(std::env::var_os("DH_UPSCALER")?);
        if p.is_file() {
            log::line(&format!("live upscaling with {}", p.display()));
            Some(p)
        } else {
            log::line(&format!("live upscaling off: {} not found", p.display()));
            None
        }
    })
    .as_ref()
}

pub fn enabled() -> bool {
    exe().is_some()
}

/// Upscale `rgb` (w x h, 3 bytes a pixel) to an HD layer of k times the size.
pub fn request(key: Key, w: usize, h: usize, k: usize, rgb: Vec<u8>) {
    let Some(exe) = exe().cloned() else { return };
    std::thread::spawn(move || {
        let _one = RUNNING.lock().unwrap_or_else(|e| e.into_inner());
        let t0 = std::time::Instant::now();
        let dir = std::env::temp_dir().join("dh_live");
        let _ = std::fs::create_dir_all(&dir);
        let src = dir.join(format!("{:016x}.png", key.1));
        let dst = dir.join(format!("{:016x}_up.png", key.1));
        let res = (|| -> Result<Vec<u32>, String> {
            crate::art::save_rgb(&src, w, h, &rgb).map_err(|e| e.to_string())?;
            let model = std::env::var("DH_UPSCALE_MODEL").unwrap_or_else(|_| "realesr-animevideov3".into());
            let mut cmd = std::process::Command::new(&exe);
            cmd.arg("-i").arg(&src).arg("-o").arg(&dst).arg("-n").arg(&model);
            if model.starts_with("realesr-animevideov3") {
                cmd.args(["-s", "2"]);
            }
            {
                use std::os::windows::process::CommandExt;
                cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
            }
            let out = cmd.output().map_err(|e| e.to_string())?;
            if !out.status.success() {
                return Err(format!("upscaler failed: {}", String::from_utf8_lossy(&out.stderr).trim()));
            }
            let (iw, ih, px) = crate::art::load_rgba(&dst).map_err(|e| e.to_string())?;
            Ok(crate::art::resize_hd(&px, iw, ih, w * k, h * k))
        })();
        let _ = std::fs::remove_file(&src);
        let _ = std::fs::remove_file(&dst);
        match res {
            Ok(hd) => {
                log::line(&format!("live upscale {w}x{h} done in {:.1} s", t0.elapsed().as_secs_f32()));
                READY.lock().unwrap().get_or_insert_with(HashMap::new).insert(key, hd);
                READY_COUNT.fetch_add(1, Ordering::Release);
            }
            Err(e) => log::line(&format!("live upscale {w}x{h}: {e}")),
        }
    });
}

/// The finished HD layer for this surface and picture, if there is one.
pub fn take(key: Key) -> Option<Vec<u32>> {
    if READY_COUNT.load(Ordering::Acquire) == 0 {
        return None;
    }
    let mut r = READY.lock().unwrap();
    let hd = r.as_mut()?.remove(&key)?;
    READY_COUNT.fetch_sub(1, Ordering::Release);
    Some(hd)
}
