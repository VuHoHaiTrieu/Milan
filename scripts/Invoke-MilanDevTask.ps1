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
    [ValidateSet('--desktop-goal','--native-ui-manual','--ocr-regions','--windows-identity','--computer-agent','--pdf-page')]
    [string]$Suite
)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\Use-MilanDevEnvironment.ps1"
$repo = $env:MILAN_REPO_ROOT
$npm = Resolve-MilanDriveDPath 'D:\Node\node_modules\npm\bin\npm-cli.js'
$tauri = if ($Task -in 'WindowsDev','WindowsDebug','WindowsPackage','AndroidBuild') {
    Resolve-MilanDriveDPath (Join-Path $repo 'node_modules\@tauri-apps\cli\tauri.js')
}
$program = (Get-Command node.exe -CommandType Application | Select-Object -First 1).Source
$reserveC = 64MB
$reserveD = 5GB
$argsForTask = switch ($Task) {
    'FrontendBuild' { $npm, 'run', 'build' }
    'FrontendTest' { $npm, 'test' }
    'FrontendLint' { $npm, 'run', 'lint' }
    'WindowsDev' { $tauri, 'dev' }
    'WindowsDebug' { $tauri, 'build', '--debug', '--no-bundle', '--ci' }
    'WindowsPackage' {
        $reserveC = 128MB
        $reserveD = 10GB
        $tauri, 'build', '--bundles', 'msi,nsis', '--ci', '--no-sign'
    }
    'AndroidBuild' {
        $reserveC = 128MB
        $reserveD = 10GB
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
        (Join-Path $PSScriptRoot 'Test-MilanBrowserFixture.mjs'), $destination
    }
    'Lab' {
        if ($Source -notmatch '^[0-9a-f]{40}$' -or $Sha256 -notmatch '^[0-9a-f]{64}$' -or !$Suite) {
            throw 'The Lab requires an exact source SHA, executable digest and suite.'
        }
        $image = Resolve-MilanDriveDPath $Executable
        $destination = Resolve-MilanDriveDPath $Artifact -CreateDirectory
        if ([IO.Path]::GetFileName($image) -ne 'milan.exe') { throw 'The Lab requires a Milan executable.' }
        (Join-Path $PSScriptRoot 'Test-MilanAILab.mjs'), $image, $destination, $Source, $Sha256, [string]$Port, $Suite
    }
    default {
        $program = (Get-Command cargo.exe -CommandType Application | Select-Object -First 1).Source
        $command = switch ($Task) { 'RustCheck' {'check'} 'RustTest' {'test'} 'RustClippy' {'clippy'} }
        $command, '--manifest-path', 'src-tauri/Cargo.toml', '--locked', '--offline'
        if ($Task -eq 'RustClippy') { '--all-targets', '--all-features', '--', '-D', 'warnings' }
    }
}

$program = Resolve-MilanDriveDPath $program
$space = Assert-MilanDevGuard -ReserveD $reserveD -ReserveC $reserveC
$runs = Resolve-MilanDriveDPath "$env:MILAN_TOOLS_ROOT\artifacts\drive-guard" -CreateDirectory
$runDir = Join-Path $runs ("{0}-{1}-{2}" -f (Get-Date -Format 'yyyyMMdd-HHmmss'), $Task, $PID)
New-Item -ItemType Directory -Path $runDir | Out-Null
$runDir = Resolve-MilanDriveDPath $runDir

