"""Turns the game's WinHelp file (DEERHUNT.HLP) into one web page, since Windows 10 and
11 can no longer show .HLP files.

    python tools/hlp2html.py

Writes orig/help/index.html (private, like all game material). How to Play and the
in-hunt Help open it (tools/run.ps1 sets DH_HELP), with a link to the archived Sunstorm
website when tools/archive_site.py has saved it.

Reads text only (topic titles and paragraphs); pictures in the help file are left out.
Handles the WinHelp 3.1/4.0 layout: internal file system, LZ77-compressed |TOPIC blocks
and, if present, |Phrases compression.
"""

import html
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def files(d):
    magic, dir_start = struct.unpack_from("<Ii", d, 0)
    assert magic == 0x35F3F, "not a WinHelp file"
    o = dir_start + 9
    page_size, = struct.unpack_from("<H", d, o + 4)
    root, = struct.unpack_from("<h", d, o + 26)
    total, levels = struct.unpack_from("<hh", d, o + 30)
    pages = o + 38
    page = root
    for _ in range(levels - 1):  # down to the first leaf
        page, = struct.unpack_from("<h", d, pages + page * page_size + 4)
    out = {}
    while page != -1:
        b = pages + page * page_size
        n, _prev, nxt = struct.unpack_from("<hhh", d, b + 2)
        q = b + 8
        for _ in range(n):
            e = d.index(b"\0", q)
            off, = struct.unpack_from("<i", d, e + 1)
            out[d[q:e].decode("latin-1")] = off
            q = e + 5
        page = nxt
    def read(name):
        off = out[name]
        _reserved, used = struct.unpack_from("<ii", d, off)
        return d[off + 9: off + 9 + used]
    return out, read


def lz77(src, limit=None):
    out = bytearray()
    i = 0
    while i < len(src):
        flags = src[i]
        i += 1
        for bit in range(8):
            if i >= len(src):
                break
            if flags & (1 << bit):
                v, = struct.unpack_from("<H", src, i)
                i += 2
                length, dist = (v >> 12) + 3, (v & 0xFFF) + 1
                for _ in range(length):
                    out.append(out[-dist])
            else:
                out.append(src[i])
                i += 1
            if limit and len(out) >= limit:
                return bytes(out[:limit])
    return bytes(out)


class Reader:
    def __init__(self, b):
        self.b, self.i = b, 0

    def byte(self):
        v = self.b[self.i]
        self.i += 1
        return v

    def word(self):
        v, = struct.unpack_from("<H", self.b, self.i)
        self.i += 2
        return v

    def cword(self):  # compressed unsigned short
        return self.word() >> 1 if self.b[self.i] & 1 else self.byte() >> 1

    def clong(self):  # compressed unsigned long
        if self.b[self.i] & 1:
            v, = struct.unpack_from("<I", self.b, self.i)
            self.i += 4
            return v >> 1
        return self.word() >> 1


def layout(ld1, segs):
    """Paragraphs of one text record, from its formatting commands (LinkData1): each
    command ends one text segment; 0x82 ends a paragraph, 0x81 is a line break."""
    r = Reader(ld1)
    r.clong()  # topic size
    r.cword()  # topic length
    r.byte()
    r.byte()
    r.word()  # id
    bits = r.word()
    if bits & 1:
        r.clong()
    for f in (2, 4, 8, 0x10, 0x20, 0x40):
        if bits & f:
            r.cword()
    if bits & 0x100:
        r.byte()
        r.word()
    if bits & 0x200:
        for _ in range(r.cword()):
            if r.cword() & 0x4000:
                r.cword()
    paras, cur, k = [], "", 0
    while True:
        if k < len(segs):
            cur += segs[k]
            k += 1
        c = r.byte()
        if c == 0xFF:
            break
        if c in (0x20, 0xE0, 0xE1, 0xE2, 0xE3, 0xE6, 0xE7):
            r.i += 4
        elif c in (0x21, 0x80):
            r.i += 2
        elif c == 0x81:
            cur += "\n"
        elif c == 0x82:
            paras.append(cur)
            cur = ""
        elif c == 0x83:
            cur += "\t"
        elif c in (0xC8, 0xCC):
            r.i += r.word()
        elif c in (0xEA, 0xEB, 0xEE, 0xEF):
            r.i += r.word()
        elif c in (0x86, 0x87, 0x88):
            raise ValueError("picture")
        elif c not in (0x89, 0x8B, 0x8C):
            raise ValueError(f"command {c:#x}")
    if cur.strip():
        paras.append(cur)
    return [" ".join(p.split()) for p in paras if p.strip()]


