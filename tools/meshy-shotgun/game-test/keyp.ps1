param([int]$Vk, [int]$Msg = 0x100, [int]$P = 0)
Add-Type @"
using System; using System.Runtime.InteropServices;
public class Key6 { [DllImport("user32.dll")] public static extern bool PostMessageA(IntPtr h, uint m, IntPtr w, IntPtr l); }
"@
$h = (Get-Process -Id $P).MainWindowHandle
[Key6]::PostMessageA($h, $Msg, [IntPtr]$Vk, [IntPtr]1) | Out-Null; Start-Sleep -Milliseconds 50
[Key6]::PostMessageA($h, $Msg + 1, [IntPtr]$Vk, [IntPtr]0xC0000001) | Out-Null

