"""mounts.py <out> [coat...]: the trophy room's four mounts in the other coats, from the pack's own
CTRLS/hd/DEER1..4.png: only the hair, nose and eyes change, so plaque, antlers and outline stay.
Writes <out>/<coat>/hd/DEERn.png. The outlines are drawn for the i2ichardt Pack's 532x784 mounts."""
import sys,cv2   # pip install opencv-python
from lib import *
from scipy.ndimage import gaussian_filter as gf, map_coordinates
SRC=P+'/../CTRLS/hd/'
# head and neck outline; eyes (x,y,rx,ry); nose (x,y,rx,ry)
M={1:([(93,303),(118,304),(140,318),(165,335),(188,350),(204,346),(224,322),(250,320),(290,320),(302,334),(314,348),(324,344),(345,320),(375,307),(408,305),(410,320),(402,350),(385,375),(355,397),(332,398),(325,420),(328,460),(340,500),(343,540),(345,600),(335,640),(310,670),(285,695),(245,708),(215,705),(195,690),(170,678),(150,640),(137,600),(135,560),(145,510),(158,470),(170,440),(185,415),(170,395),(148,385),(125,355),(108,335)],
      [(203,392,13,12),(306,394,13,12)],(258,440,37,30)),
   2:([(133,285),(160,297),(200,318),(230,340),(240,348),(258,334),(275,312),(295,303),(315,307),(335,328),(352,338),(362,328),(370,310),(395,290),(425,282),(447,288),(443,310),(428,340),(400,365),(370,380),(367,400),(368,455),(355,475),(352,510),(345,535),(325,560),(305,585),(280,605),(250,620),(205,605),(170,592),(150,565),(140,520),(138,480),(150,445),(180,420),(208,403),(200,380),(175,350),(155,330)],
      [(258,384,14,11),(359,380,10,11)],(338,436,27,32)),
   3:([(152,285),(165,272),(195,278),(220,298),(240,318),(256,338),(272,334),(286,314),(300,302),(340,300),(352,312),(365,328),(385,340),(395,330),(420,305),(455,285),(485,287),(490,297),(475,335),(455,355),(430,372),(405,382),(390,375),(383,400),(378,440),(368,470),(370,490),(362,520),(345,555),(325,590),(300,620),(270,650),(245,655),(215,650),(185,625),(163,590),(157,550),(157,480),(160,440),(185,415),(225,390),(232,375),(205,360),(178,335),(158,305)],
      [(269,383,12,11),(371,388,11,11)],(329,473,31,27)),
   4:([(122,290),(140,286),(170,295),(205,315),(230,335),(242,322),(252,306),(275,304),(325,304),(338,318),(348,330),(360,322),(372,300),(395,280),(420,271),(440,275),(442,290),(430,315),(410,340),(385,358),(368,370),(352,385),(353,420),(350,470),(353,500),(350,560),(338,590),(320,615),(295,630),(260,628),(235,615),(210,590),(192,560),(185,520),(190,480),(203,440),(225,405),(232,390),(215,380),(185,373),(160,360),(140,335),(125,308)],
      [(244,378,12,11),(343,371,11,11)],(307,447,30,29))}
M[5]=M[4]   # DOE.png: the fourth without its antlers
NAME=lambda n:'DOE' if n==5 else f'DEER{n}'
ss=lambda x,a,b:(lambda t:t*t*(3-2*t))(np.clip((x-a)/(b-a),0,1))
def mix(a,b,w): return a*(1-w[...,None])+b*w[...,None]
def tint(c,g): return np.array(c,np.float32)*g[...,None]
def oval(sh,e,soft=.12):
    y,x=np.mgrid[:sh[0],:sh[1]]; r=np.hypot((x-e[0])/e[2],(y-e[1])/e[3]); return ss(-r,-1-soft,-1+soft)
def noise(sh,scale,seed):
    r=np.random.default_rng(seed); o=0; t=0
    for i in range(3):
        g=r.standard_normal((40,40)); f=2**i/scale; y,x=np.mgrid[:sh[0],:sh[1]]*f
        o=o+.5**i*map_coordinates(g,[y%40,x%40],order=3,mode='grid-wrap'); t+=.25**i
    return o/t**.5
def head(img,poly):
    """The hand outline, moved to the real edge of the hair where that is near."""
    s=np.zeros(img.shape[:2],np.uint8); cv2.fillPoly(s,[np.array(poly,np.int32)],1); k=np.ones((3,3),np.uint8)
    g=np.where(s,cv2.GC_PR_FGD,cv2.GC_PR_BGD).astype(np.uint8); g[cv2.erode(s,k,iterations=7)>0]=cv2.GC_FGD; g[cv2.dilate(s,k,iterations=6)==0]=cv2.GC_BGD
    cv2.setRNGSeed(1); b=np.zeros((1,65)); f=np.zeros((1,65))
    cv2.grabCut(np.ascontiguousarray(img[...,::-1]),g,None,b,f,6,cv2.GC_INIT_WITH_MASK)
    m=((g==1)|(g==3)).astype(np.uint8); m=cv2.morphologyEx(cv2.morphologyEx(m,cv2.MORPH_OPEN,k),cv2.MORPH_CLOSE,k,iterations=2)
    # hair on wood has no sharp edge: a smooth line along the neck
    y=np.mgrid[:m.shape[0],:m.shape[1]][0]; f=m.astype(np.float32); low=ss(gf(.5*f+.5*s,5),.40,.60); up=gf(f,1.1); w=ss(y,poly[0][1]+100,poly[0][1]+140)
    return up*(1-w)+low*w
