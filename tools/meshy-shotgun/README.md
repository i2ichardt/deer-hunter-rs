# Shotgun sprite scripts

Blender 5.2 and Python scripts that turned the Meshy shotgun and arms model into the
art pack's `GUN1`-`GUN4` sprites.

- `sight.py` makes the front bead, `real4.py` sets the camera and renders, and
  `make_sprites.py` writes the sprites, the 8-bit fallbacks and the aim files.
- `rend.py`, `gif9.py` and `ov.py` make previews.
- `fitting/` poses the hands on the gun and builds the animation.
- `game-test/` clicks through a test copy of the game and grabs frames.

The Blender files, fitted hand poses and rendered art are not in the repository. The
scripts hold fixed paths to the folder they were made in, so change those to use them
elsewhere.
