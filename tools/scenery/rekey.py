"""Re-cuts the Arkansas sprites (and Indiana's) from the raw pictures: the magenta seen through leaves becomes
see-through instead of being painted over, and its tint is taken off the leaves."""
import sys,numpy as np
from pathlib import Path
from PIL import Image
from scipy import ndimage as nd
sys.path.insert(0,str(__import__("pathlib").Path(__file__).resolve().parents[1]))
import nb3_scenery as S, nanobanana_art as nb
RAW=Path(__import__("os").environ.get("DH_NB3_RAW","nb3-raw"))  # raw pictures from nb3_scenery.py
def key(img):
    a=np.asarray(img.convert("RGB")).astype(np.float32); r,g,b=a[...,0],a[...,1],a[...,2]
    m=np.clip(np.minimum(r,b)-g,0,255)           # how much magenta is in the pixel (leaves: blue is never above green)
    al=np.clip(1-(m-14)/190,0,1)
    F=(a-(1-al[...,None])*np.array([255,0,255],np.float32))/np.maximum(al,.08)[...,None]
    r,g,b=F[...,0],F[...,1],F[...,2]
    b=np.minimum(b,np.maximum(g*1.02,0)+4)       # last trace of spill: blue held to green
    dark=lambda x:x.clip(0,255)
    al=np.where(al<.12,0,np.where(al>.93,1,al))
    lab,n=nd.label(al>.3); 
    if n:
        z=nd.sum(np.ones_like(al),lab,range(1,n+1)); keep=np.r_[False,z>60]; al=al*np.where(lab>0,keep[lab],1)*(nd.maximum_filter((lab>0)&keep[lab],5))
    al=np.minimum(al,nd.uniform_filter(nd.grey_erosion(al,3),3)*1.15).clip(0,1)
    return Image.fromarray(np.dstack([dark(r),dark(g),dark(b),al*255]).astype(np.uint8),"RGBA")
class G:
    def out(self,rel): p=Path("out")/rel; p.parent.mkdir(parents=True,exist_ok=True); return p
def one(m,n):
    pan=Image.open(f"out/pictures/{m}/150.png").convert("RGB"); hz=1185 if m=="MAP2" else S.GROUND[m]
    band=np.asarray(pan.crop((0,hz-200,pan.width,hz+200)).resize((1280,50))).reshape(-1,3).astype(np.float32)
    orig=Image.open(S.ORIG/f"sprites/{m}/{n}.png").convert("RGBA"); w,h=orig.size
    src=Path(f"raw/{m}_{n}.png"); src=src if src.exists() else RAW/f"{m}_{n}.png"
    art=S.grade(key(Image.open(src)),band.mean(0),band.std(0),.15)
    if m=="MAP3":  # autumn leaves are russet, never purple: blue under green, green not far under red
        q=np.asarray(art).astype(np.float32); r,g,b=q[...,0],q[...,1],q[...,2]; leaf=np.clip((r-g-18)/30,0,1)
        g2=np.maximum(g,r*(.47 if n.startswith("TREE") else .30)); g=g+(g2-g)*leaf; b=b+(np.minimum(b,g*.62)-b)*leaf; b=np.minimum(b,g*1.03+3)
        art=Image.fromarray(np.dstack([r,g,b,q[...,3]]).clip(0,255).astype(np.uint8),"RGBA")
    if m=="MAP2":  # evergreens: near see-through edges red and blue are held to green
        q=np.asarray(art).astype(np.float32); r,g,b=q[...,0],q[...,1],q[...,2]; e=nd.gaussian_filter(nd.maximum_filter((q[...,3]<245).astype(np.float32),9),2)
        r=np.minimum(r,g*1.28+2)
        r=r+(np.minimum(r,g*1.02)-r)*e; b=b+(np.minimum(b,g*.95)-b)*e; b=np.minimum(b,g*1.08+4)
        art=Image.fromarray(np.dstack([r,g,b,q[...,3]]).clip(0,255).astype(np.uint8),"RGBA")
    if n=="FORG": hd=art.crop(art.getchannel("A").getbbox()).resize((w*4,h*4),Image.LANCZOS)
    else: hd=nb.fit(S.grass_base(art),orig)
    S.write_sprite(G(),m,n,hd)
if __name__=="__main__":
    m=sys.argv[1]
    for n in sys.argv[2:]: one(m,n)
