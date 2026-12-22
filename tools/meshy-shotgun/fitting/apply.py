# puts pose.npz onto the rig; ED = wanted elbow directions (wrist -> elbow)
import bpy,math,numpy as np
from mathutils import Vector,Matrix,Euler
def apply_pose(npz,ED,cone=12.):
    ZZ={k:np.load(npz.replace('pose.npz','pose'+k+'.npz')) for k in 'LR'};A=bpy.data.objects['FP_Arms_Rig'];up=bpy.context.view_layer.update;info={}
    for side in 'LR':
        Z=ZZ[side]
        Mw=Matrix(Z[f'Wrist_{side}'].tolist());R0=A.data.bones['Wrist_'+side].matrix_local.to_3x3();Rd=Mw.to_3x3()@R0.inverted()
        d=Rd@Vector((0,-1,0));n=Rd@Vector((0,0,-1));az=(-n).normalized();ay=d.normalized();ax=ay.cross(az);Ah=Matrix((ax,ay,az)).transposed()
        want=-Vector(ED[side]).normalized();dl,dh=(-28,20) if side=='R' else (-20,28);best=None
        for tx in range(-50,61,4):
            for tz in range(dl,dh+1,4):
                Af=Ah@Euler((math.radians(tx),0,math.radians(tz)),'XYZ').to_matrix().transposed();a=math.degrees(Af.col[1].angle(want))
                c=(abs(tx)*.6+abs(tz))+4*max(0,a-cone)+.1*a
                if best is None or c<best[0]:best=(c,tx,tz,a,Af)
        _,tx,tz,a,Af=best;info[side]=dict(ext=tx,dev=tz,off=round(a),elbow=[round(v,2) for v in -Af.col[1]])
        fa=A.pose.bones['Forearm_'+side];F0=fa.bone.matrix_local.to_3x3()
        # forearm keeps its rest relation (rest frame: axis -Y, back +Z)
        G=Matrix((Vector((0,-1,0)).cross(Vector((0,0,1))),Vector((0,-1,0)),Vector((0,0,1)))).transposed()
        L=(fa.bone.tail_local-fa.bone.head_local).length
        M=(Af@G.inverted()@F0).to_4x4();M.translation=Mw.translation-Af.col[1]*L;fa.matrix=M;up()
        for n_ in ['Wrist']+[f'{f}_0{j}' for f in('Index','Middle','Ring','Pinky','Thumb') for j in(1,2,3)]:
            pb=A.pose.bones[f'{n_}_{side}'];pb.rotation_mode='QUATERNION';pb.matrix=Matrix(Z[f'{n_}_{side}'].tolist());up()
    return info
