"""Paints the coat textures from the model's own texture: fur recoloured (hair detail kept),
antlers, eyes, nose and hooves treated separately. Output: skins/<coat>.png"""
import numpy as np, os
from lib import H
from PIL import Image
from scipy.ndimage import gaussian_filter, map_coordinates
z = np.load(H+'posmap.npz'); p = z['pos']; hd = z['head']; near = z['near']
T = np.asarray(Image.open(H+'tex_ImageTexture.png').convert('RGB')).astype(np.float32)
L = T @ np.array([.299, .587, .114], np.float32)
X, Y, Zz = p[..., 0], p[..., 1], p[..., 2]
ss = lambda x, a, b: (lambda t: t*t*(3-2*t))(np.clip((x-a)/(b-a), 0, 1))
def blur(a, s): return gaussian_filter(a*near, s)/np.maximum(gaussian_filter(near.astype(np.float32), s), 1e-3)
Lb = blur(L, 10); D = np.clip(L/np.maximum(Lb, 8), .55, 1.6)          # hair detail
sat = (T.max(-1)-T.min(-1))/np.maximum(T.max(-1), 1)
sb = blur(sat, 6); L4 = blur(L, 4)
# --- parts (rest pose, metres)
m = np.load(H+'mesh.npz'); co, tri = m['co'], m['tri']
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components as cc
u, inv = np.unique(np.round(co, 5), axis=0, return_inverse=True); t = inv.ravel()[tri]
k = u[:, 2] > .605; e = np.r_[t[:, :2], t[:, 1:], t[:, [0, 2]]]; e = e[k[e].all(1)]
n, l = cc(coo_matrix((np.ones(len(e)), (e[:, 0], e[:, 1])), shape=(len(u),)*2), directed=False)
from scipy.spatial import cKDTree
ant = np.zeros(L.shape, np.float32); earpts = []
comps = [c for c in np.unique(l[k]) if (l == c).sum() > 20]
up = Zz > .60; lowb = (Zz > .55) & (Zz <= .61) & (hd > .3)
tree_all = cKDTree(u[k]); lab = l[k]
q = p[up]; near_c = lab[tree_all.query(q)[1]]
for c in comps:
    v = u[l == c]
    if v[:, 2].max() < .70: earpts.append(v); continue
    ant[up] = np.maximum(ant[up], near_c == c)
    s1 = v[v[:, 2] < .618]; s1 = s1[np.linalg.norm(s1-s1[np.argmax(s1[:, 1])], axis=1) < .045]; s2 = v[(v[:, 2] > .618) & (v[:, 2] < .64)]
    s2 = s2[np.linalg.norm(s2[:, :2]-s1[:, :2].mean(0), axis=1) < .035]
    c1, c2 = s1.mean(0), s2.mean(0); ax = (c2-c1)/np.linalg.norm(c2-c1); rad = min(.021, np.linalg.norm((s1-c1)-((s1-c1)@ax)[:, None]*ax, axis=1).max())
    d = p[lowb]-c1; h = d@ax; r = np.linalg.norm(d-h[:, None]*ax, axis=1)
    print('antler base', c1.round(3), 'axis', ax.round(2), 'radius', round(float(rad), 3))
    ant[lowb] = np.maximum(ant[lowb], (r < rad*1.35) & (Zz[lowb] > .572) & (h > -.05))
