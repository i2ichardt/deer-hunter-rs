# Making art packs

An art pack replaces the game's pictures with your own: sprites (deer, weapons, buttons,
trees), full-screen pictures (menus, hunt panoramas, map ground) and the backgrounds the
game builds itself. You can paint the art by hand, upscale the original with Real-ESRGAN,
or have Grok Imagine draw new art. Packs are picked in the F9 menu.

**New to this?** Open `tools/modding-guide.html` in Chrome or Edge: a step-by-step guide with
photos and prompts. `tools/pack-maker.html` does the cutting out, fitting and saving for you,
and needs only an installed game. This page is the reference, for making packs by hand.

Before you start, run `tools\setup.ps1` once (see the [README](../README.md)). It exports
the original art that you work from:

- `orig/sprites/<DLL>/<SPRITE>.png`: every sprite, and `orig/sprites/sprites.csv`, which
  lists them with their size and what they are.
- `orig/pictures/<FILE>/<ID>.png`: the full-screen pictures.

These exports are made from your copy of the game. Keep them, and anything made from them,
to yourself.

## 1. Where things are

The game keeps its art in five files. Each one is a folder in a pack:

| Art file | What's in it |
|---|---|
| `CTRLS` | Buttons, the toolbar, weapons as you hold them (rifle scope, shotgun, bow), binoculars, the hunting options, the deer-sign pictures, the compass and wind arrows |
| `DEER` | Every frame of every deer animation (walk, run, eat, scrape, fall) in each direction |
| `MAP1` | Indiana winter: trees, bushes, rocks, and the tiny tree dots on the map |
| `MAP2`, `MAP3` | The other two hunting areas, with the same kinds of sprites |
| `MAP4` | The target range: targets, arrows and bullet holes |

Full-screen pictures are under `pictures/`:

| Picture | What it is |
|---|---|
| `pictures/DEERHUNT/132` | The main menu |
| `pictures/DEERHUNT/159` | The hunting options dialog |
| `pictures/DEERHUNT/142`, `144` | The location picker board and the map screen board |
| `pictures/DEERHUNT/157` | The toolbar along the bottom |
| `pictures/MAP1/150` (and `MAP2`, `MAP3`) | The hunt panorama: the 360° view around you, 2560 x 800 |
| `pictures/MAP1/152` (and `MAP2`, `MAP3`) | The map's ground, seen from above |
| `pictures/MAP4/129` | The target range panorama |

To find a sprite, look through `orig/sprites/<DLL>/` or search `orig/sprites/sprites.csv`.
Buttons come in pairs or triples: `_N` is normal, and `_P` or `_I` is pressed or
highlighted.

**Three pictures for every button.** Some buttons have only two pictures in the game. Your
pack can add the third in `CTRLS/hd/`, and the game shows it:

| Buttons | The game has | Add |
|---|---|---|
| Main menu: `SNH`, `TRO`, `HTP`, `LDH` | `SNH2` normal, `SNH1` mouse over | `SNH3.png` pressed |
| `CREDITS`, and the toolbar's `CALL`, `HELP`, `HUNT`, `MAP`, `QUIT`, `RESET` | `_N` normal, `_I` mouse over | `_P` pressed |
| Hunting options: `RIFLE`, `SHOTGUN`, `BOW`, `TREEST`, `BOTTLE`, `ATRSCNT`; toolbar: `AIM`, `LOOK` | `_N` normal, `_P` chosen | `_I` mouse over |

Give all three the same outline, because the game's own low-resolution sprite underneath is
the one of the state it does have. `tools/menu-art` makes the i2ichardt Pack's set.

## 2. The pack folder

A pack is a folder in `mods/packs/`. Its name is what the F9 menu shows.

```
mods/
  packs/
    My Pack/
      CTRLS/
        hd/
          RIFLE.png          high-resolution art for the sprite RIFLE
          OK.png
        OK.png               optional: a new low-resolution shape for OK (see step 4)
      DEER/
        hd/
          STANDE01.png
      MAP1/
        hd/
          TREE01.png
      pictures/
        DEERHUNT/
          132.png            a new main menu
        MAP1/
          150.png            a new hunt panorama
      textures/
        640x56_f6927d1bb8a08d8a.png
      voice/
        190.wav              a new line for the hunting guide
        doe1.wav
  settings.ini               your F9 settings
```

