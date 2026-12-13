param([string]$Skip = "")
$s = $env:DH_SCRATCH  # folder with clickp.ps1 and shot.ps1
Set-Location "C:\Users\i2ich\OneDrive\Desktop\Deer Hunter\deer-hunter-rs"
if ($Skip) { $env:DH_SKIP = $Skip } else { Remove-Item Env:DH_SKIP -ErrorAction SilentlyContinue }
.\tools\run.ps1 -AutoQuit 200 -Scale 2 -Skip $Skip | Out-Null
$steps = @()
function Alive { [bool](Get-Process DEERHUNT -ErrorAction SilentlyContinue) }
function Step($n) { $script:steps += "$n=$(if(Alive){'ok'}else{'DEAD'})" }
Start-Sleep 15; Step menu
& "$s\clickp.ps1" -X 344 -Y 410 | Out-Null; Start-Sleep 3; Step options
& "$s\shot.ps1" -Out "$s\smoke_opt.png" | Out-Null
& "$s\clickp.ps1" -X 514 -Y 732 | Out-Null; Start-Sleep 4
& "$s\clickp.ps1" -X 406 -Y 828 | Out-Null; Start-Sleep 20; Step map
& "$s\shot.ps1" -Out "$s\smoke_map.png" | Out-Null
& "$s\clickp.ps1" -X 80 -Y 910 | Out-Null; Start-Sleep 20; Step hunt
& "$s\clickp.ps1" -X 186 -Y 930 | Out-Null; Start-Sleep 3
& "$s\clickp.ps1" -X 610 -Y 924 | Out-Null; Start-Sleep 3
foreach($p in @(@(610,500),@(920,600),@(150,600))){ & "$s\clickp.ps1" -X $p[0] -Y $p[1] | Out-Null; Start-Sleep 4 }
Step fired
& "$s\shot.ps1" -Out "$s\smoke_hunt.png" | Out-Null
& "$s\clickp.ps1" -X 80 -Y 930 | Out-Null; Start-Sleep 6; Step backtomap
& "$s\clickp.ps1" -X 1190 -Y 930 | Out-Null; Start-Sleep 5; & "$s\shot.ps1" -Out "$s\smoke_quit.png" | Out-Null; Step quitmap
& "$s\clickp.ps1" -X 280 -Y 640 | Out-Null; Start-Sleep 6; & "$s\shot.ps1" -Out "$s\smoke_trophy.png" | Out-Null; Step trophy
& "$s\clickp.ps1" -X 1065 -Y 924 | Out-Null; Start-Sleep 4; & "$s\clickp.ps1" -X 290 -Y 515 | Out-Null; Start-Sleep 5; & "$s\shot.ps1" -Out "$s\smoke_credits.png" | Out-Null; Step credits
& "$s\clickp.ps1" -X 645 -Y 924 | Out-Null; Start-Sleep 4; & "$s\clickp.ps1" -X 340 -Y 815 | Out-Null; Start-Sleep 8; $steps += "exited=$(if(Alive){'no'}else{'yes'})"
"STEPS " + ($steps -join ' ')
Get-Process DEERHUNT -ErrorAction SilentlyContinue | Stop-Process -Force
Remove-Item Env:DH_SKIP -ErrorAction SilentlyContinue
Get-Content orig\game\dh_ddraw.log | Select-String 'PANIC|panick|Rust functions active|FAILED' | % Line




