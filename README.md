# Deer Hunter HD (deer-hunter-rs)

A mod for **Deer Hunter** (Sunstorm Interactive, 1997, Windows) that runs the game in a
modern window, at higher resolution, with replaceable art, and with its game code rebuilt
in Rust.

![The original main menu (left) and the same screen with a modern art pack (right)](docs/images/before-after-menu.jpg)

- **Runs on Windows 10 and 11** in a window of any size (drag its edges) or in full screen
  (Alt+Enter). With a pack, hunts fill a wide screen with more of the scenery.
  The original exclusive full screen mode is no longer needed.
- **Art packs**: every sprite, button and background can be replaced with high-resolution
  art. You can make packs with AI tools, or paint your own. A
  [beginner's guide and a Pack Maker](#make-your-own-art) help you do it.
- **Hit boxes**: a small browser tool paints where a deer or a tree can be hit, including
  a deer's kill zone.
- **Deer debug menu (F10, in the hunt view)**: brings a deer into view and makes it walk or run
  N/NE/E/SE/S/SW/W/NW (as seen from you), stand, eat/scrape or drop, over and over, with a
  line at the top naming the art the game shows, to check each animation's direction.
- **Deer in different coats**: an art pack can bring gray, red, piebald, black, white and
  albino deer next to the usual brown ones, the rare ones seldom.
- **Does, young bucks and bigger racks**: a pack can also bring its own deer, each kind in
  every coat, running with the tail up and seen from every side, also straight toward you.
- **In-game settings (F9)**: scroll speed, display mode, window size, art pack, NVIDIA RTX
  Video Super Resolution and the game's cheat codes.
- **Hold your breath**: hold Shift while aiming and the sway shrinks to a quarter for up to
  5 seconds. Hold too long and you're winded for 3 seconds, with a shakier aim.
  With a pack that has the sounds, you hear the breath go in and out.
- **Fixes**: the help pages open again (Windows 11 can't show the old .HLP files), the
  map no longer glitches after walking, frames are paced smoothly, and edge scrolling runs
  at the same speed on any PC.
- **Rust port**: all 671 game functions are rewritten in Rust and patched into the running
  game, so the game can be changed in readable code.

**No game files are in this repository.** You need your own copy of the Deer Hunter CD.
Everything taken from it goes to `orig/`, and art packs go to `mods/`. Both folders are
git-ignored. Don't commit or share them, because they contain the original game or are
made from it.

## Screenshots

| | |
|---|---|
| ![Main menu](docs/images/main-menu.jpg) | ![F9 settings](docs/images/settings-f9.jpg) |
| Main menu with an AI-made art pack | The F9 mod settings |
| ![Choosing a hunting area](docs/images/location-picker.jpg) | ![The map screen](docs/images/map-screen.jpg) |
| Choosing a hunting area | The map screen (Indiana winter) |
| ![Hunting options](docs/images/hunt-options.jpg) | ![The trophy room](docs/images/trophy-room.jpg) |
| Choosing a weapon and extras | The trophy room |
| ![The hunt view](docs/images/hunt-view.jpg) | ![Looking through binoculars](docs/images/binoculars.jpg) |
| The hunt view | Looking through the binoculars |

## Easy install (no programming tools)

1. Download **DeerHunterHD.zip** from the
   [Releases page](https://github.com/i2ichardt/deer-hunter-rs/releases) and unzip it
   (right-click, *Extract All...*).
2. Put your Deer Hunter CD in the drive and double-click **Install Deer Hunter HD**. Or
   drag the CD drive or your disc image (`.bin`, `.cue` or `.iso`) onto it. Or double-click it and pick
   the image or `DEERHUNT.EXE`.
3. Click **Yes** to play. From then on, use the **Deer Hunter HD** icon on the desktop or
   in the Start menu.

The installer copies the game to `C:\Users\<you>\Deer Hunter HD`, adds the mod and any
art packs in your `mods/packs` folder, and makes the icons. It checks that your copy is the 1997 US release the
mod is made for. If Windows says "Windows protected your PC", click *More info*, then
*Run anyway*. To uninstall, delete that folder and the icons.

`tools\package.ps1` builds this zip (in `dist/`).

## Install (to build the mod yourself)

You need:

- Windows 10 or 11.
- Your Deer Hunter CD, or an image of it (`.bin`/`.cue`).
- [Rust](https://rustup.rs) with the 32-bit Windows target, and the Visual Studio C++
  build tools (the "Desktop development with C++" workload).
- Python 3 with Pillow and NumPy (`pip install pillow numpy`), for the art tools.

Then, in PowerShell in this folder:

```powershell
rustup target add i686-pc-windows-msvc
powershell -File tools\setup.ps1 -Image "D:\path\to\Deer Hunter.bin"
```

`setup.ps1` copies the game from the disc image to `orig/game`, checks that the EXE is the
version this mod expects (it prints `IMAGE OK`), and exports the original art to
`orig/sprites` and `orig/pictures` for you to work from.

Build output goes to `C:\dev\cargo-target\deer-hunter-rs` (see `.cargo/config.toml`), so
it stays out of OneDrive and other synced folders.

## Play

```powershell
tools\run.ps1
```

This builds the mod, copies its `ddraw.dll` next to `DEERHUNT.EXE` in `orig/game` and
starts the game. After the first build you can also start `orig\game\DEERHUNT.EXE`
directly.

**Ctrl+Shift+F12 always closes the game**, even if it stops responding.

| Command | What it does |
|---|---|
| `tools\run.ps1` | Play with the Rust code and your F9 settings |
| `tools\run.ps1 -Original` | Run the original game code (still windowed, still with art packs) |
| `tools\run.ps1 -Scale 3` | Use this window size for this run, whatever F9 says |
| `tools\run.ps1 -Mods D:\my-mods` | Load mods from another folder instead of `mods\` |
| `tools\run.ps1 -AutoQuit 60` | Close the game by itself after 60 seconds |

The log is `orig/game/dh_ddraw.log`. It shows which art pack loaded, how many sprites
were replaced, and why a file was skipped.

## The i2ichardt Pack

The **i2ichardt Pack** is the art pack that comes with the
[download](https://github.com/i2ichardt/deer-hunter-rs/releases). It is not in this repo. It has new art for the
menus, buttons, weapons, trees and all four hunting areas, and deer from a 3D model: does
and four sizes of buck, each in eight coats. After the easy install it is already chosen.
To use it with a build of your own, copy it to `mods/packs/`, press F9, set **Art pack** to
`i2ichardt Pack` and choose **Restart the game to apply**. `setup.ps1` must have run first,
because the pack's full-screen pictures are matched through `mods/pictures/index.txt`,
which setup writes.

The pack was made from the original art, so it's only for people who own the game.

## In-game settings (F9)

Press **F9** at any time in the game. Click a row or use the mouse wheel to change it
(right click goes back), or use the arrow keys. F9 or Esc closes the menu.

| Setting | What it does |
|---|---|
| Hold breath (Shift) | On or off: holding Shift while aiming steadies the sway for up to 5 seconds |
| Hunt view scroll speed | How fast the view turns when the mouse is at a screen edge, from 10% to 400% of the original |
| Display | Windowed, or full screen (Alt+Enter also switches) |
| Window size | From 640x480 up to the largest size that fits your screen. You can also drag the window's edges or maximize it |
| Widescreen hunts | More scenery beside the hunt on a wide screen instead of black |
| RTX Video Super Resolution | On NVIDIA RTX cards, also upscales the picture on the GPU |
| Art pack | `Original`, or any folder in `mods/packs/` |
| Hunting guide | Who talks to you on the hunt, when the art pack has guides of its own. The `Original` art keeps the voice of 1997 |
| Doe in heat, Stealth, Show deer on the map | The game's own cheats (`dhdoeinheat`, `dhstealth`, `dhbambi`). Deer you harvest with them are marked "Cheated!" |

Display and window size change at once. The game prepares its art for the size it starts
in, so after a big change a restart gives the sharpest picture. The art pack and the
hunting guide need a restart: the menu then shows **Restart the game to apply**, which
restarts it for you. Settings are saved in `mods/settings.ini`.

The game's picture is 4:3 and never stretched. Where the screen or a maximized window is
wider, hunts and the target range show more of the scenery on both sides (*Widescreen hunts*
in F9, packs only). In the menus, on the map and with the Original art the sides stay black.

## Make your own art

You don't need to draw or write code. The guide shows how the i2ichardt Pack was made, and
the Pack Maker does the fiddly parts for you.

### The guide

`tools/modding-guide.html` starts with one tree and goes on to hunt views, weapons, deer,
trophy mounts, buttons and the hunting guide's voice. It has photos of each step, prompts
you can copy, what the AI tools cost, and a list of things that go wrong with how to fix them.

| | |
|---|---|
| ![The first page of the guide](docs/images/guide.jpg) | ![A part of the guide with a prompt to copy](docs/images/guide-prompts.jpg) |
| The guide starts here | Every kind of art has prompts to copy |

### The Pack Maker

`tools/pack-maker.html` shows every picture in the game and gives you a prompt for it. Drop in
what the AI drew: it is cut out, fitted and saved to your pack. It also joins hunt views into
a full circle, and **Check my pack** finds common mistakes. It needs Chrome or Edge.

| | |
|---|---|
| ![Cutting out and fitting a tree](tools/guide-images/pack-maker-fit.jpg) | ![Looking round a finished hunt view](tools/guide-images/pack-maker-look.jpg) |
| Cutting out and fitting a tree | Looking round a new hunt view |
| ![A hunt with art from the Pack Maker](docs/images/pack-maker-hunt.jpg) | ![The hitbox editor with a kill zone painted on a deer](docs/images/hitmask-editor.jpg) |
| Trees, bushes and a view saved by the Pack Maker, in the game | The hitbox editor: where a shot counts |

### How to open them

1. Install the game first (see [Easy install](#easy-install-no-programming-tools)).
2. Open the *Deer Hunter HD* folder in your user folder (`C:\Users\<you>\Deer Hunter HD`) and
   double-click `modding-guide.html` or `pack-maker.html`. They come with release 1.3 and later.
3. In the Pack Maker, choose your *Deer Hunter HD* folder.

### More to read

- **[docs/MODDING.md](docs/MODDING.md)**: how art packs work, and how to make one by hand,
  with Real-ESRGAN or with Grok Imagine.
- **[docs/HITBOXES.md](docs/HITBOXES.md)**: how to change where things can be hit, with
  the hitbox editor.

## For developers

The game's code is rebuilt function by function in Rust, in the style of
[f4decomp](https://f4decomp.com/), but matched by behaviour instead of by bytes:

1. `dh-analyze` finds every function in `DEERHUNT.EXE` and tracks it in
   `config/functions.csv`.
2. Each function is rewritten in Rust in `crates/dh-game`, with the same calling
   convention and object layout.
3. `crates/dh-ddraw` builds a `ddraw.dll` that the game loads instead of the system one.
   On startup it patches each Rust function over the original (a `jmp` at its first
   byte). It also implements DirectDraw itself, which is where the art and resolution
   changes happen.
4. Any port can be switched off (`tools\run.ps1 -Skip 4044e0`) to compare it with the
   original.

```powershell
cargo run -q --release -p dh-analyze -- disasm 0x4044e0   # read a function
cargo run -q --release -p dh-analyze -- xrefs 0x4044e0    # who calls it
cargo run -q --release -p dh-analyze -- progress          # how far along it is
```

| Path | What |
|---|---|
| `crates/dh-game` | The Rust ports (`engine/` = Sunstorm engine, `game/` = Deer Hunter) |
| `crates/dh-ddraw` | The `ddraw.dll`: DirectDraw, art packs, settings menu, hit masks |
| `config/functions.csv` | Every function: address, size, status, name, notes |
| `tools/` | Disc extraction, sprite export, art tools, hitbox editor, run scripts |
| `docs/NOTES.md`, `docs/HITS.md`, `docs/SPRITEMAP.md` | What is known about the program and its file formats |
| `docs/STANDARDS.md` | Rules for a port to count as done |

Function status: `todo`, then `ported` (a Rust version is hooked in), then `verified`
(played and compared with the original). `lib` (MFC 4.2 and the MSVC 5 runtime) and
`thunk` (import stubs) are not ported. Progress is in [docs/PROGRESS.md](docs/PROGRESS.md).

## Credits

The shotgun, compound bow and arms in the **i2ichardt Pack** are models created with
Meshy (https://www.meshy.ai), rendered into sprites with Blender.

Its deer sprites: Deer model: 3D whitetail buck created with Meshy (https://www.meshy.ai), licensed under CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/). Rendered into sprites with Blender.
