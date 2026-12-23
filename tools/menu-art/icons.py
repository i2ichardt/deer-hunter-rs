"""The small objects for menu_art.py, rendered in Blender on a clear background:

    blender -b --factory-startup -P icons.py -- stand|cover|attract OUT_FOLDER
    blender -b --factory-startup -P icons.py -- buck OUT_FOLDER BUCK.glb   (a deer model; its head in brass)
"""
import bpy,sys,math,mathutils as M,os
A=sys.argv[sys.argv.index('--')+1:];K=A[0];OUT=os.path.abspath(A[1])
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete()
S=bpy.context.scene;V=M.Vector
def mat(n,c,r=.5,m=0,trans=0,noise=None,coat=0):
    x=bpy.data.materials.new(n);x.use_nodes=True;b=x.node_tree.nodes['Principled BSDF'];b.inputs['Base Color'].default_value=(*c,1);b.inputs['Roughness'].default_value=r;b.inputs['Metallic'].default_value=m;b.inputs['Transmission Weight'].default_value=trans;b.inputs['Coat Weight'].default_value=coat
    if noise:
        nt=x.node_tree;t=nt.nodes.new('ShaderNodeTexNoise');t.inputs['Scale'].default_value=noise[0];t.inputs['Detail'].default_value=8
        mp=nt.nodes.new('ShaderNodeMapping');tc=nt.nodes.new('ShaderNodeTexCoord');mp.inputs['Scale'].default_value=noise[2];nt.links.new(tc.outputs['Object'],mp.inputs[0]);nt.links.new(mp.outputs[0],t.inputs[0])
        r2=nt.nodes.new('ShaderNodeValToRGB');r2.color_ramp.elements[0].position=.35;r2.color_ramp.elements[1].position=.65;r2.color_ramp.elements[0].color=(*c,1);r2.color_ramp.elements[1].color=(*noise[1],1);nt.links.new(t.outputs[0],r2.inputs[0]);nt.links.new(r2.outputs[0],b.inputs['Base Color'])
        bp=nt.nodes.new('ShaderNodeBump');bp.inputs['Strength'].default_value=.6;nt.links.new(t.outputs[0],bp.inputs['Height']);nt.links.new(bp.outputs[0],b.inputs['Normal'])
    return x
def put(o,m,smooth=True,bev=0):
    o.data.materials.clear();o.data.materials.append(m)
    if smooth:
        for p in o.data.polygons:p.use_smooth=True
    if bev:
        b=o.modifiers.new('b','BEVEL');b.width=bev;b.segments=3
    return o
def cyl(a,b,r,m,r2=None,n=48):
    a,b=V(a),V(b);d=b-a;bpy.ops.mesh.primitive_cone_add(vertices=n,radius1=r,radius2=r if r2 is None else r2,depth=d.length,location=(a+b)/2);o=bpy.context.object;o.rotation_euler=d.to_track_quat('Z','Y').to_euler();put(o,m,False,.004)
    for p in o.data.polygons:p.use_smooth=len(p.vertices)==4
    return o
def box(c,s,m,bev=.015,rot=(0,0,0)):
    bpy.ops.mesh.primitive_cube_add(size=1,location=c,rotation=rot);o=bpy.context.object;o.scale=s;bpy.ops.object.transform_apply(location=False,rotation=False,scale=True);return put(o,m,False,bev)
def lathe(prof,m,at=(0,0,0),n=96):
    vs=[];fs=[]
    for r,z in prof:
        for i in range(n):a=2*math.pi*i/n;vs.append((r*math.cos(a),r*math.sin(a),z))
    for j in range(len(prof)-1):
        for i in range(n):fs.append((j*n+i,j*n+(i+1)%n,(j+1)*n+(i+1)%n,(j+1)*n+i))
    fs+=[tuple(range(n))[::-1],tuple(range((len(prof)-1)*n,len(prof)*n))]
    me=bpy.data.meshes.new('l');me.from_pydata(vs,[],fs);o=bpy.data.objects.new('l',me);o.location=at;S.collection.objects.link(o);bpy.context.view_layer.objects.active=o;put(o,m);o.modifiers.new('e','EDGE_SPLIT').split_angle=math.radians(50);return o
