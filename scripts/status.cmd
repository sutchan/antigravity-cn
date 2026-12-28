@echo off
rem scripts/status.cmd v1.0.0
rem 一键查询状态：双击运行，并可转发 CLI 参数。
call "%~dp0agcn.cmd" status %*
set "CODE=%ERRORLEVEL%"
if "%~1"=="" (
  echo.
  echo 按任意键关闭窗口...
  pause >nul
)
exit /b %CODE%
