//! Minimal PE32 reader: just enough for DEERHUNT.EXE (sections, imports).

use anyhow::{bail, Result};
use std::collections::BTreeMap;

pub struct Section {
    pub name: String,
    pub va: u32,
    pub vsize: u32,
    pub raw_off: u32,
    pub raw_size: u32,
}

pub struct Pe {
    pub data: Vec<u8>,
    pub image_base: u32,
    pub entry: u32,
    pub sections: Vec<Section>,
    /// IAT slot VA -> "DLL!Name"
    pub imports: BTreeMap<u32, String>,
}

fn u16le(d: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([d[o], d[o + 1]])
}
pub fn u32le(d: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}

impl Pe {
    pub fn parse(data: Vec<u8>) -> Result<Pe> {
        if &data[0..2] != b"MZ" {
            bail!("not an MZ executable");
        }
        let pe = u32le(&data, 0x3c) as usize;
        if &data[pe..pe + 4] != b"PE\0\0" {
            bail!("no PE signature");
        }
        let nsec = u16le(&data, pe + 6) as usize;
        let opt_size = u16le(&data, pe + 20) as usize;
        let opt = pe + 24;
        if u16le(&data, opt) != 0x10b {
            bail!("not PE32");
        }
        let entry = u32le(&data, opt + 16);
        let image_base = u32le(&data, opt + 28);
        let import_rva = u32le(&data, opt + 96 + 8);
        let mut sections = Vec::new();
        let sec0 = opt + opt_size;
        for i in 0..nsec {
            let s = sec0 + i * 40;
            let name = String::from_utf8_lossy(&data[s..s + 8]).trim_end_matches('\0').to_string();
            sections.push(Section {
                name,
                vsize: u32le(&data, s + 8),
                va: u32le(&data, s + 12),
                raw_size: u32le(&data, s + 16),
                raw_off: u32le(&data, s + 20),
            });
        }
        let mut p = Pe { data, image_base, entry: image_base + entry, sections, imports: BTreeMap::new() };
        p.read_imports(import_rva);
        Ok(p)
    }

    pub fn rva_to_off(&self, rva: u32) -> Option<usize> {
        self.sections
            .iter()
            .find(|s| rva >= s.va && rva < s.va + s.raw_size.max(s.vsize))
            .and_then(|s| {
                let d = rva - s.va;
                (d < s.raw_size).then(|| (s.raw_off + d) as usize)
            })
    }

    /// Bytes at a virtual address, up to `len` (shorter if the section's raw data ends).
    pub fn bytes_at(&self, va: u32, len: usize) -> &[u8] {
        let rva = va.wrapping_sub(self.image_base);
        let Some(s) = self.sections.iter().find(|s| rva >= s.va && rva < s.va + s.raw_size) else {
            return &[];
        };
        let off = (s.raw_off + rva - s.va) as usize;
        let end = (s.raw_off + s.raw_size) as usize;
        &self.data[off..end.min(off + len)]
    }

    pub fn read_u32(&self, va: u32) -> Option<u32> {
        let b = self.bytes_at(va, 4);
        (b.len() == 4).then(|| u32le(b, 0))
    }

    fn cstr(&self, rva: u32) -> String {
        let Some(o) = self.rva_to_off(rva) else { return String::new() };
        let end = self.data[o..].iter().position(|&c| c == 0).unwrap_or(0);
        String::from_utf8_lossy(&self.data[o..o + end]).to_string()
    }

    fn read_imports(&mut self, rva: u32) {
        if rva == 0 {
            return;
        }
        let mut desc = rva;
        loop {
            let Some(o) = self.rva_to_off(desc) else { break };
            let ilt = u32le(&self.data, o);
            let name_rva = u32le(&self.data, o + 12);
            let iat = u32le(&self.data, o + 16);
            if name_rva == 0 {
                break;
            }
            let dll = self.cstr(name_rva);
            let lookup = if ilt != 0 { ilt } else { iat };
            let mut i = 0;
            loop {
                let Some(eo) = self.rva_to_off(lookup + i * 4) else { break };
                let e = u32le(&self.data, eo);
                if e == 0 {
                    break;
                }
                let name = if e & 0x8000_0000 != 0 { format!("#{}", e & 0xffff) } else { self.cstr(e + 2) };
                self.imports.insert(self.image_base + iat + i * 4, format!("{dll}!{name}"));
                i += 1;
            }
            desc += 20;
        }
    }

    pub fn section(&self, name: &str) -> Option<&Section> {
        self.sections.iter().find(|s| s.name == name)
    }
}
