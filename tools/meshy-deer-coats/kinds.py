"""Shapes of the buck for the other kinds of deer (run inside Blender by render_kinds.py):
doe, young (4 to 6 points), mid (7 to 10), big (the model's own rack), giant."""
import bpy, math, numpy as np
from mathutils import Vector, Matrix, Quaternion, Euler
# size: of the whole animal; antlers: size of the model's own rack (0: none); neck: girth; belly: girth of the trunk; head: size
KINDS = dict(doe=dict(size=.87, ant=0, neck=.80, trunk=.96, head=.95), young=dict(size=.90, ant=0, neck=.84, trunk=.94, head=.96, own=True),
             mid=dict(size=.96, ant=.74, neck=.93, trunk=.98, head=.98), big=dict(size=1, ant=1, neck=1.02, trunk=1, head=1), giant=dict(size=1.03, ant=1.24, neck=1.10, trunk=1.03, head=1.0))
unit = lambda v: v/np.linalg.norm(v)

def shape(mesh, arm, kind, H):
    """Changes the mesh in its rest pose; returns the objects added to it."""
    K = KINDS[kind]; me = mesh.data; n = len(me.vertices)
    co = np.empty(n*3); me.vertices.foreach_get('co', co); co = co.reshape(-1, 3)
    z = np.load(H+'antlers.npz'); w, side, base, axis = z['w'], z['s'], z['base'], z['axis']
    if len(w) != n: raise SystemExit('antlers.npz is for another mesh')
    g = {x.name: x.index for x in mesh.vertex_groups}
    W = np.zeros((n, len(g)))
    for v in me.vertices:
        for e in v.groups: W[v.index, e.group] = e.weight
    ws = lambda *names: W[:, [g[x] for x in names if x in g]].sum(1)
    # the tips the model has cut off flat: drawn out to a point
    for i in range(2):
        a = (w > .9) & (side == i); u = np.unique(np.round(co[a], 5), axis=0)
        for tip in tips(u):
            m = a & (np.linalg.norm(co-tip[0], axis=1) < .0085)
            if m.sum() > 2:
                c = co[m].mean(0); co[m] = c+(co[m]-c)*.12+tip[1]*.017
    if K['ant'] == 0: co = z['flat'].copy()
    elif K['ant'] != 1:
        for i in range(2):
            m = side == i; f = 1+(K['ant']-1)*np.clip(w[m]*1.6, 0, 1)
            foot = base[i]-axis[i]*.008
            co[m] = foot+(co[m]-foot)*f[:, None]
    # neck: closer to (or farther from) the line through its bones
    J = [np.array(arm.data.bones[b].head_local) for b in ('chest', 'neck_01', 'neck1', 'neck2', 'head')]
    nk = np.clip(ws('neck_01', 'neck1', 'neck2')*1.25, 0, 1)*(1-np.clip(w*4, 0, 1))
    best = np.full(n, 9.); near = np.zeros((n, 3))
    for a, b in zip(J, J[1:]):
        t = np.clip(((co-a)@(b-a))/((b-a)@(b-a)), 0, 1); q = a+t[:, None]*(b-a); d = np.linalg.norm(co-q, axis=1); c = d < best
        best[c] = d[c]; near[c] = q[c]
    co += (co-near)*((K['neck']-1)*nk)[:, None]
    tr = ws('spine2', 'spine_03', 'spine_04', 'chest')
    co[:, 0] += (co[:, 0]-.035)*(K['trunk']-1)*tr; low = np.clip((.47-co[:, 2])/.12, 0, 1); co[:, 2] += low*tr*(1-K['trunk'])*.10
    hw = ws('head', 'head_01', 'head_02', 'head_03'); c = J[-1]; co += (co-c)*((K['head']-1)*hw)[:, None]
    tl = ws('tail1', 'tail2', 'tail3', 'tail_04'); tl = tl*np.clip((co[:, 1]-co[tl > .5, 1].min())/.03, 0, 1); mid = co[tl > .5, 0].mean(); co[:, 0] += (co[:, 0]-mid)*.45*np.clip(tl, 0, 1)   # a fuller flag
    me.vertices.foreach_set('co', co.ravel()); me.update()
    added = []
    if K.get('own'):
        up = unit(axis.sum(0)); nose = np.array((-.054, -.328, .437)); f = nose-J[-1]; f = unit(f-up*(f@up)); r = np.cross(f, up)
        tubes = []
        for i in range(2):
            b = c+(base[i]-axis[i]*.044-c)*K['head']; o = unit(axis[i]-up*(axis[i]@up)); s = 1 if o@r > 0 else -1; o = unit(o*.35+r*s*.65)
            L = (.150, .138)[i]; P = lambda t: b+L*(up*(1.02*t-.22*t*t)+o*(.62*t+.05*t*t)+f*(-.50*t+.86*t*t))
            tubes.append([(P(t), .0088*(1-t)**.6*(1+.35*max(0,1-t/.22-.0)*(t>.16))+.0011, t) for t in np.linspace(0, 1, 17)])
            q = P(.52); d = unit(up*.95-f*.12-o*.10); l = (.058, .048)[i]
            tubes.append([(q+d*l*t+f*l*.18*t*t, .0058*(1-t)**.7+.001, .45+.55*t) for t in np.linspace(0, 1, 8)])
        added.append(tube_mesh(tubes, arm, mesh))
    return added

