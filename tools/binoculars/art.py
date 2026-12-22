"""raw/C.png -> out/hd/BINOCULARS.png, out/BINOCULARS.png (8-bit), out/aim/BINOCULARS.txt"""
import os,sys,numpy as np
from pathlib import Path
from PIL import Image
from scipy import ndimage as nd
sys.path.insert(0,os.environ['DH_REPO']+'/tools')
from nanobanana_art import low_res
O=Path('out');[(O/d).mkdir(parents=True,exist_ok=True) for d in('hd','aim')]
ORI=os.environ['DH_REPO']+'/orig/sprites/CTRLS/BINOCULARS.png'
W,H,S=2664,1348,2                       # work at twice the final size
im=Image.open('raw/C.png').convert('RGB')
im=im.resize((W*S,round(W*S*im.height/im.width)),Image.LANCZOS);im=im.crop((0,im.height-H*S,W*S,im.height))
a=np.asarray(im).astype(np.float32)/255
r,g,b=a[...,0],a[...,1],a[...,2]
ex=g-np.maximum(r,b)                    # how green: 1 on the background, about 0 on the subject
al=1-np.clip((ex-.10)/.62,0,1)
hole,n=nd.label(al>.5);sz=nd.sum(al>.5,hole,range(1,n+1));al=np.where(np.isin(hole,1+np.flatnonzero(sz>50000))|(al<.5),al,0)
# small gaps between glove and barrel are dark, not see-through
gap,n=nd.label(al<.5);keep=np.unique(np.concatenate([gap[0],gap[-1],gap[:,0],gap[:,-1]]));big=1+np.flatnonzero(nd.sum(al<.5,gap,range(1,n+1))>400000)
fill=(gap>0)&~np.isin(gap,np.concatenate([keep,big]));fill=nd.binary_dilation(fill,iterations=8);print('gaps filled',n,int(fill.sum()))
# colour next to the edge from inside, so no green is left in it
solid=nd.binary_erosion(al>.97,iterations=5);i=nd.distance_transform_edt(~solid,return_distances=False,return_indices=True)
c=np.where((al[...,None]>.97)&solid[...,None],a,a[i[0],i[1]]);c[...,1]=np.minimum(c[...,1],np.maximum(c[...,0],c[...,2])*1.12)
fs=nd.gaussian_filter(fill.astype(np.float32),3);fs=np.maximum(fs,fill)[...,None];c=c*(1-fs)+.03*fs;al=np.where(nd.binary_dilation(fill,iterations=40),1,al)
XX=(np.arange(W*S)+.5)/(4*S);YY=(np.arange(H*S)+.5)/(4*S);box=((YY>232)&(YY<268))[:,None]&(((XX>140)&(XX<180))|((XX>486)&(XX<526)))[None]
tint=nd.gaussian_filter((box&(c[...,1]>np.maximum(c[...,0],c[...,2])*1.03)&(c.max(-1)>.12)).astype(np.float32),5);c=c*(1-np.clip(tint*2.5,0,1)[...,None]*.92)
# the sleeves end inside the 640 pixels of the view (sprite x 16..650), in the line of the wrist
yy=(np.arange(H*S)+.5)/(4*S);xx=(np.arange(W*S)+.5)/(4*S);e=17+np.interp(yy,[0,240,262,300,337],[0,0,1,-0.5,0]);dl=np.minimum(xx[None]-e[:,None],(666-xx)[None]-e[:,None])
al=al*np.clip(dl*4+.5,0,1);u=np.clip(dl/16,0,1)[...,None];low_=np.clip((yy-250)/20,0,1)[:,None,None];c=c*(1-low_*(1-u)**2*.75)
# the opening: the original's (two rounds joined by a waist), as a smooth curve
o=np.asarray(Image.open(ORI).convert('RGB')).astype(int);red=(o[...,0]>240)&(o[...,1]<10)&(o[...,2]<10)
xs=np.flatnonzero(red.any(0));top=np.array([np.flatnonzero(red[:,x])[0] for x in xs]);bot=np.array([np.flatnonzero(red[:,x])[-1]+1 for x in xs])
print('opening',xs[0],xs[-1]+1,top.min(),bot.max(),'waist',top[len(top)//2],bot[len(bot)//2])
R=80.;cy=160.;cl,cr=xs[0]+R,xs[-1]+1-R;m=(cl+cr)/2;hw=(bot[len(bot)//2]-top[len(top)//2])/2
k=4*S;X=(np.arange(W*S)+.5)/k;Y=(np.arange(H*S)+.5)/k
def half(x):
    h=np.zeros_like(x);L=x<cl;h[L]=np.sqrt(np.maximum(R*R-(x[L]-cl)**2,0));Q=x>cr;h[Q]=np.sqrt(np.maximum(R*R-(x[Q]-cr)**2,0));M=~L&~Q
    h[M]=hw+(R-hw)*(.5-.5*np.cos(2*np.pi*(x[M]-m)/(cr-cl)));return h
ins=abs(Y[:,None]-cy)<half(X)[None]
d=np.where(ins,-nd.distance_transform_edt(ins),nd.distance_transform_edt(~ins))/k   # sprite pixels outside the opening
# a rubber rim along it: two soft steps, lit from above
RIM=float(sys.argv[1]) if len(sys.argv)>1 else 13.
gy=nd.gaussian_filter(np.gradient(nd.gaussian_filter(d,3),axis=0)*k,3)
t=np.clip(d/RIM,0,1);prof=np.sin(np.pi*np.clip((t-.28)/.72,0,1));inner=np.clip(t/.28,0,1)
rng=np.random.default_rng(3);noise=nd.gaussian_filter(rng.standard_normal(d.shape).astype(np.float32),1.6);noise/=noise.std()
lum=.035+.05*inner+prof*(.085+.075*np.clip(-gy,-1,1))+.004*noise
rim=np.dstack([lum*.97,lum,lum*1.05])
w=np.clip((RIM-d)/1.0,0,1)*(d>-1);shade=1-.55*np.exp(-np.clip(d-RIM,0,None)/4)
c=c*shade[...,None];c=c*(1-w[...,None])+rim*w[...,None];al=np.maximum(al,w)*np.clip(d*4*1+.5,0,1)
p=np.dstack([c*al[...,None],al]).reshape(H,S,W,S,4).mean((1,3));A=p[...,3:]
out=np.concatenate([np.where(A>0,p[...,:3]/np.maximum(A,1e-6),0),A],-1);hd=Image.fromarray((out*255).round().clip(0,255).astype(np.uint8),'RGBA');hd.save(O/'hd/BINOCULARS.png')
low=low_res(hd,ORI);q=np.asarray(low).copy();ko=np.asarray(Image.open(ORI));lens_i=ko[160,300];Z=np.asarray(hd.resize((666,337),Image.LANCZOS))[...,3]
yy,xx=np.mgrid[:337,:666];q[(Z<128)&(abs(yy+.5-cy)<half(xx[0]+.5)[None]+2)&(xx>xs[0]-2)&(xx<xs[-1]+2)]=lens_i
L=Image.fromarray(q,'P');L.putpalette(Image.open(ORI).getpalette());L.info['transparency']=1;L.save(O/'BINOCULARS.png',transparency=1)
print('key',ko[0,0],'lens',lens_i,'used',np.bincount(q.ravel())[:3])
# few circles (each is tested for every pixel): they must cover the opening and stay under the rim
N=9;xc=np.linspace(cl,cr,N);rc=np.array([half(np.array([x]))[0]+5 for x in xc]);rc[[0,-1]]=R+3
gx,gy_=np.meshgrid(np.arange(666)+.5,np.arange(337)+.5);cov=np.zeros(gx.shape,bool)
for x,q_ in zip(xc,rc):cov|=(gx-x)**2+(gy_-cy)**2<=q_*q_
dd=d[4*S//2::4*S,4*S//2::4*S];print('uncovered',int((~cov&(dd<1)).sum()),'farthest under the rim',round(float(dd[cov].max()),1),'of',RIM)
lines=['size=666,337']+[f'lens={x:.2f},{cy:.2f},{q_:.2f}' for x,q_ in zip(xc,rc)]
(O/'aim/BINOCULARS.txt').write_text('\n'.join(lines)+'\n')
bg=Image.new('RGB',hd.size,(150,190,225));bg.paste((200,170,90),(0,500,W,H));bg.paste(hd,(0,0),hd);bg.save(O/'prev.png');bg.resize((1332,674),Image.LANCZOS).save(O/'prev_s.png')
