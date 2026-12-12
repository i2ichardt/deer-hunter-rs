//! dh-sprites: read the game's SPRITEMAP art.
//!
//! Every art DLL (DEER, CTRLS, MAP1-4) holds one SPRITEMAP resource: a sprite table, a
//! 256-colour palette and the raw 8-bit pixels of every sprite. At load time the game
//! copies the sprites into one tall offscreen surface (the "atlas", e.g. 1200x3383 for
//! DEER) at the x,y in the table and draws from there. See docs/SPRITEMAP.md.
//!
//!   dh-sprites export [game_dir] [out_dir]   PNG per sprite + atlas.png + sprites.csv
//!   dh-sprites list   [game_dir]             print the sprite tables

use std::fs;
use std::path::{Path, PathBuf};

const ART_DLLS: [&str; 6] = ["DEER.DLL", "CTRLS.DLL", "MAP1.DLL", "MAP2.DLL", "MAP3.DLL", "MAP4.DLL"];

type Result<T> = std::result::Result<T, String>;

fn u16le(d: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([d[o], d[o + 1]])
}
fn u32le(d: &[u8], o: usize) -> u32 {
    u32::from_le_bytes(d[o..o + 4].try_into().unwrap())
}
fn i32le(d: &[u8], o: usize) -> i32 {
    u32le(d, o) as i32
}

/// The data of the first resource of type `kind` (a named type such as "SPRITEMAP").
fn find_resource(pe: &[u8], kind: &str) -> Result<(u32, Vec<u8>)> {
    let e = u32le(pe, 0x3c) as usize;
    let nsec = u16le(pe, e + 6) as usize;
    let opt = e + 24;
    let sec_tab = opt + u16le(pe, e + 20) as usize;
    let secs: Vec<(u32, u32, u32, u32)> = (0..nsec)
        .map(|i| {
            let s = sec_tab + i * 40;
            (u32le(pe, s + 8), u32le(pe, s + 12), u32le(pe, s + 16), u32le(pe, s + 20))
        })
        .collect();
    let off = |rva: u32| -> Result<usize> {
        secs.iter()
            .find(|(vs, va, rs, _)| rva >= *va && rva < va + vs.max(rs))
            .map(|(_, va, _, ro)| (rva - va + ro) as usize)
            .ok_or_else(|| format!("rva {rva:#x} outside the image"))
    };
    let base = off(u32le(pe, opt + 96 + 2 * 8))?;
    let name_of = |entry: u32| -> Option<String> {
        if entry & 0x8000_0000 == 0 {
            return None;
        }
        let p = base + (entry & 0x7fff_ffff) as usize;
        let n = u16le(pe, p) as usize;
        let w: Vec<u16> = (0..n).map(|i| u16le(pe, p + 2 + 2 * i)).collect();
        Some(String::from_utf16_lossy(&w))
    };
    let entries = |dir: usize| -> Vec<(u32, u32)> {
        let n = u16le(pe, dir + 12) as usize + u16le(pe, dir + 14) as usize;
        (0..n).map(|i| (u32le(pe, dir + 16 + 8 * i), u32le(pe, dir + 20 + 8 * i))).collect()
    };
    // type -> id -> language -> data entry
    for (t, tdir) in entries(base) {
        if name_of(t).as_deref() != Some(kind) || tdir & 0x8000_0000 == 0 {
            continue;
        }
        let (id, idir) = entries(base + (tdir & 0x7fff_ffff) as usize)[0];
        let (_, ldata) = entries(base + (idir & 0x7fff_ffff) as usize)[0];
        let de = base + ldata as usize;
        let (rva, size) = (u32le(pe, de), u32le(pe, de + 4) as usize);
        let o = off(rva)?;
        return Ok((id, pe[o..o + size].to_vec()));
    }
    Err(format!("no {kind} resource"))
}

#[derive(Debug, Clone)]
struct Sprite {
    file: String,
    name: String,
    tags: [String; 4],
    lead: i32,
    frame: i32,
    offset: usize,
    x: i32,
    y: i32,
    w: usize,
    h: usize,
    extra: [i32; 3],
}

struct SpriteMap {
    atlas_w: usize,
    atlas_h: usize,
    sprites: Vec<Sprite>,
    palette: [[u8; 3]; 256],
    pixels: Vec<u8>,
}

const HEADER: usize = 0x30;
const ENTRY: usize = 272;

fn cstr(b: &[u8]) -> String {
    let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    String::from_utf8_lossy(&b[..end]).into_owned()
}

fn parse(d: &[u8]) -> Result<SpriteMap> {
    if d.len() < HEADER {
        return Err("too short".into());
    }
    let count = i32le(d, 12) as usize;
    let pixel_size = u32le(d, 28) as usize;
    let (atlas_w, atlas_h) = (i32le(d, 32) as usize, i32le(d, 36) as usize);
    let pal_at = HEADER + count * ENTRY;
    let px_at = pal_at + 1024;
    if px_at > d.len() {
        return Err(format!("{count} entries do not fit"));
    }
    let mut palette = [[0u8; 3]; 256];
    for (i, c) in palette.iter_mut().enumerate() {
        let p = pal_at + 4 * i; // stored B, G, R, 0
        *c = [d[p + 2], d[p + 1], d[p]];
    }
    let sprites = (0..count)
        .map(|k| {
            let e = &d[HEADER + k * ENTRY..HEADER + (k + 1) * ENTRY];
            let s = |i: usize| cstr(&e[4 + 32 * i..4 + 32 * (i + 1)]);
            let n = |i: usize| i32le(e, 0xE4 + 4 * i);
            Sprite {
                file: s(0),
                name: s(2),
                tags: [s(3), s(4), s(5), s(6)],
                lead: i32le(e, 0),
                frame: n(0),
                offset: n(4) as usize,
                x: n(5),
                y: n(6),
                w: n(7) as usize,
                h: n(8) as usize,
                extra: [n(9), n(10), n(1)],
            }
        })
        .collect::<Vec<_>>();
    let pixels = d[px_at..].to_vec();
    for s in &sprites {
        if s.offset + ((s.w + 3) & !3) * s.h > pixels.len().max(pixel_size) {
            return Err(format!("sprite {} runs past the pixel data", s.name));
        }
    }
    Ok(SpriteMap { atlas_w, atlas_h, sprites, palette, pixels })
}

