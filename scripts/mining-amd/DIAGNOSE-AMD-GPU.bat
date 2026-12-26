@echo off
setlocal EnableExtensions DisableDelayedExpansion
title AMD OpenCL diagnostic (gfx1201 / RX 9070 XT)

set "REPO_ROOT=%~dp0..\.."
set "BIN=%REPO_ROOT%\target\release"
if not exist "%BIN%\poworker.exe" set "BIN=%REPO_ROOT%\target\debug"

echo.
echo  === Hacash AMD GPU diagnostic ===
echo  Repo: %REPO_ROOT%
echo  Bin:  %BIN%
echo.

if not exist "%BIN%\diagnose_opencl.exe" (
    echo  Building diagnose_opencl + poworker...
    cd /d "%REPO_ROOT%"
    cargo build --release --features ocl
    if errorlevel 1 (
        echo  BUILD FAILED
        pause
        exit /b 1
    )
)

echo --- 1) GPU drivers (Windows) ---
powershell -NoProfile -Command "Get-CimInstance Win32_VideoController | Select-Object Name, DriverVersion, DriverDate | Format-Table -AutoSize"

echo.
echo --- 2) OpenCL scan ---
cd /d "%BIN%"
"%BIN%\diagnose_opencl.exe" --report "%BIN%\diagnose-opencl.json"

echo.
echo --- 3) Kernel cache ---
dir /b "%REPO_ROOT%\x16rs\opencl\*.bin" 2>nul
if errorlevel 1 echo   (no cached .bin files)

echo.
set "CFG=%BIN%\poworker.config.ini"
if not exist "%CFG%" (
    echo  No %CFG% — skip benchmark. Run miner-panel Save first.
    goto :done
)

echo --- 4) X16RS GPU benchmark, 16 rounds per nonce ---
for %%D in ("%BIN%") do set "BUILD=%%~nxD"
powershell.exe -NoProfile -NonInteractive -File "%~dp0run-gpu-benchmark.ps1" -Build "%BUILD%"
if not "%ERRORLEVEL%"=="0" exit /b 1

echo.
echo --- 5) Report files ---
echo   %BIN%\diagnose-opencl.json
echo   %BIN%\diagnose-benchmark.log
echo.
echo  Check device_ids and platform_id against the OpenCL scan before comparing results.

:done
echo.
pause
exit /b 0
