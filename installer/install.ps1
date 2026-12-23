# Deer Hunter HD installer. Started by "Install Deer Hunter HD.bat": drop your Deer Hunter
# CD, disc image (.bin, .cue or .iso), DEERHUNT.EXE or game folder on that file, or
# double-click it to look for the CD or pick a file.
# Copies the game to %USERPROFILE%\Deer Hunter HD, adds the mod and its art pack, and puts
# a "Deer Hunter HD" shortcut on the desktop and in the Start menu.
param([string]$Source = "", [string]$Dest = "", [switch]$Quiet)
$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Windows.Forms
[System.Windows.Forms.Application]::EnableVisualStyles()
$files = $PSScriptRoot
$title = "Deer Hunter HD"
# SHA-1 of the US retail DEERHUNT.EXE (1997-10-16 disc) that the mod is made for.
$expected = "591718456a12d782c0fcb1c8f19164b769e3dab3"
if (-not $Dest) { $Dest = Join-Path $env:USERPROFILE "Deer Hunter HD" }

function Say([string]$text, [string]$icon = "Information", [string]$buttons = "OK") {
    if ($Quiet) { Write-Host $text; return "Yes" }
    return [string][System.Windows.Forms.MessageBox]::Show($text, $title, $buttons, $icon)
}
function Fail([string]$text) { Say $text "Error" | Out-Null; exit 1 }

