# Build the Rust code and start the game with it.
#   tools\run.ps1              Rust ports active
#   tools\run.ps1 -Original    same proxy, but no hooks (the untouched original code)
#   tools\run.ps1 -Skip 4044e0,4199f0   leave these originals in place (A/B a port)
param([switch]$Original, [string]$Skip = "")
$ErrorActionPreference = "Stop"
Set-Location (Split-Path $PSScriptRoot)
cargo build --release -p dh-ddraw
$game = Resolve-Path orig/game
Copy-Item "C:\dev\cargo-target\deer-hunter-rs\i686-pc-windows-msvc\release\ddraw.dll" $game -Force
Remove-Item "$game\dh_ddraw.log" -ErrorAction SilentlyContinue
$env:DH_HOOKS = if ($Original) { "0" } else { "1" }
$env:DH_SKIP = $Skip
Start-Process -FilePath "$game\DEERHUNT.EXE" -WorkingDirectory $game
Start-Sleep 3
Get-Content "$game\dh_ddraw.log"
