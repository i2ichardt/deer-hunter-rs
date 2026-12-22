"""Lays new treeline photos round a panorama: sky matted out, trees set on the ground line,
joined along least-difference cuts, field blended into the old one. Usage: treeline.py MAP1 [...]"""
import sys,numpy as np
from PIL import Image
from scipy import ndimage as nd
Image.MAX_IMAGE_PIXELS=None
P=__import__("os").environ.get("DH_PACK","pack")  # the pack to start from
import os
SRC="backup" if os.path.isdir("backup/pictures") else P+"/"
C={ # number, ground row, wanted tree height (typical), field blend depth, order
 "MAP1":dict(n=150,g=1360,h=380,d=110),"MAP2":dict(n=150,g=1185,h=330,d=200,solid=120),
 "MAP3":dict(n=150,g=1410,h=520,d=110),"MAP4":dict(n=129,g=1378,h=520,d=150)}
def lum(a): return a@np.array([.3,.59,.11],np.float32)
def load(p,lo_=9,hi_=45):
    a=np.asarray(Image.open(p).convert("RGB")).astype(np.float32); H,W,_=a.shape
    # base: strongest step of row brightness, then followed column by column and levelled
    L=lum(a); r=nd.gaussian_filter1d(L.mean(1),3); lo,hi=int(H*.45),int(H*.82); base=lo+int(np.diff(r)[lo:hi].argmax())
    k=W//24; pts=[]
    for i in range(24):
        q=nd.gaussian_filter1d(L[base-60:base+61,i*k:(i+1)*k].mean(1),3); pts.append(np.diff(q).argmax()-60)
    pts=nd.median_filter(np.array(pts,float),5); off=np.interp(np.arange(W),(np.arange(24)+.5)*k,pts); off=nd.gaussian_filter1d(off,300)
    print(p,"base drift",off.min().round(),off.max().round())
    a=np.dstack([nd.map_coordinates(a[...,c],[np.arange(H)[:,None]+off[None],np.broadcast_to(np.arange(W),(H,W))],order=1,mode="nearest") for c in range(3)]).astype(np.float32)
    # sky: smooth surface fitted to sky pixels only, refined so the haze at the treetops counts as sky
    Y,X=np.mgrid[0:H,0:W].astype(np.float32); Y/=H; X/=W
    f=lambda y,x:np.stack([np.ones_like(y),y,y*y,y*y*y,x,x*x,x*y],-1)
    st=8; g=a[:base,:,:][::st,::st]; sm=nd.uniform_filter(np.abs(nd.gaussian_laplace(L[:base],1.5)),25)[::st,::st]
    ys,xs=Y[:base:st,::st],X[:base:st,::st]; ok=ys<.12
    top=np.full(xs.shape[1],0)
    q=np.median(np.abs(nd.gaussian_laplace(L[:int(H*.1)],1.5)))*4+.6
    calm=np.minimum.accumulate(sm<q,0); calm=np.logical_and(calm,nd.shift(calm.astype(int),(-6,0),order=0)>0)
    A=f(ys[calm],xs[calm]); co,*_=np.linalg.lstsq(A,g[calm],rcond=None)
    ymax=nd.gaussian_filter1d(np.where(calm,ys,0).max(0),3); lim=np.percentile(ymax,90)
    sky=(f(np.minimum(Y,lim),X)@co.astype(np.float32)).clip(0,255)
    print("  sky rows to",round(float(lim),3))
    diff=np.abs(a-sky).max(-1)
    top=np.array([np.argmax(c) for c in (nd.uniform_filter(diff,9)>40).T]); th=base-np.median(top)
    al=np.clip((diff-lo_)/hi_,0,1); al=al*al*(3-2*al)
    low=np.clip((Y*H-(base-.45*th))/(.12*th),0,1); al=np.maximum(al,low)
    al[:int(max(0,top.min()-60))]=0
    F=np.where(al[...,None]>.02,(a-(1-al[...,None])*sky)/np.maximum(al[...,None],.02),a).clip(0,255)
    F=np.minimum(F,np.maximum(sky,a)) 
    print(p,"base",round(base/H,3),"tree h",th,"min h",base-np.percentile(top,99),flush=True)
    return np.dstack([F,al*255]),base,th
def rs(a,w,h): # premultiplied resize
    al=a[...,3:]/255; pre=np.dstack([a[...,:3]*al,a[...,3]])
    o=np.dstack([np.asarray(Image.fromarray(pre[...,c]).resize((w,h),Image.LANCZOS)) for c in range(4)])
    al=(o[...,3:]/255).clip(0,1); return np.dstack([(o[...,:3]/np.maximum(al,1e-3)).clip(0,255),al*255])
