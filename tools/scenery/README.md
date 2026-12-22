# Scenery touch-ups

Rebuilds the distant treelines, fields and plant sprites of the hunt maps. Run from an empty work
folder (pictures go to `raw/`, `out/` and `look/`; make those first). `out/` is laid out like a pack.
Needs `GEMINI_API_KEY`, and `DH_PACK` set to the pack whose panoramas are the starting point.

| Step | Command | What it does |
|---|---|---|
| 1 | `strips.py MAP1_0 MAP1_1 ...` | Draws treeline photos from text only (the old art as a guide gave painted-looking trees) |
| 2 | `treeline.py MAP1 MAP1_0,MAP1_1,...` | Mattes the sky out, levels the ground line, joins the pieces round the panorama |
| 3 | `field.py MAP1` (or `MAP2`) | Redraws the open field in four pieces |
| 4 | `finish.py MAP2` / `finish.py MAP4` | Colorado's sky join; target range colours |
| 5 | `colorado_props.py`, then `rekey.py MAP2 TREE01 ...` | Draws and cuts Colorado's trees and bushes |
| 6 | `rekey.py MAP3 TREE01 ...` | Re-cuts Arkansas from the raw pictures of `nb3_scenery.py` (`DH_NB3_RAW`), with no pink |

Raw pictures are reused when they exist, so only missing ones cost anything. Panorama size, the wrap
join and the ground row stay as they were: the game stands trees and deer on that row.
