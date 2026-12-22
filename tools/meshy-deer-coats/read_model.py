import bpy,numpy as np,sys
"""blender -b --python-expr with argv [glb, work folder]: the mesh and its textures (run by prepare.py)."""
GLB,H=sys.argv[-2:]
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=GLB)
m=bpy.data.objects['Mesh_0']; me=m.data; me.calc_loop_triangles()
co=np.array([v.co[:] for v in me.vertices]); no=np.array([v.normal[:] for v in me.vertices])
tri=np.array([t.vertices[:] for t in me.loop_triangles]); lt=np.array([t.loops[:] for t in me.loop_triangles])
uv=np.array([u.uv[:] for u in me.uv_layers.active.data])[lt]
g=[x.name for x in m.vertex_groups]; W=np.zeros((len(co),len(g)),np.float32)
for v in me.vertices:
    for e in v.groups: W[v.index,e.group]=e.weight
np.savez(H+"mesh.npz",co=co,no=no,tri=tri,uv=uv,W=W,g=np.array(g))
print('BB',co.min(0),co.max(0)); print('G',g)
mt=me.materials[0]; nt=mt.node_tree
for l in nt.links: print('L',l.from_node.name,l.from_socket.name,'->',l.to_node.name,l.to_socket.name)
for n in nt.nodes:
    if n.type=='TEX_IMAGE':
        i=n.image; i.filepath_raw=H+f"tex_{n.name.replace(' ','')}.png"; i.file_format='PNG'; i.save(); print('T',n.name,i.name,i.colorspace_settings.name)
