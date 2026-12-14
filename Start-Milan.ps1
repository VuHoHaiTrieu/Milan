[CmdletBinding()]
param(
    [switch]$SkipChecks,
    [switch]$ValidateOnly,
    [string]$PackagedExe
)
$ErrorActionPreference = 'Stop'
$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '.')).Path
Set-Location -LiteralPath $repoRoot

$packagedPath = $null
if (-not [string]::IsNullOrWhiteSpace($PackagedExe)) {
    $packagedPath = (Resolve-Path -LiteralPath $PackagedExe).Path
    if (-not $packagedPath.StartsWith('D:\', [StringComparison]::OrdinalIgnoreCase) -or
        [IO.Path]::GetFileName($packagedPath) -ne 'milan.exe' -or
        -not (Test-Path -LiteralPath $packagedPath -PathType Leaf)) {
        throw 'Choose a Milan executable on drive D.'
    }
}

$portable = 'D:\MilanTools\milan-data'
if (Test-Path -LiteralPath 'D:\MilanTools' -PathType Container) {
    foreach ($relative in @('.', 'webview', 'storage')) {
        $path = Join-Path $portable $relative
        $item = New-Item -Path $path -ItemType Directory -Force
        if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) {
            throw "Portable data directory is a reparse point: $path"
        }
    }
    $env:WEBVIEW2_USER_DATA_FOLDER = Join-Path $portable 'webview'
    $env:MILAN_PROFILE_ROOT = $portable
    $env:MILAN_DRIVE_D_PROFILE = '1'
    $env:TEMP = 'D:\MilanTools\temp'
    $env:TMP = $env:TEMP
    Write-Host "Milan drive D profile: $portable"
}

if (-not $SkipChecks -and -not $packagedPath) {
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
if ($packagedPath) {
    Start-Process -FilePath $packagedPath -WindowStyle Normal
    exit 0
}
& npm.cmd run tauri dev
exit $LASTEXITCODE
