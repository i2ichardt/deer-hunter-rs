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

## What a hit on a deer means

In the hunt (`0x40e6b0`), the rifle's result type (`+0x88`) is checked after the bullet stops: -1 nothing yet, 0 hit the ground (a ricochet sound; far shots spook deer), above 0 an object: `0x40c600(object, x, y)` asks each deer `0x4057e0` whether the object is its sprite.

`0x4057e0` (SDeer): the hit point is turned into the deer sprite's own pixel coordinates (mirrored when the deer faces the other way). Then **one hard-coded rectangle per pose is the kill zone** (the heart/lung area), picked by the deer's state `+0x74` (0, 1, 2, 3) and, for some states, its facing `+0x7c` or `+0x84`. Examples, in sprite pixels (left, top, right, bottom): state 0 = (0x5f, 0x3d, 0xb5, 0x76); state 2 facing 0/4 = (0x70, 0x33, 0xc9, 0x6e); state 2 facing 2 = (0x0e, 0x26, 0x3d, 0x62).

- Point in the rectangle: a kill. The deer goes to state 4 (`+0x78 = 4`), it is recorded as the bagged deer (`[0x44f6ec] + 0x14`), and event `(3, 100)` follows.
- Anywhere else on the deer: a wound. `+0x78 = 3`, the deer runs (`0x4043f0`), event `(2, 100)`.

There is no head, leg or body distinction: only kill zone or not.

The target range (MAP4) uses its own fixed rectangles for the bullseye in `0x413b70`.

## Plan for custom hit areas

One mask image per sprite, `mods/<DLL>/hit/<SPRITE>.png`, any size (stretched over the sprite):

- transparent: not part of the object (shots pass through, e.g. between branches);
- red (255, 0, 0): the deer's kill zone;
- any other colour: solid (for a deer, a wounding hit).

Two hooks: `0x418270` answers "is this pixel solid" from the mask, and `0x4057e0` (a Rust port) decides kill or wound from the mask's red area instead of the fixed rectangle. Without a mask, both behave as the original. More parts (head, legs) would need new game reactions, which the original does not have.