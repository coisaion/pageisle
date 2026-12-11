@echo off
cd /d "%~dp0.."
call "%~dp0with-dev-env.cmd" npx tauri build