Then press F9, set **Art pack** to your pack, and choose **Restart the game to apply**.

## 3. High-resolution art (`<DLL>/hd/<SPRITE>.png`)

- Use the sprite's name exactly as in `orig/sprites`, as a PNG.
- Any size works: the picture is stretched over the sprite. Make it **4 times the
  original size** (the original's width and height times 4), so it stays sharp at every
  window size.
- Use transparency for everything that isn't part of the sprite. Soft edges are fine:
  partly transparent pixels are blended with what's behind them.
- Keep the same layout as the original: the deer's feet, the gun's barrel, the button's
  edges should be where they were. The game places, flips and hit-tests the sprite by its
  original pixels.
- **See-through parts stay see-through.** The rifle scope lens and the binocular lenses
  are pure red (255, 0, 0) in the original sprite: the game shows the zoomed view
  there. Leave those areas fully transparent in your art.
  For smooth edges also give the sprite an aim file with `lens=X,Y,R` circles that cover
  the opening and reach a little under its rim (`tools/binoculars` has an example).
  The Pack Maker writes it for the binoculars.
- The game keeps the resized art in `mods/cache/<pack>` so screens open at once the
  next time. Changing a picture (or its aim file) makes it redo that part by itself;
  deleting the cache folder is always safe.

## 4. When the new art has a different shape (`<DLL>/<SPRITE>.png`)

The game still draws its original low-resolution sprite, and your HD art goes on top of
it. Where your art is transparent but the original sprite isn't, the old pixels show
through. That looks like a thin outline, an old frame around a button, or old letters
behind new ones.

To fix it, give the pack a low-resolution sprite with your art's outline:

- Same name, in `<DLL>/` instead of `<DLL>/hd/`, at **exactly the original size**.
- Start from the exported sprite in `orig/sprites/<DLL>/` and keep its palette.
- Paint pixels that should be empty with the transparent colour (palette index 1, the
  magenta 255, 0, 255), or give them alpha below 128.

The low-resolution sprite also decides where shots hit, unless you give it a hit mask
(see [HITBOXES.md](HITBOXES.md)). Don't make a deer or a tree much smaller than its art,
or shots will pass through visible parts.

HD art may reach a little outside the old sprite's outline, but not far.

### Deer of your own (`DEER/looks/<kind>/<coat>/`)

The game has few deer pictures: none of a deer running toward you, and one buck for all
sizes. A pack can bring its own set, with every pose from every side and in several kinds:

```text
DEER/looks/
  kinds.txt                       doe = 30   (does in a hundred deer)
  coats.txt                       how often each coat is seen (see below)
  doe/ young/ mid/ big/ giant/    the kinds you have; the nearest one stands in for the rest
    poses.txt                     sizes, timing and kill zones
    brown/ red/ ...               one folder per coat
      RUNS00.webp RUNS01.webp ... <POSE><SIDE><number>, .webp or .png
```

- Poses: `STAND`, `EAT`, `SCRAPE`, `WALK`, `RUN`, `DEAD`. Sides: `E` (to the right), `SE`,
  `S` (toward you), `NE`, `N` (away). The other three are mirrored. A kind needs all of them.
- A buck's kind follows the points the game gives it: `young` up to 6, `mid` up to 10, `big`
  up to 16, `giant` above. A `doe` counts 0 points and has its own mount,
  `CTRLS/hd/DOE.png` (and `CTRLS/coats/<coat>/hd/DOE.png`). There is always a buck in a hunt.
- `poses.txt`: `canvas=W,H,D` is the size of the whole picture in the game's own pixels (330
  at most) with the feet `D` above its bottom; `pose=RUN,12,540,loop` is the number of
  pictures, the milliseconds for all of them, and `loop` or `once`; then a line per picture,
  `RUNS00 x,y,w,h x,y x,y ...`: where the file sits in the canvas, and the outline of the
  heart and lungs. A shot hits where the picture is solid and kills inside that outline.
