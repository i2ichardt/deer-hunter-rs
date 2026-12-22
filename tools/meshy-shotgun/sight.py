import bpy,sys,json,math
from mathutils import Vector
av=json.loads(sys.argv[-1]);P=r"C:/Users/i2ich/Downloads/Claude Code/meshy-shotgun/"
D=bpy.data;S=bpy.context.scene;S.frame_set(1);old=D.objects['Front sight bead'];par=old.parent
b=[old.matrix_world@Vector(v) for v in old.bound_box];zlo=min(v.z for v in b);c=sum(b,Vector())/8
r,R,m=av['r'],av['R'],av['m']                       # glowing bead, ring radius, ring thickness (metres)
c=Vector((c.x,c.y,zlo+R*.75))
def mat(n,col,emit=0,rough=.5):
    M=D.materials.new(n);M.use_nodes=True;p=next(x for x in M.node_tree.nodes if x.type=='BSDF_PRINCIPLED');p.inputs['Base Color'].default_value=(*col,1);p.inputs['Roughness'].default_value=rough
    if emit:p.inputs['Emission Color'].default_value=(*col,1);p.inputs['Emission Strength'].default_value=emit
    return M
def done(n,M):
    o=bpy.context.object;o.name=n;o.data.materials.clear();o.data.materials.append(M)
    for f in o.data.polygons:f.use_smooth=True
    o.parent=par;o.matrix_parent_inverse=par.matrix_world.inverted();return o
D.objects.remove(old)
bpy.ops.mesh.primitive_uv_sphere_add(radius=r,location=c,segments=32,ring_count=16);done('Front sight bead',mat('Sight glow',av['col'],av['emit']))
bpy.ops.mesh.primitive_torus_add(major_radius=R,minor_radius=m,location=c,rotation=(math.pi/2,0,0),major_segments=40,minor_segments=12);done('Front sight ring',mat('Sight ring',(.004,.004,.004),0,.7))
bpy.context.view_layer.update()
# bead centre on the game's sight pixel (276,14)
from bpy_extras.object_utils import world_to_camera_view as W
S.render.resolution_x,S.render.resolution_y=536,496;S.render.resolution_percentage=100;cam=S.camera
for _ in range(2):
    q=W(S,cam,c);cam.data.shift_x+=q.x-276/536;cam.data.shift_y+=(q.y-(1-14/496))*496/536;bpy.context.view_layer.update()
q=W(S,cam,c);print('BEAD',round(q.x*536,2),round((1-q.y)*496,2),'view',S.view_settings.view_transform,S.view_settings.look,'eng',S.render.engine)
for f in (6,10,14,18,32):
    S.frame_set(f);q=W(S,cam,D.objects['Front sight bead'].matrix_world.translation);print('BEAD',f,round(q.x*536,1),round((1-q.y)*496,1))
S.frame_set(1);bpy.ops.wm.save_as_mainfile(filepath=P+av['out'])
S.render.engine='BLENDER_EEVEE';S.render.film_transparent=True;S.render.filepath=P+'spr/'+av['tag']+'.png';bpy.ops.render.render(write_still=True)
