@echo off
chcp 65001 >nul
cd /d "%~dp0"
if not exist "target\release\fa-en-dictation.exe" (
  echo [build] first run, compiling...
  cargo build --release || exit /b 1
)
if "%~1"=="" (
  start "" "target\release\fa-en-dictation.exe"
) else (
  "target\release\fa-en-dictation.exe" %*
)