ant = np.clip(gaussian_filter(ant, 1.5), 0, 1)
def ball(c, r): return np.linalg.norm(p-np.array(c), axis=-1) < r
dark = ss(-L4, -75, -45)
eye = np.maximum(ball((-.055, -.275, .528), .016), ball((0, -.317, .519), .016))*1.0
eyeball = eye*ss(-L4, -70, -48)
nose = ball((-.054, -.328, .437), .034)*dark
hoof = (Zz < .05)*ss(-L4, -72, -50)
ear = np.zeros(L.shape, np.float32)
# inside of the ears: the pale, unsaturated hair round the ear tips
for v in earpts: ear = np.maximum(ear, (cKDTree(v).query(p.reshape(-1, 3), distance_upper_bound=.03)[0].reshape(L.shape) < .02).astype(np.float32))
ear *= (1-ant)
white0 = ss(L4, 128, 172)*(1-ant)*ss(-sb, -.30, -.16)                           # the coat's own white marks
belly = ss(L4, 128, 165)*(1-ant)*(Zz < .5); white0 = np.maximum(white0, belly*(Zz > .2))
hard = np.clip(eyeball+nose+hoof, 0, 1)
fur = (1-ant)*(1-hard)
def mix(a, b, w): return a*(1-w[..., None])+b*w[..., None]
def tint(c, gain): return np.array(c, np.float32)*gain[..., None]
def noise(scale, seed, octaves=3):
    r = np.random.default_rng(seed); o = 0; amp = 1; tot = 0
    for i in range(octaves):
        g = r.standard_normal((24, 24, 24)).astype(np.float32); f = 1/scale*2**i
        o = o+amp*map_coordinates(g, [((p[..., j]+.5)*f) % 24 for j in range(3)], order=3, mode='grid-wrap'); tot += amp*amp; amp *= .5
    return o/np.sqrt(tot)
rel = np.clip(L/88, .25, 1.9)                                            # brightness against plain fur
out = {}
# common coats: brown is the model's own texture
g = tint((102, 94, 86), rel**.95); out['gray'] = mix(T, mix(g, T, white0), fur)
r_ = tint((134, 83, 53), rel**.9); out['red'] = mix(T, mix(r_, T, white0*.95), fur)
# white hair with the fur's relief
W = lambda c: tint(c, np.clip(D, .65, 1.3)**.95*(0.93+.07*ss(Zz, .1, .45)))
def piebald(seed, bias, head, scale):
    n_ = noise(scale, seed)+.30*noise(scale/7, seed+9)+.5*(D-1)
    f = n_+bias(Y, Zz)-head*ss(hd, .1, .6)
    w = ss(f, -.05, .10)*fur
    return mix(T, W((200, 193, 181)), np.maximum(w, 0)), w
side = lambda b0, low: (lambda y, h: b0+low*ss(-h, -.42, -.14)+.35*ss(-np.abs(y-.08), -.22, -.02))
out['piebald'], w1 = piebald(5, side(-.75, 1.0), 1.1, .13)
out['piebald_heavy'], w2 = piebald(12, side(.35, 1.0), .75, .15)
# black: too much pigment, the white marks go too
bk = tint((40, 33, 29), np.clip(rel, .5, 1.6)**.8); wm = mix(bk, tint((74, 66, 60), np.clip(D, .7, 1.4)), white0*.75)
out['melanistic'] = mix(mix(T, wm, fur), T*np.array([.80, .74, .68]), ant)
# white: no pigment in the hair, dark eyes, nose and hooves
pink = np.array((226, 178, 166), np.float32)
wl = mix(W((206, 200, 189)), pink*np.clip(D, .8, 1.2)[..., None], ear*white0*.35)
out['leucistic'] = mix(T, wl, (1-ant)*(1-hard))
wa = mix(W((212, 203, 191)), pink*np.clip(D, .8, 1.2)[..., None], np.clip(ear*white0*.8+eye*.75, 0, 1))
al = mix(T*np.array([1.08, 1.05, 1.02]), wa, 1-ant)
al = mix(al, tint((222, 150, 142), np.clip(.75+L/160, .7, 1.2)), nose)
al = mix(al, tint((222, 186, 168), np.clip(.75+L/160, .7, 1.2)), hoof)
al = mix(al, tint((176, 48, 52), np.clip(.45+L/70, .5, 1.6)), eyeball)
out['albino'] = al
os.makedirs(H+'skins', exist_ok=True)
for c, a in out.items(): Image.fromarray(np.clip(a, 0, 255).astype(np.uint8)).save(H+f'skins/{c}.png')
print('white share', (w1*near)[z['hit']].mean().round(2), (w2*near)[z['hit']].mean().round(2))
