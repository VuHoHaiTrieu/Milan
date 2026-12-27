# Dot-source this file. Configuration is process-only; no registry or user/machine environment writes.
[CmdletBinding()]
param(
    [string]$MilanToolsRoot = $env:MILAN_TOOLS_ROOT,
    [string]$ConfigPath = '',
    [switch]$ResolveOnly
)

$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\MilanDriveGuard.ps1"

function Test-MilanToolsRoot {
    param([Parameter(Mandatory)][string]$Root)

    $required = @(
        @{ Path = 'cargo-home'; Kind = 'Container' },
        @{ Path = 'cargo-target'; Kind = 'Container' },
        @{ Path = 'rustup'; Kind = 'Container' },
        @{ Path = 'gradle-home'; Kind = 'Container' },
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
    $Path = Resolve-MilanDriveDPath $Path
    if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) {
        throw "Milan development configuration does not exist: $Path"
    }
    try {
        $config = Get-Content -LiteralPath $Path -Raw | ConvertFrom-Json
    } catch {
        throw "Milan development configuration is not valid JSON: $Path"
    }
    $root = [string]$config.toolsRoot
    if ([string]::IsNullOrWhiteSpace($root)) {
        throw "Milan development configuration points to an invalid tools root: $root"
    }
    return Resolve-MilanDriveDPath $root
}

function Resolve-MilanToolsRoot {
    param(
        [string]$ExplicitRoot,
        [string]$ExplicitConfigPath
    )

    if (-not [string]::IsNullOrWhiteSpace($ExplicitRoot)) {
        return Resolve-MilanDriveDPath $ExplicitRoot
    }

    if (-not [string]::IsNullOrWhiteSpace($ExplicitConfigPath)) {
        return Get-MilanConfiguredRoot -Path $ExplicitConfigPath
    }
    return Resolve-MilanDriveDPath 'D:\MilanTools'
}

$resolvedRoot = Resolve-MilanToolsRoot -ExplicitRoot $MilanToolsRoot -ExplicitConfigPath $ConfigPath
if (-not (Test-MilanToolsRoot $resolvedRoot)) { throw "Incomplete Milan tools root: $resolvedRoot" }
$env:MILAN_TOOLS_ROOT = $resolvedRoot
$env:MILAN_REPO_ROOT = Resolve-MilanDriveDPath (Split-Path -Parent $PSScriptRoot)
$space = Get-MilanDriveSpace
if ($space.FreeD -lt 5GB) { throw "Insufficient available space on D: $($space.FreeD) bytes." }
$paths = Get-MilanWritablePaths -ToolsRoot $env:MILAN_TOOLS_ROOT -RepoRoot $env:MILAN_REPO_ROOT
foreach ($name in $paths.Keys) {
    $path = $paths[$name]
    if ($name -ne 'UV_PROJECT_ENVIRONMENT') { $null = Resolve-MilanDriveDPath $path -CreateDirectory }
    [Environment]::SetEnvironmentVariable($name, $path, 'Process')
}
$env:MILAN_REQUIRE_DRIVE_D = '1'
$env:MILAN_DRIVE_D_PROFILE = '1'
$env:PIP_REQUIRE_VIRTUALENV = '1'
$env:JAVA_HOME = Resolve-MilanDriveDPath $(if ($env:JAVA_HOME -match '^D:\\') { $env:JAVA_HOME } else { 'D:\JDK 21' })
$env:JAVA_TOOL_OPTIONS = "-Djava.io.tmpdir=$env:TEMP"
$mavenRepository = Resolve-MilanDriveDPath (Join-Path $resolvedRoot 'maven-repository') -CreateDirectory
$env:MAVEN_OPTS = "-Dmaven.repo.local=$mavenRepository"
$env:NDK_HOME = Resolve-MilanDriveDPath "$env:ANDROID_HOME\ndk\28.1.13356709"
$null = Resolve-MilanDriveDPath "$env:MILAN_PROFILE_ROOT\storage" -CreateDirectory
$null = Resolve-MilanDriveDPath "$resolvedRoot\artifacts" -CreateDirectory
$toolchain = Resolve-MilanDriveDPath "$env:RUSTUP_HOME\toolchains\stable-x86_64-pc-windows-msvc\bin"
$node = Resolve-MilanDriveDPath 'D:\Node'
$preferred = @("$env:CARGO_HOME\bin", $toolchain, "$env:JAVA_HOME\bin", $node)
$env:Path = ($preferred + @($env:Path.Split(';') | Where-Object { $_ -and $_ -notin $preferred })) -join ';'
foreach ($name in 'node.exe','npm.cmd','cargo.exe','rustc.exe','rustup.exe','java.exe') {
    $command = Get-Command $name -CommandType Application -ErrorAction Stop | Select-Object -First 1
    $null = Resolve-MilanDriveDPath $command.Source
}
$space = Assert-MilanDevGuard
Set-Location -LiteralPath $env:MILAN_REPO_ROOT
Write-Host "Milan development on D: $resolvedRoot"
Write-Host "Available bytes C=$($space.FreeC) D=$($space.FreeD)"

if ($ResolveOnly) { return }
