# rest-pose position, normal and bone weight of every texel of the 2048 texture
import numpy as np
from lib import *
z=np.load(H+'mesh.npz'); co,no,tri,uv,W,g=[z[k] for k in ('co','no','tri','uv','W','g')]
N=2048; pos=np.zeros((N,N,3),np.float32); nor=np.zeros((N,N,3),np.float32); hit=np.zeros((N,N),bool)
heads=[i for i,n in enumerate(g) if n.startswith('head')]; hw=W[:,heads].sum(1); hm=np.zeros((N,N),np.float32)
for t,u in zip(tri,uv):
    p=np.c_[u[:,0]*N-.5,(1-u[:,1])*N-.5]
    x0,y0=np.floor(p.min(0)).astype(int).clip(0,N-1); x1,y1=np.ceil(p.max(0)).astype(int).clip(0,N-1)
    X,Y=np.meshgrid(np.arange(x0,x1+1),np.arange(y0,y1+1))
    d=(p[1,1]-p[2,1])*(p[0,0]-p[2,0])+(p[2,0]-p[1,0])*(p[0,1]-p[2,1])
    if abs(d)<1e-9: continue
    a=((p[1,1]-p[2,1])*(X-p[2,0])+(p[2,0]-p[1,0])*(Y-p[2,1]))/d; b=((p[2,1]-p[0,1])*(X-p[2,0])+(p[0,0]-p[2,0])*(Y-p[2,1]))/d; c=1-a-b
    e=-0.02; m=(a>=e)&(b>=e)&(c>=e); 
    if not m.any(): continue
    B=np.stack([a,b,c],-1)[m]; yy,xx=Y[m],X[m]
    pos[yy,xx]=B@co[t]; nor[yy,xx]=B@no[t]; hm[yy,xx]=B@hw[t]; hit[yy,xx]=True
from scipy.ndimage import distance_transform_edt
d,(iy,ix)=distance_transform_edt(~hit,return_indices=True)
np.savez(H+'posmap.npz',pos=pos[iy,ix],nor=nor[iy,ix],head=hm[iy,ix],near=d<14,hit=hit); print(hit.mean())
