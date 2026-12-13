# How a shot finds what it hits

Found 2026-12-12 from a Ghidra decompile of the game code (`orig/decomp/deerhunt.c`, private; made with `C:\tools\ghwork\scripts\DecompileRange.java`, which also creates the functions only reached through vtables, from `config/functions.csv`).

## The bullet

- `0x410ae0` (SRifle vtable slot 5, the fire step): sets up the shot rectangle around the crosshair and starts the bullet.
- `0x410fb0` (SRifle slot 12, called every tick while a bullet flies): the bullet moves 200 depth units per tick, up to its range (`+0x70`). It walks the scene objects sorted by depth (vfunc `+0x90` is an object's depth). For each object closer than the bullet:
  1. vfunc `+0x30` gives the object's screen rectangle; it must intersect the bullet's rectangle (`+0x60`).
  2. vfunc `+0x70(x, y)` is the object's own hit test.
  3. On a hit the rifle stores the hit point (`+0x8c` x, `+0x90` y), depth / 100 (`+0x94`), the object's field `+0xd4` (`+0x88`), and the object (`+0x8`).
  The first object hit stops the bullet, so a tree in front of a deer stops the shot.

SShotgun (`0x412200`) is the same idea for its pellets.

## The hit test: per pixel, from the sprite

Two scene-object vtables (`0x4422e8` scaled sprite, `0x4423a0` plain sprite) have slot `+0x70` = `0x4177d0` / `0x418270`.

- `0x4177d0` (scaled objects: trees and deer drawn smaller with distance): checks the point is in the screen rectangle, maps it back to sprite pixels, then calls `0x418270`.
- `0x418270`: point in the sprite's rectangle; undo horizontal (`+0x7c`) and vertical (`+0x80`) mirroring; then `0x41e5a0(frame, x, y)` reads the sprite's 8-bit pixel straight from the SPRITEMAP data (rows bottom-up, padded to 4). **It is a hit when the pixel is not the colour key** (`+0x84 -> +0x10 -> +0x30`, index 1).

So hit areas are exactly the visible pixels of the 8-bit sprite. No separate collision boxes exist in the data.

## Plan for custom hit areas

Hook `0x418270` (and keep `0x4177d0`, which calls it): with a mask for the sprite (from `mods/<DLL>/hit/<SPRITE>.png`, or the HD art's alpha), answer from the mask instead of the pixel. A mask could also carry colours for deer parts (head, heart/lungs, body, legs), once we find where the game decides what a hit on the deer means (it uses the stored hit point and `+0xd4`; not traced yet).
