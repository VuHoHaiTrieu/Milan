[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'
$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$helper = Join-Path $repoRoot 'scripts\Use-MilanDevEnvironment.ps1'
$toolsRoot = 'D:\MilanTools'
$fixtureBase = Join-Path $toolsRoot 'temp'
if (-not (Test-Path -LiteralPath $fixtureBase -PathType Container)) { throw "Missing Milan temp directory: $fixtureBase" }
$fixtureBase = (Resolve-Path -LiteralPath $fixtureBase).Path
if (-not $fixtureBase.StartsWith('D:\MilanTools\', [StringComparison]::OrdinalIgnoreCase) -or
    ((Get-Item -LiteralPath $fixtureBase).Attributes -band [IO.FileAttributes]::ReparsePoint)) {
    throw "Unexpected launcher fixture directory: $fixtureBase"
}
$tempRoot = Join-Path $fixtureBase ('Milan launcher regression ' + [guid]::NewGuid().ToString('N'))
$configPath = Join-Path $tempRoot 'dev-environment.json'

if (-not (Test-Path -LiteralPath $helper -PathType Leaf)) { throw "Missing helper: $helper" }
New-Item -ItemType Directory -Path $tempRoot | Out-Null
try {
    $config = @{ toolsRoot = $toolsRoot } | ConvertTo-Json
    Set-Content -LiteralPath $configPath -Value $config -Encoding UTF8

    function Invoke-LauncherCase {
        param(
            [string]$Name,
            [string]$Body,
            [int]$ExpectedExitCode = 0
        )
        $command = @"
Set-Location -LiteralPath '$repoRoot'
$Body
"@
        $process = Start-Process -FilePath 'powershell.exe' -ArgumentList @('-NoProfile', '-Command', $command) -Wait -PassThru -NoNewWindow
        if ($process.ExitCode -ne $ExpectedExitCode) {
            throw "$Name failed with exit code $($process.ExitCode), expected $ExpectedExitCode"
        }
        Write-Host "PASS $Name"
    }

    Invoke-LauncherCase -Name 'missing environment discovers D drive' -Body ". '$helper' -ResolveOnly"
    Invoke-LauncherCase -Name 'explicit valid root' -Body "`$env:MILAN_TOOLS_ROOT='$toolsRoot'; . '$helper' -ResolveOnly"
    Invoke-LauncherCase -Name 'local config path with spaces' -Body ". '$helper' -ConfigPath '$configPath' -ResolveOnly"
    Invoke-LauncherCase -Name 'missing explicit config fails closed' -Body "try { . '$helper' -ConfigPath '$configPath.missing' -ResolveOnly; exit 1 } catch { Write-Host `$_.Exception.Message; exit 0 }"
    Invoke-LauncherCase -Name 'invalid explicit root fails closed' -Body "`$env:MILAN_TOOLS_ROOT='C:\missing-milan-tools'; try { . '$helper' -ResolveOnly; exit 1 } catch { Write-Host `$_.Exception.Message; exit 0 }"
    Invoke-LauncherCase -Name 'repeated resolution' -Body ". '$helper' -ResolveOnly; . '$helper' -ResolveOnly"
} finally {
    if (Test-Path -LiteralPath $configPath -PathType Leaf) {
        Remove-Item -LiteralPath $configPath -ErrorAction SilentlyContinue
    }
    if ((Test-Path -LiteralPath $tempRoot -PathType Container) -and
        @(Get-ChildItem -LiteralPath $tempRoot -Force).Count -eq 0) {
        Remove-Item -LiteralPath $tempRoot -ErrorAction SilentlyContinue
    }
}

Write-Host 'Milan launcher regression checks passed.' -ForegroundColor Green
