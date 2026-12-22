import sys,json,time
from pathlib import Path
from PIL import Image
from concurrent.futures import ThreadPoolExecutor
import numpy as np
sys.path.insert(0,str(__import__("pathlib").Path(__file__).resolve().parents[1]))
import nb3_scenery as S, nanobanana_art as nb
W={"TREE01":"a tall mature Engelmann spruce, narrow spire crown, drooping dark green branches with small gaps between them, a short bare trunk at the bottom",
"TREE02":"a broad Colorado blue spruce, dense, blue-green needles, branches down to the ground","TREE03":"a young subalpine fir, neat narrow cone, branches down to the ground",
"TREE04":"a big old Douglas fir, irregular dark green crown with visible layered boughs, a few dead lower twigs","TREE05":"a very tall narrow subalpine fir, thin spire shape, dark green",
"BUSH01":"a rounded mountain willow shrub with narrow grey-green leaves","BUSH02":"a low wide shrubby cinquefoil bush with small yellow flowers beside a little sagebrush",
"BUSH03":"a wide low thicket of mountain willow and bog birch, green leaves"}
pan=Image.open("out/pictures/MAP2/150.png").convert("RGB"); style=pan.crop((2000,900,4400,2100)).resize((1200,600))
def one(n):
    p=Path(f"raw/MAP2_{n}.png")
    if p.exists(): return
    o=Image.open(S.ORIG/f"sprites/MAP2/{n}.png").convert("RGBA"); w,h=o.size
    ratio=min((k for k in S.RATIOS if k!="21:9"),key=lambda k:abs(np.log(S.RATIOS[k]/(w/h))))
    pr=(f"Draw {W[n]}, as a photorealistic photograph matching image 1 (a subalpine meadow in the Colorado Rocky Mountains, summer morning) exactly in light and natural muted colours, so it looks like part of that same photo. "
        "Show the whole plant from the ground up, centred, nothing cropped, a natural irregular outline; a few tall grass blades in front of the base, but no patch of ground, no soil disc and no shadow under it. "
        "Background: perfectly flat solid magenta (#FF00FF), also in every gap between the branches, no sky, no other objects.")
    t=time.time(); img,use=nb.call("gemini-nano-banana-3",[{"text":pr},nb.png_part(style)],ratio,"2K"); img.save(p)
    open("calls.jsonl","a").write(json.dumps({"key":"MAP2_"+n,"px":img.size,"s":round(time.time()-t),"tokens":use.get("candidatesTokenCount")})+"\n")
with ThreadPoolExecutor(4) as ex: list(ex.map(one,W))
