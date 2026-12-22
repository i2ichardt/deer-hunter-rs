"""Capture the Deer Hunter window's client area with PrintWindow (works while covered). argv: out.png"""
import ctypes, sys
from ctypes import wintypes as W
from PIL import Image
u, g = ctypes.windll.user32, ctypes.windll.gdi32
u.SetProcessDPIAware()
h = int(sys.argv[2]) if len(sys.argv) > 2 else u.FindWindowW(None, "Deer Hunter")
if u.IsIconic(h): u.ShowWindow(h, 4); import time; time.sleep(1.0)
if not h: sys.exit("no window")
r = W.RECT(); u.GetClientRect(h, ctypes.byref(r)); w, hh = r.right, r.bottom
dc = u.GetDC(h); mdc = g.CreateCompatibleDC(dc); bmp = g.CreateCompatibleBitmap(dc, w, hh); g.SelectObject(mdc, bmp)
u.PrintWindow(h, mdc, 3)  # PW_CLIENTONLY | PW_RENDERFULLCONTENT
class BIH(ctypes.Structure):
    _fields_ = [("biSize", W.DWORD), ("biWidth", W.LONG), ("biHeight", W.LONG), ("biPlanes", W.WORD), ("biBitCount", W.WORD),
                ("biCompression", W.DWORD), ("biSizeImage", W.DWORD), ("a", W.LONG), ("b", W.LONG), ("c", W.DWORD), ("d", W.DWORD)]
bi = BIH(ctypes.sizeof(BIH), w, -hh, 1, 32, 0, 0, 0, 0, 0, 0)
buf = ctypes.create_string_buffer(w * hh * 4)
g.GetDIBits(mdc, bmp, 0, hh, buf, ctypes.byref(bi), 0)
Image.frombuffer("RGBA", (w, hh), buf, "raw", "BGRA", 0, 1).convert("RGB").save(sys.argv[1])
print(sys.argv[1], w, hh)

