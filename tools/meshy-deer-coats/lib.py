import json,subprocess,os,numpy as np
from PIL import Image
# Where things are; set these before running (see README.md).
slash=lambda p:os.path.abspath(p).replace(os.sep,'/')+'/'
S=slash(os.path.dirname(os.path.abspath(__file__)))    # the scripts
H=slash(os.environ.get('DEER_WORK','work')); os.makedirs(H,exist_ok=True)    # renders, textures, placement
G=os.environ.get('DEER_GLB',H+'Majestic_Whitetail_Buck_ScrapingAdded.glb')           # the Meshy buck
B=os.environ.get('BLENDER','C:/Program Files/Blender Foundation/Blender 5.2/blender.exe')
P=os.environ.get('DEER_PACK','')                                                     # <pack>/DEER, with the brown deer
def masks(out,shots,**kw):
    cfg=H+"_"+out.replace('/','_')+".json"
    a=dict(glb=G,out=H+out,w=512,h=512,headyaw=30,look='v2',jobs=[],shots=shots); a.update(kw)
    # the arguments go through a file: Windows limits the command line
    boot=f"import sys;sys.argv.append(open(r'{cfg}').read());p=r'{S}masks.py';exec(compile(open(p).read(),p,'exec'),dict(__name__='__main__',__file__=p))"
    json.dump(a,open(cfg,'w'))
    p=subprocess.run([B,"-b","--python-expr",boot],capture_output=True,text=True)
    if 'Error' in p.stderr+p.stdout: print(p.stderr[-1500:],p.stdout[-500:])
def norm(a,N=192):
    ys,xs=np.nonzero(a>=128); b=(xs.min(),ys.min(),xs.max()+1,ys.max()+1)
    im=Image.fromarray(a).crop(b); w,h=im.size
    return np.asarray(im.resize((N,N),Image.BILINEAR))>=128, w/h
def score(x,y):
    (m,ar),(c,ca)=x,y
    return float((m&c).sum()/(m|c).sum())*min(ar/ca,ca/ar)
def alpha(f): return np.asarray(Image.open(f).getchannel('A'))
def render(out,coats,shots,**kw):
    cfg=H+f"_r_{out.replace('/','_')}_{os.getpid()}.json"
    a=dict(glb=G,out=H+out,w=1024,h=1024,headyaw=30,elev=8,dist=3.4,look='v2',sat=0.9,engine='CYCLES',samples=32,jobs=[],coats=coats,shots=shots); a.update(kw)
    json.dump(a,open(cfg,'w'))
    boot=f"import sys;sys.argv.append(open(r'{cfg}').read());p=r'{S}render_coats.py';exec(compile(open(p).read(),p,'exec'),dict(__name__='__main__',__file__=p))"
    p=subprocess.run([B,"-b","--python-expr",boot],capture_output=True,text=True)
    o=p.stdout+p.stderr
    if 'DONE' not in o or 'Traceback' in o: print(o[-2500:])
    return o
def kind(out,kind,coats,shots,**kw):
    """One kind of deer (kinds.py) in some coats, with render_kinds.py."""
    cfg=H+f"_k_{kind}_{os.getpid()}_{next(_n)}.json"
    a=dict(glb=G,out=H+out,work=H,kind=kind,w=800,h=800,headyaw=30,elev=8,dist=3.4,look='v2',sat=0.9,engine='CYCLES',samples=32,jobs=[],coats=coats,shots=shots); a.update(kw)
    json.dump(a,open(cfg,'w'))
    boot=f"import sys;sys.argv.append(open(r'{cfg}').read());p=r'{S}render_kinds.py';exec(compile(open(p).read(),p,'exec'),dict(__name__='__main__',__file__=p))"
    p=subprocess.run([B,"-b","--python-expr",boot],capture_output=True,text=True); os.remove(cfg)
    o=p.stdout+p.stderr
    if 'DONE' not in o or 'Traceback' in o: print(o[-2500:])
    return o
import itertools; _n=itertools.count()
