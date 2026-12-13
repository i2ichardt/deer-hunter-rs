"""Compares the smoke test's screenshots of static screens with the original game's."""
import sys
from PIL import Image, ImageChops
d = sys.argv[1]
out = []
for n in ("opt", "quit", "trophy", "credits")  # the map screen is random (markings, wind):
    try:
        a = Image.open(f"{d}/base_{n}.png").convert("RGB")
        b = Image.open(f"{d}/smoke_{n}.png").convert("RGB")
    except OSError:
        out.append(f"{n}=missing"); continue
    if a.size != b.size:
        out.append(f"{n}=size"); continue
    diff = ImageChops.difference(a, b).convert("L").point(lambda v: 255 if v > 24 else 0)
    frac = sum(diff.histogram()[255:]) / (a.width * a.height)
    out.append(f"{n}={'same' if frac < 0.02 else f'DIFF{frac:.0%}'}")
print("SCREENS " + " ".join(out))

