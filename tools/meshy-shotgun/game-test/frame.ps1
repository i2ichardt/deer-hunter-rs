param([string]$Out)
$g = "C:\Users\i2ich\OneDrive\Desktop\Deer Hunter\deer-hunter-rs\orig\game"
Remove-Item "$g\dh_frame.bmp","$g\dh_snap.bmp" -EA 0
New-Item "$g\dh_frame.req" -ItemType File -Force | Out-Null
New-Item "$g\dh_snap.req" -ItemType File -Force | Out-Null
Start-Sleep -Milliseconds 1500
python -c "from PIL import Image; Image.open(r'$g\dh_frame.bmp').convert('RGB').save(r'$Out.png'); Image.open(r'$g\dh_snap.bmp').convert('RGB').save(r'$Out-8.png')"