def poly(pts,m,y,at=(0,0,0),t=.02):
    n=len(pts);vs=[(x,0,z) for x,z in pts];me=bpy.data.meshes.new('p');me.from_pydata(vs,[],[tuple(range(n))]);o=bpy.data.objects.new('p',me);o.location=(at[0],y,at[2]);S.collection.objects.link(o);o.data.materials.append(m);s=o.modifiers.new('s','SOLIDIFY');s.thickness=t;return o
cream=mat('cream',(.80,.68,.44),.6);dark=mat('dark',(.03,.022,.015),.4);blk=mat('blk',(.02,.02,.02),.35,coat=.5)
view=(.0,-1,.12)
if K=='buck':
    bpy.ops.import_scene.gltf(filepath=os.path.abspath(A[2]))
    for o in bpy.data.objects:
        if o.type=='ARMATURE':o.data.pose_position='REST'
    bpy.context.view_layer.update();dg=bpy.context.evaluated_depsgraph_get()
    src=max((o for o in bpy.data.objects if o.type=='MESH'),key=lambda o:len(o.data.vertices));e=src.evaluated_get(dg);me=bpy.data.meshes.new_from_object(e);me.transform(src.matrix_world)
    for o in list(bpy.data.objects):bpy.data.objects.remove(o)
    cs=[v.co for v in me.vertices];lo=[min(c[i] for c in cs) for i in range(3)];hi=[max(c[i] for c in cs) for i in range(3)];print('BOUNDS',lo,hi)
    top=[c for c in cs if c.z>lo[2]+.93*(hi[2]-lo[2])];print('ANTLER',[sum(c[i] for c in top)/len(top) for i in range(3)])
    import bmesh
    b=bmesh.new();b.from_mesh(me);h=hi[2]-lo[2]
    # head end is where the antlers are; cut the neck with a slanted plane
    s=-1 if sum(c.y for c in top)/len(top)<(lo[1]+hi[1])/2 else 1
    head=hi[1] if s>0 else lo[1]
    p=V((0,head-s*.30*h,lo[2]+.52*h));n=V((0,-s*.75,-.65))
    r=bmesh.ops.bisect_plane(b,geom=b.verts[:]+b.edges[:]+b.faces[:],plane_co=p,plane_no=n,clear_outer=True);bmesh.ops.holes_fill(b,edges=[x for x in r['geom_cut'] if isinstance(x,bmesh.types.BMEdge)])
    b.to_mesh(me);o=bpy.data.objects.new('buck',me);S.collection.objects.link(o);put(o,mat('brass',(.62,.42,.16),.33,1.0))
    view=(-.75,s*1.0,.10)
elif K=='stand':
    bark=mat('bark',(.10,.055,.03),.9,noise=(3,(.42,.27,.15),(6,6,.8)));cut=mat('cut',(.65,.45,.24),.7);st=mat('st',(.16,.19,.13),.4,.4);wd=mat('wd',(.50,.30,.14),.6,noise=(4,(.68,.44,.22),(1,8,8)));pad=mat('pad',(.75,.22,.04),.8)
    cyl((0,.25,-1.6),(0,.25,1.6),.27,bark,.24,64);cyl((0,.25,1.6),(0,.25,1.615),.235,cut)
    for x in(-.2,.2):cyl((x,-.62,-1.6),(x,-.32,.12),.035,st)
    for i in range(6):t=(i+.6)/6.2;y=-.62+.3*t;z=-1.6+1.72*t;cyl((-.2,y,z),(.2,y,z),.03,st)
    box((0,-.33,.15),(.98,.74,.07),wd,.02)
    for x in(-.45,.45):
        cyl((x,-.68,.18),(x,-.68,.80),.035,st);cyl((x,-.68,.80),(x,.05,.80),.035,st);cyl((x,-.60,.14),(x*.5,.02,-.55),.03,st);cyl((x,0,.18),(x,0,.95),.03,st)
    cyl((-.45,-.68,.80),(.45,-.68,.80),.045,pad)
    box((0,-.15,.52),(.62,.34,.09),pad,.035);box((0,.0,.86),(.62,.08,.48),pad,.035)
    for z in(1.15,-.35):cyl((0,.25,z),(0,.25,z+.09),.285,blk)
    view=(.62,-1,.28)
