import sys,shutil,numpy as np
from pathlib import Path
from PIL import Image
sys.path.insert(0,r'C:/Users/i2ich/OneDrive/Desktop/Deer Hunter/deer-hunter-rs/tools');sys.dont_write_bytecode=True
from nanobanana_art import low_res
R=Path(r'C:/Users/i2ich/OneDrive/Desktop/Deer Hunter/deer-hunter-rs');O=Path('aim/out14');(O/'hd').mkdir(parents=True,exist_ok=True);(O/'aim').mkdir(exist_ok=True)
import subprocess
sheet=Image.new('RGB',(3*536,2*496),(110,135,110))
for i,(n,f) in enumerate({'GUN1':1,'GUN2':5,'GUN2_1':9,'GUN2_2':15,'GUN3':18,'GUN4':32}.items()):
    im=Image.open(f'aim/X_{f:02d}.png').convert('RGBA');a=np.asarray(im).astype(np.float64);p=a.copy();p[...,:3]*=a[...,3:]/255
    q=p.reshape(496,2,536,2,4).mean((1,3));al=q[...,3:];rgb=np.where(al>0,q[...,:3]*255/np.maximum(al,1e-6),0);out=Image.fromarray(np.concatenate([rgb,al],-1).round().clip(0,255).astype(np.uint8),'RGBA')
    out.save(O/'hd'/f'{n}.png');A=np.asarray(out)[...,3];print(n,'sides',int((A[:,0]>8).sum()),int((A[:,-1]>8).sum()),'top',np.argwhere(A.max(1)>40)[0][0],'bottom row px',int((A[-1]>200).sum()))
    if '_' not in n:
        lo=low_res(out,R/'orig'/'sprites'/'CTRLS'/f'{n}.png');print('  low',lo and (lo.size,lo.mode));lo.save(O/f'{n}.png',transparency=1)
        (O/'aim'/f'{n}.txt').write_text('size=536,496\nreticle=276.0,14.0\n')
    sheet.paste(out,(i%3*536,i//3*496),out)
sheet.save('aim/sheet.jpg',quality=93)
