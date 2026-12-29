# scripts/agcn-menu.ps1 v1.0.0
# Windows 一键交互菜单：仅调度 patch/cli.mjs，写入安全与回滚由 CLI 负责。
param(
    [ValidateSet('menu', 'install-minimal', 'install-full', 'status', 'uninstall', 'diagnose')]
    [string]$Action = 'menu',
    [string]$ExtraArgsJson = '[]',
    [switch]$NoPause
)

$ErrorActionPreference = 'Stop'
# 额外 CLI 参数以 JSON 数组传入，避免 PowerShell 将 --install-dir 误判为脚本参数。
$parsedExtraArgs = ConvertFrom-Json $ExtraArgsJson
$extraArgs = @($parsedExtraArgs)
$root = Split-Path -Parent $PSScriptRoot
$cli = Join-Path $root 'patch\cli.mjs'
$exitCodes = @{
    0  = '成功'
    1  = '用法错误'
    2  = '内部错误'
    10 = '不兼容'
    11 = '应用运行中（已中止写入）'
    12 = '校验失败'
    13 = 'IO 失败'
    14 = '未安装'
}

function Test-NodeRuntime {
    if (-not (Get-Command node -ErrorAction SilentlyContinue)) {
        Write-Host '未找到 Node.js（需要 20 或更高版本），请先安装 Node.js。' -ForegroundColor Red
        return $false
    }
    $parts = ((node -v) -replace '^v', '') -split '\.'
    if ([int]$parts[0] -lt 20) {
        Write-Host ('Node.js 版本过低：{0}，需要 20 或更高版本。' -f (node -v)) -ForegroundColor Red
        return $false
    }
    return $true
}

function Invoke-Agcn {
    # 使用脚本作用域数组逐个传参，直接输出 CLI 到 stdout（--json 可被解析）；退出码单独记录。
    & node @($cli) @($script:agcnArgs)
    $script:LAST_AGCN_CODE = $LASTEXITCODE
    $desc = if ($exitCodes.ContainsKey($script:LAST_AGCN_CODE)) { $exitCodes[$script:LAST_AGCN_CODE] } else { '未知错误' }
    $color = if ($script:LAST_AGCN_CODE -eq 0) { 'Green' } else { 'Red' }
    Write-Host ('退出码 {0}：{1}' -f $script:LAST_AGCN_CODE, $desc) -ForegroundColor $color
}

$actionMap = @{
    'install-minimal' = @('install', '--mode', 'minimal')
    'install-full'    = @('install', '--mode', 'full')
    'status'          = @('status')
    'uninstall'       = @('uninstall')
    'diagnose'        = @('diagnose')
}

if (-not (Test-NodeRuntime)) {
    if (-not $NoPause) { Read-Host '按回车关闭' | Out-Null }
    exit 1
}

function Start-AgcnAction {
    param([string]$Name)
    $script:agcnArgs = @($actionMap[$Name]) + @($extraArgs)
    Invoke-Agcn
}

if ($Action -ne 'menu') {
    Start-AgcnAction $Action
    if (-not $NoPause) { Read-Host '按回车关闭' | Out-Null }
    exit $script:LAST_AGCN_CODE
}

Write-Host '=== antigravity-cn 一键菜单（非官方汉化补丁） ==='
Write-Host ' 1. 安装补丁（minimal，默认）'
Write-Host ' 2. 安装补丁（full，含主进程壳层）'
Write-Host ' 3. 查看当前状态'
Write-Host ' 4. 卸载并还原'
Write-Host ' 5. 诊断信息'
Write-Host ' 0. 退出'

$choice = Read-Host '请选择'
$mapped = switch ($choice) {
    '1' { 'install-minimal' }
    '2' { 'install-full' }
    '3' { 'status' }
    '4' { 'uninstall' }
    '5' { 'diagnose' }
    default { $null }
}
if (-not $mapped) {
    if (-not $NoPause) { Read-Host '按回车关闭' | Out-Null }
    exit 0
}
Start-AgcnAction $mapped
if (-not $NoPause) { Read-Host '按回车关闭' | Out-Null }
exit $script:LAST_AGCN_CODE
