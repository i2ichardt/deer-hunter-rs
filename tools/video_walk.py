"""Makes a deer walk (or run) cycle from one AI video instead of separately drawn frames,
so every frame shows the same animal in the same light and the steps flow into each other.

    python tools/video_walk.py WALKN --make     # ask Gemini Omni for a video, then cut frames
    python tools/video_walk.py WALKN            # cut frames again from the saved video
    python tools/video_walk.py WALKN --sheet    # also write a preview sheet and a GIF

1. --make sends the pack's current first frame of that animation (on chroma green) to Gemini
   Omni (Interactions API, GEMINI_API_KEY) with a prompt for the direction, and saves the
   video in mods/packs/<PACK>/raw/video/<ANIM>.mp4.
2. The green is keyed out, the length of one step cycle is measured from the legs, and the
   cycle that loops most cleanly is picked. Its frames are taken at even steps, as many as
   the original animation has, so the last frame leads back into the first.
3. All frames get ONE scale and ONE feet line (camera drift over the cycle is taken out), so
   the deer does not grow, shrink or hop between frames. They are placed where the original
   deer stands, and the 8-bit outline frames are rewritten like nanobanana_art.py does.
"""

import argparse
import base64
import json
import os
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path

import cv2
import numpy as np
from PIL import Image, ImageFilter

sys.path.insert(0, str(Path(__file__).resolve().parent))
from nanobanana_art import low_res  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
API = "https://generativelanguage.googleapis.com/v1beta/interactions"
GREEN = (0, 177, 64)
# Where the deer is headed, as seen by the camera.
MOTION = {
    "N": "walks straight away from the camera, seen from directly behind the whole time, never turning",
    "S": "walks straight toward the camera, seen from directly in front the whole time, never turning",
    "E": "walks to the right, seen exactly side-on the whole time, never turning",
    "NE": ("walks away from the camera and to the right at a 45 degree angle, seen from behind and the left side, "
           "never turning: its rump and white tail are nearer the camera than its head, its head points to the upper "
           "right of the picture, and it moves diagonally into the distance, never side-on"),
    "SE": "walks toward the camera and to the right at a 45 degree angle, seen from the front and the left side, never turning",
}


def direction(anim):
    a = anim.upper()
    for p in ("WALK", "RUN"):
        if a.startswith(p) and a[len(p):] in MOTION:
            return a[len(p):]
    return None