def cut(A,B): # vertical least-difference path through an overlap; returns weight of B
    e=nd.gaussian_filter(np.abs(A[...,:3]*A[...,3:]/255-B[...,:3]*B[...,3:]/255).sum(-1)+np.abs(A[...,3]-B[...,3]),1.5)+2
    h,w=e.shape; c=e.copy()
    for y in range(1,h):
        p=c[y-1]; c[y]+=np.minimum(p,np.minimum(np.r_[1e9,p[:-1]],np.r_[p[1:],1e9]))
    x=int(c[-1,20:-20].argmin())+20; W=np.zeros((h,w),np.float32)
    for y in range(h-1,-1,-1):
        W[y]=np.clip((np.arange(w)-x)/6+.5,0,1)
        if y: lo=max(0,x-1); x=lo+int(c[y-1,lo:x+2].argmin())
    return W[...,None]
def make(m,files,flips=()):
    c=C[m]; g,d=c["g"],c["d"]
    old=np.asarray(Image.open(f"{SRC}/pictures/{m}/{c['n']}.png").convert("RGB")).astype(np.float32); H,W,_=old.shape
    up=int(c["h"]*1.9); T=[]
    for i,f in enumerate(files):
        a,b,th=load(f,*((30,90) if m=='MAP4' else (9,45)))
        if i in flips: a=a[:,::-1]
        s=c["h"]/th; a=rs(a,round(a.shape[1]*s),round(a.shape[0]*s)); b=round(b*s)
        pad=max(0,up-b); a=np.pad(a,((pad,0),(0,0),(0,0))); b+=pad
        T.append(a[b-up:b+d+40])
    # same light in every piece
    st=[(t[:up][t[:up,:,3]>200][:,:3].mean(0),t[:up][t[:up,:,3]>200][:,:3].std(0)) for t in T]
    M,S=np.mean([x[0] for x in st],0),np.mean([x[1] for x in st],0)
    for t,(a,b) in zip(T,st): t[:up,:,:3]=((t[:up,:,:3]-a)*(1+.7*(S/b-1))+a+.7*(M-a)).clip(0,255)
    fm=np.mean([t[up+4:,:,:3].mean((0,1)) for t in T],0)
    for t in T: t[up:,:,:3]+=fm-nd.gaussian_filter1d(t[up+4:,:,:3].mean(0),150,axis=0,mode='nearest')
    tot=sum(t.shape[1] for t in T); n=len(T); ov=(tot-W)//n
    assert ov>60,(m,"not enough width",tot)
    ov=min(ov,500); need=W+ov*n
    k=need/tot; T=[t[:,:max(ov*2,round(t.shape[1]*k))] for t in T]; T[-1]=T[-1][:,:need-sum(t.shape[1] for t in T[:-1])]
    out=np.zeros((up+d+40,W,4),np.float32); x=0; R=[]
    for i,t in enumerate(T):
        nx=T[(i+1)%n]; w=cut(t[:,-ov:],nx[:,:ov]); j=t[:,-ov:]*(1-w)+nx[:,:ov]*w
        R.append(np.concatenate([t[:,ov:-ov],j],1))
    out=np.concatenate(R,1); assert out.shape[1]==W,out.shape
    out=np.roll(out,ov//2,1)
    bg=old.copy()
    if m=="MAP1": # even winter sky: old treeline out, colour blotches smoothed
        sk=old[:1060]; Lm=nd.gaussian_filter(lum(sk),(40,120),mode=('nearest','wrap'))[...,None]; ch=sk-lum(sk)[...,None]; ch=np.dstack([nd.gaussian_filter(ch[...,q],(60,700),mode=("nearest","wrap")) for q in range(3)])
        s2=(Lm+ch*.6).clip(0,255); q=np.dstack([np.asarray(Image.fromarray(s2[...,q].astype(np.float32)).resize((W,g+8),Image.BICUBIC)) for q in range(3)]); bg[:g+8]=q+np.random.default_rng(3).normal(0,1.1,(g+8,W,1))
    y0=g-up; a=out[...,3:]/255
    # field: new strip takes the old field's broad colour, fades into it
    f=out[up:,:,:3]; o=old[g+110:g+110+f.shape[0]]
    bl=lambda z:np.dstack([nd.gaussian_filter(z[...,q],(60,200),mode=("nearest","wrap")) for q in range(3)])
    f=f+(bl(o)-bl(f)); out[up:,:,:3]=f
    a[up:]=(1-np.clip((np.arange(d+40)-c.get("solid",25))/(d+15-c.get("solid",25)),0,1))[:,None,None]
    z=bg[y0:g+d+40]; bg[y0:g+d+40]=z*(1-a)+out[...,:3]*a
    os.makedirs(f"out/pictures/{m}",exist_ok=True); im=Image.fromarray(bg.clip(0,255).astype(np.uint8)); im.save(f"out/pictures/{m}/{c['n']}.png",compress_level=3)
    q=Image.new("RGB",(1600,2000)); K=W/10240
    for i in range(4): q.paste(im.crop((int(i*W/4),int(g-600*K),int((i+1)*W/4),int(g+200*K))).resize((1600,500)),(0,500*i))
    q.save(f"look/n{m}.png"); im.resize((1600,500)).save(f"look/np{m}.png"); print(m,"done")
if __name__=="__main__":
    m=sys.argv[1]; make(m,[f"raw/{x}.png" for x in sys.argv[2].split(",")],[int(x) for x in sys.argv[3].split(",")] if len(sys.argv)>3 else ())
