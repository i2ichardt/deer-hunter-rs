# Build the "Deer Hunter HD" download: an installer, the mod and an art pack, as
# dist\DeerHunterHD.zip. People unzip it and drop their Deer Hunter disc on
# "Install Deer Hunter HD.bat". No game files go in (the installer copies them from
# the player's own disc), but the art pack is made from the game's art: share it only
# with people who own the game.
#   tools\package.ps1            build and zip
#   tools\package.ps1 -NoZip     only fill dist\Deer Hunter HD (for testing)
#   -Pack <name> -PackDir <folder>  ship another pack, such as the one in the installed
#                                   game (its backup* folders are left out)
param([switch]$NoZip, [string]$Pack = "i2ichardt Pack", [string]$PackDir = "", [string]$Pictures = "mods\pictures\index.txt")
$ErrorActionPreference = "Stop"
Set-Location (Split-Path $PSScriptRoot)
# No paths of this computer in the files that are shared.
$env:CARGO_ENCODED_RUSTFLAGS = "--remap-path-prefix=$env:USERPROFILE=~"
$ErrorActionPreference = "Continue"
cargo build --release -p dh-ddraw -p dh-extract 2>&1 | ForEach-Object { "$_" } | Select-String -Pattern "^error" | ForEach-Object { "$_" }
if ($LASTEXITCODE -ne 0) { throw "build failed" }
$ErrorActionPreference = "Stop"
$bin = "C:\dev\cargo-target\deer-hunter-rs\i686-pc-windows-msvc\release"
$out = "dist\Deer Hunter HD"
Remove-Item dist -Recurse -Force -ErrorAction SilentlyContinue
$f = "$out\files"
New-Item -ItemType Directory -Force "$f\mods\packs", "$f\mods\pictures" | Out-Null
Copy-Item "installer\Install Deer Hunter HD.bat", "installer\How to install.txt" $out
Copy-Item installer\install.ps1, "$bin\ddraw.dll", "$bin\dh-extract.exe", tools\hitmask-editor.html, tools\pack-maker.html, tools\modding-guide.html $f
Copy-Item tools\guide-images $f -Recurse
if (-not $PackDir) { $PackDir = "mods\packs\$Pack" }
robocopy $PackDir "$f\mods\packs\$Pack" /E /XD "backup*" /XF RIFLEold.png /NFL /NDL /NJH /NJS /NP | Out-Null
if ($LASTEXITCODE -ge 8) { throw "copying the pack failed" }
# The full-screen pictures are found by the hash of the original picture: the same for
# every copy of this game version.
Copy-Item $Pictures "$f\mods\pictures\"
# How to Play / Help: the game's help file as a web page (tools/hlp2html.py).
if (Test-Path orig\help\index.html) { New-Item -ItemType Directory -Force "$f\help" | Out-Null; Copy-Item orig\help\index.html "$f\help\" }
else { Write-Warning "orig\help\index.html is missing (run python tools/hlp2html.py): How to Play won't open" }
if (-not $NoZip) {
    tar -a -c -f dist\DeerHunterHD.zip -C dist "Deer Hunter HD"
    "dist\DeerHunterHD.zip  $([math]::Round((Get-Item dist\DeerHunterHD.zip).Length / 1MB)) MB"
}
