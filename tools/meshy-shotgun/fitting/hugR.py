import sys,json,numpy as np,io,contextlib
from solve import *
i=int(sys.argv[1]);h=Hand('R')
P=np.load('poseR_1.npz');R0=P['Wrist_R'][:3,:3]@rest[bones.index('Wrist_R')][:3,:3].T
x=P['x'].copy();x[3:6]=0
pf,pw,twist,e=[(.35,2.5,0,(-.6,.55,-.58)),(.5,3,0,(-.6,.55,-.58)),(.5,3,20,(-.6,.55,-.58)),(.5,3,40,(-.65,.55,-.52)),(.7,4,20,(-.6,.55,-.58)),(.5,3,-15,(-.6,.55,-.58))][i]
base=dict(e=e,ext0=10,extlim=25,devlim=25,group=[1,2,3],taxis=(.6,.8,.6),slack=.001,
 target={'Index2':((.001,-.034,-.047),.6),'Middle2':((.022,.030,-.022),.06),'Ring2':((.022,.050,-.036),.06),'Pinky2':((.022,.068,-.052),.06),'Thumb2':((.014,.03,.0),.08)},
 lim={'7':[-10,10],'11':[-9,7],'15':[-5,5],'19':[-8,8],'22':[-25,25],'23':[-25,25],'24':[-25,25],'25':[-5,40],'26':[-5,55],'10':[5,88],'14':[5,88],'18':[5,88],'12':[5,85],'16':[5,85],'20':[5,85],'13':[5,60],'17':[5,60],'21':[5,60]})
# desired frame: palm rolled round the stock axis so it faces the wood from the side
T=lambda p:(p[0]*1.25,.2+(p[1]-.2)*1.25,-.055+(p[2]+.055)*1.25)
base['target']={k:(T(t),w) for k,(t,w) in base['target'].items()}
for s,(f,nf) in enumerate(((.25,9),(.5,9),(.75,9),(1,14))):
    Rf=Ro.from_rotvec(np.radians(twist*f)*np.array([0,1.,0])).as_matrix()@R0
    if s==0: base['d']=Rf@[0,-1,0];base['n']=Rf@[0,0,-1]
    else:
        old=Ro.from_rotvec(np.radians(x[3:6])).as_matrix()@h.Rg;base['d']=Rf@[0,-1,0];base['n']=Rf@[0,0,-1]
        Rg=frame(base['d'],base['n'])@REST.T;x[3:6]=np.degrees(Ro.from_matrix(old@Rg.T).as_rotvec())
    fr=lambda a,b:a+(b-a)*f
    c=dict(base,wrot=.25 if twist else .02,wext=.25*f,wdev=.25*f,nfev=nf,x0=x.tolist(),W=x[:3].tolist(),frac={'palm':fr(.2,pf),'0':fr(.25,.6),'1':fr(.25,.6),'2':fr(.25,.5)},
     touch={'palm':fr(1.2,pw),'Index0':.3*f,'Middle0':fr(.4,1.2),'Ring0':fr(.4,1.2),'Pinky0':.8*f,'Middle1':1.4,'Ring1':1.4,'Pinky1':1.2,'Index2':1.,'Middle2':1.8,'Ring2':1.8,'Pinky2':1.5,'Thumb0':.5*f,'Thumb1':1.2,'Thumb2':1.5})
    b=io.StringIO()
    with contextlib.redirect_stdout(b): x,D=solve(h,c)
    t=b.getvalue().split('\n')
np.savez(f'poseR_{50+i}.npz',x=x,**basis(h,D))
p=h.skin(D,np.arange(len(h.V)));Rw=Ro.from_rotvec(np.radians(x[3:6])).as_matrix()@h.Rg
print(f'== {i}',t[0],'axis',(Rw@[0,-1.,0]).round(2),'palm',(Rw@[0,0,-1.]).round(2));print('\n'.join(t[2:]))
print('  median gaps',{f'{a}{b}' if a!='palm' else a:round(float(np.median(h.sdf(p[h.pad[q]],h.gt))*1000),1) for q in h.pad for a,b in [(q if isinstance(q,tuple) else (q,''))]})
