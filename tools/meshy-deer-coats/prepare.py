"""Reads the mesh and textures out of the model, for posmap.py and paint.py."""
from lib import *
boot=f"import sys;sys.argv+=[r'{G}',r'{H}'];p=r'{S}read_model.py';exec(compile(open(p).read(),p,'exec'))"
p=subprocess.run([B,"-b","--python-expr",boot],capture_output=True,text=True)
print((p.stdout+p.stderr)[-600:])
