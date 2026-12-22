from lib import *
from scipy.fft import next_fast_len as nf
from concurrent.futures import ThreadPoolExecutor
def fit(ra,ta,ks):
    """scale and shift of the render's alpha ra that best covers the sprite's alpha ta (clipped to its box)"""
    H,W=ta.shape; t=(ta>=128).astype(np.float32); best=(-1,)
    for k in ks:
        im=Image.fromarray(ra); w,h=round(im.width*k),round(im.height*k)
        m=(np.asarray(im.resize((w,h),Image.BILINEAR))>=128).astype(np.float32)
        S=(nf(H+h,True),nf(W+w,True)); c=np.fft.irfft2(np.fft.rfft2(t,S)*np.conj(np.fft.rfft2(m,S)),S)
        y,x=np.unravel_index(c.argmax(),c.shape); y=y-S[0] if y>H else y; x=x-S[1] if x>W else x
        p=np.zeros((H,W),bool); y0,x0=max(0,y),max(0,x); y1,x1=min(H,y+h),min(W,x+w)
        p[y0:y1,x0:x1]=m[y0-y:y1-y,x0-x:x1-x]>0
        tt=t>0; s=(p&tt).sum()/(p|tt).sum()
        if s>best[0]: best=(float(s),float(k),int(x),int(y))
    return best
