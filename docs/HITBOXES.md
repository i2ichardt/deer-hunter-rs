# Changing where things can be hit

In the original game, a shot hits a deer, tree or bush wherever that sprite has a visible
pixel. A deer is killed only when the shot lands in one fixed rectangle per pose, the
heart and lung area, and anywhere else on the deer wounds it. (Details:
[HITS.md](HITS.md).)

With a **hit mask** you paint those areas yourself, for any sprite:

- Shots can pass through the gaps between a tree's branches.
- A deer's kill zone can follow its real shape in every frame.
- Art that is bigger or smaller than the original can still be hit where it's visible.

## The mask file

A mask is a PNG named after the sprite, in `mods/<DLL>/hit/<SPRITE>.png`. For example,
`mods/DEER/hit/STANDE01.png` is the mask for the deer frame `STANDE01`.

- Any size works. The mask is stretched over the sprite, so you can paint it at the size
  of your HD art.
- **Transparent**: not part of the object. Shots pass through.
- **Red (255, 0, 0)**: a deer's kill zone. Any strong red works (red at least 200, green
  and blue below 64).
- **Any other colour**: solid. On a deer this is a wounding hit. On a tree or bush it
  stops the shot.

Sprites without a mask work as in the original. Masks are used with every art pack,
including the original art. The exception is a pack with deer pictures of its own
(`DEER/looks`, see [MODDING.md](MODDING.md)): those deer are hit where their picture is
solid, and the kill zones are in the pack's `poses.txt`.

## Paint one with the hitbox editor

Open `tools/hitmask-editor.html` in your web browser (double-click it). It runs entirely
on your computer and uploads nothing.

![The hitbox editor with a kill zone painted on a deer](images/hitmask-editor.jpg)

1. **Open the sprite.** Under *Sprite*, choose the PNG from `orig/sprites/<DLL>/`, for
   example `orig/sprites/DEER/STANDE01.png`. To change a mask you made before, also open
   it under *Existing mask*.
2. **Start from the sprite's shape.** This fills the mask with the sprite's visible
   pixels, which is exactly how the original game hits it.
3. **Paint.**
   - *Kill zone (red)*: paint the heart and lung area on a deer.
   - *Solid / wound*: add areas that should be hit.
   - *Pass through (erase)*: remove areas that shots should miss, like the gaps between
     branches.
   - *Brush size* and *Zoom* change the brush and the view. *Mask opacity* and *Show the
     sprite* help you see the sprite under the mask.
   - *Undo* (Ctrl+Z) takes back a stroke. *Clear mask* starts over.
4. **Save mask PNG.** It saves to your Downloads folder under the sprite's name. Move it
   to `mods/<DLL>/hit/`, using the folder the sprite came from (here `mods/DEER/hit/`).
5. Start the game. Masks load when the game starts.

Deer animations have many frames (`STANDE01`, `WALKE01` to `WALKE14`, and so on), and each
frame needs its own mask. A frame without a mask uses the original rules.

## Check it in the game

Every hit on a deer is written to the log, `orig/game/dh_ddraw.log`:

```
deer hit at 112,64: kill zone
deer hit at 40,70: wound
```

The numbers are the hit point in the sprite's own pixels. To find a deer quickly, turn on
**Doe in heat** in the F9 menu. It brings deer close, but the harvest is marked "Cheated!".

To turn all masks off for a test, set the environment variable `DH_HITMASKS=0` before
starting the game.
