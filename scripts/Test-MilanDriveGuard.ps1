$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\Use-MilanDevEnvironment.ps1"

function Assert-Rejected([scriptblock]$Check, [string]$Expected) {
    try { & $Check | Out-Null } catch {
        if ($_.Exception.Message -notlike "*$Expected*") { throw }
        return
    }
    throw "Expected drive guard rejection: $Expected"
}

foreach ($name in 'TEMP','NPM_CONFIG_CACHE','CARGO_TARGET_DIR','ANDROID_HOME','HF_HOME','WEBVIEW2_USER_DATA_FOLDER') {
    $saved = [Environment]::GetEnvironmentVariable($name, 'Process')
    try {
        [Environment]::SetEnvironmentVariable($name, 'C:\Windows\Temp', 'Process')
        Assert-Rejected { Assert-MilanDevGuard } "rejected $name"
    } finally { [Environment]::SetEnvironmentVariable($name, $saved, 'Process') }
}
Assert-Rejected { Assert-MilanDevGuard -ReserveD ([long]::MaxValue) } 'available on D'
Assert-Rejected { Assert-MilanDevGuard -ReserveC ([long]::MaxValue) } 'available on C'
Assert-Rejected { Resolve-MilanDriveDPath 'D:relative' } 'absolute path'
try {
    $env:TAURI_CONFIG = '{"bundle":{"useLocalToolsDir":false}}'
    Assert-Rejected { Assert-MilanDevGuard } 'TAURI_CONFIG'
} finally { $env:TAURI_CONFIG = $null }

$testRoot = Resolve-MilanDriveDPath (Join-Path $env:TEMP ('milan-drive-guard-' + [guid]::NewGuid().ToString('N'))) -CreateDirectory
$target = Resolve-MilanDriveDPath (Join-Path $testRoot 'target') -CreateDirectory
$link = Join-Path $testRoot 'junction'
New-Item -ItemType Junction -Path $link -Target $target | Out-Null
Assert-Rejected { Resolve-MilanDriveDPath $link } 'Redirected Milan path'

$npm = Join-Path 'D:\Node' 'node_modules\npm\bin\npm-cli.js'
$cache = & node.exe $npm config get cache
if ($LASTEXITCODE -ne 0 -or $cache -ne $env:NPM_CONFIG_CACHE) { throw 'npm did not use its configured cache.' }
$prefix = & node.exe $npm config get prefix
if ($LASTEXITCODE -ne 0 -or $prefix -ne $env:NPM_CONFIG_PREFIX) { throw 'npm did not use its configured prefix.' }
$metadata = & cargo.exe metadata --no-deps --offline --locked --format-version 1 --manifest-path src-tauri/Cargo.toml | ConvertFrom-Json
if ($LASTEXITCODE -ne 0 -or $metadata.target_directory -ne $env:CARGO_TARGET_DIR) { throw 'Cargo did not use its configured target.' }
$childProbe = @'
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const tmp = os.tmpdir();
if (!/^D:\\/.test(tmp)) process.exit(1);
const name = path.join(fs.mkdtempSync(path.join(tmp, 'milan-node-probe-')), 'proof.txt');
fs.writeFileSync(name, 'Milan child inherited TEMP on D', { flag: 'wx' });
console.log(name);
'@
$file = & node.exe -e $childProbe
if ($LASTEXITCODE -ne 0 -or !(Test-Path -LiteralPath $file -PathType Leaf)) { throw 'Child temporary write did not complete.' }
$file = Resolve-MilanDriveDPath $file
[pscustomobject]@{
    Rejected = @('C temp, npm, Cargo, Android, model, WebView paths','C and D reserve failures','drive-relative path','junction','Tauri config override')
    NpmCache = $cache; NpmPrefix = $prefix; CargoTarget = $metadata.target_directory; ChildFile = $file; Space = Get-MilanDriveSpace
} | ConvertTo-Json -Depth 3
