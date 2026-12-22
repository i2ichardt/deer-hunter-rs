"""Every deer picture of the pack: which clip of the model, turned how far, at which frame."""
import os
from lib import P
T=dict(WALKE=('deer_walk',0,32/14),WALKNE=('deer_walk',45,32/12),WALKN=('deer_walk',90,32/9),WALKSE=('deer_walk',-45,32/12),WALKS=('deer_walk',-90,32/14),
 RUNN=('dog_run',90,8.8/8),RUNNE=('dog_run',45,8.8/9),SCRAPEE=('fox_mon_xiaohuli_01_xiuwen',0,84/15),DEADE=('wolf_dead',0,30.4/9),STANDE=('deer_idle',0,0),EATE=('dog_chigouliang',0,0))
EAT=40.0
names=sorted(f[:-4] for f in os.listdir(P+'/hd') if f.endswith('.png'))
anim=lambda n:n.split('_')[0][:-2]
bt={}
for n in names:
    if '_' in n: bt[anim(n)]=max(bt.get(anim(n),1),int(n.split('_')[1])+1)
def shot(n):
    a=anim(n); c,y,s=T[a]; b=n.split('_'); i=int(b[0][-2:])-1; j=int(b[1]) if len(b)>1 else 0
    return (n,c,y,EAT if a=='EATE' else (i+j/bt.get(a,1))*s)
SHOTS=[shot(n) for n in names]
if __name__=='__main__': print(len(SHOTS),bt)
