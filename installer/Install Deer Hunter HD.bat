@echo off
rem Drop your Deer Hunter CD, disc image (.bin, .cue, .iso) or DEERHUNT.EXE on this file, or double-click it.
title Installing Deer Hunter HD
echo Installing Deer Hunter HD. This takes about a minute...
set "src=%~1"
rem A CD drive arrives as D:\ and the \ would swallow the quote after it.
if not "%~1"=="" if "%~n1"=="" set "src=%~1."
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0files\install.ps1" -Source "%src%"
