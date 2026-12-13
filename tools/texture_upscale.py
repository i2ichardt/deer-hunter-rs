"""AI-upscales the pictures the game builds itself (backgrounds, the hunt panorama).

Run the game once with `tools/run.ps1 -Scale 2 -Dump` to write them to
orig/dump/textures, then:

    python tools/texture_upscale.py [--exe PATH] [--model realesrgan-x4plus] [--all]

Writes mods/packs/AI Upscale/textures/<W>x<H>_<HASH>.png, which the game loads at -Scale 2 and up when the
same picture appears again. Sizes that show up many times with different contents are
scratch surfaces the game redraws all the time; they are skipped unless --all is given.
"""

import argparse
import collections
import subprocess
import sys
import tempfile
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--exe", default=r"C:\tools\realesrgan\realesrgan-ncnn-vulkan.exe")
    p.add_argument("--model", default="realesrgan-x4plus")
    p.add_argument("--all", action="store_true")
    a = p.parse_args()

    src = ROOT / "orig" / "dump" / "textures"
    out = ROOT / "mods" / "packs" / "AI Upscale" / "textures"
    out.mkdir(parents=True, exist_ok=True)
    files = sorted(src.glob("*.png"))
    sizes = collections.Counter(f.stem.split("_")[0] for f in files)
    tmp = Path(tempfile.mkdtemp())
    for f in files:
        if not a.all and sizes[f.stem.split("_")[0]] > 4:
            continue
        dst = out / f.name
        if dst.exists():
            continue
        rgb = tmp / f.name
        Image.open(f).convert("RGB").save(rgb)
        up = tmp / ("up_" + f.name)
        r = subprocess.run([a.exe, "-i", str(rgb), "-o", str(up), "-n", a.model, "-f", "png"],
                           capture_output=True, text=True)
        if r.returncode != 0 or not up.exists() or Image.open(up).convert("L").getextrema()[1] == 0:
            print(f"{f.name}: upscaler failed, using a plain resize", file=sys.stderr)
            img = Image.open(rgb)
            img.resize((img.width * 4, img.height * 4), Image.LANCZOS).save(dst)
        else:
            up.replace(dst)
        print(dst.relative_to(ROOT))


if __name__ == "__main__":
    main()
