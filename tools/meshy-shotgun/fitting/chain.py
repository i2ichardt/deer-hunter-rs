import sys,json,numpy as np,io,contextlib
import solve as M
from solve import *
i=int(sys.argv[1]);h=Hand('L')
R=np.load('poseL_20.npz');x7=R['x'];Rh=R['Wrist_L'][:3,:3]@rest[bones.index('Wrist_L')][:3,:3].T
d0=Rh@[0,-1,0];n0=Rh@[0,0,-1]
E=[(.6,.5,-.62),(.68,.45,-.58),(.5,.55,-.67),(.6,.4,-.7),(.55,.6,-.58),(.7,.5,-.5)][i]
T=lambda p:(p[0]*1.25,.2+(p[1]-.2)*1.25,-.055+(p[2]+.055)*1.25)
x=x7.copy();x[:3]=T(x7[:3]);x[3:6]=0
tg={'Index2':((-.028,-.425,-.016),.1),'Middle2':((-.027,-.402,-.008),.1),'Ring2':((-.027,-.380,-.008),.1),'Pinky2':((-.028,-.360,-.02),.1),'Thumb2':((.028,-.41,-.018),.15)}
c=dict(d=d0,n=n0,e=E,wrot=0.0,ext0=5,extlim=10,devlim=8,group=[0,1,2,3],taxis=(.5,.8,.5),
 touch={'palm':2.,'Index0':.4,'Middle0':.6,'Ring0':.6,'Pinky0':.4,'Index1':.8,'Middle1':.8,'Ring1':.8,'Pinky1':.8,'Index2':1.5,'Middle2':1.5,'Ring2':1.5,'Pinky2':1.5,'Thumb2':1.5,'Thumb1':.6},
 target={k:(T(t),w) for k,(t,w) in tg.items()},lim={'7':[-8,9],'11':[-7,8],'15':[-9,6],'19':[-12,5],'22':[-18,18],'23':[-18,18],'24':[-18,18],'25':[-4,40],'26':[-6,60]})
for w,nf in ((.05,8),(.25,8),(.6,10),(1.2,12)):
    c.update(wext=w,wdev=w,nfev=nf,x0=x.tolist(),W=x[:3].tolist())
    b=io.StringIO()
    with contextlib.redirect_stdout(b): x,D=solve(h,c)
    t=b.getvalue().split('\n');Rw=Ro.from_rotvec(np.radians(x[3:6])).as_matrix()@h.Rg
    print(i,'w',w,t[0],t[-2].split('palm')[1],'axis',(Rw@[0,-1.,0]).round(2),flush=True)
    np.savez(f'poseL_{30+i}{"abcd"[(.05,.25,.6,1.2).index(w)]}.npz',x=x,**basis(h,D))
print('\n'.join(t[2:]))
