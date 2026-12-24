# Build the "Deer Hunter HD" download: an installer, the mod and an art pack, as
# dist\DeerHunterHD.zip. People unzip it and drop their Deer Hunter disc on
# "Install Deer Hunter HD.bat". No game files go in (the installer copies them from
# the player's own disc), but the art pack is made from the game's art: share it only
# with people who own the game.
#   tools\package.ps1            build and zip
#   tools\package.ps1 -NoZip     only fill dist\Deer Hunter HD (for testing)
#   -Pack <name> -PackDir <folder>  ship another pack, such as the one in the installed
#                                   game (its backup* folders are left out)
#   -WithVoice                   ship the pack's voice folder too: only when its recordings may
#                                   be shared (the ones made on a free ElevenLabs plan may not)
#   -Out <folder>                build there instead of in dist (outside a synced folder)
param([switch]$NoZip, [switch]$WithVoice, [string]$Pack = "i2ichardt Pack", [string]$PackDir = "", [string]$Pictures = "mods\pictures\index.txt", [string]$Out = "dist")
$ErrorActionPreference = "Stop"
Set-Location (Split-Path $PSScriptRoot)
# No paths of this computer in the files that are shared.
$env:CARGO_ENCODED_RUSTFLAGS = "--remap-path-prefix=$env:USERPROFILE=~"
$ErrorActionPreference = "Continue"
cargo build --release -p dh-ddraw -p dh-extract 2>&1 | ForEach-Object { "$_" } | Select-String -Pattern "^error" | ForEach-Object { "$_" }
if ($LASTEXITCODE -ne 0) { throw "build failed" }
$ErrorActionPreference = "Stop"
$bin = "C:\dev\cargo-target\deer-hunter-rs\i686-pc-windows-msvc\release"
$folder = "$Out\Deer Hunter HD"
$zip = "$Out\DeerHunterHD.zip"
# Only what this script makes: -Out can be a folder with other things in it.
Remove-Item $folder, $zip -Recurse -Force -ErrorAction SilentlyContinue
$f = "$folder\files"
New-Item -ItemType Directory -Force "$f\mods\packs", "$f\mods\pictures" | Out-Null
Copy-Item "installer\Install Deer Hunter HD.bat", "installer\How to install.txt" $folder
Copy-Item installer\install.ps1, "$bin\ddraw.dll", "$bin\dh-extract.exe", tools\hitmask-editor.html, tools\pack-maker.html, tools\modding-guide.html $f
Copy-Item tools\guide-images $f -Recurse
if (-not $PackDir) { $PackDir = "mods\packs\$Pack" }
$skip = @("backup*"); if (-not $WithVoice) { $skip += "$((Resolve-Path $PackDir).Path)\voice" }
robocopy $PackDir "$f\mods\packs\$Pack" /E /MT:16 /XD $skip /XF RIFLEold.png /NFL /NDL /NJH /NJS /NP | Out-Null
if ($LASTEXITCODE -ge 8) { throw "copying the pack failed" }
$global:LASTEXITCODE = 0  # robocopy says 1 when it copied something
# The full-screen pictures are found by the hash of the original picture: the same for
# every copy of this game version.
Copy-Item $Pictures "$f\mods\pictures\"
# How to Play / Help: the game's help file as a web page (tools/hlp2html.py).
if (Test-Path orig\help\index.html) { New-Item -ItemType Directory -Force "$f\help" | Out-Null; Copy-Item orig\help\index.html "$f\help\" }
else { Write-Warning "orig\help\index.html is missing (run python tools/hlp2html.py): How to Play won't open" }
if (-not $NoZip) {
    # Windows' own tar: the one in Git Bash writes a tar file under the .zip name, which
    # Windows can't open.
    & "$env:SystemRoot\System32\tar.exe" -a -c -f $zip -C $Out "Deer Hunter HD"
    if ($LASTEXITCODE -ne 0) { throw "zipping failed" }
    $s = [IO.File]::OpenRead((Resolve-Path $zip).Path); $magic = $s.ReadByte(), $s.ReadByte(); $s.Close()
    if ($magic[0] -ne 0x50 -or $magic[1] -ne 0x4B) { throw "$zip is not a zip file" }
    "$zip  $([math]::Round((Get-Item $zip).Length / 1MB)) MB"
}
