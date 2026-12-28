@echo off
rem scripts/agcn-menu.cmd v1.0.0
rem 绕过默认执行策略启动 PowerShell 交互菜单，支持转发参数。
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0agcn-menu.ps1" %*
exit /b %ERRORLEVEL%
