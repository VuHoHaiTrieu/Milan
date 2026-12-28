[CmdletBinding()]
param(
    [switch]$Worker,
    [string]$Artifact,
    [string]$Request
)

$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\MilanDriveGuard.ps1"

if ($Worker) {
    $Request = Resolve-MilanDriveDPath $Request
    $out = Split-Path -Parent $Request
    $settings = Get-Content -LiteralPath $Request -Raw | ConvertFrom-Json
    $env:TEMP = Resolve-MilanDriveDPath 'D:\MilanTools\temp' -CreateDirectory
    $env:TMP = $env:TEMP
    $identity = [Security.Principal.WindowsIdentity]::GetCurrent()
    $principal = [Security.Principal.WindowsPrincipal]::new($identity)
    $admin = $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
    $integrity = [regex]::Match((& whoami.exe /groups /fo csv /nh | Out-String), 'S-1-16-(\d+)').Groups[1].Value
    $launch = [ordered]@{ Source = $settings.Source; RunnerAdministrator = $settings.RunnerAdministrator; Integrity = $integrity; Administrator = $admin; Session = (Get-Process -Id $PID).SessionId; Status = 'checking' }
    $proof = Join-Path $out 'runtime-launch.json'
    try {
        if (!$integrity -or $admin -or [int]$integrity -ge 12288 -or $launch.Session -eq 0) {
            throw 'Hosted runtime requires a standard-user desktop session.'
        }
        $program = Resolve-MilanDriveDPath (Join-Path $out 'node.exe')
        $image = Resolve-MilanDriveDPath $settings.Executable
        $lab = Resolve-MilanDriveDPath (Join-Path $PSScriptRoot 'Test-MilanAILab.mjs')
        if ($settings.Source -notmatch '^[a-f0-9]{40}$' -or $settings.Sha256 -notmatch '^[a-f0-9]{64}$') {
            throw 'Windows runtime provenance is invalid.'
        }
        if ((Get-FileHash -LiteralPath $image).Hash -ne $settings.Sha256) { throw 'Windows executable hash mismatch.' }
        if ((Get-FileHash -LiteralPath $program).Hash -ne $settings.NodeSha256) { throw 'Node executable hash mismatch.' }
        $argsForLab = '"{0}" "{1}" "{2}" {3} {4} 9684 --windows-identity' -f $lab, $image, $out, $settings.Source, $settings.Sha256
        $test = Start-Process -FilePath $program -ArgumentList $argsForLab -WorkingDirectory $out -WindowStyle Hidden -Wait -PassThru `
            -RedirectStandardOutput (Join-Path $out 'runtime-stdout.log') -RedirectStandardError (Join-Path $out 'runtime-stderr.log')
        $launch.ExitCode = $test.ExitCode
        $launch.Status = if ($test.ExitCode -eq 0) { 'verified' } else { 'testFailed' }
    } catch {
        $launch.Status = 'launchBlocked'
        $launch.Error = $_.Exception.Message
    }
    $launch | ConvertTo-Json -Depth 3 | Set-Content -LiteralPath "$proof.tmp" -Encoding UTF8
    Move-Item -LiteralPath "$proof.tmp" -Destination $proof
    return
}

if ($env:GITHUB_ACTIONS -ne 'true' -or $env:MILAN_RUNTIME_VM -ne 'github-hosted' -or
    (git rev-parse HEAD) -ne $env:GITHUB_SHA) {
    throw 'The runtime check requires the dedicated GitHub-hosted job and exact source.'
}
$package = Resolve-MilanDriveDPath $Artifact
$out = Resolve-MilanDriveDPath 'D:\MilanTools\windows-identity' -CreateDirectory
$proof = Join-Path $out 'runtime-launch.json'
if (Test-Path -LiteralPath $proof) { throw 'Expected a fresh runtime evidence directory.' }
$manifest = Get-Content -LiteralPath (Join-Path $package 'windows-packages.json') -Raw | ConvertFrom-Json
if ($manifest.sourceSha -ne $env:GITHUB_SHA) { throw 'Artifact revision mismatch.' }
$entry = $manifest.files | Where-Object name -eq 'milan.exe'
$node = (Get-Command node.exe -CommandType Application | Select-Object -First 1).Source
$stagedNode = Join-Path $out 'node.exe'
[IO.File]::Copy($node, $stagedNode)
$nodeHash = (Get-FileHash -LiteralPath $node).Hash
$identity = [Security.Principal.WindowsIdentity]::GetCurrent()
$who = [Security.Principal.WindowsPrincipal]::new($identity)
$runnerAdmin = $who.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
$requestFile = Join-Path $out 'request.json'
[ordered]@{ Source = $manifest.sourceSha; Sha256 = $entry.sha256; Executable = Join-Path $package 'milan.exe'; NodeSha256 = $nodeHash; RunnerAdministrator = $runnerAdmin } |
    ConvertTo-Json | Set-Content -LiteralPath $requestFile -Encoding UTF8

if (!$runnerAdmin) {
    & $PSCommandPath -Worker -Request $requestFile
} else {
    $name = 'MilanFixture-' + [guid]::NewGuid().ToString('N')
    $powerShell = Join-Path ([Environment]::SystemDirectory) 'WindowsPowerShell\v1.0\powershell.exe'
    $argsForWorker = '-NoProfile -NonInteractive -File "{0}" -Worker -Request "{1}"' -f $PSCommandPath,$requestFile
    $action = New-ScheduledTaskAction -Execute $powerShell -Argument $argsForWorker -WorkingDirectory $out
    $principal = New-ScheduledTaskPrincipal -UserId $identity.Name -LogonType Interactive -RunLevel Limited
    $settings = New-ScheduledTaskSettingsSet -ExecutionTimeLimit ([TimeSpan]::FromMinutes(4))
    $null = Register-ScheduledTask -TaskName $name -Action $action -Principal $principal -Settings $settings
    try {
        Start-ScheduledTask -TaskName $name
        $deadline = [DateTime]::UtcNow.AddMinutes(3)
        while (!(Test-Path -LiteralPath $proof) -and [DateTime]::UtcNow -lt $deadline) {
            Start-Sleep -Seconds 2
        }
        if (!(Test-Path -LiteralPath $proof)) {
            $details = Get-ScheduledTaskInfo -TaskName $name
            throw "The standard-user worker did not finish. Task Scheduler result $($details.LastTaskResult)."
        }
    } finally {
        Stop-ScheduledTask -TaskName $name -ErrorAction SilentlyContinue
        Unregister-ScheduledTask -TaskName $name -Confirm:$false
    }
}

$launch = Get-Content -LiteralPath $proof -Raw | ConvertFrom-Json
$launch | ConvertTo-Json -Depth 3
if ($launch.Status -ne 'verified') {
    $stderr = Join-Path $out 'runtime-stderr.log'
    if (Test-Path -LiteralPath $stderr) { Get-Content -LiteralPath $stderr -Tail 15 }
    throw 'Packaged Milan runtime verification did not pass.'
}