def main():
    src = ROOT / "orig" / "game" / "DEERHUNT.HLP"
    d = src.read_bytes()
    names, read = files(d)
    system = read("|SYSTEM")
    _magic, minor, _major, _date, flags = struct.unpack_from("<HHHiH", system, 0)
    compressed = minor > 16 and flags in (4, 8)
    block = 2048 if (minor <= 16 or flags == 8) else 4096

    phrases = []
    if "|Phrases" in names:
        p = read("|Phrases")
        n, = struct.unpack_from("<H", p, 0)
        if minor <= 16:
            offs = struct.unpack_from(f"<{n + 1}H", p, 4)
            chars = p
        else:
            size, = struct.unpack_from("<i", p, 4)
            offs = struct.unpack_from(f"<{n + 1}H", p, 8)
            chars = b"\0" * offs[0] + lz77(p[8 + (n + 1) * 2:], size)
        phrases = [chars[offs[i]:offs[i + 1]] for i in range(n)]

    topic = read("|TOPIC")
    stream = bytearray()
    for b in range(0, len(topic), block):
        data = topic[b + 12: b + block]
        stream += lz77(data, 0x4000 - 12) if compressed else data

    def expand(t):
        if not phrases:
            return t
        out, i = bytearray(), 0
        while i < len(t):
            c = t[i]
            if 0 < c < 10 and i + 1 < len(t):
                k = 256 * (c - 1) + t[i + 1]
                out += phrases[k // 2] + (b" " if k & 1 else b"")
                i += 2
            else:
                out.append(c)
                i += 1
        return bytes(out)

    topics = []
    pos = 0
    while pos + 21 <= len(stream):
        size, len2, _prev, _next, len1, kind = struct.unpack_from("<iiiiiB", stream, pos)
        if size <= 0:
            break
        rec = bytes(stream[pos: pos + size])
        raw2 = rec[len1:]
        text2 = expand(raw2) if len2 > len(raw2) else raw2
        segs = [s.decode("cp1252", "replace") for s in text2.split(b"\0")]
        parts = [s.strip() for s in segs if s.strip()]
        if kind == 2:
            topics.append({"title": parts[0] if parts else "", "paras": []})
        elif kind in (0x20, 0x23) and topics and parts:
            try:
                paras = layout(rec[21:len1], segs) if kind == 0x20 else None
            except (IndexError, struct.error, ValueError):
                paras = None
            topics[-1]["paras"] += paras if paras else [" ".join(parts)]
        pos += size

    site = ROOT / "orig" / "website" / "www.sunstorm.net" / "products" / "windows_value" / "deer_hunter" / "index.htm"
    out = ROOT / "orig" / "help" / "index.html"
    out.parent.mkdir(parents=True, exist_ok=True)
    body = []
    toc = []
    for i, t in enumerate(topics):
        if not t["title"] and not t["paras"]:
            continue
        title = t["title"] or f"Topic {i + 1}"
        toc.append(f'<li><a href="#t{i}">{html.escape(title)}</a></li>')
        body.append(f'<section id="t{i}"><h2>{html.escape(title)}</h2>')
        body += [f"<p>{html.escape(p)}</p>" for p in t["paras"] if p != t["title"]]
        body.append("</section>")
    link = (f'<p class="site"><a href="{Path("..", "website", site.relative_to(ROOT / "orig" / "website")).as_posix()}">'
            f"Old Sunstorm website (offline copy)</a></p>") if site.exists() else ""
    out.write_text(f"""<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><title>Deer Hunter help</title>
<style>
body {{ font: 16px/1.5 Georgia, serif; max-width: 46em; margin: 2em auto; padding: 0 1em; color: #222; background: #f6f1e7; }}
h1 {{ font-size: 1.8em; }} h2 {{ font-size: 1.25em; margin-top: 2em; border-bottom: 1px solid #c9bda4; }}
nav ul {{ columns: 2; }} a {{ color: #6b3e12; }} .site {{ font-size: .9em; }}
</style></head><body>
<h1>Deer Hunter help</h1>
{link}
<nav><ul>{''.join(toc)}</ul></nav>
{''.join(body)}
</body></html>
""", encoding="utf-8")
    print(f"{len(toc)} topics -> {out.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
