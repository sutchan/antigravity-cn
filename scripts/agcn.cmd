@echo off
rem scripts/agcn.cmd v1.0.0
rem 通用 CLI 包装：转发全部参数给 patch/cli.mjs，不触碰真实安装目录以外的资源。
chcp 65001 >nul
setlocal
set "ROOT=%~dp0.."
set "CLI=%ROOT%\patch\cli.mjs"
where node >nul 2>nul
if errorlevel 1 (
  echo [antigravity-cn] 未找到 Node.js（需要 20 或更高版本），请先安装 Node.js。
  exit /b 1
)
node "%CLI%" %*
exit /b %ERRORLEVEL%
