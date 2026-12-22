import sys,glob
from PIL import Image
f=sorted(sum([glob.glob(f'aim/{t}_*.png') for t in sys.argv[1:]],[]));s=Image.new('RGB',(3*536,((len(f)+3)//3)*496),(110,135,110))
R='C:/Users/i2ich/OneDrive/Desktop/Deer Hunter/deer-hunter-rs/orig/sprites/CTRLS/'
def orig():
    im=Image.open(R+'GUN1.png');a=Image.new('L',im.size);a.putdata([0 if v==im.info['transparency'] else 255 for v in im.getdata()]);return im.convert('L').convert('RGB').resize((536,496),0),a.resize((536,496),0)
o,a=orig();s.paste(o,(0,0),a)
for i,n in enumerate(f,1):
    im=Image.open(n).convert('RGBA').resize((536,496));s.paste(im,(i%3*536,i//3*496),im)
s.save('aim/ov.jpg')