def make_video(anim, pack, out, model, seconds):
    grok = model.startswith("grok")
    key = os.environ.get("XAI_API_KEY" if grok else "GEMINI_API_KEY", "").strip().strip('"')
    if not key:
        sys.exit("Set XAI_API_KEY first." if grok else "Set GEMINI_API_KEY first.")
    src = Image.open(pack / "DEER" / "hd" / f"{anim}01.png").convert("RGBA")
    # Side-on and angled deer are long: landscape, and the deer at most 60% of the width,
    # so the nose and tail never leave the picture.
    wide = direction(anim) in ("E", "NE", "SE")
    VW, VH = (1920, 1080) if wide else (1080, 1920)
    bg = Image.new("RGB", (VW, VH), GREEN)
    s = src.crop(src.getbbox())
    k = min((VH * 0.55) / s.height, (VW * 0.6) / s.width)
    s = s.resize((round(s.width * k), round(s.height * k)), Image.LANCZOS)
    bg.paste(s, ((VW - s.width) // 2, (VH - s.height) // 2), s)
    out.parent.mkdir(parents=True, exist_ok=True)
    bg.save(out.with_suffix(".start.png"))
    gait = "running at a steady gallop" if anim.upper().startswith("RUN") else "at a steady, natural, relaxed walking pace"
    prompt = (f"Realistic wildlife footage. Starting from this picture: the white-tailed deer buck "
              f"{MOTION[direction(anim)]}, {gait}. The camera tracks it at a constant distance, so the deer "
              "stays centred and exactly the same size in frame, with its whole body, nose to tail and hooves to "
              "antler tips, always well inside the picture with empty space all around it. Plain flat chroma-key green background, no "
              "ground, no shadows, no grass, no other objects, even lighting, locked framing, no camera shake, "
              "no cuts. Show several full step cycles of all four legs with a clear, regular gait.")
    import io
    buf = io.BytesIO()
    bg.save(buf, "PNG")
    if grok:
        grok_video(key, model, buf.getvalue(), prompt, seconds, out)
        return
    body = {"model": model,
            "input": [{"type": "image", "data": base64.b64encode(buf.getvalue()).decode(), "mime_type": "image/png"},
                      {"type": "text", "text": prompt}],
            "response_format": {"type": "video", "aspect_ratio": "16:9" if wide else "9:16", "resolution": "1080p", "duration": f"{seconds}s"}}
    req = urllib.request.Request(API, data=json.dumps(body).encode(), method="POST",
                                 headers={"x-goog-api-key": key, "Content-Type": "application/json"})
    t = time.time()
    try:
        with urllib.request.urlopen(req, timeout=900) as r:
            d = json.load(r)
    except urllib.error.HTTPError as e:
        sys.exit(f"Gemini API error {e.code}: {e.read().decode(errors='replace')[:500]}")
    for step in d.get("steps", []):
        for c in step.get("content") or []:
            if c.get("type") == "video" and c.get("data"):
                out.write_bytes(base64.b64decode(c["data"]))
                print(f"video: {out} ({time.time() - t:.0f}s) {d.get('usage', {}).get('total_output_tokens')} tokens")
                return
    sys.exit("no video in the answer: " + json.dumps(d)[:400])


def grok_video(key, model, png, prompt, seconds, out):
    """xAI Grok Imagine image-to-video: start the job, poll it, download the MP4. The video
    keeps the start picture's aspect ratio."""
    api = os.environ.get("XAI_VIDEO_API", "https://api.x.ai/v1")
    hdr = {"Authorization": f"Bearer {key}", "Content-Type": "application/json", "User-Agent": "video-walk/1.0"}
    body = {"model": model, "prompt": prompt, "duration": min(15, seconds), "resolution": "720p",
            "image": {"url": "data:image/png;base64," + base64.b64encode(png).decode()}}

    def call(url, data=None):
        req = urllib.request.Request(url, data=json.dumps(data).encode() if data else None,
                                     method="POST" if data else "GET", headers=hdr)
        try:
            with urllib.request.urlopen(req, timeout=120) as r:
                return json.load(r)
        except urllib.error.HTTPError as e:
            sys.exit(f"xAI API error {e.code}: {e.read().decode(errors='replace')[:500]}")
    t = time.time()
    rid = call(f"{api}/videos/generations", body)["request_id"]
    print(f"grok video job {rid}")
    while True:
        time.sleep(10)
        d = call(f"{api}/videos/{rid}")
        st = d.get("status")
        if st == "done":
            url = (d.get("video") or {}).get("url")
            if not url:
                sys.exit("video held back by moderation: " + json.dumps(d)[:300])
            with urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "video-walk/1.0"}), timeout=300) as r:
                out.write_bytes(r.read())
            cost = (d.get("usage") or {}).get("cost_in_usd_ticks")
            print(f"video: {out} ({time.time() - t:.0f}s) cost ticks {cost}")
            return
        if st not in ("pending", "processing", "queued", None):
            sys.exit("video failed: " + json.dumps(d)[:400])
        if time.time() - t > 1200:
            sys.exit(f"video not done after 20 minutes (job {rid})")


def read_frames(path):
    v = cv2.VideoCapture(str(path))
    out = []
    while True:
        ok, f = v.read()
        if not ok:
            return out
        out.append(cv2.cvtColor(f, cv2.COLOR_BGR2RGB))


def key_green(a):
    """Chroma green to transparency, green spill taken off the fur, edge pulled in a pixel."""
    a = a.astype(np.float32)
    r, g, b = a[..., 0], a[..., 1], a[..., 2]
    m = (g - np.maximum(r, b)) / np.maximum(g, 1)
    alpha = np.clip(1 - (m - 0.12) / 0.25, 0, 1)
    g2 = np.minimum(g, np.maximum(r, b) * 1.02 + 2)  # no channel greener than the others
    im = Image.fromarray(np.dstack([r, g2, b, alpha * 255]).clip(0, 255).astype(np.uint8), "RGBA")
    al = im.getchannel("A")
    al = Image.fromarray(np.minimum(np.asarray(al), np.asarray(al.filter(ImageFilter.MinFilter(3)).filter(ImageFilter.BoxBlur(1)))))
    opened = al.filter(ImageFilter.MinFilter(5)).filter(ImageFilter.MaxFilter(9))
    im.putalpha(Image.fromarray(np.minimum(np.asarray(al), np.asarray(opened))))
    return im