elif K=='cover':
    gr=mat('gr',(.05,.17,.07),.35,coat=.6);tr=mat('tr',(.04,.14,.05),.7)
    lathe([(.40,0),(.46,.03),(.47,.1),(.47,1.05),(.44,1.2),(.33,1.34),(.19,1.42),(.17,1.5)],gr);lathe([(.478,.18),(.478,.98)],cream)
    for z,w in((.80,.13),(.62,.20),(.42,.27)):poly([(-w,z-.12),(w,z-.12),(0,z+.16)],tr,-.505)
    poly([(-.035,.22),(.035,.22),(.035,.31),(-.035,.31)],tr,-.505)
    lathe([(.22,1.48),(.22,1.64),(.19,1.66)],blk);box((-.04,0,1.80),(.40,.20,.24),blk,.05);cyl((-.22,0,1.84),(-.42,0,1.84),.06,mat('or',(.8,.22,.03),.5));box((-.24,0,1.62),(.07,.12,.30),blk,.03,(0,.45,0));cyl((0,0,1.6),(0,0,1.75),.1,blk)
    view=(-.0,-1,.10)
else:
    am=mat('am',(.36,.11,.015),.18,coat=1);am2=mat('am2',(.50,.17,.02),.18,coat=1);tr=mat('tr',(.12,.05,.02),.8)
    def bottle(at,k,m,cap):
        o=lathe([(.38*k,0),(.43*k,.04*k),(.43*k,.85*k),(.38*k,1.0*k),(.17*k,1.10*k),(.16*k,1.26*k)],m,at)
        lathe([(.438*k,.13*k),(.438*k,.78*k)],cream,at);lathe([(.21*k,1.22*k),(.21*k,1.42*k),(.17*k,1.46*k)],blk,at)
        if cap:lathe([(.10*k,1.45*k),(.15*k,1.55*k),(.15*k,1.74*k),(.08*k,1.86*k)],blk,at)
    bottle((-.24,0,0),1.05,am,True);bottle((.52,-.22,0),.72,am2,False)
    for s in(-1,1):
        q=[(.02,.0),(.10,.03),(.13,.14),(.10,.30),(.035,.44),(.012,.25)];poly([(s*x*.95-.0,z) for x,z in q],tr,-.485,(-.24,0,.27))
        poly([(s*x*.68,z*.68) for x,z in q],tr,-.555,(.52,0,.18))
    view=(0,-1,.12)
S.render.engine='CYCLES';S.cycles.samples=96;S.cycles.use_denoising=True;S.render.film_transparent=True;S.view_settings.view_transform='AgX' if K!='buck' else 'Standard'
S.view_settings.exposure=.5
try:
    pr=bpy.context.preferences.addons['cycles'].preferences;pr.compute_device_type='OPTIX';pr.get_devices()
    for d in pr.devices:d.use=True
    S.cycles.device='GPU'
except Exception as e:print(e)
w=bpy.data.worlds.new('w');S.world=w;w.use_nodes=True;w.node_tree.nodes['Background'].inputs[0].default_value=(.75,.62,.5,1);w.node_tree.nodes['Background'].inputs[1].default_value=.55
bpy.context.view_layer.update();dg=bpy.context.evaluated_depsgraph_get()
pts=[o.matrix_world@V(c) for o in S.objects if o.type=='MESH' for c in o.evaluated_get(dg).bound_box];c=sum(pts,V())/len(pts);R=max((p-c).length for p in pts)
v=V(view).normalized();cam=bpy.data.cameras.new('c');co=bpy.data.objects.new('c',cam);S.collection.objects.link(co);S.camera=co;cam.type='ORTHO';cam.ortho_scale=2.1*R;cam.clip_end=1e4;co.location=c+v*R*6;q=(-v).to_track_quat('-Z','Y');co.rotation_euler=q.to_euler()
def area(off,e,size,col):
    l=bpy.data.lights.new('l','AREA');l.energy=e*R*R;l.size=size*R;l.color=col;o=bpy.data.objects.new('l',l);S.collection.objects.link(o);o.location=c+q@V(off)*R;o.rotation_euler=(c-o.location).to_track_quat('-Z','Y').to_euler()
area((-2.5,2.5,3),260,1.5,(1,.93,.82));area((3,.5,1.5),70,2,(1,.85,.7));area((1.5,2.5,-2.5),200,1,(1,.9,.75))
S.render.resolution_x=S.render.resolution_y=900;S.render.filepath=f'{OUT}/{K}.png';bpy.ops.render.render(write_still=True)