def coats(n):
    poly,eyes,nz=M[n]; im=np.asarray(Image.open(SRC+NAME(n)+'.png').convert('RGBA')).astype(np.float32); T,A=im[...,:3],im[...,3]
    h=head(T.astype(np.uint8),poly); sh=h.shape; L=T@np.array([.299,.587,.114],np.float32)
    bl=lambda a,s:gf(a*h,s)/np.maximum(gf(h,s),1e-3)
    Lb,Ls=bl(L,7),bl(L,3); D=np.clip(L/np.maximum(Lb,10),.5,1.7); med=np.median(Lb[h>.9])
    sat=bl((T.max(-1)-T.min(-1))/np.maximum(T.max(-1),1),4)
    dark=ss(-Ls,-70,-40); eye=np.maximum(oval(sh,eyes[0]),oval(sh,eyes[1])); ball=eye*ss(-Ls,-75,-45); nose=gf(oval(sh,nz)*ss(-gf(L,1.5),-85,-45),1.5)
    fur=h*(1-np.clip(ball+nose,0,1)); y,x=np.mgrid[:sh[0],:sh[1]].astype(np.float32)
    pale=ss(Ls,115,165)*ss(-sat,-.42,-.24)                              # the deer's own white hair
    ears=ss(-y,-385,-370)*np.maximum(ss(-x,-(eyes[0][0]-14),-(eyes[0][0]-34)),ss(x,eyes[1][0]+16,eyes[1][0]+36))
    rel=np.clip(L/med,.2,2.2); form=np.clip(Lb/med,.25,1.8)            # shape and shadows, less the dark face
    W=lambda c:tint(c,np.clip(gf(D,.6),.65,1.3)**.6*np.clip(form**.36,.5,1.1))
    out={}
    out['gray']=mix(T,mix(tint((105,96,86),rel**.92),T,pale),fur)
    out['red']=mix(T,mix(tint((124,80,55),np.clip(rel,.2,1.8)**.85),T,pale*.95),fur)
    # patches with ragged edges along the hair; the light one keeps a mostly brown face
    face=ss(-y,-(nz[1]+30),-(nz[1]-10))
    def pie(seed,scale,bias,onface):
        f=noise(sh,scale,seed)+.25*noise(sh,scale/8,seed+9)+.7*(D-1)+bias-onface*face; return mix(T,W((203,196,184)),ss(f,-.07,.12)*fur)
    out['piebald']=pie(*PIE[n]); out['piebald_heavy']=pie(*HEAVY[n])
    bk=tint((40,33,29),np.clip(rel,.35,1.9)**.75); out['melanistic']=mix(T,mix(bk,tint((70,62,56),np.clip(D,.6,1.5)*np.clip(form**.3,.6,1.1)),pale*.7),fur)
    pink=lambda k:np.array((226,176,164),np.float32)*np.clip(D,.75,1.25)[...,None]*k
    inner=ears*ss(Ls,95,140)
    out['leucistic']=mix(T,mix(W((208,202,191)),pink(1),inner*.18),fur)
    a=mix(W((214,205,193)),pink(1),np.clip(inner*.5+eye*.55,0,1)); a=mix(T,a,h)
    a=mix(a,tint((196,140,130),np.clip(.66+L/120,.6,1.4)),nose*h); out['albino']=mix(a,tint((158,40,46),np.clip(.4+L/75,.4,2)),ball*h)
    return {c:np.dstack([np.clip(v,0,255),A]).astype(np.uint8) for c,v in out.items()},h
# per mount: noise seed, patch size, how much white, how much less on the face
PIE={1:(3,75,-.05,1.0),2:(5,75,-.05,1.0),3:(8,75,-.05,1.0),4:(11,75,-.05,1.0),5:(14,75,-.05,1.0)}
HEAVY={1:(21,80,.75,.35),2:(22,80,.75,.35),3:(23,80,.75,.35),4:(24,80,.75,.35),5:(27,80,.75,.35)}
if __name__=='__main__':
    out,want=sys.argv[1],sys.argv[2:]
    for n in M:
        if not os.path.isfile(SRC+NAME(n)+'.png'): continue
        r,_=coats(n)
        for c in want or r:
            os.makedirs(f'{out}/{c}/hd',exist_ok=True); Image.fromarray(r[c]).save(f'{out}/{c}/hd/{NAME(n)}.png')
