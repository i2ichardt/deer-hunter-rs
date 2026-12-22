# real v9 model only: nothing replaced, only camera (and optional whole-gun widening) + plain metal bead colour
import bpy,sys,json,math
from mathutils import Vector,Matrix
from bpy_extras.object_utils import world_to_camera_view as W
P=r"C:/Users/i2ich/Downloads/Claude Code/meshy-shotgun/"
D=bpy.data;S=bpy.context.scene;S.frame_set(1);cam=S.camera;cam.animation_data_clear()
b=D.objects['Front sight bead'];B=b.matrix_world@(sum((Vector(v) for v in b.bound_box),Vector())/8)
S.render.resolution_x,S.render.resolution_y=536,496;S.render.resolution_percentage=100;S.render.film_transparent=True;S.render.engine='BLENDER_EEVEE'
cam.data.sensor_fit='HORIZONTAL';cam.data.sensor_width=36;cam.data.clip_start=.004
a=json.loads(sys.argv[-1]);y,z,f,pitch=a['cam'];root=D.objects['Viewmodel_Root'];R1=root.matrix_world.copy()
cam.rotation_mode='XYZ';cam.rotation_euler=(Vector((0,-1,-math.tan(math.radians(pitch))))).to_track_quat('-Z','Y').to_euler();cam.location=(a.get('cx',0),y,z)
E=Vector((0,a.get('yend',-.125),.056))
cam.data.shift_x=cam.data.shift_y=0;cam.data.lens=f*36/536
for _ in range(12):
    bpy.context.view_layer.update();q=W(S,cam,B);e=W(S,cam,E);cam.data.lens*=(482/496)/(q.y-e.y);bpy.context.view_layer.update()
    q=W(S,cam,B);cam.data.shift_x+=q.x-276/536;cam.data.shift_y+=(q.y-(1-14/496))*496/536
bpy.context.view_layer.update();print('LENS px',round(cam.data.lens*536/36))
if a.get('out'):bpy.ops.wm.save_as_mainfile(filepath=P+a['out'])
C1=cam.matrix_world.copy();L=R1.inverted()@B;lock=a.get('lock',0)
if a.get('q')=='c':
    S.render.engine='CYCLES';S.cycles.samples=160;S.cycles.use_denoising=True;S.render.resolution_percentage=200;S.render.image_settings.color_depth='16'
    pr=bpy.context.preferences.addons['cycles'].preferences;pr.compute_device_type='OPTIX';pr.get_devices();[setattr(d,'use',d.type=='OPTIX') for d in pr.devices];S.cycles.device='GPU'
S.render.image_settings.file_format='PNG';S.render.image_settings.color_mode='RGBA'
SY=cam.data.shift_y;gunonly=a.get('gunonly')
if gunonly:
    for o in D.objects:
        if o.type=='MESH' and ('Hand' in o.name or 'Sleeve' in o.name):o.hide_render=True
for fr in a['frames']:
    S.frame_set(fr);M=(root.matrix_world@R1.inverted()@C1);k=lock if fr!=32 else a.get('lock32',0)
    cam.matrix_world=M;cam.data.shift_y=SY+a['dip'][str(fr)]/536;bpy.context.view_layer.update();q=W(S,cam,root.matrix_world@L);print('TIP',fr,round(q.x*536,1),round((1-q.y)*496,1))
    S.render.filepath=P+f"aim/{a['tag']}_{fr:02d}.png";bpy.ops.render.render(write_still=True)
