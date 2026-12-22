# Deer coat scripts

Blender 5.2 and Python scripts that put other coats on the Meshy buck and take its
pictures again, from the same angles as the art pack's brown deer. They write
`<pack>/DEER/coats/<coat>/hd/`; [docs/MODDING.md](../../docs/MODDING.md) says how the game
uses it.

Set these first: `DEER_PACK` (the pack's `DEER` folder, with the brown deer in `hd/`),
`DEER_GLB` (the model), `DEER_WORK` (a folder for the renders) and, if Blender is
elsewhere, `BLENDER`. Then, in this folder:

```
python prepare.py                    the mesh and its textures out of the model
python posmap.py                     where on the deer each texture pixel is
python paint.py                      <work>/skins/<coat>.png
python sheet.py                      a contact sheet, to judge the coats
python render_all.py orig gray red   285 pictures per coat; "orig" is the brown deer
python place.py                      where each picture sits, from "orig" and the pack
python build.py <pack>/DEER/coats gray red
python mounts.py <pack>/CTRLS/coats  the trophy room's mounts, from the pack's CTRLS/hd
```

### Does, young bucks and bigger racks

These make `<pack>/DEER/looks/`, the pack's own deer in every pose from every side:

```
python antlers.py                    which part of the mesh is antler
python noantlers.py                  the doe's head: hair where the antlers were
python sets.py doe brown gray red    420 pictures per kind and coat, with the kill zones
```

The kinds (`doe young mid big giant`) and their sizes, antlers and running are in
`kinds.py`. A set takes about a minute and a half and 7 to 13 MB. `mounts.py` also does the
doe's mount when `CTRLS/hd/DOE.png` is there. Afterwards write `coats.txt` and `kinds.txt`.

`shots.py` has the angles and frames; `lib.py` has the camera. A coat takes about two
minutes on an RTX 5060. A finished picture is skipped, so an interrupted run goes on where
it stopped.

The model, the textures and the art are not in the repository. Deer model: 3D whitetail
buck created with Meshy (https://www.meshy.ai), licensed under CC BY 4.0
(https://creativecommons.org/licenses/by/4.0/); the coats are changes to its texture.