def tips(u):
    """Ends of the tines: points with nothing beyond them. (point, direction)"""
    out = []
    for p in u:
        d = u-p; r = np.linalg.norm(d, axis=1); m = (r > .012) & (r < .034)
        if m.sum() < 3: continue
        q = d[m]/r[m][:, None]; a = -unit(q.mean(0)); 
        if np.linalg.norm(q.mean(0)) > .93 and (d@a).max() < .006 or np.linalg.norm(q.mean(0)) > .96:
            nb = [o for o in out if np.linalg.norm(o[0]-p) < .02]
            if not nb: out.append((p, a))
    return out

def tube_mesh(tubes, arm, body, N=14):
    V, F, S = [], [], []
    for T in tubes:
        P = np.array([t[0] for t in T]); D = np.gradient(P, axis=0); st = len(V); a = np.array((1., 0, 0))
        for j, (p, r, t) in enumerate(T):
            d = unit(D[j]); a = unit(a-d*(a@d)); b = np.cross(d, a)
            for i in range(N):
                an = 2*math.pi*i/N; bump = 1+.09*math.sin(an*5+j*.7)*(1-t); V.append(p+(a*math.cos(an)+b*math.sin(an))*r*bump); S.append(t)
        for j in range(len(T)-1):
            for i in range(N): F.append((st+j*N+i, st+j*N+(i+1) % N, st+(j+1)*N+(i+1) % N, st+(j+1)*N+i))
        F.append(tuple(st+(len(T)-1)*N+i for i in range(N)))
    me = bpy.data.meshes.new('antlers'); me.from_pydata([tuple(v) for v in V], [], F); me.update()
    for p in me.polygons: p.use_smooth = True
    o = bpy.data.objects.new('antlers', me); bpy.context.scene.collection.objects.link(o); o.parent = body.parent; o.matrix_world = body.matrix_world.copy()
    c = me.color_attributes.new('t', 'FLOAT_COLOR', 'POINT')
    for i, t in enumerate(S): c.data[i].color = (t, t, t, 1)
    vg = o.vertex_groups.new(name='head'); vg.add(range(len(V)), 1, 'REPLACE'); md = o.modifiers.new('a', 'ARMATURE'); md.object = arm
    m = bpy.data.materials.new('antler'); m.use_nodes = True; nt = m.node_tree; bs = nt.nodes['Principled BSDF']; at = nt.nodes.new('ShaderNodeAttribute'); at.attribute_name = 't'
    ramp = nt.nodes.new('ShaderNodeValToRGB'); e = ramp.color_ramp.elements; e[0].color = (.12, .072, .042, 1); e[1].color = (.50, .41, .32, 1); mid = e.new(.35); mid.color = (.27, .19, .13, 1)
    no = nt.nodes.new('ShaderNodeTexNoise'); no.inputs['Scale'].default_value = 160; mx = nt.nodes.new('ShaderNodeMix'); mx.data_type = 'RGBA'; mx.blend_type = 'MULTIPLY'; mx.inputs['Factor'].default_value = .55
    tint = nt.nodes.new('ShaderNodeMix'); tint.name = 'tint'; tint.data_type = 'RGBA'; tint.blend_type = 'MULTIPLY'; tint.inputs['Factor'].default_value = 1; tint.inputs[7].default_value = (1, 1, 1, 1)
    L = nt.links; L.new(at.outputs['Fac'], ramp.inputs['Fac']); L.new(ramp.outputs['Color'], mx.inputs[6]); L.new(no.outputs['Color'], mx.inputs[7]); L.new(mx.outputs[2], tint.inputs[6]); L.new(tint.outputs[2], bs.inputs['Base Color'])
    bs.inputs['Roughness'].default_value = .7; bp = nt.nodes.new('ShaderNodeBump'); bp.inputs['Strength'].default_value = .5; bp.inputs['Distance'].default_value = .002; L.new(no.outputs['Fac'], bp.inputs['Height']); L.new(bp.outputs['Normal'], bs.inputs['Normal'])
    me.materials.append(m)
    return o

