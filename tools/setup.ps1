# One-time setup: extract your own Deer Hunter CD image into orig/ (git-ignored),
# check it is the supported build, and build the function table.
#   powershell -File tools\setup.ps1 -Image "..\Deer-Hunter_Win_EN\deer-hunter\Deer Hunter.bin"
param([string]$Image = "..\Deer-Hunter_Win_EN\deer-hunter\Deer Hunter.bin")
$ErrorActionPreference = "Stop"
Set-Location (Split-Path $PSScriptRoot)
cargo run -q --release -p dh-extract -- $Image orig/disc
New-Item -ItemType Directory -Force orig/game | Out-Null
Copy-Item orig/disc/DISK1/* orig/game -Force
cargo run -q --release -p dh-analyze -- check-image
if (-not (Test-Path config/functions.csv)) { cargo run -q --release -p dh-analyze -- scan }
cargo run -q --release -p dh-analyze -- progress
# Export the art (private, in orig/): sprites for art packs and hit masks, and the pictures.
cargo run -q --release -p dh-sprites --target x86_64-pc-windows-msvc -- export
if (Get-Command python -ErrorAction SilentlyContinue) { python tools/extract_pictures.py } else { "Python not found: run python tools/extract_pictures.py later to export the pictures." }
