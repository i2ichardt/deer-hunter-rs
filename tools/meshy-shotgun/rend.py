import bpy,sys
from mathutils import Vector
P=r"C:/Users/i2ich/Downloads/Claude Code/meshy-shotgun/"
v,fr,sub=(sys.argv[sys.argv.index('--')+1:]+['an'])[:3];S=bpy.context.scene;D=bpy.data
S.render.engine='BLENDER_EEVEE';S.render.film_transparent=True;S.render.resolution_percentage=100;S.eevee.taa_render_samples=16
if v=='fp':S.render.resolution_x,S.render.resolution_y=536,496
else:
    l=D.lights.new('k','SUN');l.energy=1.4;lo=D.objects.new('k',l);S.collection.objects.link(lo)
    cd=D.cameras.new('q');c=D.objects.new('q',cd);S.collection.objects.link(c);S.camera=c;cd.lens=38;t=Vector((0,-.25,-.07));dd=Vector((-1,.25,.12) if v=='side' else (1,.15,.12)).normalized()
    c.location=t+dd*1.1;c.rotation_euler=dd.to_track_quat('Z','Y').to_euler();lo.rotation_euler=(1.1,0,-1.2 if v=='side' else 1.2);S.render.resolution_x,S.render.resolution_y=640,400
for f in ([int(x) for x in fr.split(',')] if fr!='all' else range(1,33)):
    S.frame_set(f);S.render.filepath=f'{P}{sub}/{v}_{f:04d}.png';bpy.ops.render.render(write_still=True)
