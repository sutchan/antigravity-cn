@echo off
rem scripts/install.cmd v1.0.0
rem 一键安装（minimal 模式）：双击运行，并可转发 --install-dir / --data-dir 等参数。
call "%~dp0agcn.cmd" install --mode minimal %*
set "CODE=%ERRORLEVEL%"
if "%~1"=="" (
  echo.
  echo 按任意键关闭窗口...
  pause >nul
)
exit /b %CODE%