- **Kind** in the F10 menu goes through the kinds. `tools/meshy-deer-coats/sets.py` makes all
  of this from a 3D model.

The original art and packs without the folder are not touched by any of it.

### Deer in other coats (`DEER/coats/<coat>/hd/`)

A pack can bring the deer in more than one coat. Each coat is a folder with the same
pictures as `DEER/hd`, under the same names, with the deer in the same place:

```
DEER/
  hd/STANDE01.png ...               the usual deer
  coats/
    coats.txt                       how often each coat is seen
    piebald/hd/STANDE01.png ...
    albino/hd/STANDE01.png ...
```

Every deer of a hunt gets a coat when it appears and keeps it. `coats.txt` has a line per
coat, `name = number`; the numbers are shares of the total, `brown` is the usual deer, and
0 switches a coat off. Shots hit by the usual deer's outline, so keep the shape.
The deer's mount in the trophy room keeps its coat: put `DEER1.png` to `DEER4.png` in that
coat in `CTRLS/coats/<coat>/hd/`, next to the usual ones in `CTRLS/hd`. A coat without them
gets the usual mount. **Coat** in the F10 menu goes through the coats. `tools/meshy-deer-coats` has the scripts
that made the coats from a 3D model.

## 5. Full-screen pictures (`pictures/<FILE>/<ID>.png`)

- Same names as `orig/pictures`, any size. 4x (2560 x 1920 for a 640 x 480 screen) is
  sharp at every window size.
- The mod recognises pictures through `mods/pictures/index.txt`, which
  `tools/extract_pictures.py` writes. Run it again if that file is missing.
- **Hunt panoramas wrap around.** `MAPn/150` is a 360° view, so its right edge must
  continue seamlessly into its left edge.
- **Keep the horizon where it was.** Trees, bushes and deer are placed on the original
  picture's ground line. If your horizon is higher or lower, they'll float or sink.
- **The trophy room's wall (`DEERHUNT/146`) can be any picture.** The text beside the mounts
  turns light or dark to suit what is behind it, with a soft edge so it stays readable.
- The map ground (`MAPn/152`) is seen from high above. Close-up grass looks far too big
  next to the map's tree dots.

## 6. Pictures the game builds itself (`textures/`)

Some backgrounds are assembled by the game while it runs, and have no file of their own.
Start the game with `tools\run.ps1 -Dump`: every one it builds is saved to
`orig/dump/textures/<width>x<height>_<hash>.png`. Put your version in the pack's
`textures/` folder under the same name.

### The guide's voice (`voice/<ID>.wav`)

A pack can have its own hunting guide. Save each line as a WAV file named after the number
the original sound has in `DEERHUNT.EXE`. What each line says is in the voice section of
`tools/modding-guide.html`:

| File | When it plays |
|---|---|
| `190`, `191` | the hunt starts |
| `192` to `198` | nothing has happened for a while (`193` is about the cold and plays at one place only, `198` is about the wind) |
| `199`, `200`, `205` | the deer was hit in the wrong place and runs |
| `201` to `204` | the deer was hit in the kill zone |
| `206` to `210` | a click on a deer in the binoculars: up to 5 points, 6 or 7, 8 or 9, 10 or 11, 12 and more |
| `211` to `213` | a shot into the woods that may scare the deer off |
| `214` to `220` | the target range: `214` bull's-eye, `217` kill zone, `220` some other hit, `215`, `216` and `219` a miss (`218` is never used) |
| `221` to `223` | a new trophy on the wall |
| `241` | the deer is too small for the trophy room |
| `doe1` to `doe9` | a click on a doe in the binoculars, picked at random (the original has none, so without them a doe gets the line for up to 5 points) |
| `breath-in`, `breath-out` | Shift is pressed while aiming, to hold the breath; it is let go or runs out (the original has neither) |

- Save them as 16-bit PCM, mono, at 44100 Hz or less. Other files are skipped, and
  `dh_ddraw.log` says why.
- A line you leave out keeps the original voice. The Original art always keeps all of it.
- Cut the silence off both ends, and make the lines about as loud as the originals.
- Use a voice you have the right to share. Don't clone the original actor.

