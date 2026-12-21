@echo off
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0vram-test.ps1" %*
if errorlevel 1 pause
