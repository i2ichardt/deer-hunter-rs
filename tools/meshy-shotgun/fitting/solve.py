import numpy as np,sys,json,time
from scipy.optimize import least_squares
from scipy.spatial.transform import Rotation as Ro
Z=np.load('data.npz');bones=list(Z['bones']);par=Z['parent'];rest=Z['rest'];tail=Z['tail'];AM=Z['AM'];off=AM[:3,3]
F=['Index','Middle','Ring','Pinky']
def unit(v): v=np.asarray(v,float);return v/np.linalg.norm(v)
def frame(d,n):
    d=unit(d);n=np.asarray(n,float);n=unit(n-n@d*d);return np.stack([d,n,np.cross(d,n)],1)
REST=frame((0,-1,0),(0,0,-1))
class Hand:
    def __init__(s,side):
        s.side=side;s.sg=1 if side=='R' else -1
        s.idx=[bones.index(f'{f}_{side}') for f in ['Wrist']+[f'{a}_0{j}' for a in F+['Thumb'] for j in (1,2,3)]]
        s.V=Z[f'Hand_{side}_v'];s.W=Z[f'Hand_{side}_w'][:,s.idx];s.F=Z[f'Hand_{side}_f']
        s.R0=rest[s.idx];s.head=s.R0[:,:3,3];s.tl=tail[s.idx]
        s.Vh=np.c_[s.V,np.ones(len(s.V))]
        s.g=Z['sdf'+side];s.glo=Z[f'sdf{side}_lo'];s.gh=float(Z[f'sdf{side}_h'])
        s.gt=Z['t'+side];s.dom=s.W.argmax(1)
        s.ax={};s.rf={}
        for fi,f in enumerate(F):
            k=1+3*fi;h=s.tl[k]-s.head[k];h[2]=0;a=np.cross(unit(h),(0,0,-1));s.ax[f]=unit(a)
            ang=[np.degrees(np.arctan2(-(s.tl[k+j]-s.head[k+j])[2],np.linalg.norm((s.tl[k+j]-s.head[k+j])[:2]))) for j in range(3)]
            s.rf[f]=(ang[0],ang[1]-ang[0],ang[2]-ang[1])
        s.tax=np.array([0,0,-s.sg*1.0])
        # palmar pads
        vn=np.zeros_like(s.V);t=s.V[s.F];n=np.cross(t[:,1]-t[:,0],t[:,2]-t[:,0])
        for c in range(3): np.add.at(vn,s.F[:,c],n)
        vn/=np.linalg.norm(vn,axis=1,keepdims=True)+1e-12;s.vn=vn
        s.pad={}
        for fi,f in enumerate(F+['Thumb']):
            for j in range(3):
                k=1+3*fi+j;b=unit(s.tl[k]-s.head[k])
                p=np.array([-s.sg,0,.15]) if f=='Thumb' else np.cross(s.ax[f],b)
                m=(s.dom==k)&(vn@unit(p)>.75);s.pad[f,j]=np.where(m)[0]
        s.pad['palm']=np.where((s.dom==0)&(vn[:,2]<-.75)&(s.V[:,1]<s.head[0][1]-.03))[0]
        s.cen=np.array([s.V[(s.dom==k)].mean(0) for k in range(16)])
        s.sub=np.arange(0,len(s.V),2)
    def fk(s,x):
        # x: pos3, rotvec3, [mcp,abd,pip,dip]*4, thumb cmc3, mcp, ip (deg)
        Rw=Ro.from_rotvec(np.radians(x[3:6])).as_matrix()@s.Rg
        M=np.zeros((16,4,4));M[:,3,3]=1
        M[0,:3,:3]=Rw;M[0,:3,3]=x[:3]-off-0
        # delta matrices D_k maps rest armature space -> posed
        D=np.zeros((16,4,4));D[:,3,3]=1
        D[0,:3,:3]=Rw;D[0,:3,3]=x[:3]-off-Rw@s.head[0]
        def ch(p,k,R):
            D[k,:3,:3]=D[p,:3,:3]@R;D[k,:3,3]=D[p,:3,:3]@(s.head[k]-R@s.head[k])+D[p,:3,3]
        for fi,f in enumerate(F):
            a=x[6+4*fi:10+4*fi];k=1+3*fi;ax=s.ax[f];rf=s.rf[f]
            ch(0,k,Ro.from_rotvec(np.radians(a[1])*np.array([0,0,1.])).as_matrix()@Ro.from_rotvec(np.radians(a[0]-rf[0])*ax).as_matrix())
            ch(k,k+1,Ro.from_rotvec(np.radians(a[2]-rf[1])*ax).as_matrix());ch(k+1,k+2,Ro.from_rotvec(np.radians(a[3]-rf[2])*ax).as_matrix())
        t=x[22:27]
        ch(0,13,Ro.from_rotvec(np.radians(t[:3])).as_matrix());ch(13,14,Ro.from_rotvec(np.radians(t[3])*s.tax).as_matrix());ch(14,15,Ro.from_rotvec(np.radians(t[4])*s.tax).as_matrix())
        return D
    def skin(s,D,ix):
        P=np.einsum('kij,nj->nki',D[:,:3,:],s.Vh[ix]);return np.einsum('nk,nki->ni',s.W[ix],P)+off
    def sdf(s,p,g=None):
        q=(p-s.glo)/s.gh;n=np.array(s.g.shape);qc=np.clip(q,0,n-1.001);i=qc.astype(int);f=qc-i;g=s.g if g is None else g;r=0
        for a in(0,1):
            for b in(0,1):
                for c in(0,1):
                    r=r+g[i[:,0]+a,i[:,1]+b,i[:,2]+c]*(f[:,0] if a else 1-f[:,0])*(f[:,1] if b else 1-f[:,1])*(f[:,2] if c else 1-f[:,2])
        return r+np.linalg.norm(q-qc,axis=1)*s.gh