impl SpriteMap {
    /// The sprite's pixels, top row first. They are stored like a BMP: bottom row first,
    /// each row padded to a multiple of 4 bytes.
    fn sprite_rows(&self, s: &Sprite) -> Vec<u8> {
        let stride = (s.w + 3) & !3;
        let mut out = Vec::with_capacity(s.w * s.h);
        for row in (0..s.h).rev() {
            let a = s.offset + row * stride;
            let line = self.pixels.get(a..a + s.w).unwrap_or(&[]);
            out.extend_from_slice(line);
            out.resize(out.len() + (s.w - line.len()), 0);
        }
        out
    }

    fn atlas(&self) -> Vec<u8> {
        let mut a = vec![0u8; self.atlas_w * self.atlas_h];
        for s in &self.sprites {
            let rows = self.sprite_rows(s);
            for y in 0..s.h {
                let ay = s.y as usize + y;
                if ay >= self.atlas_h {
                    break;
                }
                let n = s.w.min(self.atlas_w.saturating_sub(s.x as usize));
                let d = ay * self.atlas_w + s.x as usize;
                a[d..d + n].copy_from_slice(&rows[y * s.w..y * s.w + n]);
            }
        }
        a
    }
}

/// Writes an 8-bit indexed PNG. Index 0 (magenta in every map) is the colour key and is
/// marked transparent.
fn write_png(path: &Path, w: usize, h: usize, px: &[u8], pal: &[[u8; 3]; 256]) -> Result<()> {
    let f = fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(f), w as u32, h as u32);
    enc.set_color(png::ColorType::Indexed);
    enc.set_depth(png::BitDepth::Eight);
    enc.set_palette(pal.iter().flatten().copied().collect::<Vec<u8>>());
    enc.set_trns(vec![255u8, 0u8]);
    let mut wr = enc.write_header().map_err(|e| e.to_string())?;
    wr.write_image_data(px).map_err(|e| e.to_string())
}

fn safe(name: &str) -> String {
    name.chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' }).collect()
}

fn load(game: &Path, dll: &str) -> Result<(u32, SpriteMap)> {
    let pe = fs::read(game.join(dll)).map_err(|e| format!("{dll}: {e}"))?;
    let (id, data) = find_resource(&pe, "SPRITEMAP")?;
    Ok((id, parse(&data).map_err(|e| format!("{dll}: {e}"))?))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("");
    let game = PathBuf::from(args.get(1).map(String::as_str).unwrap_or("orig/game"));
    let r = match cmd {
        "list" => list(&game),
        "export" => export(&game, &PathBuf::from(args.get(2).map(String::as_str).unwrap_or("orig/sprites"))),
        _ => Err("usage: dh-sprites export [game_dir] [out_dir] | list [game_dir]".into()),
    };
    if let Err(e) = r {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}

fn list(game: &Path) -> Result<()> {
    for dll in ART_DLLS {
        let (id, m) = load(game, dll)?;
        println!("{dll} SPRITEMAP {id}: {} sprites, atlas {}x{}", m.sprites.len(), m.atlas_w, m.atlas_h);
        for s in &m.sprites {
            println!("  {:<12} {:>4}x{:<4} at {:>4},{:<4} frame {:>3} {:?} {}", s.name, s.w, s.h, s.x, s.y, s.frame, s.extra, s.tags.join("/"));
        }
    }
    Ok(())
}

fn export(game: &Path, out: &Path) -> Result<()> {
    let mut csv = String::from("dll,name,file,x,y,w,h,frame,lead,e0,e1,e2,tag0,tag1,tag2,tag3\n");
    let mut total = 0;
    for dll in ART_DLLS {
        let (_, m) = load(game, dll)?;
        let dir = out.join(dll.trim_end_matches(".DLL"));
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        write_png(&dir.join("atlas.png"), m.atlas_w, m.atlas_h, &m.atlas(), &m.palette)?;
        for s in &m.sprites {
            write_png(&dir.join(format!("{}.png", safe(&s.name))), s.w, s.h, &m.sprite_rows(s), &m.palette)?;
            csv += &format!(
                "{},{},{},{},{},{},{},{},{},{},{},{},{}\n",
                dll, s.name, s.file, s.x, s.y, s.w, s.h, s.frame, s.lead, s.extra[0], s.extra[1], s.extra[2],
                s.tags.join(",")
            );
        }
        println!("{dll}: {} sprites, atlas {}x{} -> {}", m.sprites.len(), m.atlas_w, m.atlas_h, dir.display());
        total += m.sprites.len();
    }
    fs::write(out.join("sprites.csv"), csv).map_err(|e| e.to_string())?;
    println!("{total} sprites exported to {}", out.display());
    Ok(())
}
