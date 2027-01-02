[CmdletBinding()]
param(
    [switch]$Worker,
    [switch]$Direct,
    [switch]$Application,
    [string]$Artifact,
    [string]$Request,
    [string]$Profile,
    [int]$Port,
    [ValidateSet('windows-identity', 'workbook-reconciliation')][string]$Suite = 'windows-identity'
)

$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\MilanDriveGuard.ps1"
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:MILAN_RUNTIME_VM -ne 'github-hosted') {
    throw 'The runtime check requires the dedicated GitHub-hosted job.'
}
$packageSource = if ($env:MILAN_WINDOWS_PACKAGE_SOURCE) { $env:MILAN_WINDOWS_PACKAGE_SOURCE } else { $env:GITHUB_SHA }

if ($Application) {
    $out = Resolve-MilanDriveDPath $PSScriptRoot
    $Profile = Resolve-MilanDriveDPath $Profile
    if ($out -ne 'D:\MilanTools\windows-identity' -or $Port -ne 9684 -or
        $Profile -notmatch '^D:\\MilanTools\\temp\\milan-ai-lab-[a-zA-Z0-9]+$') {
        throw 'Invalid hosted application fixture scope.'
    }
    $settings = Get-Content -LiteralPath (Join-Path $out 'request.json') -Raw | ConvertFrom-Json
    $proof = [ordered]@{ Source = $settings.Source; Stage = 'verifyArtifact'; Status = 'checking' }
    try {
        if ($settings.Source -ne $packageSource -or $settings.HarnessSource -ne $env:GITHUB_SHA -or $settings.Source -notmatch '^[a-f0-9]{40}$') {
            throw 'Windows runtime provenance is invalid.'
        }
        $image = Resolve-MilanDriveDPath (Join-Path $out 'milan.exe')
        $helper = Resolve-MilanDriveDPath (Join-Path $out 'MilanHostedDesktop.dll')
        if ((Get-FileHash -LiteralPath $image).Hash -ne $settings.Sha256 -or
            (Get-FileHash -LiteralPath $helper).Hash -ne $settings.HelperSha256) {
            throw 'Hosted application fixture hash mismatch.'
        }
        [void][Reflection.Assembly]::LoadFrom($helper)
        $ready = Join-Path $out 'restricted-app-ready.json'
        $stop = Join-Path $out 'restricted-app-stop'
        if ((Test-Path -LiteralPath $ready) -or (Test-Path -LiteralPath $stop)) { throw 'Expected a fresh application session.' }
        $proof.Stage = 'launchAndObserve'
        $proof.ExitCode = '0x{0:X8}' -f [MilanHostedDesktop]::RunStandardUserApplication($image, $Profile, $ready, $stop, $Port)
        $proof.StopRequested = Test-Path -LiteralPath $stop
        $proof.Status = 'exited'
        if ($proof.ExitCode -ne '0x00000000') { exit 1 }
    } catch {
        $cause = $_.Exception.GetBaseException()
        $proof.Status = 'failed'
        $proof.Error = $cause.Message
        if ($cause -is [ComponentModel.Win32Exception]) { $proof.NativeErrorCode = $cause.NativeErrorCode }
        throw
    } finally {
        $proof | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath (Join-Path $out 'runtime-launch.json') -Encoding UTF8
    }
    return
}