LB=[-30]*0
def solve(h,cfg,verbose=True):
    h.Rg=frame(cfg['d'],cfg['n'])@REST.T
    lo=[-.2]*3+[-60]*3+[-8,-12,5,0]*4+[-40,-40,-40,-15,-25];hi=[.2]*3+[60]*3+[88,14,105,75]*4+[40,40,40,45,75]
    x0=np.array(list(cfg['W'])+[0,0,0]+cfg.get('f0',[25,0,45,20])*4+[0,0,0,5,10],float)
    if 'x0' in cfg: x0=np.array(cfg['x0'],float)
    lo=np.array(lo,float);hi=np.array(hi,float);lo[:3]=x0[:3]-.09;hi[:3]=x0[:3]+.09
    for k,v in cfg.get('lim',{}).items(): lo[int(k)],hi[int(k)]=v
    x0=np.clip(x0,lo+1e-3,hi-1e-3)
    sub=h.sub;scale=np.array([.01]*3+[10.]*24)
    dw=unit(cfg['d']);nw=unit(cfg['n']);e=-unit(cfg['e'])
    def res(u,wp=1.):
        x=u*scale;D=h.fk(x);p=h.skin(D,sub);sd=h.sdf(p);r=[]
        r.append(wp*np.minimum(sd+.0002,0)*1000*cfg.get('penw',.35))                # mm of sink-in
        allp={}
        for (nm,w) in cfg['touch'].items():
            key=nm if nm=='palm' else (nm[:-1],int(nm[-1]));q=h.skin(D,h.pad[key]);dq=h.sdf(q,h.gt)
            m=np.sort(dq)[:max(3,int(len(dq)*cfg.get('frac',{}).get(nm[:4] if nm=='palm' else nm[-1],(.2 if nm=='palm' else .25))))].mean();r.append([w*max(m-cfg.get('slack',0),0)*1000])
        for nm,(t,w) in cfg['target'].items():
            key=nm if nm=='palm' else (nm[:-1],int(nm[-1]));q=h.skin(D,h.pad[key]).mean(0);r.append(w*(q-np.array(t))*1000*.3*np.array(cfg.get('taxis',(1,1,1))))
        rot=Ro.from_rotvec(np.radians(x[3:6]))
        r.append(x[3:6]*cfg.get('wrot',.1))
        A=x[6:22].reshape(4,4)
        r.append((A[:,3]-.55*A[:,2])*.06);r.append(A[:,1]*.12)
        g=cfg.get('group',[1,2,3]);r.append(((A[g][:,[0,2]]-A[g][:,[0,2]].mean(0))*.05).ravel())
        r.append(x[22:25]*.06);r.append((x[25:27]-[8,15])*.05)
        # fingers must not pass through each other: distance between neighbouring segment middles
        C=np.array([D[k,:3,:3]@h.cen[k]+D[k,:3,3] for k in range(1,13)]).reshape(4,3,3)
        for a in range(3):
            for j in (1,2):
                L=min(np.linalg.norm(C[a,j]-C[a+1,jj]) for jj in (1,2));L=max(L,1e-6)
                r.append([max(0,(.0165 if j==1 else .0145)-L)*1000*.8, max(0,np.linalg.norm(C[a,j]-C[a+1,j])-.027)*1000*.12])
        # wrist angles against the forearm direction wanted
        Rh=rot.as_matrix()@h.Rg;d=Rh@np.array([0,-1.,0]);n=Rh@np.array([0,0,-1.])
        c=np.cross(d,n);ext=np.degrees(np.arctan2(-(e@-n)*-1*-1,e@d));dev=np.degrees(np.arcsin(np.clip(e@c,-1,1)))
        r.append([cfg.get('wext',.25)*max(0,abs(ext-cfg.get('ext0',0))-cfg.get('extlim',45)),cfg.get('wdev',.25)*max(0,abs(dev)-cfg.get('devlim',35))])
        h.info=(ext,dev)
        h.brk=[round(float((np.ravel(a)**2).sum())/2,1) for a in r]
        return np.concatenate([np.ravel(a) for a in r])
    u=x0/scale;t=time.time()
    for wp in (.25,1.,2.5):
        s=least_squares(res,u,bounds=(lo/scale-1e-9,hi/scale+1e-9),args=(wp,),diff_step=2e-3,max_nfev=cfg.get('nfev',25),x_scale=1.);u=s.x
    x=u*scale;D=h.fk(x);p=h.skin(D,np.arange(len(h.V)));sd=h.sdf(p)
    if verbose:
        print(h.side,'cost',round(s.cost,1),'t',round(time.time()-t,1),'maxpen_mm',round(-sd.min()*1000,1),'n>1mm',int((sd<-.001).sum()))
        res(u,2.5);print('  brk',h.brk);print('  W',x[:3].round(4),'rot',x[3:6].round(0),'thumb',x[22:27].round(0))
        for i,f in enumerate(F): print('  ',f,x[6+4*i:10+4*i].round(0),'pen',round(-min(0,sd[(h.dom>=1+3*i)&(h.dom<4+3*i)].min())*1000,1),'gap',[round(float(np.sort(h.sdf(p[h.pad[f,j]],h.gt))[:3].mean()*1000),1) for j in range(3)])
        print('   thumb pen',round(-min(0,sd[h.dom>=13].min())*1000,1),'gap',round(float(np.sort(h.sdf(p[h.pad['Thumb',2]],h.gt))[:3].mean()*1000),1),'palm pen',round(-min(0,sd[h.dom==0].min())*1000,1),'gap',round(float(np.sort(h.sdf(p[h.pad['palm']],h.gt))[:20].mean()*1000),1),'wrist ext/dev',np.round(h.info,0))
    return x,D
