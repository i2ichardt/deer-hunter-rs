"""Renders one kind of deer in its coats (run through lib.blender). Args as render_coats.py, plus
kind, work, and shots [[name, clip, yaw, frame]]; writes <out>/<coat>~<name>.png, and with
`marks` a file with where the ground and the heart and lungs are in each picture."""
import bpy, sys, math, os, json, time
import numpy as np
a = json.loads(sys.argv[-1]); here = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, here)
exec(open(os.path.join(here, 'render_deer.py')).read().split("os.makedirs(out, exist_ok=True)")[0])
import kinds
from bpy_extras.object_utils import world_to_camera_view
from mathutils import Vector
extra = kinds.shape(mesh, arm, a['kind'], a['work']); kinds.flee(arm); kinds.feed(arm)
p = bpy.context.preferences.addons['cycles'].preferences
for t in ('OPTIX', 'CUDA'):
    try:
        p.compute_device_type = t; p.get_devices()
        for d in p.devices: d.use = d.type == t
        sc.cycles.device = 'GPU'; break
    except Exception as e: print('no', t, e)
# the sky lights the deer from above; from below it is the ground's light, not blue
nt = sc.world.node_tree; bg = nt.nodes['Background']; sky = tuple(bg.inputs[0].default_value)
tc = nt.nodes.new('ShaderNodeTexCoord'); sx = nt.nodes.new('ShaderNodeSeparateXYZ'); mr = nt.nodes.new('ShaderNodeMapRange'); cr = nt.nodes.new('ShaderNodeValToRGB')
mr.inputs[1].default_value, mr.inputs[2].default_value = -.35, .45
cr.color_ramp.elements[0].color = (.66, .60, .49, 1); cr.color_ramp.elements[1].color = sky
nt.links.new(tc.outputs['Generated'], sx.inputs[0]); nt.links.new(sx.outputs[2], mr.inputs[0]); nt.links.new(mr.outputs[0], cr.inputs[0]); nt.links.new(cr.outputs[0], bg.inputs[0])
r.use_persistent_data = True; sc.cycles.denoising_use_gpu = True; r.image_settings.compression = 5
if a.get('closeup'):
    x, y, z, d, e = a['closeup']; e = math.radians(e)
    cam.location = (x, y - d*math.cos(e), z + d*math.sin(e)); cam.rotation_euler = (math.pi/2 - e, 0, 0)
texn = mesh.active_material.node_tree.nodes['Image Texture']; orig = texn.image; os.makedirs(out, exist_ok=True)
if kinds.KINDS[a['kind']]['ant'] == 0:
    nt = mesh.active_material.node_tree; tn = nt.nodes['Normal Map'].inputs['Color'].links[0].from_node; print('NORMAL', tn.name)
    im = bpy.data.images.load(a['work']+'normal_doe.png'); im.colorspace_settings.name = tn.image.colorspace_settings.name; tn.image = im
def pose(clip, yaw, f):
    act = bpy.data.actions[clip]; arm.animation_data.action = act
    try: arm.animation_data.action_slot = act.slots[0]
    except Exception: pass
    lift, pitch = kinds.bound(f) if clip == 'dog_run' else (0, 0)
    root.rotation_mode = 'XYZ'; root.rotation_euler = (math.radians(pitch), 0, base_yaw + math.radians(90 + yaw)); root.location = (0, 0, lift*Z); root.scale = (Z, Z, Z)
    sc.frame_set(int(math.floor(f)), subframe=f - math.floor(f)); bpy.context.view_layer.update()
Z = kinds.KINDS[a['kind']]['size']
def px(v):
    q = world_to_camera_view(sc, cam, Vector(v)); return round(q.x*r.resolution_x, 1), round((1-q.y)*r.resolution_y, 1)
def vitals():
    """Outline of the heart and lungs as the camera sees them, somewhat bigger than life."""
    b = arm.pose.bones['chest']; M = arm.matrix_world @ b.matrix @ arm.data.bones['chest'].matrix_local.inverted(); P = []
    for i in range(12):
        for j in range(24):
            t, u = math.pi*(i+.5)/12, 2*math.pi*j/24; P.append(px(M @ Vector((.043+.062*math.sin(t)*math.cos(u), .018+.120*math.sin(t)*math.sin(u), .425+.092*math.cos(t)))))
    P = sorted(set(P)); H = []
    for S in (P, P[::-1]):
        h = []
        for q in S:
            while len(h) > 1 and (h[-1][0]-h[-2][0])*(q[1]-h[-2][1])-(h[-1][1]-h[-2][1])*(q[0]-h[-2][0]) <= 0: h.pop()
            h.append(q)
        H += h[:-1]
    return H[::max(1, len(H)//14)]
if a.get('marks'):
    J = {}
    for n, clip, yaw, f in a['shots']: pose(clip, yaw, f); J[n] = vitals()
    json.dump(dict(size=[r.resolution_x, r.resolution_y], ground=px((0, 0, 0)), vitals=J), open(a['marks'], 'w'))
for c, f in a['coats'].items():
    if f: im = bpy.data.images.load(f); im.colorspace_settings.name = orig.colorspace_settings.name; texn.image = im
    else: texn.image = orig
    for o in extra: o.active_material.node_tree.nodes['tint'].inputs[7].default_value = dict(melanistic=(.62, .55, .5, 1), albino=(1.2, 1.2, 1.2, 1)).get(c, (1, 1, 1, 1))
    for n, clip, yaw, fr in a['shots']:
        fp = os.path.join(out, f"{c}~{n}.png")
        if a.get('resume') and os.path.isfile(fp): continue
        pose(clip, yaw, fr); r.filepath = fp; bpy.ops.render.render(write_still=True)
print('DONE')
