"""A contact sheet of all the coats: <work>/sheet.png"""
from lib import *; import sys
C=['orig','gray','red','piebald','piebald_heavy','melanistic','leucistic','albino']
cs={c:(None if c=='orig' else H+f'skins/{c}.png') for c in C}
from concurrent.futures import ThreadPoolExecutor
S=[("E","deer_walk",0,4),("SE","deer_walk",-45,4)]
render("sh",cs,S,w=700,h=700)
render("shh",cs,[("hq","deer_idle",-45,0)],closeup=[.25,-.1,.58,1.1,5],w=640,h=640)
W=Image.new('RGB',(4*640,2*900),(110,125,100))
for i,c in enumerate(C):
    x,y=i%4*640,i//4*900
    b=Image.open(H+f"sh/{c}~E.png").crop((60,170,640,640)); W.paste(b,(x+30,y-0),b); b=Image.open(H+f"shh/{c}~hq.png").crop((0,0,640,640)).resize((420,420)); W.paste(b,(x+110,y+470),b)
W.save(H+'sheet.png')
