import bpy,numpy as np
S=bpy.context.scene;S.frame_set(1);dg=bpy.context.evaluated_depsgraph_get();allv=[]
for o in bpy.data.objects:
    if o.type!='MESH':continue
    e=o.evaluated_get(dg);m=e.to_mesh();v=np.array([o.matrix_world@x.co for x in m.vertices]);e.to_mesh_clear()
    print(o.name,o.parent and o.parent.name,np.round(v.min(0),3),np.round(v.max(0),3))
    if not any(k in o.name for k in('Hand','Sleeve')):allv.append(v)
v=np.concatenate(allv);print('cam',S.camera.location)
for y in np.arange(v[:,1].min(),v[:,1].max(),.03):
    q=v[(v[:,1]>=y)&(v[:,1]<y+.03)]
    if len(q):print(round(y,3),'x',np.round([q[:,0].min(),q[:,0].max()],3),'z',np.round([q[:,2].min(),q[:,2].max()],3))
