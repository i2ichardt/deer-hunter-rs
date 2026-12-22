from PIL import Image
from concurrent.futures import ThreadPoolExecutor as T
pano=Image.open(r'C:/Users/i2ich/Deer Hunter HD/mods/packs/i2ichardt Pack/pictures/MAP1/150.png').convert('RGBA').crop((3000,900,4600,2100)).resize((640,496))
L=lambda v:[Image.open(f'an9/{v}_{i:04d}.png').convert('RGBA') for i in range(1,33)]
fp,sd,lf=L('fp'),L('side'),L('left')
order=[0]*8+list(range(18))+[17]*5+list(range(17,32))+[31]*6+list(range(31,16,-1))
def F(i):
    a=pano.copy();a.alpha_composite(fp[i],(52,0))
    b=Image.new('RGBA',(1280,400),(110,135,110,255));b.alpha_composite(sd[i]);b.alpha_composite(lf[i],(640,0));return a.convert('RGB'),b.convert('RGB').resize((1120,350))
fr=[F(i) for i in range(32)]
def save(k,n):
    pal=fr[0][k].quantize(255);q=[f[k].quantize(palette=pal,dither=1) for f in fr];s=[q[i] for i in order];s[0].save(n,save_all=True,append_images=s[1:],duration=50,loop=0)
with T(2) as t:list(t.map(lambda a:save(*a),((0,'shotgun_fp_preview_v9.gif'),(1,'shotgun_arms_preview_v9.gif'))))
import glob
R=r'C:/Users/i2ich/.claude/projects/C--Users-i2ich-OneDrive-Desktop-Deer-Hunter-deer-hunter-rs/bf045dcf-e48b-4c91-8826-a11654f18aa1/tool-results/mcp-hearthbot-blob-'
s=Image.new('RGB',(1300,800),(110,135,110))
p=Image.open(R+'1797887339672-2rc2nv.webp').convert('RGB');p=p.resize((650,p.height*650//p.width));s.paste(p,(0,60))
p=Image.open(R+'1797887340544-kjr37o.webp').convert('RGB').crop((0,60,612,460)).resize((650,425));s.paste(p,(650,0))
im=sd[0];im=im.resize((650,406));s.paste(im,(0,410),im)
a=Image.open('t92/k_6Rr.png').convert('RGBA').resize((325,244));b=Image.open('t92/k_3Lr.png').convert('RGBA').resize((325,244));s.paste(a,(650,490),a);s.paste(b,(975,490),b)
s.save('shotgun_v9_vs_photos.jpg',quality=90)
