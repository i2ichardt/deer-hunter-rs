"""all.py coat...: render the 285 pictures of each coat into full/ (skips finished ones)."""
import sys,glob,os
from lib import *
from shots import SHOTS
C={c:(None if c=='orig' else H+f'skins/{c}.png') for c in sys.argv[1:]}
render('full',C,SHOTS,resume=True)
