@echo off
setlocal
cd /d "%~dp0"

echo Cleaning VORBE build outputs only (keeping dependency caches)...
cargo clean --package vorbe
if errorlevel 1 goto failed

echo Rebuilding and launching VORBE...
cargo run --locked
if errorlevel 1 goto failed

exit /b 0

:failed
echo Build or launch failed.
pause
exit /b 1
