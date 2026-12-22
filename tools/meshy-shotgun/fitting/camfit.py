# best camera: bead at the game's sight pixel (276,14), sleeves never reach the picture's sides, gun as wide as possible
import bpy,numpy as np,itertools
from mathutils import Vector,Matrix
S=bpy.context.scene;D=bpy.data;cam=S.camera
print('CAM',cam.location[:],cam.data.lens,cam.data.sensor_width,cam.data.sensor_fit,cam.data.shift_x,cam.data.shift_y)
def V(o,dg):
    e=o.evaluated_get(dg);m=e.to_mesh();a=np.empty(len(m.vertices)*3);m.vertices.foreach_get('co',a);a=a.reshape(-1,3);M=np.array(o.matrix_world);e.to_mesh_clear();return a@M[:3,:3].T+M[:3,3]
F=(1,6,10,14,18,32);P={}
for f in F:
    S.frame_set(f);dg=bpy.context.evaluated_depsgraph_get()
    P[f]=np.concatenate([V(D.objects[n],dg) for n in('Hand_R','Hand_L','Sleeve_R','Sleeve_L','UpperSleeve_L')])
    if f==1: B=V(D.objects['Front sight bead'],dg).mean(0);G=V(D.objects['Solid charcoal body'],dg)
def proj(p,c,R,lens,sh):
    q=(p-c)@R;z=-q[:,2];k=lens/36*536;ok=z>.01
    return np.c_[268+k*q[:,0]/np.maximum(z,.01),248-k*q[:,1]/np.maximum(z,.01)]+sh,ok
res=[]
for cx,cy,cz,lens in itertools.product((0,-.01,-.02),(.17,.19,.215,.24,.27),(.2,.24,.28,.32),(20,22,24,26,28,30)):
    c=np.array((cx,cy,cz));R=np.array((Vector(B-c)).to_track_quat('-Z','Y').to_matrix());b,_=proj(B[None],c,R,lens,0);sh=np.array((276,14))-b[0];bad=0
    for f in F:
        q,ok=proj(P[f],c,R,lens,sh);q=q[ok];bad+=((q[:,0]>533)|(q[:,0]<3))[(q[:,1]<494)].sum()
        if bad: break
    if bad: continue
    g,_=proj(G,c,R,lens,sh);res.append((np.ptp(g[:,0]),cx,cy,cz,lens,*sh.round(1)))
res.sort(reverse=True)
for r in res[:12]:print('FIT',[round(float(v),3) for v in r])
