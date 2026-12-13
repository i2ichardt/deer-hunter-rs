@echo off
rem Drop your Deer Hunter CD, disc image (.bin, .cue, .iso) or DEERHUNT.EXE on this file, or double-click it.
title Installing Deer Hunter HD
echo Installing Deer Hunter HD. This takes about a minute...
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0files\install.ps1" -Source "%~1"
