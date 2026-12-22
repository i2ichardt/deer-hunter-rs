import bpy, sys, math, mathutils, json, os
args = json.loads(sys.argv[-1])
glb, out = args['glb'], args['out']
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=glb)
for o in list(bpy.data.objects):
    if o.name.startswith('Icosphere'): bpy.data.objects.remove(o)
arm = bpy.data.objects['purebind_armature']; mesh = bpy.data.objects['Mesh_0']
sc = bpy.context.scene
hy = args.get('headyaw', 0.0); hp = args.get('headpitch', 0.0)
if hy or hp:
    bonesw = {'neck_01':0.2,'neck1':0.25,'neck2':0.25,'head':0.3}
    for bn,w in bonesw.items():
        b = arm.data.bones[bn]; Br = b.matrix_local.to_quaternion()
        R = mathutils.Euler((math.radians(hp*w),0,math.radians(hy*w))).to_quaternion()
        qoff = Br.inverted() @ R @ Br
        for act in bpy.data.actions:
            fcs = {}
            for fc in (act.fcurves if hasattr(act,'fcurves') and len(act.fcurves) else [fc for l in act.layers for s in l.strips for cb in s.channelbags for fc in cb.fcurves]):
                if fc.data_path == f'pose.bones["{bn}"].rotation_quaternion': fcs[fc.array_index]=fc
            if len(fcs)!=4:
                continue
            n = len(fcs[0].keyframe_points)
            for k in range(n):
                q = mathutils.Quaternion([fcs[i].keyframe_points[k].co[1] for i in range(4)])
                q2 = qoff @ q
                for i in range(4):
                    kp = fcs[i].keyframe_points[k]; d = q2[i]-kp.co[1]; kp.co[1]=q2[i]; kp.handle_left[1]+=d; kp.handle_right[1]+=d
        print('HEADFIX', bn)
# root empty to rotate
root = bpy.data.objects.new('root', None); sc.collection.objects.link(root); arm.parent = root
# head direction: vertices with top z
me = mesh.data; mw = mesh.matrix_world
vs = [mw @ v.co for v in me.vertices]
zmax = max(v.z for v in vs); top = [v for v in vs if v.z > zmax - 0.05]
heady = sum(v.y for v in top)/len(top); cy = sum(v.y for v in vs)/len(vs)
print('HEAD_SIGN', heady - cy)
base_yaw = 0.0 if heady < cy else math.pi   # make head point -Y
# camera looks from -X side so a deer facing +Y... we define E = deer faces screen-right
cam_data = bpy.data.cameras.new('cam'); cam_data.lens = args.get('lens', 85)
cam = bpy.data.objects.new('cam', cam_data); sc.collection.objects.link(cam); sc.camera = cam
elev = math.radians(args.get('elev', 8)); dist = args.get('dist', 6.0)
height = (zmax)*0.5
cam.location = (0, -dist*math.cos(elev), height + dist*math.sin(elev))
cam.rotation_euler = (math.pi/2 - elev, 0, 0)
# lights
sun = bpy.data.objects.new('sun', bpy.data.lights.new('sun', 'SUN')); sc.collection.objects.link(sun)
sun.data.energy = 3.5; sun.rotation_euler = (math.radians(50), 0, math.radians(35)); sun.data.angle = math.radians(8)
world = bpy.data.worlds.new('w'); sc.world = world; world.use_nodes = True
world.node_tree.nodes['Background'].inputs[0].default_value = (0.75, 0.8, 0.9, 1); world.node_tree.nodes['Background'].inputs[1].default_value = 0.9
r = sc.render; r.engine = args.get('engine', 'BLENDER_EEVEE'); r.film_transparent = True
r.resolution_x = args.get('w', 512); r.resolution_y = args.get('h', 512); r.image_settings.file_format = 'PNG'; r.image_settings.color_mode = 'RGBA'
if r.engine == 'CYCLES': sc.cycles.samples = args.get('samples', 24); sc.cycles.device = 'CPU'; sc.cycles.use_denoising = True
else:
    try: sc.eevee.taa_render_samples = 16
    except Exception: pass
