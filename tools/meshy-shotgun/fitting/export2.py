import bpy,numpy as np,time
from mathutils import Vector
from mathutils.bvhtree import BVHTree
OUT=r"C:/Users/i2ich/Downloads/Claude Code/meshy-shotgun/fitting/"
D=bpy.data;S=bpy.context.scene;S.frame_set(1);A=D.objects['FP_Arms_Rig'];AM=A.matrix_world.copy()
print('ROOT',D.objects['Viewmodel_Root'].matrix_world,'ARM',AM)
out={}
bn=[b.name for b in A.data.bones];out['bones']=np.array(bn);out['parent']=np.array([bn.index(b.parent.name) if b.parent else -1 for b in A.data.bones])
out['rest']=np.array([np.array(b.matrix_local) for b in A.data.bones]);out['tail']=np.array([np.array(b.tail_local) for b in A.data.bones]);out['AM']=np.array(AM)
out['pose6']=np.array([np.array(A.pose.bones[n].matrix_basis) for n in bn])
for n in ('Hand_R','Hand_L','Sleeve_R','Sleeve_L'):
    o=D.objects[n];me=o.data;m=A.matrix_world.inverted()@o.matrix_world
    # rest-space vertices in armature space (mesh is bound with armature modifier: object->armature)
    out[n+'_v']=np.array([m@v.co for v in me.vertices]);W=np.zeros((len(me.vertices),len(bn)))
    gi=[g.name for g in o.vertex_groups]
    for v in me.vertices:
        for g in v.groups: W[v.index,bn.index(gi[g.group])]=g.weight
    out[n+'_w']=W/W.sum(1,keepdims=True);me.calc_loop_triangles();out[n+'_f']=np.array([t.vertices[:] for t in me.loop_triangles])
gun=[o for o in D.objects if o.type=='MESH' and not o.name.startswith(('Hand','Sleeve'))]
bv={}
dg=bpy.context.evaluated_depsgraph_get()
for o in gun:
    me=o.evaluated_get(dg).to_mesh();vs=[o.matrix_world@v.co for v in me.vertices]
    a=np.array(vs);bv[o.name]=(BVHTree.FromPolygons(vs,[p.vertices[:] for p in me.polygons]),a.min(0),a.max(0))
    print('PART',o.name,a.min(0).round(3),a.max(0).round(3))
    if o.name in('Walnut stock','ForeEnd_Pump','Decorative finger loop'): out['part_'+o.name.split()[0]]=a
v=out['part_Walnut']
for y in np.arange(.0,.3,.02):
    s=v[abs(v[:,1]-y)<.012]
    if len(s): print('STOCK y',round(y,2),'x',s[:,0].min().round(3),s[:,0].max().round(3),'z',s[:,2].min().round(3),s[:,2].max().round(3))
def grid(name,lo,hi,h,only=None):
    t=time.time();lo=np.array(lo);n=np.ceil((np.array(hi)-lo)/h).astype(int)+1;g=np.full(n,.05,np.float32)
    for pn,(b,mn,mx) in bv.items():
        if only and pn not in only: continue
        i0=np.maximum(0,np.floor((mn-.03-lo)/h).astype(int));i1=np.minimum(n,np.ceil((mx+.03-lo)/h).astype(int)+1)
        if (i1<=i0).any(): continue
        for i in range(i0[0],i1[0]):
            for j in range(i0[1],i1[1]):
                for k in range(i0[2],i1[2]):
                    p=Vector((lo[0]+i*h,lo[1]+j*h,lo[2]+k*h));q,nr,_,d=b.find_nearest(p,.05)
                    if q is None: continue
                    if (p-q).dot(nr)<0: d=-d
                    if d<g[i,j,k]: g[i,j,k]=d
    out[name]=g;out[name+'_lo']=lo;out[name+'_h']=h;print(name,n,'min',g.min(),round(time.time()-t,1),'s')
grid('sdfL',(-.1,-.665,-.15),(.1,-.3,.085),.003)
grid('sdfR',(-.1,-.2,-.19),(.1,.25,.095),.0018)
grid('tL',(-.1,-.665,-.15),(.1,-.3,.085),.003,('ForeEnd_Pump',))
grid('tR',(-.1,-.2,-.19),(.1,.25,.095),.0018,('Walnut stock','Solid charcoal body'))
np.savez_compressed(OUT+'data.npz',**out)
