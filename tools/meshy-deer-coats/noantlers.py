"""noantlers.py: the coat textures with fur where the antlers grow, for does and young bucks: skins/<coat>_doe.png,
and the normal map without the burrs of the antlers. Run after antlers.py, posmap.py and paint.py."""
import numpy as np, glob, os
from lib import *
from scipy.spatial import cKDTree
from scipy.ndimage import gaussian_filter, binary_dilation, distance_transform_edt
z=np.load(H+'posmap.npz'); p=z['pos']; hd=z['head']; m=np.load(H+'mesh.npz'); a=np.load(H+'antlers.npz'); co=m['co']
sel=(p[...,2]>.54)&(hd>.3); q=p[sel]; g=list(m['g'])
ear=m['W'][:,[g.index(x) for x in ('head_01','head_02')]].sum(1); e=ear[cKDTree(co).query(q)[1]]; E=np.zeros(sel.shape); E[sel]=e
d=cKDTree(co[a['skin']]).query(q)[0]; near=np.zeros(len(q),bool)
for b,x in zip(a['base'],a['axis']): v=q-b; h=v@x; near|=(np.linalg.norm(v-h[:,None]*x,axis=1)<.036)&(h>-.045)&(e<.5)
bad=np.zeros(sel.shape,bool); bad[sel]=(d<.004)|((d<.010)&(e<.3))|near
fill=binary_dilation(bad,iterations=20)&sel; by,bx=np.nonzero(fill)
good=sel&~binary_dilation(bad,iterations=3)&(p[...,2]>.55)&(E<.25)&(p[...,1]<-.14); print('hair from',good.sum()); gy,gx=np.nonzero(good); t=cKDTree(p[good])
r=np.random.default_rng(3); pick=r.integers(0,400,(len(by),24)); w=np.empty_like(pick)
for i in range(0,len(by),20000): j=t.query(p[by[i:i+20000],bx[i:i+20000]],k=400,workers=4)[1]; w[i:i+20000]=np.take_along_axis(j,pick[i:i+20000],1)
soft=np.clip(gaussian_filter(bad.astype(np.float32),7)*1.6,0,1)[...,None]
iy,ix=distance_transform_edt(~fill,return_distances=False,return_indices=True)
hair=gaussian_filter(r.normal(0,1,sel.shape),(2.2,.8))-gaussian_filter(r.normal(0,1,sel.shape),4); hair/=hair.std()
for f in [H+'tex_ImageTexture.png']+[f for f in glob.glob(H+'skins/*.png') if '_doe' not in f]:
    T=np.asarray(Image.open(f).convert('RGB')).astype(np.float32); F=T.copy(); F[by,bx]=T[gy[w],gx[w]].mean(1); F=F[iy,ix]*(1+.09*hair[...,None])
    n=os.path.basename(f)[:-4]; n='brown' if n.startswith('tex') else n
    Image.fromarray(np.clip(T*(1-soft)+F*soft,0,255).astype(np.uint8)).save(H+f'skins/{n}_doe.png')
N=np.asarray(Image.open(H+'tex_ImageTexture.%s.png'%os.environ.get('DEER_NORMAL','002')).convert('RGB')).astype(np.float32); print('normal map mean',N.mean((0,1)))
Image.fromarray((N*(1-soft)+np.array([128,128,255.])*soft).astype(np.uint8)).save(H+'normal_doe.png')
