param([string]$Tag)
$s = "C:\Users\i2ich\Downloads\Claude Code\meshy-shotgun\game-test"
$g = "C:\Users\i2ich\OneDrive\Desktop\Deer Hunter\deer-hunter-rs\orig\game"
$id = Get-Content "$s\mypid.txt"
function Snap($n) { Remove-Item "$g\dh_frame.bmp","$g\dh_snap.bmp" -EA 0; New-Item "$g\dh_frame.req" -ItemType File -Force | Out-Null; New-Item "$g\dh_snap.req" -ItemType File -Force | Out-Null; Start-Sleep 2
  python -c "from PIL import Image; Image.open(r'$g\dh_frame.bmp').convert('RGB').save(r'$s\$Tag-$n.png'); Image.open(r'$g\dh_snap.bmp').convert('RGB').save(r'$s\$Tag-$n-8.png')" }
& "$s\clickp.ps1" -X 406 -Y 828 -P $id | Out-Null; Start-Sleep 9; Snap "map"
& "$s\clickp.ps1" -X 80 -Y 930 -P $id | Out-Null; Start-Sleep 10; Snap "hunt"

