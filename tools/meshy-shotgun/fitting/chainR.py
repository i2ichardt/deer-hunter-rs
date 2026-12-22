import sys,json,numpy as np,io,contextlib
from solve import *
i=int(sys.argv[1]);h=Hand('R')
O=[((.15,-.85,-.5),(1,.2,0),(-.6,.6,-.5)),((.3,-.8,-.5),(1,.4,.1),(-.55,.6,-.58)),((.1,-.95,-.3),(1,.1,.0),(-.6,.6,-.5)),
   ((.2,-.7,-.7),(1,.3,0),(-.6,.65,-.45)),((.3,-.9,-.3),(.9,.3,.3),(-.55,.6,-.58)),((0,-.85,-.55),(1,0,.1),(-.6,.6,-.5))]
d,n,e=O[i];d=unit(d);nn=np.array(n,float);nn=unit(nn-nn@d*d)
k=np.array([-.022,.04,-.022])-nn*.026          # palm centre on the stock's right side
W=k-d*.045
x=np.array(list(W)+[0,0,0]+[25,0,25,15]+[55,0,55,30]*3+[0,0,0,5,10],float)
c=dict(d=d,n=n,e=e,ext0=10,extlim=22,devlim=22,group=[1,2,3],taxis=(.6,.8,.6),frac={'palm':.6,'0':.5,'1':.6,'2':.5},slack=.0015,
 touch={'palm':2.5,'Index0':.2,'Middle0':1.,'Ring0':1.,'Pinky0':.8,'Middle1':1.4,'Ring1':1.4,'Pinky1':1.2,'Index2':1.,'Middle2':1.6,'Ring2':1.6,'Pinky2':1.5,'Thumb0':.4,'Thumb1':1.2,'Thumb2':1.5},
 target={'Index2':((0,-.076,-.045),.6),'Middle2':((.022,-.012,-.012),.1),'Ring2':((.022,.012,-.028),.1),'Pinky2':((.022,.036,-.045),.1),'Thumb2':((.014,.0,.012),.12)},
 lim={'7':[-10,10],'11':[-7,7],'15':[-5,5],'19':[-8,8],'22':[-25,25],'23':[-25,25],'24':[-25,25],'25':[-5,40],'26':[-5,55]})
for a,wr,w,nf in (('a',.4,.1,8),('b',.12,.25,10),('c',.03,.4,14)):
    c.update(wrot=wr,wext=w,wdev=w,nfev=nf,x0=x.tolist(),W=x[:3].tolist())
    b=io.StringIO()
    with contextlib.redirect_stdout(b): x,D=solve(h,c)
    t=b.getvalue().split('\n');np.savez(f'poseR_{40+i}{a}.npz',x=x,**basis(h,D))
p=h.skin(D,np.arange(len(h.V)));Rw=Ro.from_rotvec(np.radians(x[3:6])).as_matrix()@h.Rg
print(f'== {i}',t[0],'axis',(Rw@[0,-1.,0]).round(2),'palm',(Rw@[0,0,-1.]).round(2));print('\n'.join(t[2:]))
print('  median gaps',{f'{a}{b}' if a!='palm' else a:round(float(np.median(h.sdf(p[h.pad[q]],h.gt))*1000),1) for q in h.pad for a,b in [(q if isinstance(q,tuple) else (q,''))]})