def basis(h,D):
    """posed bone matrices in armature space"""
    return {bones[k]:(D[i]@h.R0[i]) for i,k in enumerate(h.idx)}
CFG={'L':dict(W=(.035,-.30,-.075),d=(-.6,-.78,.1),n=(-.15,.05,1),e=(.35,.65,-.65),
  touch={'palm':2.5,'Index0':.4,'Middle0':.6,'Ring0':.6,'Pinky0':.4,'Index1':.8,'Middle1':.8,'Ring1':.8,'Pinky1':.8,'Index2':1.5,'Middle2':1.5,'Ring2':1.5,'Pinky2':1.5,'Thumb2':1.5,'Thumb1':.6},
  target={'Index2':((-.028,-.425,-.022),.12),'Middle2':((-.028,-.402,-.016),.12),'Ring2':((-.028,-.380,-.016),.12),'Pinky2':((-.028,-.360,-.024),.12),'Thumb2':((.028,-.40,-.014),.2)},group=[0,1,2,3],taxis=(.5,3,.5)),
 'R':dict(W=(-.045,.095,-.005),d=(.2,-.85,-.45),n=(1,.25,.0),e=(-.5,.65,-.55),
  touch={'palm':2.,'Middle0':.6,'Ring0':.6,'Pinky0':.4,'Middle1':.8,'Ring1':.8,'Pinky1':.8,'Index2':1.,'Middle2':1.5,'Ring2':1.5,'Pinky2':1.5,'Thumb2':1.5,'Thumb1':.8},
  target={'Index2':((.0,-.034,-.052),.8),'Middle2':((.018,.050,-.036),.25),'Ring2':((.019,.066,-.052),.25),'Pinky2':((.02,.080,-.070),.25),'Thumb2':((.012,.030,.008),.3)})}
if __name__=='__main__':
    side=sys.argv[1];ov=json.loads(sys.argv[2]) if len(sys.argv)>2 else {};outn=sys.argv[3] if len(sys.argv)>3 else ''
    c=dict(CFG[side]);tg=dict(c['target']);tg.update({k:tuple(v) for k,v in ov.pop('target',{}).items()});c['target']=tg
    tc=dict(c['touch']);tc.update(ov.pop('touch',{}));c['touch']=tc;c.update(ov)
    KG=1.25;T=lambda p:(p[0]*KG,.2+(p[1]-.2)*KG,-.055+(p[2]+.055)*KG)
    c['target']={a:(T(t),w) for a,(t,w) in c['target'].items()}
    h=Hand(side);x,D=solve(h,c);np.savez(f'pose{side}{outn}.npz',x=x,**basis(h,D))
