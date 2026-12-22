import bpy,math
from mathutils import Vector
P=r"C:/Users/i2ich/Downloads/Claude Code/meshy-shotgun/fitting/"
D=bpy.data;S=bpy.context.scene;S.frame_set(1)
R=D.objects['Viewmodel_Root'];g=D.objects['Decorative finger loop']
Mi=g.matrix_world.inverted();top=max((g.matrix_world@v.co).z for v in g.data.vertices)
for v in g.data.vertices:
    w=g.matrix_world@v.co
    # real guards have ~28 mm of finger room: stretch the loop down, keep the bar's thickness
    k=1.2;w.z=top+(w.z-top)*k
    v.co=Mi@w
# trigger blade
pts=[(-.026,-.034),(-.027,-.042),(-.0255,-.050),(-.027,-.0545),(-.031,-.060)]
cu=D.curves.new('Trigger','CURVE');cu.dimensions='3D';sp=cu.splines.new('BEZIER');sp.bezier_points.add(len(pts)-1)
for b,(y,z) in zip(sp.bezier_points,pts): b.co=(0,y,z);b.handle_left_type=b.handle_right_type='AUTO'
cu.bevel_depth=.0024;cu.bevel_resolution=4;cu.use_fill_caps=True
o=D.objects.new('Trigger',cu);S.collection.objects.link(o);bpy.context.view_layer.update()
dg=bpy.context.evaluated_depsgraph_get();me=D.meshes.new_from_object(o.evaluated_get(dg));D.objects.remove(o)
o=D.objects.new('Trigger',me);S.collection.objects.link(o);me.materials.append(D.objects['Decorative finger loop'].material_slots[0].material)
for p in me.polygons:p.use_smooth=True
o.parent=R;o.matrix_parent_inverse=R.matrix_world.inverted()
A=D.objects['FP_Arms_Rig'];AW=A.matrix_world.copy();K=1.25
print('FC',[f.data_path for f in (R.animation_data.action.layers[0].strips[0].channelbags[0].fcurves if R.animation_data and R.animation_data.action else [])])
R.scale=[v*K for v in R.scale];bpy.context.view_layer.update();A.matrix_world=AW;bpy.context.view_layer.update()
print('CHK',R.scale,(A.matrix_world.to_translation()-AW.to_translation()).length,A.matrix_world.to_scale())
bpy.ops.wm.save_as_mainfile(filepath=P+'base7.blend')