if ($Worker) {
    $out = Resolve-MilanDriveDPath (Split-Path -Parent $Request)
    $proof = Join-Path $out 'runtime-launch.json'
    $launch = [ordered]@{ Session = (Get-Process -Id $PID).SessionId; Status = 'checking'; Stage = 'verifyFixture' }
    try {
        $Request = Resolve-MilanDriveDPath $Request
        $settings = Get-Content -LiteralPath $Request -Raw | ConvertFrom-Json
        if ($settings.Source -ne $packageSource -or $settings.HarnessSource -ne $env:GITHUB_SHA -or $settings.Source -notmatch '^[a-f0-9]{40}$') {
            throw 'Windows runtime provenance is invalid.'
        }
        $env:TEMP = Resolve-MilanDriveDPath 'D:\MilanTools\temp'
        $env:TMP = $env:TEMP
        $helper = Resolve-MilanDriveDPath (Join-Path $out 'MilanHostedDesktop.dll')
        if ((Get-FileHash -LiteralPath $helper).Hash -ne $settings.HelperSha256) { throw 'Hosted desktop helper hash mismatch.' }
        [void][Reflection.Assembly]::LoadFrom($helper)
        $identity = [Security.Principal.WindowsIdentity]::GetCurrent()
        $principal = [Security.Principal.WindowsPrincipal]::new($identity)
        $admin = $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
        $integrity = [MilanHostedDesktop]::CurrentIntegritySid()
        $launch.Source = $settings.Source
        $launch.RunnerAdministrator = $settings.RunnerAdministrator
        $launch.IntegritySid = $integrity
        $launch.Administrator = $admin
        $launch.WindowStation = [MilanHostedDesktop]::WindowStationName()
        $launch.Desktop = [MilanHostedDesktop]::ThreadDesktopName()
        if ($admin -or $integrity -ne 'S-1-16-8192' -or $launch.Session -eq 0 -or
            $launch.WindowStation -ne 'WinSta0' -or $launch.Desktop -ne 'Default') {
            throw 'Hosted runtime requires a standard-user desktop session.'
        }
        $launch.Stage = 'verifyExecutableHashes'
        $program = Resolve-MilanDriveDPath (Join-Path $out 'node.exe')
        $image = Resolve-MilanDriveDPath $settings.Executable
        $lab = Resolve-MilanDriveDPath (Join-Path $PSScriptRoot 'Test-MilanAILab.mjs')
        if ($settings.Sha256 -notmatch '^[a-f0-9]{64}$') {
            throw 'Windows runtime provenance is invalid.'
        }
        if ((Get-FileHash -LiteralPath $image).Hash -ne $settings.Sha256) { throw 'Windows executable hash mismatch.' }
        if ((Get-FileHash -LiteralPath $program).Hash -ne $settings.NodeSha256) { throw 'Node executable hash mismatch.' }
        $env:MILAN_REQUIRE_DRIVE_D = '1'
        $launch.Stage = 'runIdentityHarness'
        $stdout = Join-Path $out 'runtime-stdout.log'
        $stderr = Join-Path $out 'runtime-stderr.log'
        # The CI worker already has a restricted token and a bounded wait. Keep its console.
        & $program $lab $image $out $settings.Source $settings.Sha256 9684 --windows-identity > $stdout 2> $stderr
        $launch.ExitCode = $LASTEXITCODE
        $launch.Status = if ($LASTEXITCODE -eq 0) { 'verified' } else { 'testFailed' }
    } catch {
        $launch.Status = 'launchBlocked'
        $launch.Error = $_.Exception.Message
        $launch.ErrorType = $_.Exception.GetBaseException().GetType().Name
    }
    $launch | ConvertTo-Json -Depth 3 | Set-Content -LiteralPath "$proof.tmp" -Encoding UTF8
    Move-Item -LiteralPath "$proof.tmp" -Destination $proof
    return
}

if ((git rev-parse HEAD) -ne $env:GITHUB_SHA) {
    throw 'The runtime check requires the dedicated GitHub-hosted job and exact source.'
}
$package = Resolve-MilanDriveDPath $Artifact
$outPath = 'D:\MilanTools\windows-identity'
if (Get-Item -LiteralPath $outPath -Force -ErrorAction SilentlyContinue) { throw 'Expected a fresh runtime evidence directory.' }
$out = Resolve-MilanDriveDPath $outPath -CreateDirectory
$proof = Join-Path $out 'runtime-launch.json'
$temp = Resolve-MilanDriveDPath 'D:\MilanTools\temp' -CreateDirectory
$manifest = Get-Content -LiteralPath (Join-Path $package 'windows-packages.json') -Raw | ConvertFrom-Json
if ($manifest.sourceSha -ne $packageSource -or $packageSource -notmatch '^[a-f0-9]{40}$') { throw 'Artifact revision mismatch.' }
$entry = $manifest.files | Where-Object name -eq 'milan.exe'
$node = (Get-Command node.exe -CommandType Application | Select-Object -First 1).Source
$stagedNode = Join-Path $out 'node.exe'
[IO.File]::Copy($node, $stagedNode)
$nodeHash = (Get-FileHash -LiteralPath $node).Hash
$identity = [Security.Principal.WindowsIdentity]::GetCurrent()
$who = [Security.Principal.WindowsPrincipal]::new($identity)
$runnerAdmin = $who.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
$labData = Resolve-MilanDriveDPath (Join-Path $out 'ai-lab') -CreateDirectory
foreach ($name in 'MilanDriveGuard.ps1','Test-MilanAILab.mjs','Test-MilanHostedRuntime.ps1') {
    [IO.File]::Copy((Resolve-MilanDriveDPath (Join-Path $PSScriptRoot $name)), (Join-Path $out $name))
}
foreach ($name in 'cases.json','calculation-validation.json','workflow-validation.json','document-validation.json') {
    [IO.File]::Copy((Resolve-MilanDriveDPath (Join-Path $PSScriptRoot "ai-lab\$name")), (Join-Path $labData $name))
}
$stagedImage = Join-Path $out 'milan.exe'
[IO.File]::Copy((Resolve-MilanDriveDPath (Join-Path $package 'milan.exe')), $stagedImage)

