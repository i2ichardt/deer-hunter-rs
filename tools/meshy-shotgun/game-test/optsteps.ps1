param([string[]]$Clicks = @(), [string]$Dll = "C:\dev\cargo-target\deer-hunter-rs\i686-pc-windows-msvc\release\ddraw.dll", [string]$Tag = "n")
$s = "C:\Users\i2ich\Downloads\Claude Code\meshy-shotgun\game-test"
$r = "C:\Users\i2ich\OneDrive\Desktop\Deer Hunter\deer-hunter-rs"
$game = "$r\orig\game"
$old = Get-Content "$s\mypid.txt" -ErrorAction SilentlyContinue
if ($old) { Get-Process -Id $old -ErrorAction SilentlyContinue | Where-Object { $_.Path -like "$game*" } | Stop-Process; Start-Sleep 2 }
Remove-Item "$game\dh_ddraw.log" -ErrorAction SilentlyContinue
Copy-Item $Dll "$game\ddraw.dll" -Force
$env:DH_HOOKS = "1"; $env:DH_FAKE_CURSOR = "1"; $env:DH_MODS = "C:\Users\i2ich\Deer Hunter HD\mods"; $env:DH_HELP = "$r\orig\help\index.html"
$p = Start-Process -FilePath "$game\DEERHUNT.EXE" -WorkingDirectory $game -PassThru
$p.Id | Set-Content "$s\mypid.txt"
function Shot($n) {
  $m = (Get-Process -Id $p.Id).MainWindowHandle; python "$s\grabwin.py" "$s\$Tag-$n.png" ([int64]$m) | Out-Null
  Remove-Item "$game\dh_snap.bmp" -ErrorAction SilentlyContinue; New-Item "$game\dh_snap.req" -ItemType File -Force | Out-Null; Start-Sleep 1
  Remove-Item "$game\dh_frame.bmp" -ErrorAction SilentlyContinue; New-Item "$game\dh_frame.req" -ItemType File -Force | Out-Null; Start-Sleep 1
  if (Test-Path "$game\dh_frame.bmp") { python -c "from PIL import Image; Image.open(r'$game\dh_frame.bmp').convert('RGB').save(r'$s\$Tag-$n-F.png')" }
  if (Test-Path "$game\dh_snap.bmp") { python -c "from PIL import Image; Image.open(r'$game\dh_snap.bmp').save(r'$s\$Tag-$n-8.png')" }
}
Start-Sleep 11
Shot "0menu"
& "$s\clickp.ps1" -X 344 -Y 410 -P $p.Id | Out-Null; Start-Sleep 3; Shot "1opt"
foreach ($c in $Clicks) { $xy = $c -split ","; & "$s\clickp.ps1" -X $xy[0] -Y $xy[1] -P $p.Id | Out-Null; Start-Sleep 2; Shot "c$($xy[0])_$($xy[1])" }

