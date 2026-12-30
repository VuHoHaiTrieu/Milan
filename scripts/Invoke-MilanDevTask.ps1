[CmdletBinding()]
param(
    [Parameter(Mandatory)]
    [ValidateSet('FrontendBuild','FrontendTest','FrontendLint','RustCheck','RustTest','RustClippy','WindowsDev','WindowsDebug','WindowsPackage','AndroidBuild','BrowserFixture','Lab')]
    [string]$Task,
    [string]$Executable,
    [string]$Artifact,
    [string]$Source,
    [string]$Sha256,
    [ValidateRange(1024,65535)][int]$Port = 9773,
    [ValidateSet('--desktop-goal','--desktop-editor-manual','--native-ui-manual','--ocr-regions','--windows-identity','--computer-agent','--pdf-page')]
    [string]$Suite
)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\Use-MilanDevEnvironment.ps1"
$repo = $env:MILAN_REPO_ROOT
$reserve = Get-MilanDevTaskReserve $Task
$runs = Resolve-MilanDriveDPath "$env:MILAN_TOOLS_ROOT\artifacts\drive-guard" -CreateDirectory
$runDir = Resolve-MilanDriveDPath (Join-Path $runs ("{0}-{1}-{2}" -f (Get-Date -Format 'yyyyMMdd-HHmmss'), $Task, $PID)) -CreateDirectory
$receiptFile = Join-Path $runDir 'receipt.json'
try {
    $space = Assert-MilanDevGuard -ReserveD $reserve.MinimumD -ReserveC $reserve.MinimumC
} catch {
    [ordered]@{ Task = $Task; Before = Get-MilanDriveSpace; Reserve = $reserve; Guard = 'preflightRejected'; Error = $_.Exception.Message } |
        ConvertTo-Json -Depth 4 | Set-Content -LiteralPath $receiptFile -Encoding UTF8
    Write-Host "Drive guard receipt: $receiptFile"
    throw
}
$inputs = @()
$npm = Resolve-MilanDriveDPath 'D:\Node\node_modules\npm\bin\npm-cli.js'
$tauri = if ($Task -in 'WindowsDev','WindowsDebug','WindowsPackage','AndroidBuild') {
    Resolve-MilanDriveDPath (Join-Path $repo 'node_modules\@tauri-apps\cli\tauri.js')
}
$program = (Get-Command node.exe -CommandType Application | Select-Object -First 1).Source
$argsForTask = switch ($Task) {
    'FrontendBuild' { $npm, 'run', 'build' }
    'FrontendTest' { $npm, 'test' }
    'FrontendLint' { $npm, 'run', 'lint' }
    'WindowsDev' { $tauri, 'dev' }
    'WindowsDebug' { $tauri, 'build', '--debug', '--no-bundle', '--ci' }
    'WindowsPackage' {
        $tauri, 'build', '--bundles', 'msi,nsis', '--ci', '--no-sign'
    }
    'AndroidBuild' {
        # Prevent reuse of a Gradle daemon outside the task's private job.
        $env:GRADLE_OPTS = '-Dorg.gradle.daemon=false'
        $local = Join-Path $repo 'src-tauri\gen\android\local.properties'
        if (Get-Item -LiteralPath $local -Force -ErrorAction SilentlyContinue) {
            $local = Resolve-MilanDriveDPath $local
            foreach ($line in Get-Content -LiteralPath $local) {
                if ($line -match '^\s*(?:[#!].*)?$') { continue }
                if ($line -notmatch '^\s*(sdk|ndk|cmake)\.dir\s*=\s*(.+?)\s*$') {
                    throw 'Android local.properties contains an unverified option.'
                }
                $kind = $Matches[1]
                $resolved = Resolve-MilanDriveDPath ($Matches[2].Replace('\\','\').Replace('\:',':'))
                if (($kind -eq 'sdk' -and $resolved -ne $env:ANDROID_HOME) -or ($kind -eq 'ndk' -and $resolved -ne $env:NDK_HOME)) {
                    throw 'Android local.properties disagrees with the guarded SDK or NDK.'
                }
            }
        }
        $tauri, 'android', 'build', '--target', 'aarch64', '--split-per-abi', '--apk', '--ci'
    }
    'BrowserFixture' {
        $destination = Resolve-MilanDriveDPath $Artifact -CreateDirectory
        $fixture = Resolve-MilanDriveDPath (Join-Path $PSScriptRoot 'Test-MilanBrowserFixture.mjs')
        $inputs = @($fixture, $destination)
        $fixture, $destination
    }
    'Lab' {
        if ($Source -notmatch '^[0-9a-f]{40}$' -or $Sha256 -notmatch '^[0-9a-f]{64}$' -or !$Suite) {
            throw 'The Lab requires an exact source SHA, executable digest and suite.'
        }
        $image = Resolve-MilanDriveDPath $Executable
        $destination = Resolve-MilanDriveDPath $Artifact -CreateDirectory
        if ([IO.Path]::GetFileName($image) -ne 'milan.exe') { throw 'The Lab requires a Milan executable.' }
        $fixture = Resolve-MilanDriveDPath (Join-Path $PSScriptRoot 'Test-MilanAILab.mjs')
        $inputs = @($fixture, $image, $destination)
        $fixture, $image, $destination, $Source, $Sha256, [string]$Port, $Suite
    }
    default {
        $program = (Get-Command cargo.exe -CommandType Application | Select-Object -First 1).Source
        $inputs = @(Resolve-MilanDriveDPath (Join-Path $repo 'src-tauri\Cargo.toml'))
        $command = switch ($Task) { 'RustCheck' {'check'} 'RustTest' {'test'} 'RustClippy' {'clippy'} }
        $command, '--manifest-path', 'src-tauri/Cargo.toml', '--locked', '--offline'
        if ($Task -eq 'RustClippy') { '--all-targets', '--all-features', '--', '-D', 'warnings' }
    }
}

$program = Resolve-MilanDriveDPath $program
if ($tauri) { $inputs += $tauri }
if ($Task -in 'FrontendBuild','FrontendTest','FrontendLint') { $inputs += $npm }

# Paths can contain spaces. These arguments come from the task registry or validated inputs.
$commandLine = ($argsForTask | ForEach-Object {
    if ($_ -match '"|[\r\n]') { throw 'Invalid command argument.' }
    if ($_ -match '\s') { '"' + ($_.TrimEnd('\')) + '"' } else { $_ }
}) -join ' '
$tracked = Get-MilanWritablePaths -ToolsRoot $env:MILAN_TOOLS_ROOT -RepoRoot $repo
$stdout = Join-Path $runDir 'stdout.log'
$stderr = Join-Path $runDir 'stderr.log'
$sourceSha = & git -C $repo rev-parse HEAD
if ($LASTEXITCODE -ne 0) { throw 'Could not identify the tested source.' }
$workspace = @(& git -C $repo status --porcelain)
if ($LASTEXITCODE -ne 0) { throw 'Could not identify working tree changes.' }
$receipt = [ordered]@{ Task = $Task; Source = $sourceSha; WorkingTree = $workspace; Program = $program; Arguments = @($argsForTask); Before = $space; Reserve = $reserve; WritablePaths = $tracked; Guard = 'starting' }
$receipt | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath $receiptFile -Encoding UTF8
Write-Host "Drive guard receipt: $receiptFile"

$minimumC = $space.FreeC
$minimumD = $space.FreeD
$firstPressure = $null
$stopReason = $null
$job = $null
$exitCode = $null
$runError = $null
$started = $false
$child = [Diagnostics.Process]::new()
$outFile = $null
$errFile = $null
try {
    $jobSource = Resolve-MilanDriveDPath (Join-Path $PSScriptRoot 'MilanDevJob.cs')
    if (!('MilanDevJob' -as [type])) { Add-Type -Path $jobSource }
    $job = [MilanDevJob]::new()
    $child.StartInfo = New-MilanDevWorkerStartInfo
    $outFile = [IO.File]::Open($stdout, 'CreateNew', 'Write', 'Read')
    $errFile = [IO.File]::Open($stderr, 'CreateNew', 'Write', 'Read')
    if (!$child.Start()) { throw 'Milan task process did not start.' }
    $started = $true
    $job.Attach($child)
    $exportOut = $child.StandardOutput.BaseStream.CopyToAsync($outFile)
    $exportErr = $child.StandardError.BaseStream.CopyToAsync($errFile)
    $null = Assert-MilanDevGuard -ReserveD $reserve.MinimumD -ReserveC $reserve.MinimumC
    $payload = [ordered]@{ Program = $program; Arguments = $commandLine; Inputs = $inputs; MinimumC = $reserve.MinimumC; MinimumD = $reserve.MinimumD }
    $json = $payload | ConvertTo-Json -Compress
    $child.StandardInput.WriteLine([Convert]::ToBase64String([Text.Encoding]::UTF8.GetBytes($json)))
    $child.StandardInput.Close()
    $receipt.Guard = 'running'
    $receipt.WorkerPid = $child.Id
    $receipt | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath $receiptFile -Encoding UTF8

    $pathCheck = [Diagnostics.Stopwatch]::StartNew()
    while ($job.ActiveProcesses -gt 0) {
        $sample = Get-MilanDriveSpace
        $minimumC = [math]::Min($minimumC, $sample.FreeC)
        $minimumD = [math]::Min($minimumD, $sample.FreeD)
        $stopReason = Get-MilanDrivePressure $sample $reserve
        if (!$firstPressure -and ($space.FreeC - $minimumC -ge 128MB -or $stopReason)) {
            $firstPressure = $sample
            $receipt.FirstPressure = $firstPressure
            $receipt.Guard = 'pressureWhileRunning'
            $receipt | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath $receiptFile -Encoding UTF8
        }
        if ($stopReason) {
            $receipt.CancellationSample = $sample
            $job.Dispose()
            $job = $null
            Write-Warning 'Drive reserve fell below the task threshold. Milan stopped its private Windows job.'
            break
        }
        if ($pathCheck.ElapsedMilliseconds -ge 5000) {
            $null = Assert-MilanDevGuard
            foreach ($path in $inputs) { $null = Resolve-MilanDriveDPath $path }
            $pathCheck.Restart()
        }
        Start-Sleep -Milliseconds 500
    }
    if (!$child.WaitForExit(10000)) { throw 'Milan worker did not exit after the job closed.' }
    if (![Threading.Tasks.Task]::WaitAll(@($exportOut, $exportErr), 10000)) { throw 'Milan task logs did not close.' }
    $exitCode = $child.ExitCode
} catch {
    $runError = $_.Exception.Message
} finally {
    if ($job) { $job.Dispose() }
    if ($started) { $child.StandardInput.Dispose() }
    $child.Dispose()
    if ($outFile) { $outFile.Dispose() }
    if ($errFile) { $errFile.Dispose() }
}
$after = Get-MilanDriveSpace
$receipt.After = $after
$receipt.MinimumC = [math]::Min($minimumC, $after.FreeC)
$receipt.MinimumD = [math]::Min($minimumD, $after.FreeD)
$receipt.ExitCode = $exitCode
$pressure = $firstPressure -or $space.FreeC - $receipt.MinimumC -ge 128MB -or (Get-MilanDrivePressure $after $reserve)
$unexpectedBundle = $Task -eq 'WindowsDebug' -and [bool](Select-String -LiteralPath $stderr -SimpleMatch 'Finished' | Where-Object Line -Match '\bbundles? at:')
$receipt.Guard = if ($stopReason) { 'cancelledForReserve' } elseif ($runError) { 'guardError' } elseif ($unexpectedBundle) { 'unexpectedBundle' } elseif ($pressure) { 'pressureNeedsReview' } else { 'withinReserve' }
if ($stopReason) { $receipt.CancellationReason = $stopReason }
if ($runError) { $receipt.Error = $runError }
$receipt | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath $receiptFile -Encoding UTF8
if ($stopReason) { exit 73 }
if ($runError) { throw $runError }
if ($exitCode -ne 0) { Get-Content -LiteralPath $stderr -Tail 25; exit $exitCode }
if ($pressure -or $unexpectedBundle) { exit 73 }
Write-Host "Drive guard complete. Free bytes C=$($after.FreeC) D=$($after.FreeD)"
