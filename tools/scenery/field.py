"""New foreground field under the kept treeline: 4 pieces round the panorama, drawn at the same time."""
import sys,json,time,numpy as np
from pathlib import Path
from PIL import Image
from scipy import ndimage as nd
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0,str(__import__("pathlib").Path(__file__).resolve().parents[1]))
import nanobanana_art as nb
Image.MAX_IMAGE_PIXELS=None
W_={"MAP1":(1480,"a snow-covered Indiana corn field in January under an even overcast sky, bare woods at the far edge",
 "smooth wind-packed snow with low soft drifts and fine ripples, a scatter of short broken tan corn stubble and a few thin dry grass stems poking through here and there, sparse and random; crisp snow grain close to the camera; flat shadowless light"),
"MAP2":(1290,"a green subalpine meadow in the Colorado Rocky Mountains on a clear summer morning, spruce and aspen forest at the far edge",
 "upright knee-high natural meadow grass and sedge in mixed greens with some tan seed heads and a light random scatter of small wildflowers (white yarrow, a few blue and yellow), every blade crisp, no wind blur")}
m=sys.argv[1]; G,scene,fg=W_[m]; n=4
p=f"out/pictures/{m}/150.png"; tl=Path(f"out/tl_{m}.png")
if not tl.exists(): Image.open(p).save(tl,compress_level=1)
oa=np.asarray(Image.open(tl).convert("RGB")); H,W,_=oa.shape; step=W//n; side=H; ov=(side-step)//2
def piece(i):
    cols=(np.arange(side)+i*step-ov)%W; f=Path(f"raw/{m}_field_{i}.png")
    if not f.exists():
        g=oa[:,cols].copy(); g[G:]=(255,0,255)
        pr=(f"Image 1 is a photograph of {scene}, with the lower part (the open field in front of the trees) missing and filled with magenta. Fill the magenta part with the open field, "
            f"photographed from standing height with a sharp lens: {fg}; detail gets larger toward the bottom edge, everything in sharp focus, no blur, no painterly look, even brightness from left to right, no vignette. "
            "Keep the top part exactly as it is. No trees, bushes, rocks, tracks, animals, people or paths in the field. No text.")
        t=time.time(); img,use=nb.call("gemini-nano-banana-3",[{"text":pr},nb.png_part(Image.fromarray(g).resize((2048,2048),Image.LANCZOS))],"1:1","4K"); img.save(f)
        open("calls.jsonl","a").write(json.dumps({"key":f.stem,"px":img.size,"s":round(time.time()-t),"tokens":use.get("candidatesTokenCount")})+"\n")
    return cols,np.asarray(Image.open(f).convert("RGB").resize((side,H),Image.LANCZOS)).astype(np.float32)
with ThreadPoolExecutor(4) as ex: P=list(ex.map(piece,range(n)))
row=np.mean([q[1][G:].mean(1) for q in P],0)          # every piece brought to the same colours row by row, and evened left to right
old=nd.gaussian_filter1d(oa[G:].astype(np.float32).mean(1),60,axis=0)
acc=np.zeros((H,W,3),np.float32); ws=np.zeros((1,W,1),np.float32); w=np.ones(side,np.float32); r=np.linspace(0,1,2*ov+2)[1:-1]; w[:2*ov]=r; w[-2*ov:]=r[::-1]
w=w*w*(3-2*w)
for cols,q in P:
    lo=np.dstack([nd.gaussian_filter(q[G:,:,c],(150,350),mode="nearest") for c in range(3)])
    q[G:]+=nd.gaussian_filter1d(.5*row+.5*old,60,axis=0)[:,None]-lo if m=="MAP1" else .8*(nd.gaussian_filter1d(row*.6+old*.4,60,axis=0)[:,None]-lo)
    acc[:,cols]+=q*w[None,:,None]; ws[:,cols]+=w[None,:,None]
o=acc/ws
if m=="MAP2": G=1318  # the pieces repeat the old strip above this row
t=np.clip((np.arange(H)-(G-30))/70,0,1)[:,None,None]
# meet the kept strip in colour at the join
a=oa.astype(np.float32); jo=nd.gaussian_filter1d(a[G-60:G].mean(0),120,axis=0,mode="wrap")-nd.gaussian_filter1d(o[G+10:G+70].mean(0),120,axis=0,mode="wrap")
o+=jo[None]*np.exp(-np.clip(np.arange(H)-G,0,None)/260)[:,None,None]
o=(a*(1-t)+o*t).clip(0,255).astype(np.uint8); im=Image.fromarray(o); im.save(p,compress_level=3)
s=Image.new("RGB",(1600,1500)); s.paste(im.resize((1600,500)),(0,0)); s.paste(im.crop((W//3,H-1000,W//3+1600,H)),(0,500)); s.save(f"look/f{m}.png"); print(m,"ok wrap",np.abs(o[:,0].astype(int)-o[:,-1]).mean())
