param([int]$X, [int]$Y, [int]$P = 0)
Add-Type @"
using System; using System.Runtime.InteropServices;
public class Clk4 { [DllImport("user32.dll")] public static extern bool PostMessageA(IntPtr h, uint m, IntPtr w, IntPtr l); }
"@
$h = $(if ($P) { (Get-Process -Id $P).MainWindowHandle } else { (Get-Process DEERHUNT | Select-Object -First 1).MainWindowHandle })
$l = [IntPtr](($Y -shl 16) -bor $X)
[Clk4]::PostMessageA($h, 0x200, [IntPtr]0, $l) | Out-Null; Start-Sleep -Milliseconds 100
[Clk4]::PostMessageA($h, 0x201, [IntPtr]1, $l) | Out-Null; Start-Sleep -Milliseconds 100
[Clk4]::PostMessageA($h, 0x202, [IntPtr]0, $l) | Out-Null
"posted $X,$Y to main window"

