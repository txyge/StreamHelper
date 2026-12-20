@echo off
cd /d "%~dp0"
if exist StreamHelper.exe (
    start "" "%~dp0StreamHelper.exe" %*
    exit /b
)
if exist dist\StreamHelper.exe (
    start "" "%~dp0dist\StreamHelper.exe" %*
    exit /b
)
cargo run --release --locked -- %*
