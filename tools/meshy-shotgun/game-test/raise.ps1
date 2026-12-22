param([string]$Tag, [int]$X=600, [int]$Y=905, [int]$MX=640, [int]$MY=420)
$s = "C:\Users\i2ich\Downloads\Claude Code\meshy-shotgun\game-test"
$g = "C:\Users\i2ich\OneDrive\Desktop\Deer Hunter\deer-hunter-rs\orig\game"
$id = Get-Content "$s\mypid.txt"
Add-Type @"
using System; using System.Runtime.InteropServices;
public class Mv5 { [DllImport("user32.dll")] public static extern bool PostMessageA(IntPtr h, uint m, IntPtr w, IntPtr l); }
"@
$h=(Get-Process -Id $id).MainWindowHandle
if ($X -ge 0) { & "$s\clickp.ps1" -X $X -Y $Y -P $id | Out-Null; Start-Sleep 2 }
for($i=0;$i -lt 8;$i++){ [Mv5]::PostMessageA($h,0x200,[IntPtr]0,[IntPtr](($MY -shl 16) -bor ($MX + ($i % 2)))) | Out-Null; Start-Sleep -Milliseconds 150 }
Start-Sleep 1
Remove-Item "$g\dh_frame.bmp" -EA 0; New-Item "$g\dh_frame.req" -ItemType File -Force | Out-Null; Start-Sleep 2
python -c "from PIL import Image; Image.open(r'$g\dh_frame.bmp').convert('RGB').save(r'$s\$Tag.png')"
