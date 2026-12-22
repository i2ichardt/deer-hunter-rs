"""Makes new art for the game with Grok Imagine (xAI), instead of upscaling the old art.

Each original picture is sent as a reference with a prompt asking for a new, detailed
version with the same subject, pose and framing on a flat magenta background. The
result is keyed back to transparency, fitted to the original's size (4x) and written
where the mod loads HD art:

    sprites   orig/sprites/<DLL>/<NAME>.png  ->  mods/packs/AI Redraw/<DLL>/hd/<NAME>.png
    pictures  orig/pictures/<FILE>/<ID>.png  ->  mods/packs/AI Redraw/pictures/<FILE>/<ID>.png
(another pack folder with --pack NAME; choose the pack in the game with F9)

Needs an xAI API key in the XAI_API_KEY environment variable (https://console.x.ai;
billed by xAI, not part of a Grok chat subscription). Usage:

    python tools/grok_art.py --list                 # what would be made, and the count
    python tools/grok_art.py DEER/STANDE01          # one sprite
    python tools/grok_art.py "MAP1/TREE*" "pictures/*"  # patterns; pictures = splash, menus, panoramas
    python tools/grok_art.py --all                  # everything (hundreds of calls)

Existing outputs are kept unless --force. Prompts can be tuned with --style.
Animation frames are made one at a time, so a walk cycle may not match frame to frame.
"""

import argparse
import base64
import fnmatch
import io
import json
import os
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path

from PIL import Image, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
API = os.environ.get("XAI_API_BASE", "https://api.x.ai/v1")
KEY_RGB = (255, 0, 255)
RATIOS = {"1:1": 1, "3:4": 3 / 4, "4:3": 4 / 3, "9:16": 9 / 16, "16:9": 16 / 9, "2:3": 2 / 3,
          "3:2": 3 / 2, "1:2": 1 / 2, "2:1": 2, "9:20": 9 / 20, "20:9": 20 / 9, "21:9": 21 / 9,
          "5:2": 5 / 2}
STYLE = ("photorealistic, natural light, sharp fine detail, North American woodland, "
         "late 1990s hunting game look but high definition")


def jobs(patterns, everything, pack):
    out = []
    for d in sorted((ROOT / "orig" / "sprites").glob("*")):
        for f in sorted(d.glob("*.png")):
            if f.name == "atlas.png":
                continue
            key = f"{d.name}/{f.stem}"
            out.append((key, f, pack / d.name / "hd" / f.name, True))
    for d in sorted((ROOT / "orig" / "pictures").glob("*")):
        for f in sorted(d.glob("*.png")):
            out.append((f"pictures/{d.name}/{f.stem}", f, pack / "pictures" / d.name / f.name, False))
    if everything:
        return out
    pats = [p if "/" in p else p + "/*" for p in patterns]
    pats += [p + "/*" for p in patterns if p.lower() == "pictures"]
    return [j for j in out if any(fnmatch.fnmatch(j[0].upper(), p.upper()) for p in pats)]


def pick_ratio(w, h):
    r = w / h
    return min(RATIOS, key=lambda k: abs(RATIOS[k] / r - 1) + abs(r / RATIOS[k] - 1))


def call(path, body):
    key = os.environ.get("XAI_API_KEY")
    if not key:
        sys.exit("Set XAI_API_KEY first (your xAI API key).")
    req = urllib.request.Request(API + path, data=json.dumps(body).encode(), method="POST",
                                 headers={"Authorization": f"Bearer {key}",
                                          "Content-Type": "application/json",
                                          "User-Agent": "dh-grok-art/1.0"})
    for attempt in range(4):
        try:
            with urllib.request.urlopen(req, timeout=300) as r:
                return json.load(r)
        except urllib.error.HTTPError as e:
            msg = e.read().decode(errors="replace")[:500]
            if e.code in (429, 500, 502, 503) and attempt < 3:
                time.sleep(5 * 2 ** attempt)
                continue
            raise RuntimeError(f"xAI API error {e.code}: {msg}")


def finish_sprite(img, orig):
    """Gives a 4x sprite the original's outline (so buttons, hit areas and hover
    highlights line up) and takes the magenta tint off its edges."""
    mask = orig.getchannel("A").resize(img.size, Image.LANCZOS)
    px, m = img.load(), mask.load()
    for y in range(img.height):
        for x in range(img.width):
            r, g, b, _ = px[x, y]
            k = min(r, b) - g
            if k > 0:  # magenta spill
                r, b = r - k, b - k
            px[x, y] = (r, g, b, m[x, y])
    return img


def mostly_opaque(orig):
    a = orig.getchannel("A")
    return sum(1 for v in a.getdata() if v < 128) < 0.03 * a.width * a.height


