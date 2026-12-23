"""One matching set of art for the main menu and the hunting options, three pictures a button.

Everything is cut from one picture of a wooden sign button (the pack's hd/SNH2.png), so wood,
brass and screws are the same everywhere, and all words are typed with one font. The three
small objects and the brass buck come from icons.py (Blender).

    python tools/menu-art/menu_art.py --pack OLD_PACK --icons raw --out NEW_FILES [--game orig]

writes a folder laid out like a pack: CTRLS/hd (4x art), CTRLS (outlines) and pictures/DEERHUNT.
Normal: plain. Mouse over: lighter wood, red edge. Pressed or chosen: pushed in, orange words.
"""
import argparse
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageEnhance, ImageFilter, ImageFont

L = Image.LANCZOS
FONT = "C:/Windows/Fonts/NotoSerif-Bold.ttf"
CREAM, WHITE, HOT = (243, 229, 200), (255, 248, 232), (255, 128, 62)
RED = (232, 62, 34)
Q = 8  # pixels drawn per game pixel; saved at 4


def smooth(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


class Wood:
    """The sign button taken apart: bare wood, brass edge, screw."""

    def __init__(self, sign):
        s = sign.convert("RGB").resize((1800, 504), L)
        self.sign = s
        # The wood above and below the words, joined with a soft seam.
        a, b = (np.asarray(s.crop((125, y, 1675, y + 145))).astype(float) for y in (40, 320))
        t = smooth(0, 24, np.arange(24))[:, None, None]
        w = np.vstack([a[:-24], a[-24:] * (1 - t) + b[:24] * t, b[24:]])
        # The strips were lit from above: take the slow change of light out.
        slow = np.asarray(Image.fromarray(w.astype(np.uint8)).filter(ImageFilter.GaussianBlur(60))).astype(float)
        self.wood = Image.fromarray(np.clip(w / slow * slow.mean((0, 1)), 0, 255).astype(np.uint8))
        d = Image.new("L", (60, 60), 0)
        ImageDraw.Draw(d).ellipse((5, 5, 54, 54), fill=255)
        self.screw = s.crop((45, 43, 105, 103)).convert("RGBA")
        self.screw.putalpha(d.filter(ImageFilter.GaussianBlur(1.2)))

    def grain(self, w, h, f, seed=0, upright=False):
        """Bare wood, f output pixels to a pixel of the sign; mirrored where it runs out."""
        if upright:
            return self.grain(h, w, f, seed).transpose(Image.ROTATE_90)
        t = self.wood.resize((max(1, round(self.wood.width * f)), max(1, round(self.wood.height * f))), L)
        out = Image.new("RGB", (w, h))
        ox, oy = seed * 397 % max(1, t.width - w + 1), seed * 61 % t.height
        for j, y in enumerate(range(-oy, h, t.height)):
            for i, x in enumerate(range(-ox, w, t.width)):
                k = t.transpose(Image.FLIP_TOP_BOTTOM) if j % 2 else t
                out.paste(k.transpose(Image.FLIP_LEFT_RIGHT) if i % 2 else k, (x, y))
        return out

    def plank(self, w, h, edge, screws=True, seed=0, light=1.0):
        """A board of any size with the sign's brass edge, `edge` pixels wide."""
        f = edge / 30
        s = self.sign.resize((round(1800 * f), round(504 * f)), L)
        c = max(3, round(48 * f))
        out = ImageEnhance.Brightness(self.grain(w, h, max(f, .30), seed)).enhance(light)
        mid = lambda box, size: s.crop(box).resize(size, L)
        SW, SH = s.size
        x0, x1 = round(150 * f), round(1650 * f)
        y0, y1 = round(130 * f), round(370 * f)
        # Only the brass and the dark line beside it, faded into the wood.
        frame = Image.new("RGB", (w, h))
        frame.paste(mid((x0, 0, x1, c), (w, c)), (0, 0))
        frame.paste(mid((x0, SH - c, x1, SH), (w, c)), (0, h - c))
        frame.paste(mid((0, y0, c, y1), (c, h - 2 * c)), (0, c))
        frame.paste(mid((SW - c, y0, SW, y1), (c, h - 2 * c)), (w - c, c))
        for sx, dx in ((0, 0), (SW - c, w - c)):
            for sy, dy in ((0, 0), (SH - c, h - c)):
                frame.paste(s.crop((sx, sy, sx + c, sy + c)), (dx, dy))
        yy, xx = np.mgrid[0:h, 0:w]
        d = np.minimum(np.minimum(xx, w - 1 - xx), np.minimum(yy, h - 1 - yy)) / f
        out.paste(frame, (0, 0), Image.fromarray((255 * (1 - smooth(33, 47, d))).astype(np.uint8)))
        if screws:
            self.screws(out, round(75 * f), f)
        return out

    def screws(self, im, at, f, box=None):
        x0, y0, x1, y1 = box or (0, 0, *im.size)
        n = max(4, round(60 * f))
        s = self.screw.resize((n, n), L)
        for x in (x0 + at, x1 - at):
            for y in (y0 + at, y1 - at):
                im.paste(s, (x - n // 2, y - n // 2), s)


def text_size(lines, width, height, gap=1.12):
    for px in range(200, 5, -1):
        f = ImageFont.truetype(FONT, px)
        if max(f.getlength(t) for t in lines) <= width and px * .74 + px * gap * (len(lines) - 1) <= height:
            return px
    return 6


def write(im, lines, px, centre, colour, gap=1.12):
    """Words with a dark rim and a small shadow, centred on their capital letters."""
    f = ImageFont.truetype(FONT, px)
    cap = -f.getbbox("H", anchor="ls")[1]
    step = px * gap
    y = centre[1] + cap / 2 - step * (len(lines) - 1) / 2
    lay, sh = Image.new("RGBA", im.size), Image.new("L", im.size)
    d, ds = ImageDraw.Draw(lay), ImageDraw.Draw(sh)
    rim = max(1, round(px * .07))
    for i, t in enumerate(lines):
        at = (centre[0], y + i * step)
        ds.text((at[0], at[1] + rim * 1.5), t, font=f, anchor="ms", fill=230, stroke_width=rim)
        d.text(at, t, font=f, anchor="ms", fill=(*colour, 255), stroke_width=rim, stroke_fill=(38, 20, 10, 255))
    im.paste((12, 6, 3), (0, 0), sh.filter(ImageFilter.GaussianBlur(rim * 1.2)))
    im.paste(lay.convert("RGB"), (0, 0), lay.getchannel("A"))


def edge_light(im, colour, width, strength):
    w, h = im.size
    yy, xx = np.mgrid[0:h, 0:w]
    d = np.minimum(np.minimum(xx, w - 1 - xx), np.minimum(yy, h - 1 - yy))
    a = np.asarray(im).astype(float) / 255
    g = (np.exp(-(d / width) ** 1.6) * strength)[..., None] * np.array(colour) / 255
    return Image.fromarray(((1 - (1 - a) * (1 - np.clip(g, 0, 1))) * 255).astype(np.uint8))


def button(wood, w, h, edge, content, state, screws=True, seed=0):
    """content(picture, shift, state) draws the words and the object."""
    q = lambda v: round(v * Q)
    W, H = q(w), q(h)
    im = wood.plank(W, H, q(edge), screws, seed, {"n": 1.0, "h": 1.42, "p": .62}[state])
    if state == "p":
        # Pushed in: shadow from the top and left edge falls on the wood.
        yy, xx = np.mgrid[0:H, 0:W]
        e = q(edge)
        dark = 1 - .62 * np.exp(-np.clip(np.minimum(yy - e, (xx - e) * 1.3), 0, None) / (Q * 2.2))
        inside = (xx >= e) & (yy >= e) & (xx < W - e) & (yy < H - e)
        a = np.asarray(im).astype(float)
        a *= np.where(inside, dark, .80)[..., None]
        im = Image.fromarray(a.astype(np.uint8))
    content(im, q(.9) if state == "p" else 0, state)
    if state != "n":
        im = edge_light(im, RED, q(edge * (1.25 if state == "h" else 1.0)), .95 if state == "h" else .60)
    return im


INK = {"n": CREAM, "h": WHITE, "p": HOT}


def cut(im, box=None):
    im = im.convert("RGBA")
    im = im.crop(box) if box else im
    return im.crop(im.getchannel("A").point(lambda v: 255 * (v > 40)).getbbox())


def fit(im, w, h):
    k = min(w / im.width, h / im.height)
    return im.resize((max(1, round(im.width * k)), max(1, round(im.height * k))), L)


def top_part(im, share):
    return cut(im, (0, 0, im.width, round(im.height * share)))


def curve(im, gamma, sat=1.0, gain=1.0):
    a = im.getchannel("A")
    x = (np.asarray(im.convert("RGB")) / 255.0) ** gamma * gain
    o = ImageEnhance.Color(Image.fromarray((x.clip(0, 1) * 255).astype(np.uint8))).enhance(sat).convert("RGBA")
    o.putalpha(a)
    return o


def place(im, obj, cx, cy, state="n", glow=.34):
    """An object on the wood: a soft light behind it so dark things stand out, and a shadow."""
    x, y = round(cx - obj.width / 2), round(cy - obj.height / 2)
    a = Image.new("L", im.size)
    a.paste(obj.getchannel("A"), (x, y))
    lit = {"n": glow, "h": glow * 1.5, "p": glow * 1.7}[state]
    col = (255, 150, 80) if state == "p" else (255, 214, 160)
    halo = a.filter(ImageFilter.GaussianBlur(Q * 2.6)).point(lambda v: min(255, int(v * 1.6 * lit)))
    im.paste(col, (0, 0), halo)
    im.paste((10, 5, 2), (round(Q * .3), round(Q * .6)), a.filter(ImageFilter.GaussianBlur(Q * .5)).point(lambda v: int(v * .7)))
    im.paste(obj.convert("RGB"), (x, y), obj.getchannel("A"))


def main():
    global Q
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--pack", required=True, type=Path, help="the pack the wood, the weapons and the two backgrounds come from")
    p.add_argument("--icons", required=True, type=Path, help="buck, stand, cover and attract .png from icons.py")
    p.add_argument("--out", required=True, type=Path)
    p.add_argument("--game", required=True, type=Path, help="the orig folder: sprites/CTRLS for the outlines")
    a = p.parse_args()
    hd = a.pack / "CTRLS" / "hd"
    out = a.out / "CTRLS"
    (out / "hd").mkdir(parents=True, exist_ok=True)
    (a.out / "pictures" / "DEERHUNT").mkdir(parents=True, exist_ok=True)
    wood = Wood(Image.open(hd / "SNH2.png"))
    save = lambda im, name: im.resize((im.width * 4 // Q, im.height * 4 // Q), L).save(out / "hd" / f"{name}.png")

    # The main menu: all words the same size.
    menu = {"SNH": "START NEW HUNT", "CREDITS": "GAME CREDITS", "TRO": "TROPHY ROOM", "HTP": "HOW TO PLAY", "LDH": "LEAVE DEER HUNTER"}
    names = lambda b: dict(n="CREDITS_N", h="CREDITS_I", p="CREDITS_P") if b == "CREDITS" else dict(n=b + "2", h=b + "1", p=b + "3")
    px = text_size([max(menu.values(), key=len)], 129 * Q, 30 * Q)
    for i, (b, t) in enumerate(menu.items()):
        for st, n in names(b).items():
            save(button(wood, 150, 42, 2.5, lambda im, s, k: write(im, [t], px, (75 * Q + s, 21 * Q + s), INK[k]), st, seed=i + 1), n)

    # OK and Cancel.
    px = text_size(["CANCEL"], 47 * Q, 12 * Q)
    for i, (b, t) in enumerate((("OK", "OK"), ("CANCEL", "CANCEL"))):
        for st, n in dict(n=b + "1", h=b, p=b + "3").items():
            save(button(wood, 66, 23, 1.7, lambda im, s, k: write(im, [t], px, (33 * Q + s, 11.5 * Q + s), INK[k]), st, seed=i + 7), n)

    # Weapons (picture above the word) and extras (picture beside it), on cards 40 high that
    # line up in rows: (words, picture, first row of the card in the sprite's box).
    low = a.game / "sprites" / "CTRLS"
    gun = lambda n, h: cut(Image.open(hd / f"{n}_N.png"), (0, 0, 360, h))
    ico = lambda n: cut(Image.open(a.icons / f"{n}.png"))
    items = {
        "RIFLE": (["RIFLE"], curve(gun("RIFLE", 92), .72, 1.05), 5),
        "SHOTGUN": (["SHOTGUN"], curve(gun("SHOTGUN", 96), .72, 1.05), 0),
        "BOW": (["BOW"], curve(gun("BOW", 92), .62, .8, 1.0), 5),
        "TREEST": (["USE TREE", "STAND"], curve(top_part(ico("stand"), .66), 1.5, 1.1), 23),
        "BOTTLE": (["USE COVER", "SCENT"], curve(ico("cover"), 1.55, 1.15), 19),
        "ATRSCNT": (["USE ATTRACTANT", "SCENT"], curve(ico("attract"), 1.6, 1.1), 12),
    }
    small = text_size(["USE ATTRACTANT"], 87 * Q, 30 * Q)
    for i, (b, (t, obj, top)) in enumerate(items.items()):
        orig = Image.open(low / f"{b}_N.png")
        w, h = orig.size
        wide = w > 100

        def content(im, s, k):
            if wide:
                place(im, fit(obj, 27 * Q, 34 * Q), 18.5 * Q + s, 20 * Q + s, k)
                write(im, t, small, (80 * Q + s, 20 * Q + s), INK[k], 1.25)
            else:
                place(im, fit(obj, 80 * Q, 19 * Q), 45 * Q + s, 14 * Q + s, k, .42)
                write(im, t, small, (45 * Q + s, 31.5 * Q + s), INK[k])

        for st, n in dict(n="N", h="I", p="P").items():
            card = button(wood, w, 40, 1.7, content, st, screws=False, seed=i + 11)
            full = Image.new("RGBA", (w * Q, h * Q))
            full.paste(card, (0, top * Q))
            save(full, f"{b}_{n}")
        # The 8-bit sprites get the card's outline; what shows is the art above.
        for n in "NP":
            o = Image.open(low / f"{b}_{n}.png")
            pal = np.array(o.getpalette()[:768]).reshape(-1, 3)
            brown = 2 + int(np.abs(pal[2:] - (62, 38, 24)).sum(1).argmin())
            v = np.full((h, w), 1, np.uint8)
            v[top:top + 40] = brown
            r = Image.fromarray(v, "P")
            r.putpalette(o.getpalette())
            r.save(out / f"{b}_{n}.png", transparency=1)

    # The options board: the same boards and brass around the old board's middle.
    old = Image.open(a.pack / "pictures" / "DEERHUNT" / "159.png").convert("RGB").resize((2560, 2640), L)
    W, H = old.size
    x0, x1, y0, y1 = 22 * Q, W - 22 * Q, 58 * Q, H - 21 * Q
    im = wood.grain(W, H, .62, 3)
    for x, s in ((0, 5), (W - x0, 6)):
        im.paste(wood.grain(x0, H - y0, .62, s, True), (x, y0))
    yy, xx = np.mgrid[0:H, 0:W]
    arr = np.asarray(im).astype(float)
    seam = np.where((xx < x0) | (xx >= x1), np.abs(yy - y0), 99)
    arr *= (1 - .75 * np.exp(-seam / 5.0))[..., None]
    im = Image.fromarray(arr.astype(np.uint8))
    rim = wood.plank(W, H, 3.2 * Q, False)
    d = np.minimum(np.minimum(xx, W - 1 - xx), np.minimum(yy, H - 1 - yy)) / (3.2 * Q / 30)
    im.paste(rim, (0, 0), Image.fromarray((255 * (1 - smooth(33, 47, d))).astype(np.uint8)))
    wood.screws(im, 12 * Q, 1.1)
    # Inner edge: a brass line, then the board set back with a shadow.
    e = round(2.0 * Q)
    inner = wood.plank(x1 - x0 + 2 * e, y1 - y0 + 2 * e, e, False)
    mid = old.crop((240, 510, 2320, 2380)).resize((x1 - x0, y1 - y0), L)
    mid = ImageEnhance.Brightness(ImageEnhance.Color(mid).enhance(1.08)).enhance(.80)
    m = np.asarray(mid).astype(float)
    my, mx = np.mgrid[0:y1 - y0, 0:x1 - x0]
    m *= (1 - .7 * np.exp(-np.minimum(my, mx * 1.2) / (Q * 3.0)) - .35 * np.exp(-np.minimum(y1 - y0 - my, x1 - x0 - mx) / (Q * 2.0)))[..., None]
    inner.paste(Image.fromarray(m.clip(0, 255).astype(np.uint8)), (e, e))
    im.paste(inner, (x0 - e, y0 - e))
    title = ["CHOOSE HUNTING OPTIONS"]
    write(im, title, text_size(title, 262 * Q, 40 * Q), (W / 2, 29.5 * Q), CREAM)
    im.resize((1280, 1320), L).save(a.out / "pictures" / "DEERHUNT" / "159.png")

    # The main menu: a new name board on the posts, and bars that hold the buttons.
    bg = Image.open(a.pack / "pictures" / "DEERHUNT" / "132.png").convert("RGB")
    k = bg.width / 640
    g = lambda *v: tuple(round(x * k) for x in v)

    def drop(box, blur, dark):
        s = Image.new("L", bg.size)
        ImageDraw.Draw(s).rectangle(box, fill=dark)
        bg.paste((8, 6, 4), (0, round(k * 1.5)), s.filter(ImageFilter.GaussianBlur(blur * k)))

    for i, y in enumerate((190, 238, 287, 336, 386)):
        x, t, r, b = g(93, y + 14, 266, y + 28)
        drop((x, t, r, b), 1, 150)
        bar = np.asarray(wood.grain(r - x, b - t, .5, i)).astype(float)
        v = np.linspace(-1, 1, b - t)[:, None, None]
        bg.paste(Image.fromarray((bar * (1.05 - .55 * v ** 2 - .2 * v)).clip(0, 255).astype(np.uint8)), (x, t))
    x, t, r, b = g(93, 103, 267, 183)
    drop((x, t, r, b), 2, 190)
    board = wood.plank(r - x, b - t, round(3 * k), True, 4)
    bg.paste(board, (x, t))
    words = ["DEER HUNTER"]
    write(bg, words, text_size(words, 146 * k, 40 * k), ((x + r) / 2, t + 62 * k), CREAM)
    buck = fit(curve(ico("buck"), 1.7, .72, .92), 74 * k, 62 * k)

    keep, Q = Q, k
    place(bg, buck, (x + r) / 2, t + 19 * k, "n", .10)
    Q = keep
    bg.save(a.out / "pictures" / "DEERHUNT" / "132.png")


if __name__ == "__main__":
    main()
