import sys,json,numpy as np,io,contextlib
from solve import *
i=int(sys.argv[1]);h=Hand('R')
src,wv,pf,pw,e=[(52,.6,.5,3,(-.55,.55,-.62)),(54,.6,.6,3.5,(-.55,.55,-.62)),(50,.6,.45,3,(-.55,.55,-.62)),(54,1.2,.6,3.5,(-.6,.6,-.53)),(55,.8,.55,3,(-.55,.6,-.58)),(52,1.2,.6,3.5,(-.5,.55,-.67))][i]
P=np.load(f'poseR_{src}.npz');R0=P['Wrist_R'][:3,:3]@rest[bones.index('Wrist_R')][:3,:3].T
x=P['x'].copy();x[3:6]=0
T=lambda p:(p[0]*1.25,.2+(p[1]-.2)*1.25,-.055+(p[2]+.055)*1.25)
tg={'Index2':((.0,-.036,-.046),.9),'Middle2':((.022,.030,-.022),.04),'Ring2':((.022,.050,-.036),.04),'Pinky2':((.022,.068,-.052),.04),'Thumb2':((.014,.03,.0),.08)}
x[6:10]=[12,0,12,12]
for s in range(3):
    f=(s+1)/3
    old=Ro.from_rotvec(np.radians(x[3:6])).as_matrix()@(h.Rg if s else R0);x[3:6]=0
    c=dict(d=old@[0,-1,0],n=old@[0,0,-1],e=e,ext0=10,extlim=25,devlim=25,group=[1,2,3],taxis=(.8,1,.8),slack=.001,target={k:(T(t),w) for k,(t,w) in tg.items()},
     lim={'6':[2,60],'7':[-10,10],'8':[3,60],'9':[0,30],'11':[-9,7],'15':[-5,5],'19':[-8,8],'22':[-25,25],'23':[-25,25],'24':[-25,25],'25':[-5,40],'26':[-5,45],'10':[5,88],'14':[5,88],'18':[5,88],'12':[5,85],'16':[5,85],'20':[5,85],'13':[5,60],'17':[5,60],'21':[5,60]},
     wrot=.0,wext=wv*f,wdev=wv*f,nfev=12 if s<2 else 16,x0=x.tolist(),W=x[:3].tolist(),frac={'palm':pf,'0':.6,'1':.6,'2':.5},
     touch={'palm':pw,'Index0':0,'Middle0':1.2,'Ring0':1.2,'Pinky0':.6,'Middle1':1.4,'Ring1':1.4,'Pinky1':1.2,'Index2':1.,'Middle2':1.8,'Ring2':1.8,'Pinky2':1.5,'Thumb0':.5,'Thumb1':1.2,'Thumb2':1.5})
    b=io.StringIO()
    with contextlib.redirect_stdout(b): x,D=solve(h,c)
    t=b.getvalue().split('\n')
np.savez(f'poseR_{60+i}.npz',x=x,**basis(h,D))
p=h.skin(D,np.arange(len(h.V)));Rw=Ro.from_rotvec(np.radians(x[3:6])).as_matrix()@h.Rg
print(f'== {i}',t[0],'axis',(Rw@[0,-1.,0]).round(2),'palm',(Rw@[0,0,-1.]).round(2));print('\n'.join(t[2:]))
print('  median gaps',{f'{a}{b}' if a!='palm' else a:round(float(np.median(h.sdf(p[h.pad[q]],h.gt))*1000),1) for q in h.pad for a,b in [(q if isinstance(q,tuple) else (q,''))]})
