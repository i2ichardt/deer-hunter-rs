"""One matching set of art for the main menu and the hunting options, three pictures a button.

Everything is cut from one picture of a wooden sign button (the pack's hd/SNH2.png), so wood,
brass and screws are the same everywhere, and all words are typed with one font. The three
small objects and the brass buck come from icons.py (Blender).

    python tools/menu-art/menu_art.py --pack OLD_PACK --icons raw --out NEW_FILES [--game orig]

writes a folder laid out like a pack: CTRLS/hd (4x art), CTRLS (outlines) and pictures/DEERHUNT.
Normal: plain. Mouse over: lighter wood, red edge. Pressed: pushed in, orange words. The
weapons and extras have no board behind them: a red light around them, then an orange outline.
"""
import argparse
from pathlib import Path

import numpy as np
from PIL import Image, ImageChops, ImageDraw, ImageEnhance, ImageFilter, ImageFont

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


def free(w, h, obj, at, lines, px, words, state):
    """An object and its words with nothing behind them. Mouse over: red light around both.
    Chosen: an orange outline, orange words, and a little lower."""
    W, H, s = w * Q, h * Q, round(.9 * Q) if state == "p" else 0
    top = Image.new("RGBA", (W, H))
    if state == "h":
        obj = curve(obj, .85, 1.05, 1.08)
    top.paste(obj, (round(at[0] * Q - obj.width / 2) + s, round(at[1] * Q - obj.height / 2) + s), obj)
    body = top.getchannel("A")
    f = ImageFont.truetype(FONT, px)
    cap, step, rim = -f.getbbox("H", anchor="ls")[1], px * 1.22, max(2, round(px * .11))
    d = ImageDraw.Draw(top)
    for i, t in enumerate(lines):
        y = words[1] * Q + cap / 2 + step * (i - (len(lines) - 1) / 2) + s
        d.text((words[0] * Q + s, y), t, font=f, anchor="ms", fill=(*INK[state], 255), stroke_width=rim, stroke_fill=(34, 18, 9, 255))
    a = top.getchannel("A")
    out = Image.new("RGBA", (W, H))

    def under(colour, mask):
        lay = Image.new("RGBA", (W, H), (*colour, 0))
        lay.putalpha(mask)
        out.alpha_composite(lay)

    blur = lambda m, r, k: m.filter(ImageFilter.GaussianBlur(r * Q)).point(lambda v: min(255, int(v * k)))
    fat = lambda m, r: m.filter(ImageFilter.GaussianBlur(r * Q)).point(lambda v: max(0, min(255, (v - 30) * 5)))
    if state == "n":
        shade = Image.new("L", (W, H))
        shade.paste(a, (round(.5 * Q), round(.9 * Q)))
        under((20, 10, 4), blur(shade, .7, .75))
    elif state == "h":
        under(RED, blur(a, 1.7, 1.9))
        under((255, 120, 70), fat(a, .3))
    else:
        under((255, 96, 24), blur(body, 1.6, 1.5))
        under((30, 12, 4), blur(ImageChops.subtract(a, body), 1.3, 1.6))
        under((255, 122, 40), fat(body, .45))
    out.alpha_composite(top)
    return out


