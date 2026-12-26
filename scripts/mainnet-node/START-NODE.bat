@echo off
setlocal
cd /d "%~dp0" || exit /b 1
set "HACASH_DB_SYNC=1"
set "HACASH_DATA_DIR="
if not exist "hacash-db1.ini" (
    echo Missing hacash-db1.ini. Extract the entire archive into a new directory.
    exit /b 1
)
echo Mainnet DB1. Check http://127.0.0.1:8080/status after startup.
echo Stop with Ctrl+C and wait for the node to finish writing to disk.
"%~dp0bin\fullnode.exe" "%~dp0hacash-db1.ini"
if errorlevel 1 (
    echo Node exited with an error. Read README.txt before restarting.
    pause
    exit /b 1
)
