"""Extracts the game's full pictures (splash, menu backgrounds, hunt panoramas, ground)
from DEERHUNT.EXE and the art DLLs.

    python tools/extract_pictures.py

Writes orig/pictures/<FILE>/<ID>.png (private, like all extracted art) and
mods/pictures/index.txt, which tells the mod which picture is which. Put new art for a
picture at mods/pictures/<FILE>/<ID>.png (any size; it is stretched over the picture)
and it shows at -Scale 2 and up.
"""

import io
import struct
from pathlib import Path

import pefile
from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
GAME = ROOT / "orig" / "game"
FILES = ["DEERHUNT.EXE", "MAP1.DLL", "MAP2.DLL", "MAP3.DLL", "MAP4.DLL", "CTRLS.DLL", "DEER.DLL"]


def fnv(data: bytes) -> int:
    # Same hash the mod uses for a surface's 8-bit pixels (fake.rs texture_hd).
    h = 0xCBF29CE484222325
    for b in data:
        h = ((h ^ b) * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return h


def main():
    lines = []
    for f in FILES:
        pe = pefile.PE(str(GAME / f))
        stem = f.split(".")[0]
        for t in getattr(pe, "DIRECTORY_ENTRY_RESOURCE", None).entries:
            if t.id != 2:  # RT_BITMAP
                continue
            for e in t.directory.entries:
                d = e.directory.entries[0].data.struct
                raw = pe.get_data(d.OffsetToData, d.Size)
                hs, = struct.unpack_from("<I", raw, 0)
                bpp, = struct.unpack_from("<H", raw, 14)
                used, = struct.unpack_from("<I", raw, 32)
                ncol = used or (1 << bpp if bpp <= 8 else 0)
                bmp = b"BM" + struct.pack("<IHHI", 14 + len(raw), 0, 0, 14 + hs + ncol * 4) + raw
                im = Image.open(io.BytesIO(bmp))
                if im.width < 64 or im.height < 64:
                    continue  # tiny MFC toolbar bits
                out = ROOT / "orig" / "pictures" / stem / f"{e.id}.png"
                out.parent.mkdir(parents=True, exist_ok=True)
                im.save(out)
                key = f"{im.width}x{im.height}_{fnv(im.tobytes()):016x}" if im.mode == "P" else ""
                lines.append(f"{key} {stem}/{e.id}")
                print(f"{stem}/{e.id}: {im.width}x{im.height}")
    idx = ROOT / "mods" / "pictures" / "index.txt"
    idx.parent.mkdir(parents=True, exist_ok=True)
    idx.write_text("\n".join(l for l in lines if not l.startswith(" ")) + "\n")
    print(f"{len(lines)} pictures; index at {idx.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
