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

## High-resolution art

Start the game with `tools\run.ps1 -Scale 2` (or 3, 4): the window shows the game that many times larger. The game still runs at 640x480; only the picture is bigger.

Put full-colour art in `mods/<DLL>/hd/<SPRITE>.png`, for example `mods/CTRLS/hd/CREDITS_N.png`. Any size works: it is resized to the scale times the sprite's size, so a 4x picture stays sharp up to `-Scale 4`. Pixels with alpha below 128 are transparent.

How it works: every surface can carry an HD layer next to its 8-bit pixels. Sprite atlases get theirs from the HD files; every blit carries it along (also through the game's intermediate surfaces), and `present` shows the HD colour wherever there is one and the 8-bit pixel through the palette everywhere else. Whatever the game draws straight into memory or with GDI shows its 8-bit pixels again.

Limits for now:

- The sprite's 8-bit shape decides where it is drawn: HD art can be transparent inside it, but cannot reach outside it.
- HD colours ignore palette effects (if the game fades by changing the palette, HD art does not fade).
- Without HD art, `-Scale` just enlarges the original pixels.

## AI-upscaled art

`python tools/hd_upscale.py [DLL ...]` makes 4x HD art for every sprite with Real-ESRGAN (`realesrgan-ncnn-vulkan`, expected in `C:\tools\realesrgan`; `--exe` to change). It reads `orig/sprites` (run `dh-sprites export` first) and writes `mods/<DLL>/hd`. All 289 sprites take about 11 minutes on an RTX 5060. Then run the game with `-Scale 2` or higher. The first screen with HD art loads a few seconds slower.


## Hit masks

`mods/<DLL>/hit/<SPRITE>.png` changes where a sprite can be hit (any size; stretched over the sprite). Transparent: shots pass through. Red (255, 0, 0): a deer's kill zone. Any other colour: solid (a wounding hit on a deer). Sprites without a mask work as in the original. How the game tests hits: docs/HITS.md. `DH_HITMASKS=0` turns the hooks off.


To paint masks, open `tools/hitmask-editor.html` in a browser: open the sprite from `orig/sprites/<DLL>/`, press *Start from the sprite's shape*, paint the kill zone red or erase gaps, then *Save mask PNG* and move the file into `mods/<DLL>/hit/`. Nothing leaves the computer.


## Pictures (splash, menus, hunt panoramas, ground)

`python tools/extract_pictures.py` saves them to `orig/pictures/<FILE>/<ID>.png`. New art goes in `mods/pictures/<FILE>/<ID>.png` (any size) and shows at `-Scale 2` and up.

## New art with Grok Imagine

Set your xAI API key in `XAI_API_KEY`, then `python tools/grok_art.py --list pictures` / `python tools/grok_art.py DEER/STANDE01`. Each call is billed by xAI; it prints the cost.

## Settings (F9)

F9 in the game opens the mod settings: hunt view scroll speed (25% to 400%), saved in `mods/settings.ini`.

## Help

How to Play and the in-hunt Help open the game's own help as a web page (`python tools/hlp2html.py` converts DEERHUNT.HLP to `orig/help/index.html`), which links the offline copy of the old Sunstorm website (`python tools/archive_site.py` saves it to `orig/website`). Windows 10 and 11 can no longer show .HLP files.


## Texture packs

Art lives in packs: `mods/packs/<NAME>/` holds `<DLL>/hd/<SPRITE>.png`, `pictures/<FILE>/<ID>.png` and `textures/`. Pick a pack with F9 (it loads at the next start); the default is the original art. `tools/hd_upscale.py` and `texture_upscale.py` write the `AI Upscale` pack, `tools/grok_art.py` the `Grok` pack (`--pack NAME` for another). Hit masks stay in `mods/<DLL>/hit`.

