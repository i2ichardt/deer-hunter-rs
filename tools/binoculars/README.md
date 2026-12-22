# The binoculars of the i2ichardt Pack

Run from a work folder with `raw/`, `out/` and `shots/`:

Set `DH_REPO` (the repository, with the original sprites in `orig/`) and `DH_PACK` (the pack).

- `gen.py A B C D`: draws the variants with Gemini (needs `GEMINI_API_KEY`). The pack uses C.
- `art.py`: cuts out variant C, gives it the original's opening as a smooth curve with a
  rubber rim, and writes `hd/BINOCULARS.png`, the low-resolution `BINOCULARS.png` and
  `aim/BINOCULARS.txt`.
- `look.py DLL MAP TAG`: raises the binoculars in a hunt, moves them, lies still and counts
  how often the picture changes.

`aim/BINOCULARS.txt` is what makes the edges smooth: without it the game cuts the art to the
old low-resolution outline. Its `lens` circles together cover the opening and reach 2 to 3
pixels under the rim.