A pack can also have several guides. Give each one a folder in `voice/`, such as
`voice/Man/190.wav` and `voice/Woman/190.wav`. The player picks one with **Hunting guide**
in the F9 menu, which shows the folders' names. Without a choice the game uses the lines
straight in `voice/` (the menu calls that guide Standard), or else the first folder by
name. A line the chosen guide doesn't have keeps the original voice.

## 7. Making a pack with AI

### Real-ESRGAN upscaling (free, on your PC)

```powershell
python tools/hd_upscale.py              # every sprite
python tools/hd_upscale.py CTRLS DEER   # only these art files
```

This upscales the original art 4x with Real-ESRGAN, which keeps the original look but
sharper. It writes the `AI Upscale` pack. It needs `realesrgan-ncnn-vulkan` in
`C:\tools\realesrgan` (or pass `--exe`). All sprites take about 11 minutes on an RTX
5060.

### Grok Imagine (new art, paid per picture)

```powershell
$env:XAI_API_KEY = "<your xAI API key>"
python tools/grok_art.py --list             # what can be made, and what's done
python tools/grok_art.py DEER/STANDE01      # one sprite
python tools/grok_art.py "MAP1/TREE*"       # several
python tools/grok_art.py pictures           # all full-screen pictures
python tools/grok_art.py --all              # everything not done yet
```

Grok redraws each picture as modern, realistic art, using the original as a guide for
shape and layout. It writes the `AI Redraw` pack (`--pack NAME` for another). It skips
pictures that already exist, so you can stop and continue. `--force` redraws them, which
also overwrites any fixes you made by hand.

Each picture is billed to your xAI account, and the tool prints the cost: about $0.04 to
$0.07 a picture, and roughly $14 for the whole game. Remove the key from your
environment when you're done (`Remove-Item Env:XAI_API_KEY`).

### Check the AI's work

AI art needs a look-over. These are the problems that came up so far, and how to fix
them:

| Problem | Cause | Fix |
|---|---|---|
| Pink or magenta edges | The AI draws sprites on magenta, and some of it stays at the edges | Remove the leftover tint from the edge pixels, or trim the edge by a pixel or two |
| A thin outline or an old frame around something | The original sprite is bigger than the new art | Add a low-resolution sprite with the new outline (step 4) |
| Blurry, odd or misspelled words on buttons | AI can't draw text well | Erase the words and type them with a real font. Use the same font everywhere |
| The normal and highlighted button look different | They were drawn separately | Use one picture for both, and change only the text colour |
| A see-through part is filled in (scope, binoculars) | The AI painted over the red lens | Make the lens area fully transparent again, in the original's exact shape |
| Something unrelated (a forest instead of snow, towers instead of arrows) | The original was too small or too plain to show what it is | Describe it better and redraw it, or leave the original |
| A visible seam in the hunt view | The panorama's left and right edges don't match | Blend the last strip of the right edge into the start of the left |
| Floating trees | The panorama's horizon moved | Move the ground line back to where the original had it |

Tiny sprites, such as the 3 x 3 and 5 x 5 pixel tree dots on the map, are better drawn by
hand or left as they are.

## 8. Sharing a pack

A pack made from the original art is a derivative of the game. That includes upscales and
AI redraws that used the original as a guide. Keep those to yourself. Art you made
entirely yourself is yours to share.

## How it works

Every DirectDraw surface carries a high-resolution layer next to its 8-bit pixels. Sprite
sheets get theirs from the pack's `hd` files, and every blit carries it along, also
through the game's scratch surfaces. When a frame is shown, the mod uses the
high-resolution colour wherever there is one and the original 8-bit pixel everywhere else.
Whatever the game draws straight into memory or with GDI shows its 8-bit pixels.

Limits:

- High-resolution colours ignore palette effects: if the game fades by changing the
  palette, HD art doesn't fade.
- Without HD art, a larger window just enlarges the original pixels.

The sprite format is described in [SPRITEMAP.md](SPRITEMAP.md).

## Credits

The deer sprites in the **i2ichardt Pack**: Deer model: 3D whitetail buck created with Meshy (https://www.meshy.ai), licensed under CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/). Rendered into sprites with Blender.
