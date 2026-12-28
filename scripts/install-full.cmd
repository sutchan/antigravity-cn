@echo off
rem scripts/install-full.cmd v1.0.0
rem 一键安装（full 模式，含主进程壳层）：双击运行，并可转发 CLI 参数。
call "%~dp0agcn.cmd" install --mode full %*
set "CODE=%ERRORLEVEL%"
if "%~1"=="" (
  echo.
  echo 按任意键关闭窗口...
  pause >nul
)
exit /b %CODE%
