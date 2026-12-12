# Dot-source this file. Process-only: no registry or user/machine environment writes.
param([string]$MilanToolsRoot = $env:MILAN_TOOLS_ROOT)
if ([string]::IsNullOrWhiteSpace($MilanToolsRoot)) {
    throw 'Set MILAN_TOOLS_ROOT to the local Milan tools directory before dot-sourcing this helper.'
}
$launcher = Join-Path $MilanToolsRoot 'scripts\Enter-MilanDev.ps1'
if (-not (Test-Path -LiteralPath $launcher -PathType Leaf)) { throw "Missing Milan launcher: $launcher" }
. $launcher