look = args.get('look','v0')
if look != 'v0':
    m = mesh.active_material; nt = m.node_tree; N = nt.nodes; L = nt.links
    bsdf = N['Principled BSDF']
    for l in list(bsdf.inputs['Metallic'].links): L.remove(l)
    bsdf.inputs['Metallic'].default_value = 0.0
    for l in list(bsdf.inputs['Roughness'].links): L.remove(l)
    bsdf.inputs['Roughness'].default_value = 0.8
    bsdf.inputs['Specular IOR Level'].default_value = 0.3
    try:
        bsdf.inputs['Sheen Weight'].default_value = args.get('sheen',0.5); bsdf.inputs['Sheen Roughness'].default_value = 0.5
        bsdf.inputs['Sheen Tint'].default_value = (0.9,0.8,0.7,1)
    except Exception as e: print('sheen',e)
    # saturation
    hs = N.new('ShaderNodeHueSaturation'); hs.inputs['Saturation'].default_value = args.get('sat',1.15); hs.inputs['Value'].default_value = args.get('val',1.0)
    tex = N['Image Texture']; L.new(tex.outputs['Color'], hs.inputs['Color']); L.new(hs.outputs['Color'], bsdf.inputs['Base Color'])
    nm = N['Normal Map']; nm.inputs['Strength'].default_value = args.get('nstr',1.5)
    # fine fur bump
    if args.get('fur',0) > 0:
        tc = N.new('ShaderNodeTexCoord'); mp = N.new('ShaderNodeMapping'); mp.inputs['Scale'].default_value = (1,1,6)
        nz = N.new('ShaderNodeTexNoise'); nz.inputs['Scale'].default_value = args.get('furscale',900); nz.inputs['Detail'].default_value = 2
        L.new(tc.outputs['Object'], mp.inputs['Vector']); L.new(mp.outputs['Vector'], nz.inputs['Vector'])
        bp = N.new('ShaderNodeBump'); bp.inputs['Strength'].default_value = args['fur']; bp.inputs['Distance'].default_value = 0.002
        L.new(nz.outputs['Fac'], bp.inputs['Height']); L.new(nm.outputs['Normal'], bp.inputs['Normal']); L.new(bp.outputs['Normal'], bsdf.inputs['Normal'])
    sun.data.energy = args.get('sun',4.5); sun.data.color = tuple(args.get('suncol',(1.0,0.93,0.82)))
    sun.rotation_euler = (math.radians(args.get('sunel',45)), 0, math.radians(args.get('sunaz',-40)))
    rim = bpy.data.objects.new('rim', bpy.data.lights.new('rim','SUN')); sc.collection.objects.link(rim)
    rim.data.energy = args.get('rim',2.5); rim.data.color=(0.85,0.9,1.0); rim.rotation_euler = (math.radians(70),0,math.radians(160))
    world.node_tree.nodes['Background'].inputs[0].default_value = (0.55,0.65,0.85,1); world.node_tree.nodes['Background'].inputs[1].default_value = args.get('sky',0.6)
    sc.view_settings.view_transform = 'AgX'
    try: sc.view_settings.look = args.get('agxlook','AgX - Medium High Contrast')
    except Exception as e: print('look',e)
else:
    sc.view_settings.view_transform = 'Standard'
os.makedirs(out, exist_ok=True)
for job in args['jobs']:
    act = bpy.data.actions[job['anim']]
    arm.animation_data.action = act
    try:
        arm.animation_data.action_slot = act.slots[0]
    except Exception: pass
    # E (screen right) means head toward +X. head currently -Y after base_yaw; rotate +90deg -> head +X
    yaw = base_yaw + math.radians(90 + job['yaw'])
    root.rotation_euler = (0, 0, yaw)
    for i, f in enumerate(job['frames']):
        sc.frame_set(int(f), subframe=f - int(f))
        r.filepath = os.path.join(out, f"{job['name']}_{i:02d}.png")
        bpy.ops.render.render(write_still=True)
print('DONE')
