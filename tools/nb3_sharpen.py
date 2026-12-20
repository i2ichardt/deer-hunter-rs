"""Makes a soft 360 panorama crisp with Nano Banana 3, piece by piece.

The panoramas from nb3_scenery.py come from one 8K call that is soft where the game shows
it biggest (the foreground). This redraws the panorama in square pieces at 4K (each about
3200x3200 of the 10240x3200 picture, so nothing is enlarged), each guided by that piece of
the old panorama so the layout, horizon and wrap stay where they were, then crossfades the
overlaps (the last piece wraps round to the first).

    python tools/nb3_sharpen.py MAP3 --pano <pictures/MAP3/150.png> --out <new.png> [--raw DIR]

Needs GEMINI_API_KEY. Raw pictures are kept in --raw and reused unless --force.
"""

import argparse
import json
import sys
import time
from pathlib import Path

import numpy as np
from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parent))
import nanobanana_art as nb  # noqa: E402

WHAT = {
    "MAP3": ("a dry autumn grass field in the Arkansas Ozark mountains on a clear mid-autumn afternoon, a dense "
             "hardwood forest edge in fall colour at the horizon",
             "sharp individual blades and seed heads of dry golden and tan broom sedge grass, crisp and in focus"),
    "MAP1": ("a snow-covered Indiana farm field in winter with a bare treeline at the horizon",
             "sharp crisp snow texture with fine drifts and a few dry grass stalks"),
    "MAP4": ("an outdoor target range lawn with a forested hillside behind it",
             "sharp individual blades of closely mown green grass"),
}


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("map")
    ap.add_argument("--pano", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--raw", default="")
    ap.add_argument("--model", default="gemini-nano-banana-3")
    ap.add_argument("--pieces", type=int, default=4)
    ap.add_argument("--force", action="store_true")
    ap.add_argument("--ground", type=int, default=0,
                    help="redraw only the field: rows from this one down are new (the sky and treeline are kept)")
    a = ap.parse_args()
    scene, fg = WHAT[a.map]
    old = Image.open(a.pano).convert("RGB")
    W, H = old.size
    raw = Path(a.raw) if a.raw else Path(a.out).parent / "raw"
    raw.mkdir(parents=True, exist_ok=True)
    n = a.pieces
    step = W // n
    side = H  # square pieces
    ov = (side - step) // 2
    oa = np.asarray(old)
    acc = np.zeros((H, W, 3), np.float64)
    wsum = np.zeros((H, W), np.float64)
    for i in range(n):
        x0 = i * step - ov
        cols = [(x0 + c) % W for c in range(side)]
        guide = Image.fromarray(oa[:, cols])
        p = raw / f"{a.map}_{'ground' if a.ground else 'sharp'}_{i}.png"
        if a.ground:
            # Only the sky and treeline are kept as the guide; the field below is new.
            gimg = np.asarray(guide).copy()
            gimg[a.ground:] = (255, 0, 255)
            send = Image.fromarray(gimg)
        else:
            send = guide
        if p.exists() and not a.force:
            img = Image.open(p).convert("RGB")
        elif a.ground:
            prompt = (f"Image 1 is a photograph of {scene}, with the lower part (the open field in front of the trees) "
                      f"missing and filled with magenta. Fill the magenta part with the open field, photographed from "
                      f"standing height with a sharp lens: {fg}, the grass larger and more detailed toward the bottom "
                      f"edge, everything in sharp focus, no blur, no smearing, no painterly look, no bare dirt patches. "
                      f"Keep the top part exactly as it is. No trees, bushes, rocks, animals, people or paths in the field. "
                      f"No text.")
        else:
            prompt = (f"Image 1 is a soft, slightly blurry photograph of {scene}. Redraw it as the same photograph taken "
                      f"with a much sharper lens: keep everything exactly where it is (the horizon and the treeline at "
                      f"the same height, the same trees, colours and light), only add fine crisp detail. In the lower "
                      f"part, {fg}; no smearing, no painterly brush strokes. No new objects, no people, no text.")
        if not p.exists() or a.force:
            t = time.time()
            img, use = nb.call(a.model, [{"text": prompt}, nb.png_part(send.resize((2048, 2048), Image.LANCZOS))], "1:1", "4K")
            img.save(p)
            with open(raw.parent / "calls.jsonl", "a") as f:
                f.write(json.dumps({"key": p.stem, "size": "4K", "ratio": "1:1", "px": img.size, "s": round(time.time() - t),
                                    "tokens": use.get("candidatesTokenCount")}) + "\n")
            print(f"  piece {i}: {img.size} in {time.time() - t:.0f}s", flush=True)
        piece = np.asarray(img.resize((side, H), Image.LANCZOS)).astype(np.float64)
        # Keep the old colours (per row band) so the pieces agree with each other.
        g = np.asarray(guide).astype(np.float64)
        from scipy import ndimage as nd
        d = nd.gaussian_filter(g, (60, 60, 0)) - nd.gaussian_filter(piece, (60, 60, 0))
        piece = piece + d
        # Weight: 1 in the middle, fading to 0 over the overlaps.
        w = np.ones(side)
        ramp = np.linspace(0, 1, 2 * ov + 2)[1:-1]
        w[:2 * ov] = ramp
        w[-2 * ov:] = ramp[::-1]
        for c in range(side):
            acc[:, cols[c]] += piece[:, c] * w[c]
            wsum[:, cols[c]] += w[c]
    out = acc / np.maximum(wsum, 1e-6)[..., None]
    if a.ground:
        # The old sky and treeline exactly, the new field below, feathered over 48 rows.
        t = np.clip((np.arange(H) - (a.ground - 24)) / 48, 0, 1)[:, None, None]
        out = oa * (1 - t) + out * t
    out = out.clip(0, 255).astype(np.uint8)
    Image.fromarray(out).save(a.out)
    print(f"  {a.out}: {W}x{H}, wrap seam diff {np.abs(out[:, -1].astype(int) - out[:, 0]).mean():.1f}")


if __name__ == "__main__":
    main()
