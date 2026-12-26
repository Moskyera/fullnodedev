@echo off
setlocal EnableExtensions DisableDelayedExpansion
title HAC X16RS 16-round GPU benchmark
powershell.exe -NoProfile -NonInteractive -File "%~dp0run-gpu-benchmark.ps1"
set "RESULT=%ERRORLEVEL%"
pause
exit /b %RESULT%
