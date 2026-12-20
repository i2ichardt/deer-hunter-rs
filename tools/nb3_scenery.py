"""Scenery for the hunt maps with Nano Banana 3 (Gemini): panoramas, trees, bushes, rocks,
stumps, close-up trunks, overhead-map ground, target-range hits and the credits screen.
New art, not traced from the old outlines, made the same way as the Colorado set:

    python tools/nb3_scenery.py pano MAP1           # 360 panorama (two calls, joined seamlessly)
    python tools/nb3_scenery.py props MAP1 [NAMES]  # TREE01-05 BUSH01-03 ROCK01-02 STUMP01 FORG
    python tools/nb3_scenery.py ground MAP1         # overhead map ground (152 + hd/SMMAP)
    python tools/nb3_scenery.py range               # MAP4 ARROW1/2, SHOT1/2
    python tools/nb3_scenery.py credits             # DEERHUNT/161 (team screen)

Sprites keep their original box: hd/<NAME>.png is 4x with real alpha, and <NAME>.png is the
8-bit sprite rewritten to the new outline (index 1 = see-through), so hit-testing and
placement follow the new shape. Pictures are written at 4x (panoramas 10240x3200).

Output goes to --stage (a folder laid out like a pack); raw API pictures are kept in
<stage>/../raw so --rekey rebuilds without new calls. Needs GEMINI_API_KEY.
"""

import argparse
import json
import sys
import time
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont
from scipy import ndimage as nd

sys.path.insert(0, str(Path(__file__).resolve().parent))
import nanobanana_art as nb  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
ORIG = ROOT / "orig"
RATIOS = {"1:1": 1, "2:3": 2 / 3, "3:2": 3 / 2, "3:4": 3 / 4, "4:3": 4 / 3, "4:5": 4 / 5, "5:4": 5 / 4,
          "9:16": 9 / 16, "16:9": 16 / 9, "21:9": 21 / 9}
PROPS = ["TREE01", "TREE02", "TREE03", "TREE04", "TREE05", "BUSH01", "BUSH02", "BUSH03",
         "ROCK01", "ROCK02", "STUMP01", "FORG"]