def curves(act):
    return list(act.fcurves) if hasattr(act, 'fcurves') and len(act.fcurves) else [f for l in act.layers for s in l.strips for cb in s.channelbags for f in cb.fcurves]

def turn(arm, act, bone, deg, axis='X'):
    """Turns a bone of one clip by `deg` about the deer's own axis, on top of what it does."""
    Br = arm.data.bones[bone].matrix_local.to_quaternion(); R = Quaternion(dict(X=(1, 0, 0), Y=(0, 1, 0), Z=(0, 0, 1))[axis], math.radians(deg)); q0 = Br.inverted() @ R @ Br
    fc = {f.array_index: f for f in curves(act) if f.data_path == f'pose.bones["{bone}"].rotation_quaternion'}
    if len(fc) != 4: print('no curve', act.name, bone); return
    for k in range(len(fc[0].keyframe_points)):
        q = q0 @ Quaternion([fc[i].keyframe_points[k].co[1] for i in range(4)])
        for i in range(4):
            p = fc[i].keyframe_points[k]; d = q[i]-p.co[1]; p.co[1] = q[i]; p.handle_left[1] += d; p.handle_right[1] += d

def widen(act, bone, w):
    """Makes a bone (and what hangs on it) thicker in one clip, not longer."""
    fc = [f for f in curves(act) if f.data_path == f'pose.bones["{bone}"].scale']
    if not fc: print('no scale curve', act.name, bone)
    for f in fc:
        if f.array_index == 1: continue
        for p in f.keyframe_points: p.co[1] *= w; p.handle_left[1] *= w; p.handle_right[1] *= w

def flee(arm):
    """A whitetail runs with its tail straight up, the white side showing, and its head high."""
    act = bpy.data.actions['dog_run']
    for b, d in (('tail1', 78), ('tail2', 20), ('tail3', 6)): turn(arm, act, b, d)
    # the raised tail is a wide brush of long white hair, not the hanging tail stood up
    for b, w in (('tail1', 1.35), ('tail2', 1.45), ('tail3', 1.0)): widen(act, b, w)
    for b, d in (('neck_01', -7), ('neck1', -7), ('head', 8)): turn(arm, act, b, d)

def feed(arm):
    """The clips for grazing and scraping carry the tail like a dog's: down instead."""
    for c in ('dog_chigouliang', 'fox_mon_xiaohuli_01_xiuwen'):
        for b, d in (('tail1', -48), ('tail2', -14)): turn(arm, bpy.data.actions[c], b, d)

def bound(f):
    """dog_run at frame f of 8.8: (lift, pitch in degrees) for the bounds a deer makes."""
    d = (f-5.6+4.4) % 8.8-4.4; up = max(0, math.cos(d/2.3*math.pi/2)) if abs(d) < 2.3 else 0
    return .095*up, -5.5*math.sin(2*math.pi*(f-5.6)/8.8)
