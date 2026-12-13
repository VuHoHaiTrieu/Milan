# Native Windows fixture checks only. No elevation; no user files or cleanup.
$ErrorActionPreference = 'Stop'
$milanRepo = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$env:CARGO_MANIFEST_DIR = Join-Path $milanRepo 'src-tauri'
. "$PSScriptRoot\Use-MilanDevEnvironment.ps1"
$fixtureRoot = if ($env:MILAN_FIXTURE_ROOT) { $env:MILAN_FIXTURE_ROOT } else { $env:TEMP }
if (-not (Test-Path -LiteralPath $fixtureRoot -PathType Container)) { throw "Fixture root does not exist: $fixtureRoot" }
$env:TEMP = $fixtureRoot
$env:TMP = $fixtureRoot
$fixture = Join-Path $fixtureRoot ('milan-junction-fixture-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path (Join-Path $fixture 'target') | Out-Null
New-Item -ItemType Junction -Path (Join-Path $fixture 'link') -Target (Join-Path $fixture 'target') | Out-Null
$env:MILAN_JUNCTION_FIXTURE = $fixture
$binary = Join-Path $fixture 'confinement-tests.exe'
& rustc --edition=2024 --test "$milanRepo\src-tauri\tests\windows_confinement.rs" -o $binary
if ($LASTEXITCODE -ne 0) { throw 'Fixture compilation failed' }
& $binary --ignored --exact junction_scope_and_child_are_rejected --nocapture
if ($LASTEXITCODE -ne 0) { throw 'Junction confinement test failed' }
& $binary --nocapture
if ($LASTEXITCODE -ne 0) { throw 'Confinement fixture tests failed; inspect privilege errors without elevation or skipping' }
Write-Output "Synthetic fixture retained at $fixture; no user data removed."
