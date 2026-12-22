import sys;from PIL import Image;import numpy as np
a=np.asarray(Image.open(sys.argv[1]).convert('RGB')).astype(int)
f=lambda y0,y1:int(((a[y0:y1,400:560,0]>180)&(a[y0:y1,400:560,1]<70)).sum())
print(sys.argv[2],'rifle',f(400,440),'shotgun',f(525,565),'bow',f(640,675))
