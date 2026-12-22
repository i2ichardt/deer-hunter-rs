$s="C:\Users\i2ich\Downloads\Claude Code\meshy-shotgun\game-test"; $g="C:\Users\i2ich\OneDrive\Desktop\Deer Hunter\deer-hunter-rs\orig\game"
New-Item -ItemType Directory -Force "$s\w1" | Out-Null
for($i=0;$i -lt 260;$i++){ Remove-Item "$g\dh_frame.bmp" -EA 0; New-Item "$g\dh_frame.req" -ItemType File -Force | Out-Null
 $t=0; while(-not (Test-Path "$g\dh_frame.bmp") -and $t -lt 40){Start-Sleep -Milliseconds 10;$t++}; Start-Sleep -Milliseconds 40; Copy-Item "$g\dh_frame.bmp" "$s\w1\f$i.bmp" -EA 0 }
Remove-Item "$g\dh_frame.req" -EA 0
