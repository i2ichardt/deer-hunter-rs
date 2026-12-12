//! dh-extract: pull the files off your own Deer Hunter CD image (.bin/.cue,
//! MODE2/2352) into `orig/disc/`. Nothing extracted here is ever committed.
//!
//! Usage: dh-extract <path-to.bin> [out-dir]

use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

const RAW: u64 = 2352;
const USER: usize = 2048;

struct Disc {
    f: File,
}

impl Disc {
    /// Read one sector's user data. Returns (data, is_form2).
    fn sector(&mut self, lba: u32) -> std::io::Result<(Vec<u8>, bool)> {
        let mut raw = vec![0u8; RAW as usize];
        self.f.seek(SeekFrom::Start(lba as u64 * RAW))?;
        self.f.read_exact(&mut raw)?;
        // 12 sync + 4 header (mode at byte 15) + 8 XA subheader.
        if raw[15] == 1 {
            return Ok((raw[16..16 + USER].to_vec(), false));
        }
        if raw[18] & 0x20 != 0 {
            Ok((raw[24..24 + 2324].to_vec(), true))
        } else {
            Ok((raw[24..24 + USER].to_vec(), false))
        }
    }

    fn read_extent(&mut self, lba: u32, size: u32) -> std::io::Result<(Vec<u8>, bool)> {
        let mut out = Vec::with_capacity(size as usize);
        let mut any_form2 = false;
        let mut left = size as usize;
        let mut cur = lba;
        while left > 0 {
            let (data, f2) = self.sector(cur)?;
            any_form2 |= f2;
            let take = left.min(USER);
            out.extend_from_slice(&data[..take]);
            left -= take;
            cur += 1;
        }
        Ok((out, any_form2))
    }
}

fn le32(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

fn walk(d: &mut Disc, lba: u32, size: u32, out: &Path, rel: &str, list: &mut Vec<String>) -> std::io::Result<()> {
    let (dir, _) = d.read_extent(lba, size)?;
    let mut pos = 0usize;
    while pos < dir.len() {
        let len = dir[pos] as usize;
        if len == 0 {
            // Records never span sectors; skip to the next one.
            pos = (pos / USER + 1) * USER;
            continue;
        }
        let r = &dir[pos..pos + len];
        let ext = le32(&r[2..]);
        let sz = le32(&r[10..]);
        let flags = r[25];
        let nlen = r[32] as usize;
        let name_raw = &r[33..33 + nlen];
        pos += len;
        if nlen == 1 && (name_raw[0] == 0 || name_raw[0] == 1) {
            continue; // "." and ".."
        }
        let mut name = String::from_utf8_lossy(name_raw).to_string();
        if let Some(i) = name.find(';') {
            name.truncate(i);
        }
        let name = name.trim_end_matches('.').to_string();
        let path = out.join(&name);
        let relp = if rel.is_empty() { name.clone() } else { format!("{rel}/{name}") };
        if flags & 2 != 0 {
            fs::create_dir_all(&path)?;
            walk(d, ext, sz, &path, &relp, list)?;
        } else {
            let (data, f2) = d.read_extent(ext, sz)?;
            File::create(&path)?.write_all(&data)?;
            list.push(format!("{relp}\t{sz}{}", if f2 { "\tFORM2" } else { "" }));
        }
    }
    Ok(())
}

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: dh-extract <image.bin> [out-dir]");
        std::process::exit(2);
    }
    let out = PathBuf::from(args.get(2).map(String::as_str).unwrap_or("orig/disc"));
    fs::create_dir_all(&out)?;
    let mut d = Disc { f: File::open(&args[1])? };
    let (pvd, _) = d.sector(16)?;
    if &pvd[1..6] != b"CD001" {
        eprintln!("no ISO9660 primary volume descriptor at sector 16");
        std::process::exit(1);
    }
    let root = &pvd[156..156 + 34];
    let mut list = Vec::new();
    walk(&mut d, le32(&root[2..]), le32(&root[10..]), &out, "", &mut list)?;
    list.sort();
    let listing = out.parent().unwrap_or(Path::new(".")).join("disc_files.txt");
    fs::write(&listing, list.join("\n") + "\n")?;
    println!("extracted {} files to {} (list: {})", list.len(), out.display(), listing.display());
    Ok(())
}
