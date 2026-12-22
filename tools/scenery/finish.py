"""Last touches: Colorado's sky join closed; target range hills and lawn brought to natural greens."""
import sys,numpy as np
from PIL import Image
from scipy import ndimage as nd
Image.MAX_IMAGE_PIXELS=None
def sv(a,p): Image.fromarray(a.clip(0,255).astype(np.uint8)).save(p,compress_level=3)
if sys.argv[1]=="MAP2":
    p="out/pictures/MAP2/150.png"; a=np.asarray(Image.open(p).convert("RGB")).astype(np.float32); k=6
    print("before",np.abs(a[:700,0]-a[:700,-1]).mean())
    d=nd.gaussian_filter1d(a[:,:k].mean(1)-a[:,-k:].mean(1),6,axis=0); fade=np.clip((880-np.arange(len(a)))/80,0,1)[:,None]; d*=fade; n=420
    t=np.linspace(.5,0,n)[None,:,None]; a[:,:n]-=d[:,None]*t; a[:,-n:]+=d[:,None]*t[:,::-1]
    print("after",np.abs(a[:700,0]-a[:700,-1]).mean()); sv(a,p)
else:
    p="out/pictures/MAP4/129.png"; a=np.asarray(Image.open(p).convert("RGB")).astype(np.float32); r,g,b=a[...,0],a[...,1],a[...,2]
    L=a@np.array([.3,.59,.11],np.float32); up=np.clip((1376-np.arange(len(a)))/4,0,1)[:,None]
    teal=np.clip((g-r-6)/18,0,1)*np.clip((b-r-4)/18,0,1)*np.clip((150-L)/40,0,1)*up
    b2=b+(np.minimum(b,g*.80+r*.05)-b)*teal*.8; r2=r+(g*.74-r).clip(0)*teal*.8
    f=(1-up)*.24; q=np.stack([r2,g,b2],-1); q=q+(L[...,None]-q)*f[...,None]; sv(q,p)
im=Image.open(p); s=Image.new("RGB",(1600,1000)); W,H=im.size
r=Image.new("RGB",(W,H)); r.paste(im.crop((W//2,0,W,H)),(0,0)); r.paste(im.crop((0,0,W//2,H)),(W-W//2,0)); s.paste(r.resize((1600,500)),(0,0)); s.paste(r.crop((W//2-800,H//4,W//2+800,H//4+500)),(0,500)); s.save(f"look/fin{sys.argv[1]}.png")
