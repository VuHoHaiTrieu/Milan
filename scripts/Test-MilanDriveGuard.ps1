$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\Use-MilanDevEnvironment.ps1"

function Assert-Rejected([scriptblock]$Check, [string]$Expected) {
    try { & $Check | Out-Null } catch {
        if ($_.Exception.Message -notlike "*$Expected*") { throw }
        return
    }
    throw "Expected drive guard rejection: $Expected"
}

foreach ($name in 'TEMP','NPM_CONFIG_CACHE','NPM_CONFIG_LOGS_DIR','CARGO_TARGET_DIR','ANDROID_HOME','HF_HOME','WEBVIEW2_USER_DATA_FOLDER') {
    $saved = [Environment]::GetEnvironmentVariable($name, 'Process')
    try {
        [Environment]::SetEnvironmentVariable($name, 'C:\Windows\Temp', 'Process')
        Assert-Rejected { Assert-MilanDevGuard } "rejected $name"
    } finally { [Environment]::SetEnvironmentVariable($name, $saved, 'Process') }
}
Assert-Rejected { Assert-MilanDevGuard -ReserveD ([long]::MaxValue) } 'available on D'
Assert-Rejected { Assert-MilanDevGuard -ReserveC ([long]::MaxValue) } 'available on C'
Assert-Rejected { Resolve-MilanDriveDPath 'D:relative' } 'absolute path'
$light = Get-MilanDevTaskReserve FrontendLint
$heavy = Get-MilanDevTaskReserve WindowsDebug
$package = Get-MilanDevTaskReserve WindowsPackage
if ((Get-MilanDrivePressure @{ FreeC = (2GB - 1); FreeD = 12GB } $light) -ne 'CReserve' -or
    (Get-MilanDrivePressure @{ FreeC = 2GB; FreeD = 12GB } $light) -or
    (Get-MilanDrivePressure @{ FreeC = (5GB - 1); FreeD = 12GB } $heavy) -ne 'CReserve' -or
    (Get-MilanDrivePressure @{ FreeC = 5GB; FreeD = 5GB } $heavy) -or
    (Get-MilanDrivePressure @{ FreeC = 5GB; FreeD = (10GB - 1) } $package) -ne 'DReserve') {
    throw 'Unexpected task reserve policy.'
}
try {
    $env:TAURI_CONFIG = '{"bundle":{"useLocalToolsDir":false}}'
    Assert-Rejected { Assert-MilanDevGuard } 'TAURI_CONFIG'
} finally { $env:TAURI_CONFIG = $null }

$testRoot = Resolve-MilanDriveDPath (Join-Path $env:TEMP ('milan-drive-guard-' + [guid]::NewGuid().ToString('N'))) -CreateDirectory
$target = Resolve-MilanDriveDPath (Join-Path $testRoot 'target') -CreateDirectory
$link = Join-Path $testRoot 'junction'
New-Item -ItemType Junction -Path $link -Target $target | Out-Null
Assert-Rejected { Resolve-MilanDriveDPath $link } 'Redirected Milan path'
$systemLink = Join-Path $testRoot 'system-junction'
New-Item -ItemType Junction -Path $systemLink -Target ([Environment]::SystemDirectory) | Out-Null
Assert-Rejected { Resolve-MilanDriveDPath (Join-Path $systemLink 'notepad.exe') } 'Redirected Milan path'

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

# The fixture consumes no reserve on C. Inject a low-space sample after a real
# worker and its descendants have started inside an unnamed Windows job.
$jobSource = Resolve-MilanDriveDPath (Join-Path $PSScriptRoot 'MilanDevJob.cs')
if (!('MilanDevJob' -as [type])) { Add-Type -Path $jobSource }
$node = Resolve-MilanDriveDPath (Get-Command node.exe -CommandType Application | Select-Object -First 1).Source
$probe = Join-Path $testRoot 'job-probe.cjs'
@'
const { spawn } = require('node:child_process');
const child = spawn(process.execPath, ['-e', 'setInterval(() => {}, 1000)']);
child.on('spawn', () => {
  console.log(process.pid + ':' + child.pid);
  setInterval(() => {}, 1000);
});
'@ | Set-Content -LiteralPath $probe -Encoding ASCII
$payload = @{ Program = $node; Arguments = ('"{0}"' -f $probe); Inputs = @($probe); MinimumC = 0; MinimumD = 5GB } | ConvertTo-Json -Compress
$encoded = [Convert]::ToBase64String([Text.Encoding]::UTF8.GetBytes($payload))
$job = [MilanDevJob]::new()
$worker = [Diagnostics.Process]::new()
try {
    $worker.StartInfo = New-MilanDevWorkerStartInfo
    $null = $worker.Start()
    $line = $worker.StandardOutput.ReadLineAsync()
    $errors = $worker.StandardError.ReadToEndAsync()
    if ($line.Wait(100)) { throw 'Worker exited or produced output before job assignment.' }
    $job.Attach($worker)
    $worker.StandardInput.WriteLine($encoded)
    $worker.StandardInput.Close()
    if (!$line.Wait(12000) -or $line.Result -notmatch '^(\d+):(\d+)$') {
        if ($errors.IsCompleted) { throw "Worker failed to start the fixture: $($errors.Result)" }
        throw 'Worker did not report the fixture processes.'
    }
    $fixturePids = [int]$Matches[1], [int]$Matches[2]
    $fixtureProcesses = @(Get-Process -Id $fixturePids)
    if ($job.ActiveProcesses -lt 3 -or !$job.Contains($worker) -or @($fixtureProcesses | Where-Object { !$job.Contains($_) }).Count) {
        throw "The job did not contain the worker and both fixture processes ($($job.ActiveProcesses) active)."
    }
    if ((Get-MilanDrivePressure @{ FreeC = 1GB; FreeD = 8GB } $heavy) -ne 'CReserve') { throw 'The simulated pressure was missed.' }
    $job.Dispose()
    if (!$worker.WaitForExit(10000) -or !$errors.Wait(10000)) { throw 'The worker did not stop on job closure.' }
    foreach ($fixtureProcess in $fixtureProcesses) {
        if (!$fixtureProcess.WaitForExit(5000)) { throw 'A fixture descendant survived job closure.' }
        $fixtureProcess.Dispose()
    }
} finally {
    $worker.StandardInput.Dispose()
    $job.Dispose()
    $worker.Dispose()
}
[pscustomobject]@{
    Rejected = @('C temp, npm, Cargo, Android, model, WebView paths','C and D reserve failures','drive-relative path','junction to D and C','Tauri config override')
    NpmCache = $cache; NpmPrefix = $prefix; CargoTarget = $metadata.target_directory; ChildFile = $file
    JobDescendantsStopped = $fixturePids.Count; Space = Get-MilanDriveSpace
} | ConvertTo-Json -Depth 3
