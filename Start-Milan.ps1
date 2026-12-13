[CmdletBinding()]
param(
    [switch]$SkipChecks,
    [switch]$ValidateOnly
)
$ErrorActionPreference = 'Stop'
$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '.')).Path
Set-Location -LiteralPath $repoRoot
if (-not $SkipChecks) {
    $helper = Join-Path $repoRoot 'scripts\Use-MilanDevEnvironment.ps1'
    if (-not (Test-Path -LiteralPath $helper -PathType Leaf)) { throw "Missing development environment helper: $helper" }
    . $helper
    foreach ($item in @(@{ Name = 'Node.js'; Command = 'node' }, @{ Name = 'npm'; Command = 'npm' }, @{ Name = 'Cargo'; Command = 'cargo' })) {
        if (-not (Get-Command $item.Command -ErrorAction SilentlyContinue)) { throw "Milan native launcher cannot find $($item.Name) in the current PATH." }
    }
    npm exec -- tauri --version | Out-Host
    $port = 1420
    $listener = Get-NetTCPConnection -LocalPort $port -State Listen -ErrorAction SilentlyContinue
    if ($listener) { throw "Port $port is already in use. No process was stopped automatically." }
    Write-Host "Milan native development launcher" -ForegroundColor Cyan
    Write-Host "Root: $repoRoot"
    Write-Host "Frontend: Tauri dev server on http://localhost:$port"
    Write-Host "Backend: real Rust/Tauri process; no browser fallback"
    Write-Host "CARGO_TARGET_DIR: $env:CARGO_TARGET_DIR"
}
if ($ValidateOnly) {
    Write-Host 'Milan launcher validation completed; no application process was started.' -ForegroundColor Green
    exit 0
}
& npm.cmd run tauri dev
exit $LASTEXITCODE
