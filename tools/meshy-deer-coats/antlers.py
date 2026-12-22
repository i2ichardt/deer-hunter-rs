"""Finds the antlers in the model's mesh (rest pose): per vertex 0..1 how much it belongs to one, which, and their bases. Writes <work>/antlers.npz."""
import numpy as np
from lib import H
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components as cc
m=np.load(H+'mesh.npz'); co,tri=m['co'],m['tri']
u,inv=np.unique(np.round(co,5),axis=0,return_inverse=True); inv=inv.ravel(); t=inv[tri]
k=u[:,2]>.605; e=np.r_[t[:,:2],t[:,1:],t[:,[0,2]]]; e=e[k[e].all(1)]
n,l=cc(coo_matrix((np.ones(len(e)),(e[:,0],e[:,1])),shape=(len(u),)*2),directed=False)
w=np.zeros(len(u)); s=np.zeros(len(u),int); base=[]; axis=[]
for c in np.unique(l[k]):
    v=u[l==c]
    if len(v)<20 or v[:,2].max()<.70: continue
    i=len(base)
    s1=v[v[:,2]<.618]; s1=s1[np.linalg.norm(s1-s1[np.argmax(s1[:,1])],axis=1)<.045]
    s2=v[(v[:,2]>.618)&(v[:,2]<.64)]; s2=s2[np.linalg.norm(s2[:,:2]-s1[:,:2].mean(0),axis=1)<.035]
    c1,c2=s1.mean(0),s2.mean(0); ax=(c2-c1)/np.linalg.norm(c2-c1)
    d=u-c1; h=d@ax; r=np.linalg.norm(d-h[:,None]*ax,axis=1); rad=min(.021,np.linalg.norm((s1-c1)-((s1-c1)@ax)[:,None]*ax,axis=1).max())
    W=np.where(l==c,1.,0); low=(u[:,2]<=.606)&(r<rad*1.2)&(h>-.045); W=np.where(low,np.clip((h+.03)/.03,0,1),W)
    b=W>w; w[b]=W[b]; s[b]=i; base.append(c1); axis.append(ax); print(i,'base',c1.round(3),'axis',ax.round(2),'r',round(float(rad),3),'n',int((W>0).sum()))
np.savez(H+'antlers.npz',w=w[inv],s=s[inv],base=np.array(base),axis=np.array(axis))
# the same head without antlers: their skin drawn tight over the holes (each point the mean of its neighbours)
from scipy.sparse import diags
from scipy.sparse.linalg import spsolve
g=list(m['g']); ear=np.zeros(len(u)); np.maximum.at(ear,inv,m['W'][:,[g.index(x) for x in ('head_01','head_02')]].sum(1))
A=w>0
for i in range(2):
    d=u-base[i]; h=d@axis[i]; r=np.linalg.norm(d-h[:,None]*axis[i],axis=1); A|=(r<.056)&(h>-.062)&(ear<.25)&(u[:,1]<base[i][1]+.034)
E=np.unique(np.sort(np.r_[t[:,:2],t[:,1:],t[:,[0,2]]],axis=1),axis=0); E=E[E[:,0]!=E[:,1]]
G=coo_matrix((np.ones(len(E)*2),(np.r_[E[:,0],E[:,1]],np.r_[E[:,1],E[:,0]])),shape=(len(u),)*2).tocsr(); Lp=diags(np.asarray(G.sum(1)).ravel())-G
B=Lp.tocsr(); I,O=np.nonzero(A)[0],np.nonzero(~A)[0]; flat=u.copy(); flat[I]=spsolve(B[I][:,I].tocsc(),-(B[I][:,O]@u[O])); print('skin',len(I))
np.savez(H+'antlers.npz',w=w[inv],s=s[inv],base=np.array(base),axis=np.array(axis),flat=flat[inv],skin=A[inv])
