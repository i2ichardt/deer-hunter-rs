import bpy,json,math
from mathutils import Vector
from mathutils.bvhtree import BVHTree
P=r"C:/Users/i2ich/Downloads/Claude Code/meshy-shotgun/fitting/"
exec(open(P+'apply.py').read())
import sys
av=json.loads(sys.argv[-1]);LE=av['le'];SH=av['sh'];OUTB=av['out']
D=bpy.data;S=bpy.context.scene;A=D.objects['FP_Arms_Rig'];pump=D.objects['ForeEnd_Pump']
S.frame_set(1);old=A.animation_data.action;A.animation_data.action=None
for t in A.animation_data.nla_tracks:t.mute=True
if old:D.actions.remove(old)
for pb in A.pose.bones:pb.matrix_basis.identity()
print('FOREARM',apply_pose(P+av.get('pose','pose.npz'),dict(L=LE,R=av['re']),av['cone']))
y0=pump.matrix_world.translation.y
# one key per bone at frame 1; the left forearm also rides the pump
for pb in A.pose.bones:
    pb.keyframe_insert('location',frame=1);pb.keyframe_insert('rotation_quaternion' if pb.rotation_mode=='QUATERNION' else 'rotation_euler',frame=1)
fa=A.pose.bones['Forearm_L'];M0=fa.matrix.copy();base=fa.location.copy();R=fa.bone.matrix_local.to_3x3().inverted()
par=pump.parent
for f in (6,10,14,18,32):
    S.frame_set(f);dy=(pump.location.y);S.frame_set(1);dy=(dy-pump.location.y)*D.objects['Viewmodel_Root'].scale.y
    fa.location=base+R@Vector((0,dy,0));fa.keyframe_insert('location',frame=f);print('pump',f,round(dy,4))
S.frame_set(1);S.frame_start=1;S.frame_end=32;S.use_preview_range=False
# upper arm for the left sleeve, so it does not stop in mid-air at the elbow
import numpy as np
def upper_arm(side,shoulder):
    o=D.objects['Sleeve_'+side];b=A.data.bones['Forearm_'+side];me=o.data.copy();m=A.matrix_world.inverted()@o.matrix_world
    v=np.array([m@x.co for x in me.vertices]);e=np.array(b.head_local);w=np.array(b.tail_local);L=np.linalg.norm(w-e);ax=(e-w)/L
    t=(v-w)@ax;end=t.max();tip=v[t>end-.02];cen=tip.mean(0);rad=np.linalg.norm((tip-cen)-np.outer((tip-cen)@ax,ax),axis=1);r=float(np.percentile(rad,80));print('SLEEVE',side,'L',round(L,3),'end',round(float(end),3),'radius',round(r,3))
    pose=A.pose.bones['Forearm_'+side].matrix@b.matrix_local.inverted()
    E=Vector(cen-ax*r*.55);Ew=pose@E;tgt=A.matrix_world.inverted()@Vector(shoulder);d=(tgt-Ew);len_=d.length;d.normalize()
    a0=Vector(ax)*-1                                # sleeve axis from its wide end toward the cuff
    q=(pose.to_3x3()@a0).rotation_difference(d).to_matrix()
    inv=pose.inverted();k=len_/(.62*L)
    new=[]
    for p in v:
        p=Vector(p)-E;al=p.dot(a0);p=p+a0*(al*(k-1) if al>0 else 0)     # stretch along the arm
        new.append(inv@(Ew+q@(pose.to_3x3()@p)))
    n=D.objects.new('UpperSleeve_'+side,me);S.collection.objects.link(n)
    cut=[i for i in range(len(v)) if (Vector(v[i])-E).dot(a0)>.62*L]
    im=m.inverted()
    for i,x in enumerate(me.vertices):x.co=new[i]
    import bmesh
    bm=bmesh.new();bm.from_mesh(me);bm.verts.ensure_lookup_table();bmesh.ops.delete(bm,geom=[bm.verts[i] for i in cut],context='VERTS');bm.to_mesh(me);bm.free()
    n.parent=A;n.matrix_parent_inverse.identity();n.vertex_groups.clear()
    g=n.vertex_groups.new(name='Forearm_'+side);g.add(range(len(me.vertices)),1,'REPLACE');mod=n.modifiers.new('First-person arm rig','ARMATURE');mod.object=A
upper_arm('L',SH)
def world(o,dg):
    e=o.evaluated_get(dg);m=e.to_mesh();v=[o.matrix_world@x.co for x in m.vertices];p=[q.vertices[:] for q in m.polygons];e.to_mesh_clear();return v,p
skin=('Hand_R','Hand_L','Sleeve_R','Sleeve_L','UpperSleeve_L');gun=[o for o in D.objects if o.type=='MESH' and o.name not in skin]
for f in (1,6,10,14,18,32):
    S.frame_set(f);dg=bpy.context.evaluated_depsgraph_get();bv=[(o.name,BVHTree.FromPolygons(*world(o,dg))) for o in gun];r={}
    for n in skin:
        w=(0,'');c=0
        for p in world(D.objects[n],dg)[0]:
            hit=0
            for gn,b in bv:
                q,nr,_,d=b.find_nearest(p,.03)
                if q is not None and (p-q).dot(nr)<0:
                    hit=max(hit,d)
                    if d>w[0]:w=(d,gn)
            c+=hit>.001
        r[n]=(round(w[0]*1000,1),w[1],c)
    print('CLIP',f,r)
cam=S.camera;b=D.objects['Front sight bead'];S.frame_set(1);bpy.context.view_layer.update();B=b.matrix_world@(sum((Vector(v) for v in b.bound_box),Vector())/8)
cam.location=av['cam'];cam.rotation_euler=(B-cam.location).to_track_quat('-Z','Y').to_euler();cam.data.lens=av['lens'];cam.data.shift_x=av['sx'];cam.data.shift_y=av['sy'];print('SHIFT',cam.data.shift_x)
bpy.ops.wm.save_as_mainfile(filepath=P+OUTB)
