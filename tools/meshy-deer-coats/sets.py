"""sets.py <kind> <coat> [...]: renders every pose of a kind of deer in a coat, from five sides, and
puts the pictures in the pack: DEER/looks/<kind>/<coat>/<POSE><SIDE><nn>.webp, with DEER/looks/<kind>/poses.txt
(see crates/dh-ddraw/src/looks.rs). DEER_OUT: the looks folder (else <pack>/DEER/looks)."""
import sys, os, json, shutil, time
import numpy as np
from concurrent.futures import ThreadPoolExecutor
from lib import *
PX=3.5      # pixels of a 1024-pixel render to one of the game's
SIDES=dict(E=0,SE=-45,S=-90,NE=45,N=90)
# pose: clip, its length in frames, pictures, how long it takes in the game (ms), goes round
POSES=dict(STAND=('deer_idle',64,10,3600,1),EAT=('dog_chigouliang',100,16,4600,1),SCRAPE=('fox_mon_xiaohuli_01_xiuwen',84,16,3800,1),
           WALK=('deer_walk',32,16,1250,1),RUN=('dog_run',8.8,12,540,1),DEAD=('wolf_dead',30.4,14,1150,0))
ONLY=os.environ.get('DEER_POSES','').split()   # e.g. RUN: takes only these again
OUT=os.environ.get('DEER_OUT') or P+'DEER/looks'
def shots():
    for p,(clip,n,k,ms,loop) in POSES.items():
        if ONLY and p not in ONLY: continue
        for s,y in SIDES.items():
            for i in range(k): yield f'{p}{s}{i:02d}',clip,y,n*i/(k if loop else k-1)
def boxes(d,coat,names):
    def one(n):
        a=np.asarray(Image.open(f'{d}/{coat}~{n}.png').getchannel('A'))>6; ys,xs=np.nonzero(a.any(1))[0],np.nonzero(a.any(0))[0]; return n,(int(xs[0]),int(ys[0]),int(xs[-1])+1,int(ys[-1])+1)
    with ThreadPoolExecutor(8) as e: return dict(e.map(one,names))
def main(k,coats):
    S0=list(shots()); names=[s[0] for s in S0]; os.makedirs(f'{OUT}/{k}',exist_ok=True); geo=H+f'geo_{k}.json'
    for c in coats:
        t=time.time(); d=H+f'set_{k}_{c}'; tx=c+('_doe' if k in('doe','young') else ''); tex=None if tx=='brown' else H+f'skins/{tx}.png'
        # in parts, so one that fails is not the whole set, and two at a time keep the GPU busy
        parts=[S0[i::4] for i in range(4)]
        def go(i): return kind(f'set_{k}_{c}',k,{c:tex},parts[i],w=1024,h=1024,samples=24,resume=True,marks=d+f'_{i}.json')
        with ThreadPoolExecutor(2) as e: list(e.map(go,range(4)))
        M=[json.load(open(d+f'_{i}.json')) for i in range(4)]; vit={n:v for m in M for n,v in m['vitals'].items()}; gx,gy=M[0]['ground']
        bx=boxes(d,c,names)
        if not os.path.isfile(geo):
            # the canvas is the same for all pictures of the kind: centred on the deer, its bottom under the lowest hoof
            half=int(np.ceil((max(max(gx-b[0],b[2]-gx) for b in bx.values())+8)/PX)); up=int(np.ceil((gy-min(b[1] for b in bx.values())+8)/PX)); dn=int(np.ceil((max(b[3] for b in bx.values())-gy+4)/PX))
            json.dump(dict(half=half,up=up,dn=dn),open(geo,'w')); print(k,'canvas',half*2,up+dn,'below the feet',dn)
        g=json.load(open(geo)); W,Ht=g['half']*2,g['up']+g['dn']; ox,oy=gx-g['half']*PX,gy-g['up']*PX
        o=f'{OUT}/{k}/{c}'; os.makedirs(o,exist_ok=True); L={}
        def save(n):
            b=bx[n]; x0,y0=[max(0,int((v-q)/PX)) for v,q in ((b[0]-3,ox),(b[1]-3,oy))]; x1,y1=min(W,int(np.ceil((b[2]+3-ox)/PX))),min(Ht,int(np.ceil((b[3]+3-oy)/PX)))
            w,h=x1-x0,y1-y0; im=Image.open(f'{d}/{c}~{n}.png').convert('RGBA'); a=np.asarray(im).astype(np.float32); a[...,:3]*=a[...,3:]/255
            pm=Image.merge('RGBA',[Image.fromarray(a[...,i].round().astype(np.uint8)) for i in range(4)])
            box=(ox+x0*PX,oy+y0*PX,ox+x1*PX,oy+y1*PX); pm=pm.transform((round(w*PX),round(h*PX)),Image.EXTENT,box,Image.BICUBIC); q=np.asarray(pm).astype(np.float32); al=q[...,3:]; q=np.concatenate([np.clip(q[...,:3]*255/np.maximum(al,1),0,255),al],-1)
            Image.fromarray(q.round().astype(np.uint8),'RGBA').save(f'{o}/{n}.webp',quality=80,alpha_quality=85,method=5)
            L[n]=f"{n} {x0},{y0},{w},{h} "+' '.join(f"{(u-ox)/PX:.0f},{(v-oy)/PX:.0f}" for u,v in vit[n])
        with ThreadPoolExecutor(8) as e: list(e.map(save,names))
        T=[f"canvas={W},{Ht},{g['dn']}"]+[f"pose={p},{v[2]},{v[3]},{'loop' if v[4] else 'once'}" for p,v in POSES.items()]+[L[n] for n in names]
        if ONLY: T=[next((L[n] for n in names if t.startswith(n+' ')),t) for t in open(f'{OUT}/{k}/poses.txt').read().splitlines()]
        open(f'{OUT}/{k}/poses.txt','w').write('\n'.join(T)+'\n')
        sz=sum(os.path.getsize(f'{o}/{f}') for f in os.listdir(o)); print(k,c,len(names),'pictures',round(sz/1e6,1),'MB',round(time.time()-t),'s',flush=True)
        if not os.environ.get('DEER_KEEP'): shutil.rmtree(d); [os.remove(d+f'_{i}.json') for i in range(4)]
if __name__=='__main__': main(sys.argv[1],sys.argv[2:])
