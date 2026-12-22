import bpy,sys,json
from mathutils import Vector
P=r"C:/Users/i2ich/Downloads/Claude Code/meshy-shotgun/fitting/"
exec(open(P+'apply.py').read())
D=bpy.data;S=bpy.context.scene;S.frame_set(1);A=D.objects['FP_Arms_Rig']
A.animation_data.action=None
for t in A.animation_data.nla_tracks:t.mute=True
av=[a for a in sys.argv[sys.argv.index('--')+1:]];ED=json.loads(av[0]);tag=av[1]
print('FOREARM',apply_pose(P+(av[2] if len(av)>2 else 'pose.npz'),ED))
S.render.engine='BLENDER_EEVEE';S.render.film_transparent=True;S.render.resolution_percentage=100
try:S.eevee.taa_render_samples=8
except Exception:pass
fp=S.camera
cd=D.cameras.new('q');c=D.objects.new('q',cd);S.collection.objects.link(c);cd.clip_start=.005
def shot(n,t,dd,lens,dist,w=480,h=360):
    S.camera=c;cd.lens=lens;dd=Vector(dd).normalized();c.location=Vector(t)+dd*dist;c.rotation_euler=dd.to_track_quat('Z','Y').to_euler();S.render.resolution_x=w;S.render.resolution_y=h;S.render.filepath=f'{P}{tag}_{n}.png';bpy.ops.render.render(write_still=True)
# headlight so the shaded sides can be judged
l=D.lights.new('k','SUN');l.energy=1.6;lo=D.objects.new('k',l);S.collection.objects.link(lo);lo.rotation_euler=(1.2,0,-1.2)
shot('1photo4',(0,-.27,-.05),(-1,.12,.05),35,.95)
shot('2left',(0,-.27,-.05),(1,.12,.05),35,.95)
shot('3Lr',(0,-.51,-.04),(-1,-.1,.1),50,.42);shot('4Ll',(0,-.51,-.04),(1,.1,.1),50,.42)
b=D.objects['Front sight bead'];B=b.matrix_world@(sum((Vector(v) for v in b.bound_box),Vector())/8)
S.camera=fp;fp.location=(0,.28,.25);fp.rotation_euler=(B-fp.location).to_track_quat('-Z','Y').to_euler();fp.data.lens=27
S.render.resolution_x,S.render.resolution_y=536,496;S.render.filepath=f'{P}{tag}_9fp.png';bpy.ops.render.render(write_still=True)
shot('6Rr',(0,-.03,-.04),(-1,-.1,.1),50,.42);shot('7Rl',(0,-.03,-.04),(1,-.1,.1),50,.42)
