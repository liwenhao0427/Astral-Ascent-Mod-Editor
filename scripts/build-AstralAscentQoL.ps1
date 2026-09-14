param(
    [string]$ModsDir = "E:\project\.tools\Reloaded-II\Mods"
)

# 构建 Astral Ascent QoL（Reloaded-II Mod）。
# 用法: pwsh -File scripts\build-AstralAscentQoL.ps1 [-ModsDir <Reloaded-II 的 Mods 目录>]
$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
$project = Join-Path $root "src\AstralAscentQoL\AstralAscentQoL.csproj"

if (-not (Test-Path $ModsDir)) {
    New-Item -ItemType Directory -Path $ModsDir -Force | Out-Null
}

$env:RELOADEDIIMODS = $ModsDir
Write-Host "输出目录: $ModsDir"
dotnet build $project -c Release