$tmp = $null; $mounted = $null
try {
    # 1. Where the game is.
    if (-not $Source) {
        foreach ($d in (Get-CimInstance Win32_LogicalDisk -Filter "DriveType=5" -ErrorAction SilentlyContinue)) {
            if (Test-Path "$($d.DeviceID)\DISK1\DEERHUNT.EXE") { $Source = "$($d.DeviceID)\"; break }
        }
    }
    if (-not $Source) {
        Say ("Please show me your copy of Deer Hunter.`n`nIn the next window, choose one of these:`n" +
             "  - the disc image (a .bin, .cue or .iso file), or`n" +
             "  - DEERHUNT.EXE from the CD or from where the game is installed.") | Out-Null
        $dlg = New-Object System.Windows.Forms.OpenFileDialog
        $dlg.Title = "Choose your Deer Hunter disc image or DEERHUNT.EXE"
        $dlg.Filter = "Deer Hunter disc or game (*.bin;*.cue;*.iso;DEERHUNT.EXE)|*.bin;*.cue;*.iso;DEERHUNT.EXE|All files (*.*)|*.*"
        if ($dlg.ShowDialog() -ne "OK") { exit 1 }
        $Source = $dlg.FileName
    }
    if (-not (Test-Path -LiteralPath $Source)) { Fail "I can't find this file or folder:`n$Source" }
    $Source = (Resolve-Path -LiteralPath $Source).Path
    # A folder with the disc image in it (not the game itself): use the image.
    if ((Test-Path -LiteralPath $Source -PathType Container) -and -not (Test-Path (Join-Path $Source "DEERHUNT.EXE")) -and -not (Test-Path (Join-Path $Source "DISK1"))) {
        $img = Get-ChildItem -LiteralPath $Source -File | Where-Object { $_.Extension -in ".cue", ".bin", ".iso" } | Sort-Object { $_.Extension -ne ".cue" } | Select-Object -First 1
        if ($img) { $Source = $img.FullName }
    }

    # 2. Get to the folder that holds DEERHUNT.EXE.
    $ext = [IO.Path]::GetExtension($Source).ToLower()
    if ($ext -eq ".cue") {
        $line = Get-Content -LiteralPath $Source | Where-Object { $_ -match '^\s*FILE\s+"(.+)"' } | Select-Object -First 1
        if (-not $line) { Fail "This .cue file doesn't name a disc image." }
        $null = $line -match '^\s*FILE\s+"(.+)"'
        $Source = Join-Path (Split-Path $Source) $Matches[1]
        if (-not (Test-Path -LiteralPath $Source)) { Fail "The .cue file points to a .bin file that isn't there:`n$Source" }
        $ext = ".bin"
    }
    if ($ext -eq ".bin") {
        $tmp = Join-Path $env:TEMP ("DeerHunterHD-" + [guid]::NewGuid().ToString("N"))
        & "$files\dh-extract.exe" $Source $tmp | Out-Null
        if ($LASTEXITCODE -ne 0) { Fail "I couldn't read this disc image. Is it the Deer Hunter CD?" }
        $Source = $tmp
    } elseif ($ext -eq ".iso") {
        $mounted = $Source
        $img = Mount-DiskImage -ImagePath $Source -PassThru
        $Source = (Get-Volume -DiskImage $img).DriveLetter + ":\"
    } elseif ($ext -eq ".exe") {
        $Source = Split-Path $Source
    }
    $src = $null
    foreach ($c in @($Source, (Join-Path $Source "DISK1"))) {
        if ((Test-Path (Join-Path $c "DEERHUNT.EXE")) -and (Test-Path (Join-Path $c "CTRLS.DLL"))) { $src = $c; break }
    }
    if (-not $src) { Fail "I couldn't find the Deer Hunter game files there.`n`nChoose the disc image, the CD, or DEERHUNT.EXE in the folder where the game is installed." }
    $sha = (Get-FileHash (Join-Path $src "DEERHUNT.EXE") -Algorithm SHA1).Hash.ToLower()
    if ($sha -ne $expected) { Fail "This is a different version of Deer Hunter.`n`nThe mod only works with the original 1997 US release (version 1.0)." }
    foreach ($f in "DEER.DLL", "MAP1.DLL", "MAP2.DLL", "MAP3.DLL", "MAP4.DLL", "MAP1.MAP") {
        if (-not (Test-Path (Join-Path $src $f))) { Fail "The game files are incomplete: $f is missing." }
    }

    # 3. Copy the game and the mod.
    if (Test-Path $Dest) {
        if ((Say "Deer Hunter HD is already installed in`n$Dest`n`nUpdate it? Your settings and trophies are kept." "Question" "YesNo") -ne "Yes") { exit 1 }
        Get-Process DEERHUNT -ErrorAction SilentlyContinue | Where-Object { $_.Path -like "$Dest\*" } | Stop-Process -Force
    }
    New-Item -ItemType Directory -Force $Dest | Out-Null
    Get-ChildItem -LiteralPath $src | ForEach-Object {
        $to = Join-Path $Dest $_.Name
        # Keep saved trophies and records from an earlier install.
        if (-not $_.PSIsContainer -and (Test-Path $to) -and $_.Extension -notin ".exe", ".dll", ".map", ".hlp", ".cnt") { return }
        Copy-Item -LiteralPath $_.FullName $to -Recurse -Force
    }
    Get-ChildItem -LiteralPath $Dest -Recurse -File | ForEach-Object { $_.IsReadOnly = $false }
    Copy-Item "$files\ddraw.dll" $Dest -Force
    if (Test-Path "$files\help") { Copy-Item "$files\help" $Dest -Recurse -Force }
    Copy-Item "$files\hitmask-editor.html", "$files\pack-maker.html", "$files\modding-guide.html" $Dest -Force -ErrorAction SilentlyContinue
    if (Test-Path "$files\guide-images") { Copy-Item "$files\guide-images" $Dest -Recurse -Force }
    Copy-Item "$files\mods" $Dest -Recurse -Force
    # Browsers hide .dll files from web pages; the Pack Maker reads these copies instead.
    $copies = Join-Path $Dest "mods\pack-maker-files"
    New-Item -ItemType Directory -Force $copies | Out-Null
    foreach ($n in "CTRLS", "DEER", "MAP1", "MAP2", "MAP3", "MAP4") { Copy-Item -LiteralPath (Join-Path $Dest "$n.DLL") (Join-Path $copies "$n.bin") -Force }
    $ini = Join-Path $Dest "mods\settings.ini"
    # The pack that comes in the zip.
    $pack = (Get-ChildItem -LiteralPath "$files\mods\packs" -Directory | Select-Object -First 1).Name
    if (-not (Test-Path $ini)) { Set-Content $ini "pack=$pack`r`ndisplay=windowed" -Encoding ASCII }
    else {
        # An earlier install's pack that this one no longer has: use the new one.
        $lines = @(Get-Content $ini)
        $old = ($lines | Where-Object { $_ -match '^pack=' } | Select-Object -First 1) -replace '^pack=', ''
        if (-not $old -or -not (Test-Path -LiteralPath (Join-Path $Dest "mods\packs\$old"))) {
            $lines = @($lines | Where-Object { $_ -notmatch '^pack=' }) + "pack=$pack"
            Set-Content $ini $lines -Encoding ASCII
        }
    }
    Get-ChildItem -LiteralPath $Dest -Recurse -File | Unblock-File -ErrorAction SilentlyContinue

    # 4. Shortcuts.
    $sh = New-Object -ComObject WScript.Shell
    $places = @([Environment]::GetFolderPath("Desktop"), [Environment]::GetFolderPath("Programs"))
    foreach ($p in $places) {
        $lnk = $sh.CreateShortcut((Join-Path $p "Deer Hunter HD.lnk"))
        $lnk.TargetPath = Join-Path $Dest "DEERHUNT.EXE"
        $lnk.WorkingDirectory = $Dest
        $lnk.IconLocation = (Join-Path $Dest "DEERHUNT.EXE") + ",0"
        $lnk.Description = "Deer Hunter with HD art"
        $lnk.Save()
    }

    $msg = "Deer Hunter HD is installed.`n`nStart it with the 'Deer Hunter HD' icon on your desktop or in the Start menu.`n`n" +
           "In the game, press F9 for settings (window size, full screen, art).`nCtrl+Shift+F12 closes the game at any time.`n`nPlay now?"
    if ((Say $msg "Information" "YesNo") -eq "Yes" -and -not $Quiet) {
        Start-Process -FilePath (Join-Path $Dest "DEERHUNT.EXE") -WorkingDirectory $Dest
    }
} catch {
    Fail ("Something went wrong:`n`n" + $_.Exception.Message)
} finally {
    if ($mounted) { Dismount-DiskImage -ImagePath $mounted -ErrorAction SilentlyContinue | Out-Null }
    if ($tmp) { Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue }
}