$env:TEMP = $temp
$env:TMP = $env:TEMP
$source = Resolve-MilanDriveDPath (Join-Path $PSScriptRoot 'MilanHostedDesktop.cs')
$helper = Join-Path $out 'MilanHostedDesktop.dll'
Add-Type -Path $source -OutputAssembly $helper
[void][Reflection.Assembly]::LoadFrom($helper)
$requestFile = Join-Path $out 'request.json'
[ordered]@{ Source = $manifest.sourceSha; HarnessSource = $env:GITHUB_SHA; Sha256 = $entry.sha256; Executable = $stagedImage; NodeSha256 = $nodeHash;
    RunnerAdministrator = $runnerAdmin; HelperSha256 = (Get-FileHash -LiteralPath $helper).Hash } |
    ConvertTo-Json | Set-Content -LiteralPath $requestFile -Encoding UTF8

$workerScript = Join-Path $out 'Test-MilanHostedRuntime.ps1'
if ($Direct) {
    $lab = Join-Path $out 'Test-MilanAILab.mjs'
    $probe = Join-Path $out 'node-entry.cjs'
    @'
const { writeFileSync } = require("node:fs");
console.log("MILAN_RESTRICTED_NODE_STDOUT");
console.error("MILAN_RESTRICTED_NODE_STDERR");
writeFileSync("node-entered.txt", "entry reached\n", {flag: "wx"});
process.exitCode = 37;
'@ | Set-Content -LiteralPath $probe -Encoding Ascii
    $transport = [ordered]@{ Source = $manifest.sourceSha; Image = 'node.exe'; Mode = 'directRestricted'; ExpectedExit = 37 }
    try {
        $transport.ExitCode = [MilanHostedDesktop]::RunStandardUserWorker($stagedNode, ('"{0}"' -f $probe), $out)
    } catch {
        $cause = $_.Exception.GetBaseException()
        $transport.Error = $cause.Message
        if ($cause -is [ComponentModel.Win32Exception]) { $transport.NativeErrorCode = $cause.NativeErrorCode }
    } finally {
        $transport.Entered = Test-Path -LiteralPath (Join-Path $out 'node-entered.txt') -PathType Leaf
        $transport | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $out 'node-transport.json') -Encoding UTF8
    }
    $env:MILAN_HOSTED_RUNTIME_MODE = 'brokered'
    & $node $lab $stagedImage $out $manifest.sourceSha $entry.sha256 9684 "--$Suite"
    exit $LASTEXITCODE
}
if (!$runnerAdmin) {
    & $workerScript -Worker -Request $requestFile
} else {
    $powerShell = Join-Path ([Environment]::SystemDirectory) 'WindowsPowerShell\v1.0\powershell.exe'
    $argsForWorker = '-NoProfile -NonInteractive -File "{0}" -Worker -Request "{1}"' -f $workerScript,$requestFile
    $native = [ordered]@{ Source = $manifest.sourceSha; Launcher = 'restrictedToken'; CreateNoWindow = $false }
    try {
        $native.ExitCode = '0x{0:X8}' -f [MilanHostedDesktop]::RunStandardUserWorker($powerShell, $argsForWorker, $out)
    } catch {
        $native.Error = $_.Exception.GetBaseException().Message
        throw
    } finally {
        $native | ConvertTo-Json -Depth 3 | Set-Content -LiteralPath (Join-Path $out 'native-worker.json') -Encoding UTF8
    }
}
if (!(Test-Path -LiteralPath $proof -PathType Leaf)) { throw "The hosted worker did not record its token and result. Exit $($native.ExitCode)." }

$launch = Get-Content -LiteralPath $proof -Raw | ConvertFrom-Json
$launch | ConvertTo-Json -Depth 3
if ($launch.Status -ne 'verified') {
    $stderr = Join-Path $out 'runtime-stderr.log'
    if (Test-Path -LiteralPath $stderr) { Get-Content -LiteralPath $stderr -Tail 15 }
    throw 'Packaged Milan runtime verification did not pass.'
}
