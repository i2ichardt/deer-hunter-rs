"""Makes new deer art with Nano Banana (Google Gemini image models), free of the old
outlines: a photorealistic deer in the same pose and facing the same way as each frame.

    python tools/nanobanana_art.py --hero                 # draw the reference deer first
    python tools/nanobanana_art.py DEER/STANDE01 WALKS07  # frames (names or patterns)
    python tools/nanobanana_art.py --all                  # every deer frame

Every frame is drawn from two pictures: the original frame (for the pose and the direction
the deer faces) and one "hero" deer (so every frame shows the same animal). The result is
keyed off its magenta background and fitted into the original frame: same frame size, feet
on the same line, about the same size. Written to:

    mods/packs/<PACK>/DEER/hd/<NAME>.png   4x art
    mods/packs/<PACK>/DEER/<NAME>.png      the 8-bit frame with the new outline, so the old
                                           pixels don't show around it and shots hit the
                                           new shape

Needs a Gemini API key in GEMINI_API_KEY (Google AI Studio, billed by Google). The model
is --model (default gemini-nano-banana-2.1). Existing outputs are kept unless --force.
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

import numpy as np
from PIL import Image, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
API = "https://generativelanguage.googleapis.com/v1beta/models"
STYLE = ("a photorealistic mature white-tailed deer buck with a symmetric 8-point rack, grey-brown "
         "late-autumn coat, white throat patch and white tail underside, natural soft daylight, "
         "sharp fine fur detail, like a wildlife photograph")
BG = (255, 0, 255)


def call(model, parts, ratio):
    key = os.environ.get("GEMINI_API_KEY", "").strip().strip('"')
    if not key:
        sys.exit("Set GEMINI_API_KEY first (your Gemini API key).")
    body = {"contents": [{"parts": parts}],
            "generationConfig": {"responseModalities": ["IMAGE"], "imageConfig": {"aspectRatio": ratio}}}
    req = urllib.request.Request(f"{API}/{model}:generateContent", data=json.dumps(body).encode(),
                                 method="POST", headers={"x-goog-api-key": key, "Content-Type": "application/json"})
    for attempt in range(4):
        try:
            with urllib.request.urlopen(req, timeout=300) as r:
                data = json.load(r)
            break
        except urllib.error.HTTPError as e:
            msg = e.read().decode(errors="replace")[:500]
            if e.code in (429, 500, 502, 503) and attempt < 3:
                time.sleep(5 * 2 ** attempt)
                continue
            raise RuntimeError(f"Gemini API error {e.code}: {msg}")
    for c in data.get("candidates", []):
        for p in c.get("content", {}).get("parts", []):
            inline = p.get("inlineData") or p.get("inline_data")
            if inline:
                img = Image.open(io.BytesIO(base64.b64decode(inline["data"]))).convert("RGB")
                return img, data.get("usageMetadata", {})
    raise RuntimeError("no image in the answer: " + json.dumps(data)[:400])


def png_part(img):
    buf = io.BytesIO()
    img.save(buf, "PNG")
    return {"inline_data": {"mime_type": "image/png", "data": base64.b64encode(buf.getvalue()).decode()}}


def reference(sprite, size=768):
    """The original frame, enlarged on magenta, centred in a square."""
    s = sprite.copy()
    k = size * 0.8 / max(s.size)
    s = s.resize((round(s.width * k), round(s.height * k)), Image.LANCZOS)
    ref = Image.new("RGB", (size, size), BG)
    ref.paste(s, ((size - s.width) // 2, (size - s.height) // 2), s)
    # Soften it: it is only a pose guide, and a sharp low-detail frame gets copied
    # pixel for pixel instead of redrawn.
    return ref.filter(ImageFilter.GaussianBlur(size / 256))


def key_out(img):
    """Magenta background to transparency, with the pink taken off the fur edges."""
    a = np.asarray(img).astype(np.float32)
    r, g, b = a[..., 0], a[..., 1], a[..., 2]
    # How magenta a pixel is: red and blue high, green low.
    m = np.clip((np.minimum(r, b) - g) / 255.0, 0, 1)
    alpha = np.clip(1.0 - (m - 0.25) / 0.45, 0, 1)
    k = np.maximum(np.minimum(r, b) - g, 0) * (1 - alpha * 0.0)
    r2, b2 = r - k * (1 - alpha) ** 0.5, b - k * (1 - alpha) ** 0.5
    # Remaining spill on partly see-through pixels.
    spill = np.maximum(np.minimum(r2, b2) - g, 0)
    r2, b2 = r2 - spill, b2 - spill
    out = np.dstack([r2, g, b2, alpha * 255]).clip(0, 255).astype(np.uint8)
    im = Image.fromarray(out, "RGBA")
    # Drop specks away from the deer.
    al = im.getchannel("A").filter(ImageFilter.MinFilter(3)).filter(ImageFilter.MaxFilter(3))
    im.putalpha(Image.fromarray(np.minimum(np.asarray(im.getchannel("A")), np.asarray(al.filter(ImageFilter.MaxFilter(5))))))
    return im


def bbox(alpha, thresh=128):
    ys, xs = np.nonzero(np.asarray(alpha) >= thresh)
    return xs.min(), ys.min(), xs.max() + 1, ys.max() + 1


def fit(art, orig, scale=4):
    """Places the new deer in the original frame (at 4x): feet on the same line, the same
    height, centred where the old deer was, kept inside the frame."""
    W, H = orig.width * scale, orig.height * scale
    ox0, oy0, ox1, oy1 = [v * scale for v in bbox(orig.getchannel("A"))]
    ax0, ay0, ax1, ay1 = bbox(art.getchannel("A"))
    deer = art.crop((ax0, ay0, ax1, ay1))
    k = min((oy1 - oy0) / deer.height, W / deer.width, H / deer.height)
    deer = deer.resize((max(1, round(deer.width * k)), max(1, round(deer.height * k))), Image.LANCZOS)
    cx = (ox0 + ox1) / 2
    x = round(min(max(cx - deer.width / 2, 0), W - deer.width))
    y = round(min(max(oy1 - deer.height, 0), H - deer.height))
    out = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    out.alpha_composite(deer, (x, y))
    return out


def low_res(hd, orig_path):
    """The 8-bit frame with the new outline: original palette, see-through (index 1) where
    the new art is, and the nearest palette colour of the new art inside it."""
    o = Image.open(orig_path)
    pal_img = o if o.mode == "P" else None
    small = hd.resize((hd.width // 4, hd.height // 4), Image.LANCZOS)
    a = np.asarray(small.getchannel("A"))
    if pal_img is None:
        return None
    pal = np.array(pal_img.getpalette()[:768]).reshape(-1, 3).astype(np.int32)
    rgb = np.asarray(small.convert("RGB")).astype(np.int32)
    usable = np.ones(len(pal), bool)
    usable[[0, 1]] = False  # 1 is the colour key; 0 is often black/special
    idx_list = np.nonzero(usable)[0]
    d = ((rgb[..., None, :] - pal[None, None, idx_list, :]) ** 2).sum(-1)
    idx = idx_list[d.argmin(-1)].astype(np.uint8)
    idx[a < 128] = 1
    out = Image.fromarray(idx, "P")
    out.putpalette(pal_img.getpalette())
    out.info["transparency"] = 1
    return out


def frames(patterns):
    allf = sorted(p.stem for p in (ROOT / "orig/sprites/DEER").glob("*.png") if p.stem not in ("atlas", "WIDE"))
    pats = [p.split("/")[-1].upper() for p in patterns]
    return [f for f in allf if any(fnmatch.fnmatch(f, p) for p in pats)] if pats else allf


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("targets", nargs="*")
    ap.add_argument("--all", action="store_true")
    ap.add_argument("--hero", action="store_true", help="draw the reference deer (from STANDE01)")
    ap.add_argument("--model", default="gemini-nano-banana-2.1")
    ap.add_argument("--pack", default="Nano Banana")
    ap.add_argument("--out", help="write here instead of the pack (for trials)")
    ap.add_argument("--force", action="store_true")
    a = ap.parse_args()
    pack = ROOT / "mods" / "packs" / a.pack
    work = Path(a.out) if a.out else pack / "DEER"
    hero_path = work / "hero.png" if a.out else pack / "hero.png"
    src = ROOT / "orig" / "sprites" / "DEER"

    if a.hero or not hero_path.exists():
        orig = Image.open(src / "STANDE01.png").convert("RGBA")
        prompt = (f"Draw {STYLE}. Use the attached old game sprite only for the pose and the direction: "
                  "the deer stands side-on facing right, exactly like the sprite. Whole deer visible from antler "
                  "tips to hooves, nothing cropped, centred. Background: perfectly flat solid magenta (#FF00FF), "
                  "no ground, no shadow, no other objects.")
        img, use = call(a.model, [{"text": prompt}, png_part(reference(orig))], "1:1")
        hero_path.parent.mkdir(parents=True, exist_ok=True)
        img.save(hero_path)
        print(f"hero: {hero_path} {use}")
    hero = Image.open(hero_path).convert("RGB")
    names = frames(a.targets) if (a.targets or a.all) else []
    for n in names:
        hd_out = (work / f"{n}_hd.png") if a.out else (pack / "DEER" / "hd" / f"{n}.png")
        if hd_out.exists() and not a.force:
            print(f"{n}: kept")
            continue
        orig = Image.open(src / f"{n}.png").convert("RGBA")
        if n == "STANDE01":
            # The hero is drawn in this pose.
            hd = fit(key_out(hero), orig)
            hd_out.parent.mkdir(parents=True, exist_ok=True)
            hd.save(hd_out)
            lo = low_res(hd, src / f"{n}.png")
            if lo is not None:
                lo.save((work / f"{n}_8bit.png") if a.out else (pack / "DEER" / f"{n}.png"), transparency=1)
            print(f"{n}: {hd_out} (the hero)")
            continue
        prompt = (f"Image 1 is a blurry low-detail frame from an old game showing a deer. Image 2 shows the deer to draw. "
                  f"Draw the deer from image 2 ({STYLE}) in exactly the pose of image 1 (use it only as a pose guide; do not copy its blur or texture): the same direction it faces "
                  f"and walks, the same camera angle, the same position of every leg, the same head and neck "
                  f"position. If image 1 shows the deer from the front or from behind, draw it from the front or "
                  f"from behind. Whole deer visible, nothing cropped, centred. Background: perfectly flat solid "
                  f"magenta (#FF00FF), no ground, no shadow, no other objects.")
        img, use = call(a.model, [{"text": prompt}, png_part(reference(orig)), png_part(hero)], "1:1")
        if a.out:
            img.save(work / f"{n}_raw.png")
        hd = fit(key_out(img), orig)
        hd_out.parent.mkdir(parents=True, exist_ok=True)
        hd.save(hd_out)
        lo = low_res(hd, src / f"{n}.png")
        if lo is not None:
            lo.save((work / f"{n}_8bit.png") if a.out else (pack / "DEER" / f"{n}.png"), transparency=1)
        print(f"{n}: {hd_out} {use.get('candidatesTokenCount')} out tokens")


if __name__ == "__main__":
    main()
