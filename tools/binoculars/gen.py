"""python gen.py A B C ... -- one Gemini picture per variant, all at once"""
import sys,time
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0,r'C:/dev/dh-binoc/tools')
import nanobanana_art as nb
from PIL import Image,ImageFilter
old=Image.open(r"C:/Users/i2ich/Deer Hunter HD/mods/packs/i2ichardt Pack/CTRLS/hd/BINOCULARS.png").convert('RGBA')
# layout guide: the old art on green, lower edge on the lower edge of a 16:9 picture
W,H=2664,1498
g=Image.new('RGB',(W,H),(0,255,0)); g.paste(old,(0,H-old.height),old); g=g.resize((1536,864)).filter(ImageFilter.GaussianBlur(2)); g.save('raw/guide.png')
BASE=("A photorealistic first-person view for a video game: the viewer's own two hands hold a pair of binoculars up in front of the face, seen from behind (the eyepiece side), exactly symmetrical and level, centred. "
"The binoculars are matte black rubber-armoured hunting binoculars: two large round eyepieces with clean, perfectly smooth, plain rubber eyecups (no spikes, no teeth), joined by a slim central bridge with a ribbed focus wheel. "
"%s The left hand comes up from the bottom left and wraps the outside of the left barrel, the right hand mirrors it: fingers over the top, thumb underneath. Natural, correct anatomy, five fingers each. The sleeves run off the BOTTOM edge of the picture only; nothing touches the left, right or top edge. "
"Crisp clean silhouette with sharp focus everywhere, soft overcast daylight from above, fine fabric and rubber detail. "
"The background, and also everything seen through the two eyepieces, is one flat uniform pure green (#00FF00) with no gradient, no shadow, no green light on the subject and no green in the clothing. No text, no logo.")
V={'A':(BASE%"The hands wear brown and tan camouflage hunting gloves (dry grass and bark pattern, no green)",True),
   'B':(BASE%"The hands wear brown and tan camouflage hunting gloves (dry grass and bark pattern, no green)",False),
   'C':(BASE%"The hands wear plain dark brown leather and canvas hunting gloves with tan and brown camouflage jacket cuffs (no green)",True),
   'D':(BASE%"The hands wear plain dark brown leather and canvas hunting gloves with tan and brown camouflage jacket cuffs (no green)",False)}
def one(k):
    t=time.time();p,ref=V[k]
    parts=([nb.png_part(g),{'text':'This picture is only a guide to the size and place of the hands and the binoculars. Its edges and rims are bad: do not copy them, photograph it anew. '+p}] if ref else [{'text':p}])
    try: im,_=nb.call('gemini-nano-banana-3',parts,'16:9','4K'); im.save(f'raw/{k}.png'); return k,im.size,round(time.time()-t)
    except BaseException as e: return k,repr(e)[:300]
with ThreadPoolExecutor(4) as ex:
    for r in ex.map(one,sys.argv[1:]): print(r,flush=True)
s=Image.new('RGB',(1600,900))
for i,k in enumerate(sys.argv[1:5]):
    try: s.paste(Image.open(f'raw/{k}.png').resize((800,450)),((i%2)*800,(i//2)*450))
    except OSError: pass
s.save('raw/sheet.png')