def mask(f):
    g = f.astype(int)
    return (g[..., 1] - np.maximum(g[..., 0], g[..., 2])) < 40


def measure(masks):
    """Per frame: x centre, top, feet line, of the deer."""
    out = []
    for m in masks:
        ys, xs = np.nonzero(m)
        out.append((xs.mean(), np.percentile(ys, 0.5), np.percentile(ys, 99.8)))
    return np.array(out)


def period(masks, box, skip):
    x0, y0, x1, y1 = box
    ly = int(y0 + 0.55 * (y1 - y0))
    sig = np.array([cv2.resize(m[ly:y1, x0:x1].astype(np.float32), (64, 32), interpolation=cv2.INTER_AREA).ravel()
                    for m in masks])
    n = len(sig)
    best = None
    for lag in range(8, min(80, (n - skip) // 2)):
        d = np.mean([np.abs(sig[i] - sig[i + lag]).mean() for i in range(skip, n - lag)])
        if best is None or d < best[1]:
            best = (lag, d)
    lag = best[0]
    # Sub-frame refinement: parabola through the neighbours.
    ds = [np.mean([np.abs(sig[i] - sig[i + l]).mean() for i in range(skip, n - l)]) for l in (lag - 1, lag, lag + 1)]
    den = ds[0] - 2 * ds[1] + ds[2]
    p = lag + (0.5 * (ds[0] - ds[2]) / den if den > 0 else 0)
    return p, sig


def lerp_sig(sig, t):
    i = int(t)
    f = t - i
    return sig[i] * (1 - f) + sig[min(i + 1, len(sig) - 1)] * f


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("anim", help="animation name without the number, e.g. WALKN")
    ap.add_argument("--pack", default="Nano Banana")
    ap.add_argument("--make", action="store_true", help="generate the video first")
    ap.add_argument("--model", default="gemini-omni-1.2-flash", help="or grok-imagine-video (XAI_API_KEY)")
    ap.add_argument("--seconds", type=int, default=10)
    ap.add_argument("--video", help="video file (default raw/video/<ANIM>.mp4 in the pack)")
    ap.add_argument("--start", type=float, help="first frame of the cycle (default: the cleanest loop)")
    ap.add_argument("--sheet", action="store_true")
    ap.add_argument("--between", type=int, default=1,
                    help="in-between pictures per frame (hd/<FRAME>_1.png...), shown by the mod between the game's frames")
    a = ap.parse_args()

    anim = a.anim.upper()
    pack = ROOT / "mods" / "packs" / a.pack
    video = Path(a.video) if a.video else pack / "raw" / "video" / f"{anim}.mp4"
    origs = sorted((ROOT / "orig/sprites/DEER").glob(f"{anim}[0-9][0-9].png"))
    if not origs:
        sys.exit(f"no original frames {anim}NN")
    if a.make:
        if not direction(anim):
            sys.exit(f"don't know the direction of {anim}")
        make_video(anim, pack, video, a.model, a.seconds)

    vf = read_frames(video)
    masks = [mask(f) for f in vf]
    geo = measure(masks)
    ys, xs = np.nonzero(np.any(masks, axis=0))
    box = (xs.min(), ys.min(), xs.max() + 1, ys.max() + 1)
    skip = min(24, len(vf) // 6)  # the first second settles from the start picture
    P, sig = period(masks, box, skip)
    n = len(origs)
    if a.start is not None:
        s0 = a.start
    else:
        # A cycle whose frames all keep the deer off the picture's edges (else it is cut).
        edge = [bool(m[:, :4].sum() > 20 or m[:, -4:].sum() > 20 or m[:4].sum() > 20) for m in masks]
        cands = [s for s in range(skip, int(len(vf) - P - 2))
                 if not any(edge[int(round(s + P * k / n)) % len(vf)] for k in range(n))]
        if not cands:
            sys.exit(f"the deer touches the edge of the video in every cycle: make a new video (--make)")
        s0 = min(cands, key=lambda s: np.abs(sig[s] - lerp_sig(sig, s + P)).mean())
    print(f"{len(vf)} frames, step cycle {P:.2f} frames, cycle from frame {s0}")

    # Camera drift over the cycle: the deer at s0 and at s0+P is in the same pose, so any
    # change in place or size between them is the camera; spread it linearly and take it out.
    def g_at(t):
        i = int(t)
        f = t - i
        return geo[i] * (1 - f) + geo[min(i + 1, len(geo) - 1)] * f
    ga, gb = g_at(s0), g_at(s0 + P)
    times = [s0 + P * k / n for k in range(n)]

    # Where the original deer stands (median over the animation), at 4x.
    ob = []
    for p in origs:
        al = np.asarray(Image.open(p).convert("RGBA"))[..., 3]
        yy, xx = np.nonzero(al > 128)
        ob.append((xx.min(), yy.min(), xx.max() + 1, yy.max() + 1))
    ob = np.median(np.array(ob), axis=0) * 4
    W, H = [v * 4 for v in Image.open(origs[0]).size]
    tgt_h = ob[3] - ob[1]
    tgt_cx = (ob[0] + ob[2]) / 2
    tgt_feet = ob[3]
    heights = [g_at(t)[2] - g_at(t)[1] for t in times]
    k = tgt_h / np.mean(heights)

    def render(t):
        f = vf[int(round(t)) % len(vf)]
        u = (t - s0) / P
        cx_ref = ga[0] + (gb[0] - ga[0]) * u
        feet_ref = ga[2] + (gb[2] - ga[2]) * u
        hscale = ((ga[2] - ga[1]) + ((gb[2] - gb[1]) - (ga[2] - ga[1])) * u) / ((ga[2] - ga[1]))
        kk = k / hscale
        im = key_green(f)
        im = im.resize((round(im.width * kk), round(im.height * kk)), Image.LANCZOS)
        # cx_ref of the cycle (not this frame's own centre): the deer's own sway stays.
        x = round(tgt_cx - cx_ref * kk)
        y = round(tgt_feet - feet_ref * kk)
        canvas = Image.new("RGBA", (W, H), (0, 0, 0, 0))
        sx0, sy0 = max(0, -x), max(0, -y)
        crop = im.crop((sx0, sy0, min(im.width, W - x), min(im.height, H - y)))
        canvas.alpha_composite(crop, (max(0, x), max(0, y)))
        return canvas

    outs = []
    for i, t in enumerate(times):
        canvas = render(t)
        name = f"{anim}{i + 1:02d}"
        hd_path = pack / "DEER" / "hd" / f"{name}.png"
        hd_path.parent.mkdir(parents=True, exist_ok=True)
        canvas.save(hd_path)
        lo = low_res(canvas, origs[i])
        if lo is not None:
            lo.save(pack / "DEER" / f"{name}.png", transparency=1)
        outs.append(canvas)
        for old_b in (pack / "DEER" / "hd").glob(f"{name}_*.png"):
            old_b.unlink()
        for b in range(1, a.between + 1):
            render(t + P / n * b / (a.between + 1)).save(pack / "DEER" / "hd" / f"{name}_{b}.png")
        print(f"{name}: video frame {t:.1f}")

    if a.sheet:
        sheet = Image.new("RGB", (W * n, H), (90, 140, 90))
        for i, o in enumerate(outs):
            sheet.paste(o, (i * W, 0), o)
        sheet.save(pack / "raw" / "video" / f"{anim}_sheet.png")
        frames = []
        for o in outs:
            b = Image.new("RGB", (W, H), (90, 140, 90))
            b.paste(o, (0, 0), o)
            frames.append(b)
        frames[0].save(pack / "raw" / "video" / f"{anim}.gif", save_all=True, append_images=frames[1:],
                       duration=110, loop=0)
        print("sheet:", pack / "raw" / "video" / f"{anim}_sheet.png")


if __name__ == "__main__":
    main()
