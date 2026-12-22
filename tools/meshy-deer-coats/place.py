"""place.py: find where each sprite picture sits in its canvas (scale, x, y of the render), by
matching the brown render's outline to the installed sprite's. Writes place.json."""
from clipfit import *
from shots import SHOTS,anim
import sys,statistics as st
Q=4
def ta(n): return np.asarray(Image.fromarray(alpha(P+f'/hd/{n}.png')).reduce(Q))
def ra(n): return np.asarray(Image.fromarray(alpha(H+f'full/orig~{n}.png')).reduce(Q))
size={}
def coarse(n):
    a=ta(n); size[n]=a.shape; return n,fit(ra(n),a,np.arange(.8,1.6,.04))
def refine(n,k):
    # full-size alpha: best shift for a fixed scale
    t=alpha(P+f'/hd/{n}.png'); r=alpha(H+f'full/orig~{n}.png'); return n,t.shape,fit(r,t,[k])
if __name__=='__main__':
    names=[s[0] for s in SHOTS]
    with ThreadPoolExecutor(10) as ex:
        C=dict(ex.map(coarse,names)); K={}
        for a in sorted({anim(n) for n in names}):
            g=[C[n] for n in names if anim(n)==a and size[n]==max(size[m] for m in names if anim(m)==a)] or [C[n] for n in names if anim(n)==a]
            ks=[C[n][1] for n in names if anim(n)==a and C[n][0]>.9] or [C[n][1] for n in names if anim(n)==a]
            print(a,'IoU min/med',round(min(C[n][0] for n in names if anim(n)==a),3),round(st.median(C[n][0] for n in names if anim(n)==a),3),'k',sorted(set(round(k,2) for k in ks)),'canvas',{size[n][::-1] for n in names if anim(n)==a})
            K[a]=ks
    json.dump({n:C[n] for n in names},open(H+'coarse.json','w'))
    # one scale per animation (the camera never moved), then the exact shift at full size
    out={}; W2={}
    for a,ks in K.items():
        k0=st.median(ks); g=sorted((n for n in names if anim(n)==a),key=lambda n:-C[n][0])[:3]
        with ThreadPoolExecutor(8) as ex:
            R=list(ex.map(lambda q:(q[1],refine(*q)[2][0]),[(n,k0+d) for n in g for d in np.arange(-.03,.031,.01)]))
        by={}
        for k,s in R: by.setdefault(round(k,4),[]).append(s)
        W2[a]=max(by,key=lambda k:sum(by[k])); print(a,'k',W2[a],round(max(sum(v)/len(v) for v in by.values()),4))
    json.dump(W2,open(H+'scale.json','w'))
    with ThreadPoolExecutor(8) as ex:
        for n,sh,(s,k,x,y) in ex.map(lambda n:refine(n,W2[anim(n)]),names): out[n]=(sh[1],sh[0],float(k),x,y); C[n]=s
    print('IoU min',sorted((round(C[n],3),n) for n in names)[:12],'median',st.median(C.values()))
    json.dump(out,open(H+'place.json','w'))