# Paths can contain spaces. These arguments come from the task registry or validated inputs.
$commandLine = ($argsForTask | ForEach-Object {
    if ($_ -match '"|[\r\n]') { throw 'Invalid command argument.' }
    if ($_ -match '\s') { '"' + ($_.TrimEnd('\')) + '"' } else { $_ }
}) -join ' '
$tracked = Get-MilanWritablePaths -ToolsRoot $env:MILAN_TOOLS_ROOT -RepoRoot $repo
$stdout = Join-Path $runDir 'stdout.log'
$stderr = Join-Path $runDir 'stderr.log'
$receiptFile = Join-Path $runDir 'receipt.json'
$sourceSha = & git -C $repo rev-parse HEAD
if ($LASTEXITCODE -ne 0) { throw 'Could not identify the tested source.' }
$workspace = @(& git -C $repo status --porcelain)
if ($LASTEXITCODE -ne 0) { throw 'Could not identify working tree changes.' }
$receipt = [ordered]@{ Task = $Task; Source = $sourceSha; WorkingTree = $workspace; Program = $program; Arguments = @($argsForTask); Before = $space; WritablePaths = $tracked; Guard = 'running' }
$receipt | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath $receiptFile -Encoding UTF8
Write-Host "Drive guard receipt: $receiptFile"

$minimumC = $space.FreeC
$minimumD = $space.FreeD
$firstPressure = $null
$info = [Diagnostics.ProcessStartInfo]::new($program, $commandLine)
$info.WorkingDirectory = $repo
$info.UseShellExecute = $false
$info.CreateNoWindow = $true
$info.RedirectStandardOutput = $true
$info.RedirectStandardError = $true
$child = [Diagnostics.Process]::new()
$child.StartInfo = $info
$outFile = $null
$errFile = $null
try {
    $outFile = [IO.File]::Open($stdout, 'CreateNew', 'Write', 'Read')
    $errFile = [IO.File]::Open($stderr, 'CreateNew', 'Write', 'Read')
    if (!$child.Start()) { throw 'Milan task process did not start.' }
    $exportOut = $child.StandardOutput.BaseStream.CopyToAsync($outFile)
    $exportErr = $child.StandardError.BaseStream.CopyToAsync($errFile)
    while (!$child.WaitForExit(5000)) {
        $sample = Get-MilanDriveSpace
        $minimumC = [math]::Min($minimumC, $sample.FreeC)
        $minimumD = [math]::Min($minimumD, $sample.FreeD)
        if (!$firstPressure -and ($space.FreeC - $minimumC -ge 128MB -or $minimumC -lt $reserveC -or $minimumD -lt $reserveD)) {
            $firstPressure = $sample
            $receipt.FirstPressure = $firstPressure
            $receipt.Guard = 'pressureWhileRunning'
            $receipt | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath $receiptFile -Encoding UTF8
            Write-Warning 'Drive pressure observed. Current child is allowed to finish. Check the receipt before the next task.'
        }
    }
    $null = $exportOut.GetAwaiter().GetResult()
    $null = $exportErr.GetAwaiter().GetResult()
    $exitCode = $child.ExitCode
} finally {
    $child.Dispose()
    if ($outFile) { $outFile.Dispose() }
    if ($errFile) { $errFile.Dispose() }
}
$after = Get-MilanDriveSpace
$receipt.After = $after
$receipt.MinimumC = [math]::Min($minimumC, $after.FreeC)
$receipt.MinimumD = [math]::Min($minimumD, $after.FreeD)
$receipt.ExitCode = $exitCode
$pressure = $firstPressure -or $space.FreeC - $receipt.MinimumC -ge 128MB -or $receipt.MinimumC -lt $reserveC -or $receipt.MinimumD -lt $reserveD
$unexpectedBundle = $Task -eq 'WindowsDebug' -and [bool](Select-String -LiteralPath $stderr -SimpleMatch 'Finished' | Where-Object Line -Match '\bbundles? at:')
$receipt.Guard = if ($unexpectedBundle) { 'unexpectedBundle' } elseif ($pressure) { 'pressureNeedsReview' } else { 'withinReserve' }
$receipt | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath $receiptFile -Encoding UTF8
if ($exitCode -ne 0) { Get-Content -LiteralPath $stderr -Tail 25; exit $exitCode }
if ($pressure -or $unexpectedBundle) { exit 73 }
Write-Host "Drive guard complete. Free bytes C=$($after.FreeC) D=$($after.FreeD)"