MAPS = {
    "MAP1": dict(
        place="a snow-covered Indiana farm field in mid-winter, overcast sky, soft flat grey light",
        pano=("a wide snow-covered Indiana farm field in mid-winter under a soft overcast sky. At the horizon a "
              "distant treeline of bare leafless hardwoods (oak, maple, sycamore) with a few dark evergreens, "
              "grey-brown and hazy. Below the horizon only smooth wind-sculpted snow with faint drifts, a few "
              "dry grass stalks poking through, the snow texture larger and more detailed toward the bottom edge"),
        ground=("a snow-covered Indiana farm field in winter: mostly white snow with subtle blue-grey shading, wind "
                "drifts, faint tracks and a few patches where dry brown grass shows through"),
        base="snow",
        open=("TREE01", "TREE04", "BUSH01", "BUSH02", "BUSH03", "STUMP01"),
        what={
            "TREE01": "a tall bare leafless white oak in winter with a broad crown of fine twigs, a dusting of snow on the branches",
            "TREE02": "a young eastern white pine heavily laden with fresh snow",
            "TREE03": "a cluster of three tall eastern red cedars / white pines close together, dark green needles with snow on the boughs",
            "TREE04": "a small young pine sapling with clumps of snow on its sparse branches",
            "TREE05": "a big spruce completely covered in thick heavy snow",
            "BUSH01": "a small bare winter shrub of thin red-brown twigs",
            "BUSH02": "a wide low thicket of bare red-osier dogwood and dry brown stems in winter",
            "BUSH03": "a clump of tall dry winter cattails and reed grass, tan and brown",
            "ROCK01": "a rounded grey granite glacial boulder with a cap of snow on top",
            "ROCK02": "a smaller grey fieldstone boulder with a little snow on top",
            "STUMP01": "an old weathered broken tree stump with gnarled roots",
            "FORG": "two thick bare oak tree trunks seen very close up, filling the frame from the top edge to the bottom edge, rough grey bark with snow caught in the crevices",
        }),
    "MAP2": dict(
        place="an open alpine meadow in the Colorado Rocky Mountains in summer",
        ground=("the open alpine meadow (Colorado Rocky Mountains, summer, same grass colours and light): patches "
                "of taller and shorter grass, a few wildflower areas, subtle damp hollows, faint game trails"),
        base="grass", what={}),
    "MAP3": dict(
        place="an Arkansas Ozark mountains clearing in mid-autumn, clear afternoon light",
        pano=("a dry autumn grass field in the Arkansas Ozark mountains on a clear mid-autumn afternoon. At the "
              "horizon a dense edge of hardwood forest in full fall colour (golden hickory, orange and red maples, "
              "rusty oaks), with low hazy blue Ozark ridges just visible behind it. Below the horizon only open "
              "field of tan and golden-brown broom sedge and dry grass with a few darker patches, getting larger "
              "and more detailed toward the bottom edge"),
        ground=("a dry tan and golden-brown autumn grass field in the Arkansas Ozarks: broom sedge, darker patches "
                "of short grass, a few bare earth spots and faint game trails"),
        base="grass",
        what={
            "TREE01": "a tall slender shagbark hickory in fall colour, golden-yellow leaves, long bare lower trunk",
            "TREE02": "a big spreading white oak with a broad crown of rusty orange and golden autumn leaves, two main trunks",
            "TREE03": "a tall narrow sweetgum tree, leaves turning from green to yellow and red",
            "TREE04": "a young sugar maple with a rounded crown of bright golden-orange leaves",
            "TREE05": "a tall thin tulip poplar with a high golden-yellow crown and a long straight pale trunk",
            "BUSH01": "a low spreading sumac and blackberry thicket, green turning red",
            "BUSH02": "a round shrub of bright orange and red autumn leaves (sassafras)",
            "BUSH03": "a wide shrub of orange and scarlet autumn leaves (sumac)",
            "ROCK01": "a large tan sandstone boulder with moss, sitting in dry grass",
            "ROCK02": "a squarish weathered sandstone boulder with lichen, sitting in dry grass",
            "STUMP01": "an old grey weathered tree stump with splintered top and roots",
            "FORG": "a close-up of the edge of an autumn hardwood thicket: several trunks and leafy branches with golden and orange leaves, filling the frame from the top edge to the bottom edge",
        }),
    "MAP4": dict(
        place="a well-kept outdoor archery and rifle target range",
        pano=("an outdoor target range: a wide closely mown green lawn running to a forested hillside of mixed "
              "deciduous and evergreen trees in late summer, the hill rising up behind the treeline into the upper "
              "part of the picture under a pale sky. Below the treeline only even mown lawn, the grass texture "
              "larger and more detailed toward the bottom edge"),
        base="grass", what={}),
}


class Gen:
    def __init__(self, args):
        self.model, self.stage, self.raw = args.model, Path(args.stage), Path(args.stage).parent / "raw"
        self.rekey, self.force = args.rekey, args.force
        self.raw.mkdir(parents=True, exist_ok=True)
        self.log = self.raw.parent / "calls.jsonl"

    def draw(self, key, parts, ratio, size):
        """One picture from the API, kept in raw/<key>.png (reused unless --force)."""
        p = self.raw / f"{key}.png"
        if p.exists() and not self.force:
            return Image.open(p).convert("RGB")
        if self.rekey:
            raise SystemExit(f"--rekey: no raw picture {p}")
        t = time.time()
        img, use = nb.call(self.model, parts, ratio, size)
        img.save(p)
        with open(self.log, "a") as f:
            f.write(json.dumps({"key": key, "size": size, "ratio": ratio, "px": img.size, "s": round(time.time() - t),
                                "tokens": use.get("candidatesTokenCount")}) + "\n")
        print(f"  {key}: {img.size} in {time.time() - t:.0f}s", flush=True)
        return img

    def out(self, rel):
        p = self.stage / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        return p


# ---------------------------------------------------------------------------- panoramas

