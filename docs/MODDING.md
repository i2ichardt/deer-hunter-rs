# Replacing the game's art

1. Export the original sprites (they stay private in `orig/`):

   ```powershell
   cargo run -p dh-sprites --target x86_64-pc-windows-msvc -- export
   ```

   This writes `orig/sprites/<DLL>/<SPRITE>.png` and `orig/sprites/sprites.csv`, which lists every sprite with its size.

2. Copy the sprites you want to change to `mods/<DLL>/<SPRITE>.png`, for example `mods/CTRLS/CREDITS_N.png` (the "Game Credits" button), and edit them.

3. Start the game with `tools\run.ps1`. It loads `mods\` by default; `-Mods <folder>` picks another folder. The log (`orig/game/dh_ddraw.log`) says how many sprites each art file had replaced, and why a file was skipped.

Rules for now:

- A replacement must be exactly the original sprite's size.
- Any PNG works. Colours are matched to the nearest colour of the game's 256-colour palette for that art file; pixels with alpha below 128 are transparent. To control the colours exactly, edit the exported indexed PNG without changing its palette.
- `mods/` is git-ignored, because edits of original art are derived from the game. Art you made yourself can be committed elsewhere.

Next step (not built yet): sprites at a higher resolution than the original, drawn at present time into a high-resolution frame.
