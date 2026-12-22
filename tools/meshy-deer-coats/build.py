"""build.py <out> [coat...]: cut the rendered coats into sprite pictures: <out>/<coat>/hd/<SPRITE>[_n].png,
each placed on its canvas exactly where the pack's own picture has the deer (place.json)."""
from clipfit import *
from shots import SHOTS
import sys
PAD=700
def cut(src,dst,W,Ht,k,x,y,cap):
    im=Image.open(src).convert('RGBa'); p=Image.new('RGBa',(im.width+2*PAD,im.height+2*PAD)); p.paste(im,(PAD,PAD))
    f=min(1,cap/max(W,Ht)); tw,th=(cap,max(1,Ht*cap//W)) if f<1 and W>=Ht else (max(1,W*cap//Ht),cap) if f<1 else (W,Ht)
    box=(PAD-x/k,PAD-y/k,PAD+(W-x)/k,PAD+(Ht-y)/k); assert min(box[:2])>=0 and box[2]<=p.width and box[3]<=p.height,(src,box)
    p.resize((tw,th),Image.LANCZOS,box=box).convert('RGBA').save(dst,optimize=False,compress_level=6)
if __name__=='__main__':
    out=sys.argv[1]; pl=json.load(open(H+'place.json')); jobs=[]
    for c in sys.argv[2:]:
        os.makedirs(f'{out}/{c}/hd',exist_ok=True)
        # base pictures first: the game skips in-betweens much older than their base
        for n,*_ in sorted(SHOTS,key=lambda s:'_' in s[0]):
            W,Ht,k,x,y=pl[n]; jobs.append((H+f'full/{c}~{n}.png',f'{out}/{c}/hd/{n}.png',W,Ht,k,x,y,512 if '_' in n else 768))
    with ThreadPoolExecutor(8) as ex: list(ex.map(lambda j:cut(*j),jobs))
    print(len(jobs),'pictures')
