"""Make HD sprite art with an AI upscaler.

Reads the sprites exported by dh-sprites (orig/sprites/<DLL>/<NAME>.png), upscales
them 4x with realesrgan-ncnn-vulkan and writes mods/packs/AI Upscale/<DLL>/hd/<NAME>.png.

    python tools/hd_upscale.py [--exe PATH] [--model realesrgan-x4plus] [DLL ...]

Transparent pixels get the colour of the nearest visible pixel first, so the
colour key does not bleed into the edges. Output stays private (mods/ and orig/
are git-ignored): it is derived from the game's art.
"""
import argparse
import pathlib
import shutil
import subprocess

import numpy as np
from PIL import Image
from scipy import ndimage

ROOT = pathlib.Path(__file__).resolve().parent.parent


def bleed(img: Image.Image) -> Image.Image:
    a = np.array(img.convert("RGBA"))
    solid = a[..., 3] >= 128
    if solid.any() and not solid.all():
        _, (iy, ix) = ndimage.distance_transform_edt(~solid, return_indices=True)
        a[..., :3] = a[iy, ix, :3]
    a[..., 3] = np.where(solid, 255, 0)
    return Image.fromarray(a, "RGBA")


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--exe", default=r"C:\tools\realesrgan\realesrgan-ncnn-vulkan.exe")
    p.add_argument("--model", default="realesrgan-x4plus")
    p.add_argument("dlls", nargs="*")
    args = p.parse_args()
    src_root = ROOT / "orig" / "sprites"
    dlls = args.dlls or sorted(d.name for d in src_root.iterdir() if d.is_dir())
    for dll in dlls:
        tmp_in = ROOT / "orig" / "hd_tmp" / dll / "in"
        tmp_out = ROOT / "orig" / "hd_tmp" / dll / "out"
        shutil.rmtree(tmp_in.parent, ignore_errors=True)
        tmp_in.mkdir(parents=True)
        tmp_out.mkdir(parents=True)
        masks = {}
        for f in sorted((src_root / dll).glob("*.png")):
            if f.stem == "atlas":
                continue
            img = bleed(Image.open(f))
            masks[f.stem] = np.array(img)[..., 3]
            img.convert("RGB").save(tmp_in / f.name)  # the upscaler gets colour only
        # One file per run: in folder mode some sprites came out black.
        for f in sorted(tmp_in.glob("*.png")):
            subprocess.run([args.exe, "-i", str(f), "-o", str(tmp_out / f.name), "-n", args.model, "-s", "4"],
                           check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        dst = ROOT / "mods" / "packs" / "AI Upscale" / dll / "hd"
        dst.mkdir(parents=True, exist_ok=True)
        for name, mask in masks.items():
            up = Image.open(tmp_out / f"{name}.png").convert("RGB")
            src = Image.open(tmp_in / f"{name}.png")
            if np.array(up).max() < 10 <= np.array(src).max():
                # The upscaler gives black for tiny sprites (a few pixels): plain resize.
                up = src.resize(up.size, Image.LANCZOS)
            # Transparency from the original shape, enlarged (smooth edge, then cut at 50%).
            m = Image.fromarray(mask).resize(up.size, Image.BILINEAR)
            out = up.copy()
            out.putalpha(m)
            out.save(dst / f"{name}.png")
        print(f"{dll}: {len(masks)} sprite(s) -> {dst}")


if __name__ == "__main__":
    main()