# Where the ground meets the bottom of the distant treeline in the original panoramas, in
# rows of a 3200-high picture. Trees and deer are placed against this line.
GROUND = {"MAP1": 1360, "MAP2": 1580, "MAP3": 1410, "MAP4": 1378}


def horizon(img, m):
    """Row of the ground line in img: the strongest dark-to-light step in the row brightness
    near where the original had it (dark treeline above, lit ground below)."""
    a = np.asarray(img.convert("L").resize((512, img.height * 512 // img.width))).astype(np.float32)
    rows = nd.gaussian_filter1d(a.mean(1), 1.5)
    h = len(rows)
    c = GROUND[m] * h / 3200
    lo, hi = int(c - h * 0.08), int(c + h * 0.08)
    d = np.diff(rows)
    return (lo + int(d[lo:hi].argmax()) + 1) * img.height / h


def pano(g, m, step):
    num = "129" if m == "MAP4" else "150"
    orig = Image.open(ORIG / f"pictures/{m}/{num}.png").convert("RGB")
    H = 3200
    W = H * orig.width // orig.height  # 10240
    A_W = round(H * 21 / 9)
    gap = W - A_W
    side = (A_W - gap) // 2
    desc = MAPS[m]["pano"]
    guide = orig.crop((0, 0, round(orig.height * 21 / 9), orig.height))
    prompt = (f"Image 1 is the layout of an old game's 360-degree hunting panorama. Repaint it as one photorealistic "
              f"wide landscape photograph of {desc}. Keep the layout exactly: the horizon (where the distant "
              f"trees meet the ground) at exactly the same height as in image 1, and the sky in the top part. No "
              f"trees, bushes, rocks, animals, people, fences, buildings or paths in front of the horizon (those are "
              f"added separately). Rich natural colours, sharp fine detail. No text, no frame.")
    a = g.draw(f"{m}_pano_a", [{"text": prompt}, nb.png_part(guide)], "21:9", g.size)
    a = a.resize((A_W, H), Image.LANCZOS)
    canvas = Image.new("RGB", (side * 2 + gap, H), (255, 0, 255))
    canvas.paste(a.crop((A_W - side, 0, A_W, H)), (0, 0))
    canvas.paste(a.crop((0, 0, side, H)), (side + gap, 0))
    small = canvas.resize((canvas.width * 2400 // H, 2400), Image.LANCZOS)
    prompt_b = ("Image 1 is a wide landscape photograph with a magenta strip in the middle. Fill the magenta strip so "
                "the picture becomes one seamless continuous photograph: continue the sky, the distant treeline and "
                "the ground from the left part into the right part, with the horizon at exactly the same height. "
                "Keep the left and right parts exactly as they are. Nothing in front of the horizon. No text.")
    b = g.draw(f"{m}_pano_b", [{"text": prompt_b}, nb.png_part(small)], "21:9", g.size)
    b = b.resize(canvas.size, Image.LANCZOS)
    aa, bb = np.asarray(a).astype(np.float32), np.asarray(b).astype(np.float32)
    # Match b's colours to a at both ends of the gap (per row, smoothed), then crossfade
    # where b meets a, so the wrap from the right edge back to the left edge is seamless.
    k = 160
    dl = nd.gaussian_filter1d(aa[:, A_W - k:A_W].mean(1) - bb[:, side - k:side].mean(1), 30, axis=0)
    dr = nd.gaussian_filter1d(aa[:, :k].mean(1) - bb[:, side + gap:side + gap + k].mean(1), 30, axis=0)
    t = np.clip((np.arange(bb.shape[1]) - side) / gap, 0, 1)[None, :, None]
    bb = bb + dl[:, None, :] * (1 - t) + dr[:, None, :] * t
    o = np.zeros((H, W, 3), np.float32)
    o[:, :A_W] = aa
    o[:, A_W:] = bb[:, side:side + gap]
    F = 320
    for i in range(F):
        t = (i + 1) / (F + 1)
        x = A_W - F + i
        o[:, x] = aa[:, x] * (1 - t) + bb[:, side - F + i] * t
        o[:, i] = bb[:, side + gap + i] * (1 - t) + aa[:, i] * t
    out = Image.fromarray(o.clip(0, 255).astype(np.uint8))
    # Put the ground line back exactly where the original had it (trees stand on it).
    want = GROUND[m] * H / 3200
    have = horizon(out, m)
    if abs(want - have) > 4:
        top = out.crop((0, 0, W, round(have))).resize((W, round(want)), Image.LANCZOS)
        bot = out.crop((0, round(have), W, H)).resize((W, H - round(want)), Image.LANCZOS)
        out = Image.new("RGB", (W, H))
        out.paste(top, (0, 0))
        out.paste(bot, (0, round(want)))
    print(f"  horizon: original {want:.0f}, new {have:.0f} (of {H})")
    out.save(g.out(f"pictures/{m}/{num}.png"))
    seam = np.abs(o[:, -1] - o[:, 0]).mean()
    print(f"  {m}/{num}: {out.size}, wrap seam diff {seam:.1f}")


# ---------------------------------------------------------------------------- sprites

def grade(im, pmean, pstd, k=0.25):
    """Pulls the object's colours part of the way toward the panorama's (same light, same haze)."""
    a = np.asarray(im).astype(np.float32)
    vis = a[..., 3] > 128
    px = a[..., :3][vis]
    mean, std = px.mean(0), px.std(0) + 1e-3
    a[..., :3] = (a[..., :3] - mean) / std * (std * (1 - k) + pstd * k) + mean * (1 - k) + pmean * k
    return Image.fromarray(a.clip(0, 255).astype(np.uint8), "RGBA")


def fill_holes(im):
    """Gaps inside the object made solid, and the outer edge pulled in a pixel (keying fringe)."""
    a = np.asarray(im).astype(np.float32)
    al = a[..., 3] / 255
    solid = nd.binary_fill_holes(al > 0.5)
    # Only small gaps: a big hole is real sky through the branches (and filling it from
    # far-away colours made black blobs).
    lab, n = nd.label(solid & (al <= 0.5))
    if n:
        sizes = nd.sum(np.ones_like(al), lab, range(1, n + 1))
        big = np.isin(lab, 1 + np.nonzero(sizes > (al > 0.5).sum() * 0.002)[0])
        solid &= ~big
    holes = solid & (al < 0.98)
    pre = np.dstack([nd.gaussian_filter(a[..., c] * al, 3) for c in range(3)])
    bleed = pre / np.maximum(nd.gaussian_filter(al, 3), 1e-4)[..., None]
    a[..., :3] = np.where(holes[..., None], bleed * (1 - al[..., None]) + a[..., :3] * al[..., None], a[..., :3])
    a[..., 3] = np.where(holes, 255, a[..., 3])
    edge = nd.grey_erosion(a[..., 3], size=3)
    a[..., 3] = np.minimum(a[..., 3], nd.uniform_filter(edge, 3))
    return Image.fromarray(a.clip(0, 255).astype(np.uint8), "RGBA")


def grass_base(im):
    """Grass blades cut into the base, so the panorama's grass shows through in front of it."""
    a = np.asarray(im).astype(np.float32)
    al = a[..., 3]
    ys, xs = np.nonzero(al > 128)
    y1, x0, x1 = ys.max() + 1, xs.min(), xs.max() + 1
    band = max(8, int((y1 - ys.min()) * 0.05))
    rng = np.random.default_rng(7)
    mask = np.ones_like(al)
    for _ in range(int((x1 - x0) * 0.6)):
        x, h, w = rng.integers(x0, x1), rng.integers(band // 3, band + 1), rng.integers(1, 4)
        lean = rng.uniform(-0.35, 0.35)
        for dy in range(h):
            xx = int(x + lean * dy)
            mask[y1 - 1 - dy, max(0, xx):min(al.shape[1], xx + w)] = 0
    a[..., 3] = al * mask
    return Image.fromarray(a.clip(0, 255).astype(np.uint8), "RGBA")


def write_sprite(g, m, n, hd):
    hd.save(g.out(f"{m}/hd/{n}.png"))
    lo = nb.low_res(hd, ORIG / f"sprites/{m}/{n}.png")
    if lo is not None:
        lo.save(g.out(f"{m}/{n}.png"), transparency=1)


def props(g, m, names):
    cfg = MAPS[m]
    num = "150"
    pano_p = g.stage / f"pictures/{m}/{num}.png"
    if not pano_p.exists():
        raise SystemExit(f"make the panorama first: {pano_p}")
    pan = Image.open(pano_p).convert("RGB")
    hz = horizon(pan, m)
    style = pan.crop((pan.width * 0.2, hz - pan.height * 0.25, pan.width * 0.6, hz + pan.height * 0.25)).resize((1200, 600))
    band = np.asarray(pan.crop((0, round(hz) - 200, pan.width, round(hz) + 200))).reshape(-1, 3).astype(np.float32)
    pmean, pstd = band.mean(0), band.std(0)
    for n in names:
        orig = Image.open(ORIG / f"sprites/{m}/{n}.png").convert("RGBA")
        w, h = orig.size
        ratio = min((k for k in RATIOS if k != "21:9"), key=lambda k: abs(np.log(RATIOS[k] / (w / h))))
        if n == "FORG":
            ground = ""
        elif cfg["base"] == "snow":
            ground = (" Show it from the ground up, its base at the bottom, sitting in a little snow; no wide patch "
                      "of ground and no shadow under it.")
        else:
            ground = (" Show it from the ground up, its base at the bottom; a few tall grass blades in front of the "
                      "base, but no patch of ground, no soil disc and no shadow under it.")
        prompt = (f"Draw {cfg['what'][n]}, as a photorealistic photograph matching image 2 ({cfg['place']}) exactly in "
                  f"light, colour grading and haze, so it looks like part of that same photo.{ground} Image 1 is only "
                  f"a rough guide to the kind of object and its framing; do not copy its shape or texture. The whole "
                  f"object is visible and centred, nothing cropped"
                  f"{' except the trunks running off the top and bottom edges' if n == 'FORG' else ''}. Background: "
                  f"perfectly flat solid magenta (#FF00FF), no sky, no shadow on the background, no other objects.")
        img = g.draw(f"{m}_{n}", [{"text": prompt}, nb.png_part(nb.reference(orig)), nb.png_part(style)], ratio, "2K")
        art = grade(nb.key_out(img), pmean, pstd, 0.2 if cfg["base"] == "snow" else 0.25)
        if n not in cfg.get("open", ()):  # bare twigs: the gaps are real
            art = fill_holes(art)
        if n == "FORG":
            a = art.crop(art.getchannel("A").getbbox())
            hd = a.resize((w * 4, h * 4), Image.LANCZOS)
        else:
            if cfg["base"] == "grass":
                art = grass_base(art)
            hd = nb.fit(art, orig)
        write_sprite(g, m, n, hd)
        print(f"  {m}/{n} {w}x{h} ({ratio})", flush=True)


def ground(g, m):
    cfg = MAPS[m]
    orig = Image.open(ORIG / f"pictures/{m}/152.png").convert("RGB").resize((1024, 1024), Image.LANCZOS)
    orig = orig.filter(ImageFilter.GaussianBlur(6))
    pano_p = g.stage / f"pictures/{m}/150.png"
    if not pano_p.exists():
        pano_p = Path(g.args_pack) / f"pictures/{m}/150.png"
    pan = Image.open(pano_p).convert("RGB")
    hz = horizon(pan, m)
    style = pan.crop((pan.width * 0.2, hz - 300, pan.width * 0.6, pan.height)).resize((1100, 500))
    prompt = (f"Draw a straight-down aerial satellite photograph, seen from about 300 m up, of {cfg['ground']}. "
              f"Image 2 shows the same place from the ground (match its colours and light). Image 1 is only a rough "
              f"guide to where the ground is lighter and darker. No trees, no bushes, no rocks, no buildings, roads, "
              f"water, text or grid: the trees are drawn on top separately. Fill the whole square edge to edge.")
    img = g.draw(f"{m}_ground", [{"text": prompt}, nb.png_part(orig), nb.png_part(style)], "1:1", "2K")
    gr = img.resize((1200, 1200), Image.LANCZOS)
    gr.save(g.out(f"pictures/{m}/152.png"))
    gr.save(g.out(f"{m}/hd/SMMAP.png"))
    print(f"  {m} ground 1200x1200")


RANGE = {
    "ARROW1": "a hunting arrow (carbon shaft, three white and red feather vanes, nock at the end) stuck into a "
              "target, seen from behind and slightly to the side, the shaft going away from the viewer, the point "
              "hidden in the target",
    "ARROW2": "a hunting arrow (carbon shaft, white and red fletching) stuck at an angle into a target, seen from "
              "the side, the point buried",
    "SHOT1": "a single small ragged bullet hole torn through, dark in the middle, with frayed edges, seen straight on",
    "SHOT2": "a single small ragged bullet hole through tightly packed straw, dark in the middle, seen straight on",
}


def range_sprites(g):
    tgt = Image.open(ORIG / "sprites/MAP4/TARGET1.png").convert("RGBA")
    for n, what in RANGE.items():
        orig = Image.open(ORIG / f"sprites/MAP4/{n}.png").convert("RGBA")
        w, h = orig.size
        ratio = min((k for k in RATIOS if k != "21:9"), key=lambda k: abs(np.log(RATIOS[k] / (w / h))))
        prompt = (f"Draw {what}, photorealistic, sharp, even daylight. Image 1 is an old tiny game sprite of it, only "
                  f"a guide to the kind of object, framing and angle"
                  f"{'; image 2 shows the archery target it is in' if n.startswith('SHOT') else ''}. "
                  f"Only the object itself{' (just the arrow shaft and fletching sticking out, NO target, no straw, no paper)' if n.startswith('ARROW') else ''}{'' if n.startswith('ARROW') else ' (the hole and a little of the material right around it)'}"
                  f", centred and filling the picture, nothing cropped. Background: perfectly flat solid magenta "
                  f"(#FF00FF), no shadow, no other objects.")
        parts = [{"text": prompt}, nb.png_part(nb.reference(orig))]
        if n.startswith("SHOT"):
            parts.append(nb.png_part(tgt.convert("RGB")))
        img = g.draw(f"MAP4_{n}", parts, ratio, "1K")
        art = nb.key_out(img)
        if n.startswith("SHOT"):
            # Fade the hole's surround out softly so it sits on whatever it hit.
            a = np.asarray(art).astype(np.float32)
            yy, xx = np.mgrid[:a.shape[0], :a.shape[1]]
            bb = art.getchannel("A").getbbox()
            cx, cy = (bb[0] + bb[2]) / 2, (bb[1] + bb[3]) / 2
            r = np.hypot((xx - cx) / ((bb[2] - bb[0]) / 2), (yy - cy) / ((bb[3] - bb[1]) / 2))
            a[..., 3] *= np.clip((1.0 - r) / 0.35, 0, 1)
            art = Image.fromarray(a.clip(0, 255).astype(np.uint8), "RGBA")
        # Fill the original box like the old sprite did (these are placed by their box).
        ob = orig.getchannel("A").getbbox()
        ab = art.getchannel("A").getbbox()
        piece = art.crop(ab)
        bw, bh = (ob[2] - ob[0]) * 4, (ob[3] - ob[1]) * 4
        k = min(bw / piece.width, bh / piece.height)
        piece = piece.resize((max(1, round(piece.width * k)), max(1, round(piece.height * k))), Image.LANCZOS)
        hd = Image.new("RGBA", (w * 4, h * 4))
        hd.alpha_composite(piece, (ob[0] * 4 + (bw - piece.width) // 2, ob[1] * 4 + (bh - piece.height) // 2))
        write_sprite(g, "MAP4", n, hd)
        print(f"  MAP4/{n} {w}x{h}")


# ---------------------------------------------------------------------------- credits

CREDITS = [  # (centre x, top y, lines) in the 640x480 original
    (320, 60, ["Deer Hunter", "Development Team"]),
    (134, 211, ["Mike Root", "Project Manager", "Lead Programmer"]),
    (322, 331, ["Anthony Campiti", "Producer"]),
    (518, 210, ["Jim Boer", "Programmer", "Art & Sound Processing", "Voice of the 'hunter'"]),
    (134, 435, ["Nate Terpstra", "Programmer", "Graphics Engine"]),
    (513, 430, ["Mike Buck", "Artwork &", "more Artwork"]),
]
# Portrait photos (ellipses in the original) put back unchanged over the new plaques.
FACES = [(102, 75, 165, 148), (290, 190, 352, 260), (480, 72, 546, 140), (100, 300, 165, 372)]


def credits(g):
    orig = Image.open(ORIG / "pictures/DEERHUNT/161.png").convert("RGB")
    W, H = 2560, 1920
    prompt = ("Image 1 is an old game's credits screen. Redraw it as a rich, photorealistic version with the exact "
              "same layout: a wall of dark polished walnut wood with beautiful figured grain, and on it the same "
              "trophy plaques in the same places and sizes, each a polished wooden shield with a real white-tailed "
              "deer antler rack mounted above it, and the deer head mount at the bottom right. Keep the four "
              "portrait photos in the plaques where they are. Remove ALL text and lettering (it is added "
              "afterwards): the areas under the plaques and the title area must be plain wood.")
    img = g.draw("DEERHUNT_161", [{"text": prompt}, nb.png_part(orig.resize((1280, 960), Image.LANCZOS))], "4:3", "4K")
    out = img.resize((W, H), Image.LANCZOS).convert("RGBA")
    # The real photos of the team, enlarged, over whatever the model drew in the plaques.
    big = orig.resize((W, H), Image.LANCZOS)
    for x0, y0, x1, y1 in FACES:
        m = Image.new("L", (W, H))
        ImageDraw.Draw(m).ellipse((x0 * 4, y0 * 4, x1 * 4, y1 * 4), fill=255)
        m = m.filter(ImageFilter.GaussianBlur(10))
        out.paste(big, (0, 0), m)
    d = ImageDraw.Draw(out)
    for cx, y, lines in CREDITS:
        title = y == 60
        size = 64 if title else 44
        font = ImageFont.truetype("C:/Windows/Fonts/arialbd.ttf", size)
        for i, line in enumerate(lines):
            yy = y * 4 + i * (size * 1.12)
            tw = d.textlength(line, font=font)
            x = cx * 4 - tw / 2
            d.text((x + 4, yy + 4), line, font=font, fill=(25, 12, 4, 220))
            d.text((x, yy), line, font=font, fill=(236, 214, 170, 255))
    v = Image.new("RGBA", (H, 60))
    ImageDraw.Draw(v).text((0, 0), "Version 1.0a", font=ImageFont.truetype("C:/Windows/Fonts/arialbd.ttf", 44),
                           fill=(236, 214, 170, 255))
    v = v.rotate(90, expand=True)
    out.alpha_composite(v, (W - 70, 0))
    out.convert("RGB").save(g.out("pictures/DEERHUNT/161.png"))
    print("  DEERHUNT/161 2560x1920")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("what", choices=["pano", "props", "ground", "range", "credits"])
    ap.add_argument("map", nargs="?")
    ap.add_argument("names", nargs="*")
    ap.add_argument("--model", default="gemini-nano-banana-3")
    ap.add_argument("--size", default="8K", help="panorama picture size asked for (4K or 8K)")
    ap.add_argument("--stage", required=True, help="output folder, laid out like a pack")
    ap.add_argument("--pack", default="", help="installed pack (ground maps fall back to its panorama)")
    ap.add_argument("--force", action="store_true", help="ask the API again even if a raw picture exists")
    ap.add_argument("--rekey", action="store_true", help="only rebuild from raw pictures")
    args = ap.parse_args()
    g = Gen(args)
    g.size = args.size
    g.args_pack = args.pack
    if args.what == "pano":
        pano(g, args.map, None)
    elif args.what == "props":
        props(g, args.map, [n.upper() for n in args.names] or PROPS)
    elif args.what == "ground":
        ground(g, args.map)
    elif args.what == "range":
        range_sprites(g)
    else:
        credits(g)


if __name__ == "__main__":
    main()
