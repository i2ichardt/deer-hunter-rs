"""Makes the shotgun's four pictures (CTRLS/GUN1-4) from one AI video, so the gun, the
gloves and the light are the same in every frame.

    python tools/gun_video.py --make           # ask Grok for a video, then cut frames
    python tools/gun_video.py --frames 125,75,90,165 --extra GUN2=80,85   # cut again at these video frames
    python tools/gun_video.py --sheet          # print every 5th video frame on a sheet to pick from

1. --make puts the pack's GUN1 on chroma green (the gun along the bottom edge, room above
   it) and asks Grok Imagine (XAI_API_KEY) for a first-person video: hold, pump the
   fore-end back and forward, then lower the gun. Saved in <pack>/raw/video/GUN.mp4.
2. The chosen frames are keyed, cropped with ONE box (the gun does not jump between
   frames) and scaled to the HD size (4x the 134x124 sprite).
3. The front sight of each frame (the topmost solid pixel of the barrel) goes in
   <pack>/CTRLS/aim/GUNn.txt, so the game lines every frame's sight up on the aim point.
   The 8-bit frames get the new outline like the deer frames do.
"""

import argparse
import base64
import io
import os
import sys
from pathlib import Path

import numpy as np
from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parent))
from nanobanana_art import low_res  # noqa: E402
from video_walk import GREEN, grok_video, read_frames  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
HD = (536, 496)
PROMPT = ("First-person view looking straight down the barrel of a pump-action shotgun held in two gloved "
          "hands, exactly as in this picture. The camera is the shooter's eye and never moves. The shooter "
          "holds the gun steady for a moment, pulls the pump fore-end back and pushes it forward again "
          "(the hands slide along the gun), holds steady again, then slowly lowers the gun out of the bottom "
          "of the picture. The gun always points straight ahead, away from the viewer, never turning sideways. "
          "Plain flat chroma-key green background, no scenery, even lighting, locked camera, no cuts, no "
          "muzzle flash, no smoke.")