def make(name, src, dst, sprite, a):
    orig = Image.open(src).convert("RGBA")
    w, h = orig.size
    if sprite and mostly_opaque(orig):
        sprite = False  # a card or panel: repaint it whole, like a picture
    ratio = pick_ratio(w, h)
    rw = RATIOS[ratio]
    # Pad the reference to the output's aspect ratio so the framing lines up.
    if w / h < rw:
        cw, ch = round(h * rw), h
    else:
        cw, ch = w, round(w / rw)
    ox, oy = (cw - w) // 2, (ch - h) // 2
    # Sprites sit on magenta; pictures and cards on a blurred stretch of themselves, so
    # no black bars come back in the padding.
    ref = (Image.new("RGB", (cw, ch), KEY_RGB) if sprite
           else orig.convert("RGB").resize((cw, ch)).filter(ImageFilter.GaussianBlur(8)))
    ref.paste(orig, (ox, oy), orig if sprite else None)
    scale = max(1, 1024 // max(cw, ch))
    ref = ref.resize((cw * scale, ch * scale), Image.LANCZOS)
    buf = io.BytesIO()
    ref.save(buf, "PNG")
    if sprite:
        prompt = (f"Repaint <IMAGE_0> as a brand new high-resolution image: same subject, same pose, "
                  f"same size and position in the frame, same viewing angle. It is a game icon or button: keep the "
                  f"same object (an arrow stays a plain direction arrow, a bow stays the same bow), fill the same outline, "
                  f"and copy any lettering exactly, letter for letter, in the same place. {a.style}. "
                  f"Keep the background a perfectly flat solid magenta (#FF00FF) with no shadow, "
                  f"no ground and no other objects.")
    else:
        prompt = (f"Repaint <IMAGE_0> as a brand new high-resolution image with the same layout, "
                  f"composition, horizon line and placement of every element. {a.style}. Keep every frame, border, panel, "
                  f"button and lettering exactly where it is and the same shape, keep solid black areas solid black "
                  f"(the game draws into them), and do not add new objects or scenery.")
    body = {"model": a.model, "prompt": prompt, "n": 1, "aspect_ratio": ratio,
            "resolution": a.resolution, "response_format": "b64_json",
            "image": {"url": "data:image/png;base64," + base64.b64encode(buf.getvalue()).decode(),
                      "type": "image_url"}}
    data = call("/images/edits", body)
    img = Image.open(io.BytesIO(base64.b64decode(data["data"][0]["b64_json"]))).convert("RGBA")
    # Cut the padding back off, then size to 4x the original.
    sx, sy = img.width / cw, img.height / ch
    img = img.crop((round(ox * sx), round(oy * sy), round((ox + w) * sx), round((oy + h) * sy)))
    img = img.resize((w * 4, h * 4), Image.LANCZOS)
    if sprite:
        img = finish_sprite(img, orig)
    dst.parent.mkdir(parents=True, exist_ok=True)
    img.save(dst)
    ticks = data.get("usage", {}).get("cost_in_usd_ticks")
    cost = f", ${ticks / 1e10:.3f}" if ticks else ""
    print(f"{name}: {dst.relative_to(ROOT)} ({ratio}{cost})")
    return ticks or 0


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("targets", nargs="*", help='e.g. DEER/STANDE01, "MAP1/TREE*", DEER, textures')
    p.add_argument("--all", action="store_true")
    p.add_argument("--list", action="store_true")
    p.add_argument("--force", action="store_true")
    p.add_argument("--model", default=os.environ.get("GROK_IMAGE_MODEL", "grok-imagine-image-2.0"))
    p.add_argument("--resolution", default="1k", choices=["1k", "1.5k", "2k"])
    p.add_argument("--style", default=STYLE)
    p.add_argument("--skip", nargs="*", default=["pictures/DEERHUNT/161"],
                   help="patterns to leave out (default: the credits picture, which has photos of real people)")
    p.add_argument("--realpha", action="store_true",
                   help="redo the outline and edge clean-up of existing sprites (free, no API call)")
    p.add_argument("--pack", default="AI Redraw", help="texture pack folder under mods/packs (default AI Redraw)")
    a = p.parse_args()
    if (ROOT / "orig" / "pictures").exists() is False:
        print("Run tools/extract_pictures.py first to get the splash, menu and panorama pictures.")
    if not a.targets and not a.all:
        p.error("name what to make (or --all, or --list with a pattern)")
    todo = [j for j in jobs(a.targets, a.all, ROOT / "mods" / "packs" / a.pack) if (a.force or not j[2].exists() or a.list)
            and not any(fnmatch.fnmatch(j[0].upper(), s.upper()) for s in a.skip)]
    if a.realpha:
        for name, src, dst, sprite in jobs(a.targets, a.all, ROOT / "mods" / "packs" / a.pack):
            o = Image.open(src).convert("RGBA")
            if sprite and dst.exists() and not mostly_opaque(o):
                finish_sprite(Image.open(dst).convert("RGBA"), o).save(dst)
                print(f"{name}: outline redone")
        return
    if a.list:
        for j in todo:
            print(j[0])
        print(f"{len(todo)} pictures")
        return
    total = 0
    for name, src, dst, sprite in todo:
        try:
            total += make(name, src, dst, sprite, a)
        except Exception as e:
            print(f"{name}: {e}", file=sys.stderr)
    if total:
        print(f"total ${total / 1e10:.2f}")


if __name__ == "__main__":
    main()
