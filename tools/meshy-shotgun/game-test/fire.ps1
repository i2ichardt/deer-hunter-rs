param([string]$Tag,[int]$X=640,[int]$Y=420,[int]$N=22)
$s="C:\Users\i2ich\Downloads\Claude Code\meshy-shotgun\game-test"; $g="C:\Users\i2ich\OneDrive\Desktop\Deer Hunter\deer-hunter-rs\orig\game"
$id=Get-Content "$s\mypid.txt"; New-Item -ItemType Directory -Force "$s\$Tag" | Out-Null
$j=Start-Process powershell -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File',"$s\clickp.ps1",'-X',$X,'-Y',$Y,'-P',$id -PassThru -WindowStyle Hidden
for($i=0;$i -lt $N;$i++){ Remove-Item "$g\dh_frame.bmp" -EA 0; New-Item "$g\dh_frame.req" -ItemType File -Force | Out-Null
 $t=0; while(-not (Test-Path "$g\dh_frame.bmp") -and $t -lt 60){Start-Sleep -Milliseconds 10;$t++}; Start-Sleep -Milliseconds 40; Copy-Item "$g\dh_frame.bmp" "$s\$Tag\f$i.bmp" -EA 0 }