def name_board(wood, light, buck, k):
    """The game's name on a thick slab of light wood with an arched top, bolted to the front
    of the posts: nothing like the buttons below it. k pixels to a game pixel."""
    w, h, rise = round(244 * k), round(92 * k), 20 * k
    im = light.resize((w, round(light.height * w / light.width)), L)
    im = ImageEnhance.Contrast(ImageEnhance.Color(im.crop((0, 0, w, h)) if im.height >= h else im.resize((w, h), L)).enhance(1.25)).enhance(1.18)
    ss = 3
    m = Image.new("L", (w * ss, h * ss), 0)
    x = np.linspace(-1, 1, 200)
    edge = [((v + 1) / 2 * (w * ss - 1), rise * (1 - np.cos(v * np.pi)) / 2 * ss) for v in x]
    ImageDraw.Draw(m).polygon(edge + [(w * ss - 1, h * ss - 1), (0, h * ss - 1)], fill=255)
    m = m.resize((w, h), L)
    # Bevel: light on the edges that face up, dark on those that face down.
    f = np.asarray(m.filter(ImageFilter.GaussianBlur(1.3 * k))).astype(float) / 255
    gy, gx = np.gradient(f)
    lit = np.clip((gy + gx * .5) * k * 1.7, -.62, .55)
    a = np.asarray(im).astype(float)
    a = np.where(lit[..., None] > 0, a + (255 - a) * lit[..., None], a * (1 + lit[..., None]))
    im = Image.fromarray(a.clip(0, 255).astype(np.uint8))
    # Carved words: dark, with light caught on the lower edge.
    t = "DEER HUNTER"
    px = text_size([t], 212 * k, 60 * k)
    font = ImageFont.truetype(FONT, px)
    at = (w / 2, h - 13 * k)
    word = Image.new("L", im.size)
    ImageDraw.Draw(word).text(at, t, font=font, anchor="ms", fill=255, stroke_width=round(.35 * k))
    low = Image.new("L", im.size)
    low.paste(word, (round(.35 * k), round(.8 * k)))
    im.paste((255, 232, 190), (0, 0), low)
    im.paste((44, 20, 8), (0, 0), word)
    n = round(10 * k)
    s = wood.screw.resize((n, n), L)
    for x in (18 * k, w - 18 * k):
        im.paste(s, (round(x - n / 2), round(33 * k - n / 2)), s)
    im = im.convert("RGBA")
    im.putalpha(m)
    return im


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

    # The sign buttons of the other screens: trophy room, location board.
    for i, (b, t, w, h) in enumerate((("CLEAR", "CLEAR", 69, 24), ("BTMM", "BACK TO MAIN MENU", 206, 25), ("HUNTBT", "HUNT HERE", 124, 25))):
        for st, n in dict(n="N", h="I", p="P").items():
            save(button(wood, w, h, 1.7, lambda im, s, k: write(im, [t], px, (w / 2 * Q + s, h / 2 * Q + s), INK[k]), st, seed=i + 21), f"{b}_{n}")
    for b, side in (("ARRLT", -1), ("ARRRT", 1)):
        def arrow(im, s, k):
            pts = [(24.5 * Q + side * x * Q + s, 23 * Q + y * Q + s) for x, y in ((11, 0), (-8, -11), (-8, 11))]
            sh = Image.new("L", im.size)
            ImageDraw.Draw(sh).polygon([(x, y + Q) for x, y in pts], fill=230)
            im.paste((12, 6, 3), (0, 0), sh.filter(ImageFilter.GaussianBlur(Q * .8)))
            d = ImageDraw.Draw(im)
            d.polygon(pts, fill=INK[k])
            d.line(pts + pts[:2], fill=(38, 20, 10), width=Q, joint="curve")
        for st, n in dict(n="N", h="I", p="P").items():
            save(button(wood, 49, 46, 2.0, arrow, st, seed=30), f"{b}_{n}")

    # Weapons and extras stand free on the board: two columns of three, each a picture above
    # one short line, the rows 59 apart and the columns as far from the middle of the name
    # box: (word, picture, middle of the row in the sprite's box).
    low = a.game / "sprites" / "CTRLS"
    gun = lambda n, h: cut(Image.open(hd / f"{n}_N.png"), (0, 0, 360, h))
    ico = lambda n: cut(Image.open(a.icons / f"{n}.png"))
    items = {
        "RIFLE": (["RIFLE"], curve(gun("RIFLE", 92), .85, 1.05), 25),
        "SHOTGUN": (["SHOTGUN"], curve(gun("SHOTGUN", 96), .85, 1.05), 21),
        "BOW": (["BOW"], curve(gun("BOW", 92), .9, .8), 27),
        "TREEST": (["TREE STAND"], curve(top_part(ico("stand"), .72), 1.6, 1.1), 43),
        "BOTTLE": (["COVER SCENT"], curve(ico("cover"), 1.7, 1.15), 40),
        "ATRSCNT": (["ATTRACTANT"], curve(ico("attract"), 1.7, 1.1), 34),
    }
    small = text_size(["COVER SCENT"], 76 * Q, 30 * Q)
    for b, (t, obj, mid) in items.items():
        orig = Image.open(low / f"{b}_N.png")
        w, h = orig.size
        arts = {}
        for st, n in dict(n="N", h="I", p="P").items():
            if w > 100:
                art = free(w, h, fit(obj, 40 * Q, 31 * Q), (80, mid - 10), t, small, (80, mid + 13), st)
            else:
                art = free(w, h, fit(obj, 80 * Q, 24 * Q), (45, mid - 8), t, small, (45, mid + 13), st)
            save(art, f"{b}_{n}")
            arts[n] = np.asarray(art.resize((w * 4, h * 4), L).getchannel("A")).reshape(h, 4, w, 4).min((1, 3))
        # The 8-bit sprites: only what is covered in every state, so no old pixel shows.
        solid = np.minimum.reduce(list(arts.values())) >= 250
        for n in "NP":
            o = Image.open(low / f"{b}_{n}.png")
            pal = np.array(o.getpalette()[:768]).reshape(-1, 3)
            brown = 2 + int(np.abs(pal[2:] - (62, 38, 24)).sum(1).argmin())
            r = Image.fromarray(np.where(solid, brown, 1).astype(np.uint8), "P")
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
    # Quiet wood from a part without trees, so nothing competes with the pictures on it.
    mid = old.crop((580, 516, 1970, 956)).resize((x1 - x0, (y1 - y0) // 2 + 1), L)
    both = Image.new("RGB", (x1 - x0, y1 - y0))
    both.paste(mid, (0, 0))
    both.paste(mid.transpose(Image.FLIP_TOP_BOTTOM), (0, mid.height))
    flat = Image.new("RGB", both.size, tuple(int(v) for v in np.asarray(both).mean((0, 1))))
    mid = ImageEnhance.Brightness(Image.blend(both, flat, .55)).enhance(.62)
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
    # Bare light wood of the old options board, away from its trees.
    light = Image.open(a.pack / "pictures" / "DEERHUNT" / "159.png").convert("RGB").crop((290, 258, 985, 478))
    two = Image.new("RGB", (light.width, 440))
    two.paste(light, (0, 0))
    two.paste(light.transpose(Image.ROTATE_180), (0, 220))
    buck = fit(curve(ico("buck"), 1.7, .72, .92), 66 * k, 58 * k)
    board = name_board(wood, two, buck, k)
    x, y = round(180 * k - board.width / 2), round(92 * k)
    sh = Image.new("L", bg.size)
    sh.paste(board.getchannel("A").point(lambda v: int(v * .8)), (x + round(k), y + round(3 * k)))
    bg.paste((8, 6, 4), (0, 0), sh.filter(ImageFilter.GaussianBlur(2.2 * k)))
    bg.paste(board, (x, y), board)
    keep, Q = Q, k
    place(bg, buck, 180 * k, y + 27 * k, "n", .05)
    Q = keep
    bg.save(a.out / "pictures" / "DEERHUNT" / "132.png")


if __name__ == "__main__":
    main()