def start_picture(pack):
    g = Image.open(pack / "CTRLS" / "hd" / "GUN1.png").convert("RGBA")
    g = g.crop(g.getbbox())
    W, H = 1280, 960
    k = (H * 0.72) / g.height
    g = g.resize((round(g.width * k), round(g.height * k)), Image.LANCZOS)
    bg = Image.new("RGB", (W, H), GREEN)
    bg.paste(g, ((W - g.width) // 2, H - g.height), g)
    return bg


def key_green(a):
    """Chroma green to transparency for the gun. Unlike the deer key there is no edge
    erosion or speck clean-up: those wiped out the thin barrel end and the front bead.
    Green spill (in the vent holes, along the edges) is taken out of the colour."""
    a = a.astype(np.float32)
    r, g, b = a[..., 0], a[..., 1], a[..., 2]
    m = (g - np.maximum(r, b)) / np.maximum(g, 1)
    alpha = np.clip(1 - (m - 0.10) / 0.22, 0, 1)
    g2 = np.minimum(g, np.maximum(r, b))
    # Holes (vent slots) still showing some green: dark, as they are on the real gun.
    holes = (m > 0.06) & (alpha > 0)
    r, g2, b = [np.where(holes, c * 0.35, c) for c in (r, g2, b)]
    return Image.fromarray(np.dstack([r, g2, b, alpha * 255]).clip(0, 255).astype(np.uint8), "RGBA")


def sight(im):
    """The topmost solid pixel (the front sight): x is the middle of that row's solid run."""
    a = np.asarray(im.getchannel("A")) >= 160
    rows = np.where(a.any(axis=1))[0]
    if not len(rows):
        return None
    y = rows[0]
    band = a[y:y + 3].any(axis=0)
    xs = np.where(band)[0]
    return float(xs.mean()), float(y) + 0.5


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--pack", default="Nano Banana")
    ap.add_argument("--make", action="store_true")
    ap.add_argument("--model", default="grok-imagine-video")
    ap.add_argument("--seconds", type=int, default=8)
    ap.add_argument("--frames", help="video frame numbers for GUN1-4, comma separated")
    ap.add_argument("--sheet", action="store_true")
    ap.add_argument("--extra", action="append", default=[],
                    help="in-between pictures, e.g. GUN2=80,85: video frames shown by the mod after GUN2 "
                         "(moved so their front sight stays on GUN2's)")
    a = ap.parse_args()
    pack = ROOT / "mods" / "packs" / a.pack
    video = pack / "raw" / "video" / "GUN.mp4"
    if a.make:
        key = os.environ.get("XAI_API_KEY", "").strip().strip('"')
        if not key:
            sys.exit("Set XAI_API_KEY first.")
        bg = start_picture(pack)
        video.parent.mkdir(parents=True, exist_ok=True)
        bg.save(video.with_suffix(".start.png"))
        buf = io.BytesIO()
        bg.save(buf, "PNG")
        grok_video(key, a.model, buf.getvalue(), PROMPT, a.seconds, video)
    frames = read_frames(video)
    print(f"{len(frames)} video frames")
    if a.sheet or not a.frames:
        picks = list(range(0, len(frames), 5))
        th = [Image.fromarray(frames[i]).resize((256, 192)) for i in picks]
        cols = 8
        s = Image.new("RGB", (256 * cols, 212 * ((len(th) + cols - 1) // cols)), "white")
        from PIL import ImageDraw
        d = ImageDraw.Draw(s)
        for j, (i, t) in enumerate(zip(picks, th)):
            x, y = (j % cols) * 256, (j // cols) * 212
            s.paste(t, (x, y))
            d.text((x + 4, y + 194), str(i), fill="black")
        out = video.with_name("GUN_pick.png")
        s.save(out)
        print(f"sheet: {out}")
        if not a.frames:
            return
    idx = [int(v) for v in a.frames.split(",")]
    assert len(idx) == 4, "four frame numbers"
    extras = {}
    for e in a.extra:
        nm, v = e.split("=")
        extras[int(nm.upper().replace("GUN", ""))] = [int(x) for x in v.split(",")]
    keyed = [key_green(frames[i]) for i in idx]
    # One crop box for all: the union of the solid areas, widened to the sprite's shape,
    # bottom on the video's bottom edge (the gun leaves the picture there).
    boxes = [k.getchannel("A").point(lambda v: 255 if v >= 24 else 0).getbbox() for k in keyed]
    l = min(b[0] for b in boxes)
    t = min(b[1] for b in boxes)
    r = max(b[2] for b in boxes)
    vh = keyed[0].height
    # Room above the highest muzzle, so no frame's barrel end is cut off.
    t = max(0, t - round((vh - t) * 0.06))
    w, h = r - l, vh - t
    asp = HD[0] / HD[1]
    if w / h < asp:
        cx = (l + r) / 2
        w = h * asp
        l, r = cx - w / 2, cx + w / 2
    else:
        h = w / asp
        t = vh - h
    # Gun 1 goes in the HD picture where the old GUN1 art was (same height on screen).
    aim = pack / "CTRLS" / "aim"
    aim.mkdir(parents=True, exist_ok=True)
    sheet = Image.new("RGBA", (HD[0] * 4, HD[1]), GREEN + (255,))
    for n, k in enumerate(keyed, 1):
        im = k.crop((round(l), round(t), round(r), round(t + h))).resize(HD, Image.LANCZOS)
        name = f"GUN{n}"
        im.save(pack / "CTRLS" / "hd" / f"{name}.png")
        lo = low_res(im, ROOT / "orig" / "sprites" / "CTRLS" / f"{name}.png")
        if lo is not None:
            lo.save(pack / "CTRLS" / f"{name}.png", transparency=1)
        sp = sight(im)
        if sp and n < 4:
            (aim / f"{name}.txt").write_text(f"size={HD[0]},{HD[1]}\nreticle={sp[0]:.1f},{sp[1]:.1f}\n")
        elif n == 4:
            # The lowered gun: same move as frame 1, so it drops away from the aim point.
            (aim / f"{name}.txt").write_text((aim / "GUN1.txt").read_text())
        for old_b in (pack / "CTRLS" / "hd").glob(f"{name}_*.png"):
            old_b.unlink()
        for b, fi in enumerate(extras.get(n, []), 1):
            ex = key_green(frames[fi]).crop((round(l), round(t), round(r), round(t + h))).resize(HD, Image.LANCZOS)
            se = sight(ex)
            if sp and se:
                ex = ex.transform(HD, Image.AFFINE, (1, 0, se[0] - sp[0], 0, 1, se[1] - sp[1]), Image.BICUBIC)
            ex.save(pack / "CTRLS" / "hd" / f"{name}_{b}.png")
            print(f"  {name}_{b}: video frame {fi}, sight {se}")
        print(f"{name}: video frame {idx[n - 1]}, sight {sp}")
        sheet.paste(im, ((n - 1) * HD[0], 0), im)
    sheet.save(video.with_name("GUN_sheet.png"))
    print(f"sheet: {video.with_name('GUN_sheet.png')}")


if __name__ == "__main__":
    main()
