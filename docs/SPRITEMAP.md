# SPRITEMAP format

Each art DLL holds one resource of type `SPRITEMAP`:

| DLL | resource id | sprites | atlas |
|---|---|---|---|
| DEER.DLL | 151 | 106 | 1200x3383 |
| CTRLS.DLL | 129 | 105 | 666x3476 |
| MAP1.DLL | 151 | 24 | 580x3163 |
| MAP2.DLL | 151 | 24 | 455x3537 |
| MAP3.DLL | 151 | 24 | 781x2661 |
| MAP4.DLL | 151 | 6 | 379x706 |

All values are little-endian.

## Header (0x30 bytes)

| offset | meaning |
|---|---|
| 0x00 | 0 |
| 0x04 | 1 |
| 0x08 | a count (116 in DEER), purpose unknown |
| 0x0C | number of sprite entries |
| 0x10, 0x14 | 1, 1 |
| 0x18 | palette size in bytes (1024) |
| 0x1C | pixel data size |
| 0x20, 0x24 | atlas width and height: the offscreen surface the game builds |
| 0x28, 0x2C | flags (0/1), unknown |

## Sprite entries (272 bytes each, starting at 0x30)

| offset | meaning |
|---|---|
| 0x00 | 0 |
| 0x04 | 7 strings of 32 bytes: source file (`DeadE01.bmp`), empty, sprite name (`DEADE01`), then four tags such as `DEER` / `DEAD` / `UNKNOWN` / `DEER_DEAD_E` (group name) |
| 0xE4 | frame or order number |
| 0xE8..0xF0 | 0 |
| 0xF4 | offset into the pixel data |
| 0xF8, 0xFC | x, y in the atlas |
| 0x100, 0x104 | width, height |
| 0x108, 0x10C | unknown, often 0; small sprites in CTRLS/MAP carry values like 67,124 (possibly a hotspot) |

## Palette and pixels

After the entries: 256 palette entries of 4 bytes, **B, G, R, 0**. Index 1 is magenta (the colour key, drawn transparent). Then the 8-bit pixels of every sprite, stored like a BMP: bottom row first, each row padded to a multiple of 4 bytes.

`dh-sprites export` writes each sprite and each atlas as an indexed PNG (index 1 transparent) to `orig/sprites/<DLL>/`, plus `orig/sprites/sprites.csv`. The exports are copies of the original art: keep them in `orig/` and do not share them.
