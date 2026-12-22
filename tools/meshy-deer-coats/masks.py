import bpy,sys,math,os,json
a=json.loads(sys.argv[-1])
src=open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'render_deer.py')).read()
exec(src.split("os.makedirs(out, exist_ok=True)")[0])
r.engine='BLENDER_WORKBENCH'; sc.display.render_aa='OFF'; sc.display.shading.light='FLAT'
os.makedirs(out,exist_ok=True)
def cam_set(elev,dist):
    e=math.radians(elev); cam.location=(0,-dist*math.cos(e),height+dist*math.sin(e)); cam.rotation_euler=(math.pi/2-e,0,0)
for n,anim,yaw,f,elev,dist in a['shots']:
    act=bpy.data.actions[anim]; arm.animation_data.action=act
    try: arm.animation_data.action_slot=act.slots[0]
    except Exception: pass
    root.rotation_euler=(0,0,base_yaw+math.radians(90+yaw)); cam_set(elev,dist)
    sc.frame_set(int(math.floor(f)),subframe=f-math.floor(f))
    r.filepath=os.path.join(out,n+".png"); bpy.ops.render.render(write_still=True)
