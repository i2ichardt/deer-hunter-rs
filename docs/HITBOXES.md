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

1. **Choose your Deer Hunter HD folder** with the button at the top (Chrome or Edge), then
   your pack. The pictures then load by themselves and everything saves into the right
   place. Without a folder, you pick each picture yourself and files save to Downloads.
2. **Choose *Deer*, then pick a picture.** They are grouped by the way the deer faces and
   what it is doing, and *Play* shows a whole movement. *Choose a picture file* opens any
   other PNG, such as a tree. The hit areas start as the picture's visible shape, or as
   the ones you saved before for a deer in your pack.
3. **Paint the hit areas.**
   - *Kill zone* (red): the heart and lung area on a deer.
   - *Body (wounds)* (grey): anywhere else a shot should hit.
   - *Miss*: spots that shots should pass through, like the gaps between legs or branches.
   - *Brush size* changes the brush and the mouse wheel zooms. *Undo* (Ctrl+Z) takes back
     a stroke. *Start again from the deer's shape* starts over.
4. **Next: save.** It saves to `mods/DEER/hit/` in your game folder. For a sprite that
   isn't a deer, don't choose a folder: the file goes to Downloads, and you move it to
   `mods/<DLL>/hit/` yourself, using the folder the sprite came from.
5. Restart the game. Masks load when the game starts.

The same page also sets where the rifle scope, shotgun and crossbow aim, for art packs with
their own weapon pictures.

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
