"""python look.py DLL MAP TAG -- one hunt with the binoculars up, under the shared lock (about a minute).
Moves them one mouse pixel, lies still (only the moves of 0 that putting the cursor back causes), and counts how often the picture changes."""
import os,sys,time,subprocess,winreg,ctypes,shutil,numpy as np
from PIL import Image
DLL,MAP,TAG=sys.argv[1],int(sys.argv[2]),sys.argv[3]
H=os.path.dirname(os.path.abspath(__file__));os.chdir(H);LOCK=os.path.join(H,'..','game-test.lock');u=ctypes.windll.user32
def busy():return b'DEERHUNT.EXE' in subprocess.run(['tasklist','/fi','imagename eq DEERHUNT.EXE'],capture_output=True).stdout.upper()
t0=time.time()
while True:
    try:
        if busy():raise FileExistsError
        fd=os.open(LOCK,os.O_CREAT|os.O_EXCL|os.O_WRONLY);os.write(fd,b'Fix the binoculars');os.close(fd);break
    except FileExistsError:
        if time.time()-t0>400:sys.exit('still busy: another game or test')
        time.sleep(2)
K=winreg.OpenKey(winreg.HKEY_CURRENT_USER,r'Software\Sunstorm Interactive\DEERHUNT\Settings',0,winreg.KEY_ALL_ACCESS);saved={}
for n in('Map','Weapon','Options','Name'):
    try:saved[n]=winreg.QueryValueEx(K,n)
    except OSError:pass
p=None
try:
    if busy():sys.exit('a game is running; not starting')
    winreg.SetValueEx(K,'Map',0,winreg.REG_DWORD,MAP);shutil.copy(DLL,'game/ddraw.dll')
    for f in('dh_ddraw.log','dh_frame.bmp','dh_frame.req'):
        if os.path.exists('game/'+f):os.remove('game/'+f)
    p=subprocess.Popen([H+r'\game\DEERHUNT.EXE'],cwd=H+r'\game',env=dict(os.environ,DH_HOOKS='1',DH_PRESENT_STATS='1',DH_FAKE_CURSOR='1',DH_MODS=H+r'\mods',DH_AUTOQUIT='100'))
    def wins():
        r=[]
        def cb(h,_):
            q=ctypes.c_ulong();u.GetWindowThreadProcessId(ctypes.c_void_p(h),ctypes.byref(q))
            if q.value==p.pid and u.IsWindowVisible(ctypes.c_void_p(h)):r.append(h)
            return True
        u.EnumWindows(ctypes.WINFUNCTYPE(ctypes.c_bool,ctypes.c_void_p,ctypes.c_void_p)(cb),0);return r
    def post(m,w,x,y):u.PostMessageA(ctypes.c_void_p(wins()[0]),m,w,(int(y)<<16)|int(x))
    def click(x,y):post(0x200,0,x,y);time.sleep(.1);post(0x201,1,x,y);time.sleep(.1);post(0x202,0,x,y)
    def frame(n=None,f='dh_frame'):
        try:os.remove('game/dh_frame.bmp')
        except OSError:pass
        open('game/dh_frame.req','w').close();s=time.time()
        while time.time()-s<4:
            time.sleep(.03)
            try:im=Image.open('game/dh_frame.bmp').convert('RGB');im.load();break
            except Exception:pass
        else:print('no frame',n);return None
        if n:im.save(f'shots/{TAG}-{n}.png')
        return np.asarray(im).astype(int)
    log=lambda:open('game/dh_ddraw.log',errors='replace').read() if os.path.exists('game/dh_ddraw.log') else ''
    def until(x,y,mark,wait):
        for _ in range(4):
            click(x,y);e=time.time()+wait
            while time.time()<e:
                time.sleep(.25)
                if mark in log():return
        frame('stuck');sys.exit('never saw '+mark)
    e=time.time()+15
    while time.time()<e and 'texture 640x480_5018' not in log():time.sleep(.3)
    time.sleep(2)
    until(344,410,'surface 320x329',4);time.sleep(1.2);until(514,732,'texture 445x459',4);time.sleep(1.5)
    until(406,828,'texture 300x300',7);time.sleep(2);until(80,930,'surface 666x337',9);time.sleep(4);frame('hunt')
    click(440,930);time.sleep(2);a=frame('up');k=a.shape[1]//640
    h=np.asarray(Image.open(f'shots/{TAG}-hunt.png').convert('RGB')).astype(int);d=(abs(a-h).max(-1)>40)[500:840].mean();print('binoculars up: changed',round(d,2))
    if d<.25:sys.exit('binoculars not up')
    # off the screen: the real mouse, in someone's hand, must not reach the test
    u.SetWindowPos(ctypes.c_void_p(wins()[0]),None,-4000,100,0,0,0x15);time.sleep(.3)
    lens=(slice(290*k,360*k),slice(170*k,470*k))
    for step in(1,2,3):
        time.sleep(.2);post(0x200,0,640+2*step,420);time.sleep(.2)
        prev=None;ch=0;n=0;seen=[];s=time.time()
        # the first 1.5 s: moves still waiting in a busy game
        while time.time()-s<5:
            for _ in range(3):post(0x200,0,640,420);time.sleep(.027)
            f=frame()
            if f is None or time.time()-s<1.5:continue
            if prev is not None:
                q=(abs(f[lens]-prev[lens]).max(-1)>12).mean();n+=1;ch+=int(q>.02);seen.append(round(float(q)*100))
                if q>.02 and ch<3:
                    for t,v in(('a',prev),('b',f)):Image.fromarray(v.astype(np.uint8)).save(f'shots/{TAG}-d{step}{ch}{t}.png')
            prev=f
        print(f'moved {step} px then still: picture changed in {ch} of {n} frames',seen,flush=True)
    r=(ctypes.c_long*4)();u.GetWindowRect(ctypes.c_void_p(wins()[0]),r);print('window at',list(r))
    import re;v=[int(x) for x in re.findall(r'(\d+) game steps',log())];load=subprocess.run(['powershell','-NoProfile','-c','(Get-CimInstance Win32_Processor).LoadPercentage'],capture_output=True,text=True).stdout.strip();print('steps a second, binoculars up:',v[-17:],'cpu load',load)
    print('stats:',*[l for l in log().splitlines() if 'steps' in l][-9:],sep='\n  ')
    for i,(x,y) in enumerate(((600,400),(600,440),(700,420))):
        for _ in range(12):post(0x200,0,x,y);time.sleep(.03)
        time.sleep(.4);frame(f'look{i}')
        shutil.copy('game/dh_window.bmp',f'shots/{TAG}-win{i}.bmp')
finally:
    if p and p.poll() is None:p.kill()
    if p:p.wait()
    for n,(v,t) in saved.items():winreg.SetValueEx(K,n,0,t,v)
    os.remove(LOCK);print('done',round(time.time()-t0),'s')
