# Dot-source this file. Configuration is process-only; no registry or user/machine environment writes.
[CmdletBinding()]
param(
    [string]$MilanToolsRoot = $env:MILAN_TOOLS_ROOT,
    [string]$ConfigPath = '',
    [switch]$ResolveOnly
)

$ErrorActionPreference = 'Stop'

function Test-MilanToolsRoot {
    param([Parameter(Mandatory)][string]$Root)

    $required = @(
        @{ Path = 'scripts\Enter-MilanDev.ps1'; Kind = 'Leaf' },
        @{ Path = 'cargo-home'; Kind = 'Container' },
        @{ Path = 'cargo-target'; Kind = 'Container' },
        @{ Path = 'rustup'; Kind = 'Container' },
        @{ Path = 'gradle-home'; Kind = 'Container' },
        @{ Path = 'gradle-project-cache'; Kind = 'Container' },
        @{ Path = 'android\sdk\platform-tools\adb.exe'; Kind = 'Leaf' },
        @{ Path = 'android\user-home'; Kind = 'Container' },
        @{ Path = 'android-avd'; Kind = 'Container' },
        @{ Path = 'npm-cache'; Kind = 'Container' },
        @{ Path = 'temp'; Kind = 'Container' }
    )

    foreach ($item in $required) {
        $candidate = Join-Path $Root $item.Path
        $valid = if ($item.Kind -eq 'Leaf') {
            Test-Path -LiteralPath $candidate -PathType Leaf
        } else {
            Test-Path -LiteralPath $candidate -PathType Container
        }
        if (-not $valid) { return $false }
    }
    return $true
}

function Get-MilanConfiguredRoot {
    param([string]$Path)

    if ([string]::IsNullOrWhiteSpace($Path)) { return $null }
    if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) {
        throw "Milan development configuration does not exist: $Path"
    }
    try {
        $config = Get-Content -LiteralPath $Path -Raw | ConvertFrom-Json
    } catch {
        throw "Milan development configuration is not valid JSON: $Path"
    }
    $root = [string]$config.toolsRoot
    if ([string]::IsNullOrWhiteSpace($root) -or -not (Test-MilanToolsRoot -Root $root)) {
        throw "Milan development configuration points to an invalid tools root: $root"
    }
    return (Resolve-Path -LiteralPath $root).Path
}

function Resolve-MilanToolsRoot {
    param(
        [string]$ExplicitRoot,
        [string]$ExplicitConfigPath
    )

    if (-not [string]::IsNullOrWhiteSpace($ExplicitRoot)) {
        if (-not (Test-MilanToolsRoot -Root $ExplicitRoot)) {
            throw "MILAN_TOOLS_ROOT is set but is not a valid Milan tools directory: $ExplicitRoot. Expected the D-drive layout or a compatible equivalent."
        }
        return (Resolve-Path -LiteralPath $ExplicitRoot).Path
    }

    $config = $ExplicitConfigPath
    if (-not [string]::IsNullOrWhiteSpace($config) -and -not (Test-Path -LiteralPath $config -PathType Leaf)) {
        throw "Milan development configuration does not exist: $config"
    }
    if ([string]::IsNullOrWhiteSpace($config) -and -not [string]::IsNullOrWhiteSpace($env:LOCALAPPDATA)) {
        $config = Join-Path $env:LOCALAPPDATA 'Milan\dev-environment.json'
    }
    if (-not [string]::IsNullOrWhiteSpace($config) -and (Test-Path -LiteralPath $config -PathType Leaf)) {
        return Get-MilanConfiguredRoot -Path $config
    }

    foreach ($candidate in @('D:\MilanTools')) {
        if (Test-MilanToolsRoot -Root $candidate) {
            return (Resolve-Path -LiteralPath $candidate).Path
        }
    }
    return $null
}

$resolvedRoot = Resolve-MilanToolsRoot -ExplicitRoot $MilanToolsRoot -ExplicitConfigPath $ConfigPath
if ($null -eq $resolvedRoot) {
    Write-Host 'Milan custom tools root not selected; using the standard process environment.' -ForegroundColor Yellow
} else {
    $launcher = Join-Path $resolvedRoot 'scripts\Enter-MilanDev.ps1'
    $env:MILAN_REPO_ROOT = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
    . $launcher
    Write-Host "Milan tools root: $resolvedRoot" -ForegroundColor Cyan
}

if ($ResolveOnly) { return }
