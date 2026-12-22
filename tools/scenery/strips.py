import sys,json,time,re
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0,str(__import__("pathlib").Path(__file__).resolve().parents[1]))
import nanobanana_art as nb
from pathlib import Path
COMMON=(" Straight-on eye-level view from the middle of the open field, 300 mm telephoto lens, everything in the distance in crisp sharp focus, "
 "an ordinary documentary photograph, not a painting, no HDR, no bokeh. The line where the field meets the trees is perfectly straight and level across the whole width, "
 "at 62% of the picture height; the woods are continuous from the left edge to the right edge, and the tallest trees take up {h} of the picture height, with irregular natural tops and "
 "irregular spacing, no two trees alike. Below the trees only empty open field, above them only {sky}. No buildings, poles, fences, roads, animals, people, text or border.")
SC={
"MAP1":("A real photograph of the edge of a farm woodlot across a snow-covered field in Indiana in January under an even overcast sky: upright bare leafless oaks, hickories, "
 "maples and ash with grey-brown trunks and fine hazy twig crowns, thin saplings and tangled brown brush along the edge, more grey woods visible through the trunks, only two or three "
 "small dark eastern red cedars low in the brush, a little snow on the ground between the trunks.","about 14%","plain light grey overcast sky"),
"MAP3":("A real photograph of the edge of an Ozark hardwood forest across a tan broom sedge field in Arkansas in late October, clear soft afternoon sun from the left: white oaks and red oaks "
 "in russet and brown-orange, hickories in dull gold, a few still olive green, a rare deep red maple or blackgum, some dark green eastern red cedars and shortleaf pines, grey trunks half hidden in shade, "
 "shrubby brush and tall dry grass along the edge. Natural muted colours, not oversaturated.","about 22%","plain pale blue clear sky"),
"MAP4":("A real photograph of the edge of a mixed forest behind a mown green field in late summer, soft hazy daylight: maples, birches, ash and oaks in varied natural greens, with some dark spruces and white pines, "
 "shaded trunks, shrubs and tall unmown grass along the edge. Natural muted greens, not oversaturated.","about 22%","plain pale hazy sky"),
"MAP2":("A real photograph of the edge of a subalpine forest across a green summer meadow in the Colorado Rocky Mountains, clear morning light: tall narrow Engelmann spruces and subalpine firs of many heights, "
 "some lodgepole pines, a few groves of quaking aspen with white trunks and light green leaves, low willow shrubs along the edge, a few grey dead snags.","about 22%","plain pale blue clear sky"),
}
def one(k):
    m,i=k.split("_"); p=Path(f"raw/{k}.png")
    if p.exists(): return
    t,h,sky=SC[m]; t0=time.time()
    img,use=nb.call("gemini-nano-banana-3",[{"text":t+COMMON.format(h=h,sky=sky)}],"21:9","4K")
    img.save(p); open("calls.jsonl","a").write(json.dumps({"key":k,"px":img.size,"s":round(time.time()-t0),"tokens":use.get("candidatesTokenCount")})+"\n")
    print(k,img.size,round(time.time()-t0),flush=True)
def safe(k):
    try: one(k)
    except Exception as e: print(k,"FAILED",re.sub(r"key=\S+","",str(e))[:300])
with ThreadPoolExecutor(3) as ex: list(ex.map(safe,sys.argv[1:]))
