"""Renders the buck in other coats: same poses, camera, lights and materials as the installed
sprites; only the base colour texture (and the eyes' colour, painted in it) changes.
Run through lib.render(). Args: out, coats (name -> texture png or null for the original),
shots [[name, clip, yaw, frame]], w, h, samples, optional closeup [x,y,z,dist,elev]."""
import bpy, time, sys, math, os, json
a = json.loads(sys.argv[-1])
src = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'render_deer.py')).read()
exec(src.split("os.makedirs(out, exist_ok=True)")[0])
p = bpy.context.preferences.addons['cycles'].preferences
for t in ('OPTIX', 'CUDA'):
    try:
        p.compute_device_type = t; p.get_devices()
        for d in p.devices: d.use = d.type == t
        sc.cycles.device = 'GPU'; print('DEVICE', t); break
    except Exception as e: print('no', t, e)
r.use_persistent_data = True
try: sc.cycles.denoising_use_gpu = True
except Exception as e: print('gpu denoise', e)
r.image_settings.compression = 5
if a.get('closeup'):
    x, y, z, d, e = a['closeup']; e = math.radians(e)
    cam.location = (x, y - d*math.cos(e), z + d*math.sin(e)); cam.rotation_euler = (math.pi/2 - e, 0, 0)
texn = mesh.active_material.node_tree.nodes['Image Texture']; orig = texn.image
imgs = {}
for c, f in a['coats'].items():
    if f:
        i = bpy.data.images.load(f); i.colorspace_settings.name = orig.colorspace_settings.name; imgs[c] = i
    else: imgs[c] = orig
os.makedirs(out, exist_ok=True)
for c, im in imgs.items():
    texn.image = im
    for n, anim, yaw, f in a['shots']:
        fp = os.path.join(out, f"{c}~{n}.png")
        if a.get('resume') and os.path.isfile(fp): continue
        act = bpy.data.actions[anim]; arm.animation_data.action = act
        try: arm.animation_data.action_slot = act.slots[0]
        except Exception: pass
        root.rotation_euler = (0, 0, base_yaw + math.radians(90 + yaw))
        sc.frame_set(int(math.floor(f)), subframe=f - math.floor(f))
        r.filepath = fp; t0=time.time(); bpy.ops.render.render(write_still=True); print('Time', n, round(time.time()-t0,2))
print('DONE')
