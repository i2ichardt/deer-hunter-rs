# Build the Rust code and start the game with it, in a window.
#   tools\run.ps1                        Rust ports active, windowed
#   tools\run.ps1 -Original              no Rust ports (original game code), still windowed
#   tools\run.ps1 -Skip 4044e0,4199f0    leave these original functions in place (A/B a port)
#   tools\run.ps1 -AutoQuit 30           close the game by itself after 30 seconds
#   tools\run.ps1 -Mods D:\my-art         load replacement sprites from this folder (default: mods\)
#   tools\run.ps1 -Scale 2              show the game twice as large (HD art from mods\<DLL>\hd\)
#   tools\run.ps1 -CheckDeer            log whether each moving deer is drawn facing the way it moves
#   tools\run.ps1 -Fullscreen            the game's original exclusive fullscreen (not recommended on Windows 11)
# Ctrl+Shift+F12 always kills the game.
param([switch]$Original, [string]$Skip = "", [int]$AutoQuit = 0, [switch]$Fullscreen, [switch]$Trace, [string]$Mods = "", [int]$Scale = 1, [switch]$Dump, [switch]$CheckDeer)
$ErrorActionPreference = "Stop"
Set-Location (Split-Path $PSScriptRoot)
$ErrorActionPreference = "Continue"; cargo build --release -p dh-ddraw 2>&1 | ForEach-Object { "$_" } | Select-String -Pattern "^(error|warning)" | ForEach-Object { "$_" }; if ($LASTEXITCODE -ne 0) { throw "build failed" }; $ErrorActionPreference = "Stop"
$game = Resolve-Path orig/game
Get-Process DEERHUNT -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Milliseconds 300
Copy-Item "C:\dev\cargo-target\deer-hunter-rs\i686-pc-windows-msvc\release\ddraw.dll" $game -Force
Remove-Item "$game\dh_ddraw.log" -ErrorAction SilentlyContinue
$env:DH_HOOKS = if ($Original) { "0" } else { "1" }
$env:DH_SKIP = $Skip
$env:DH_AUTOQUIT = if ($AutoQuit -gt 0) { "$AutoQuit" } else { "" }
$env:DH_FULLSCREEN = if ($Fullscreen) { "1" } else { "" }
$env:DH_CHECK_DEER = if ($CheckDeer) { "1" } else { "" }
$env:DH_TRACE = if ($Trace) { "1" } else { "" }
# Replacement art: mods\<DLL>\<SPRITE>.png, e.g. mods\CTRLS\CREDITS_N.png (see docs/MODDING.md)
$env:DH_MODS = if ($Mods) { (Resolve-Path $Mods).Path } else { Join-Path (Get-Location) "mods" }
# Without -Scale, the window size and display mode come from the F9 menu (mods\settings.ini).
$env:DH_SCALE = if ($PSBoundParameters.ContainsKey("Scale")) { "$Scale" } else { "" }
# How to Play / Help open the game's help as a web page (tools/hlp2html.py), which links the saved Sunstorm site.
$env:DH_HELP = Join-Path (Get-Location) "orig\help\index.html"
# -Dump: write every picture the game builds itself (backgrounds, ground) to orig\dump\textures for upscaling.
$env:DH_DUMP = if ($Dump) { Join-Path (Get-Location) "orig\dump\textures" } else { $null }
Start-Process -FilePath "$game\DEERHUNT.EXE" -WorkingDirectory $game
Write-Host "Deer Hunter started. Ctrl+Shift+F12 quits it at any time. Log: $game\dh_ddraw.log"
