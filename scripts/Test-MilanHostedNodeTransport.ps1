[CmdletBinding()]
param([switch]$Worker)

$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\MilanDriveGuard.ps1"
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:MILAN_RUNTIME_VM -ne 'github-hosted') {
    throw 'The transport probe requires a dedicated GitHub-hosted runner.'
}

$folder = 'D:\MilanTools\node-transport-probe'
if (!$Worker -and ((git rev-parse HEAD) -ne $env:GITHUB_SHA -or (Test-Path -LiteralPath $folder))) {
    throw 'The transport probe requires the checked-out source and a clean fixture directory.'
}
$folder = Resolve-MilanDriveDPath $folder -CreateDirectory
$env:TEMP = $folder
$env:TMP = $folder
$image = Join-Path $folder 'node.exe'
$source = Join-Path $folder 'entry.cjs'
$assembly = Join-Path $folder 'MilanHostedDesktop.dll'

function Set-NativeFailure($Entry, $Failure) {
    $cause = $Failure.Exception.GetBaseException()
    $Entry.Error = $cause.Message
    if ($cause -is [ComponentModel.Win32Exception]) { $Entry.NativeError = $cause.NativeErrorCode }
}

if ($Worker) {
    if ($PSScriptRoot -ne $folder) { throw 'The worker was not staged in the fixture directory.' }
    [void][Reflection.Assembly]::LoadFrom($assembly)
    $identity = [Security.Principal.WindowsPrincipal]::new([Security.Principal.WindowsIdentity]::GetCurrent())
    $record = [ordered]@{
        Source = $env:GITHUB_SHA; Integrity = [MilanHostedDesktop]::CurrentIntegritySid()
        Administrator = $identity.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
        Session = (Get-Process -Id $PID).SessionId
        Station = [MilanHostedDesktop]::WindowStationName(); Desktop = [MilanHostedDesktop]::ThreadDesktopName()
        NativeChild = [ordered]@{}; PowerShellChild = [ordered]@{}
        InheritedConsole = [ordered]@{}; ManagedPipes = [ordered]@{}
    }
    try {
        if ($record.Administrator -or $record.Integrity -ne 'S-1-16-8192' -or $record.Session -eq 0) {
            throw 'The nested probes require the existing restricted token.'
        }
        try {
            $record.NativeChild.Exit = [MilanHostedDesktop]::ProbeCurrentConsole($image, ('"{0}" native' -f $source), $folder)
        } catch { Set-NativeFailure $record.NativeChild $_ }
        try {
            $child = Start-Process -FilePath $image -WorkingDirectory $folder -ArgumentList ('"{0}" redirected' -f $source) `
                -RedirectStandardOutput (Join-Path $folder 'nested-stdout.log') `
                -RedirectStandardError (Join-Path $folder 'nested-stderr.log') -PassThru
            if (!$child.WaitForExit(10000)) { $child.Kill(); throw 'The nested probe exceeded its deadline.' }
            $record.PowerShellChild.Exit = $child.ExitCode
        } catch { Set-NativeFailure $record.PowerShellChild $_ }
        try {
            $child = Start-Process -FilePath $image -WorkingDirectory $folder -ArgumentList ('"{0}" inherited' -f $source) `
                -NoNewWindow -PassThru
            if (!$child.WaitForExit(10000)) { $child.Kill(); throw 'The inherited-console probe exceeded its deadline.' }
            $record.InheritedConsole.Exit = $child.ExitCode
        } catch { Set-NativeFailure $record.InheritedConsole $_ }
        try {
            $start = [Diagnostics.ProcessStartInfo]::new($image, ('"{0}" pipes' -f $source))
            $start.WorkingDirectory = $folder
            $start.UseShellExecute = $false
            $start.RedirectStandardOutput = $true
            $start.RedirectStandardError = $true
            $child = [Diagnostics.Process]::Start($start)
            $stdout = $child.StandardOutput.ReadToEndAsync()
            $stderr = $child.StandardError.ReadToEndAsync()
            if (!$child.WaitForExit(10000)) { $child.Kill(); throw 'The managed-pipe probe exceeded its deadline.' }
            if (!$stdout.Wait(2000) -or !$stderr.Wait(2000)) { throw 'The managed-pipe probe did not close its output.' }
            $record.ManagedPipes.Exit = $child.ExitCode
            $record.ManagedPipes.Stdout = $stdout.Result.Trim()
            $record.ManagedPipes.Stderr = $stderr.Result.Trim()
        } catch { Set-NativeFailure $record.ManagedPipes $_ }
        $record.NativeChild.Entered = Test-Path -LiteralPath (Join-Path $folder 'native.txt')
        $record.PowerShellChild.Entered = Test-Path -LiteralPath (Join-Path $folder 'redirected.txt')
        $record.InheritedConsole.Entered = Test-Path -LiteralPath (Join-Path $folder 'inherited.txt')
        $record.ManagedPipes.Entered = Test-Path -LiteralPath (Join-Path $folder 'pipes.txt')
    } finally {
        $record | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $folder 'nested-transport.json') -Encoding UTF8
    }
    return
}

$node = (Get-Command node.exe -CommandType Application | Select-Object -First 1).Source
[IO.File]::Copy($node, $image)
@'
const { writeFileSync } = require("node:fs");
const mode = process.argv[2];
if (!["parent", "native", "redirected", "inherited", "pipes"].includes(mode)) process.exit(42);
writeFileSync(`${mode}.txt`, "entry verified\n", {flag:"wx"});
console.log(`MILAN_TRANSPORT_STDOUT ${mode}`);
console.error(`MILAN_TRANSPORT_STDERR ${mode}`);
process.exitCode = 37;
'@ | Set-Content -LiteralPath $source -Encoding Ascii
Add-Type -Path (Join-Path $PSScriptRoot 'MilanHostedDesktop.cs') -OutputAssembly $assembly
[void][Reflection.Assembly]::LoadFrom($assembly)
foreach ($name in 'Test-MilanHostedNodeTransport.ps1', 'MilanDriveGuard.ps1') {
    [IO.File]::Copy((Join-Path $PSScriptRoot $name), (Join-Path $folder $name))
}
$control = [ordered]@{ Source = $env:GITHUB_SHA; NodeSha256 = (Get-FileHash -LiteralPath $image).Hash }
try {
    $control.ParentExit = [MilanHostedDesktop]::RunStandardUserWorker($image, ('"{0}" parent' -f $source), $folder)
    $control.ParentEntered = Test-Path -LiteralPath (Join-Path $folder 'parent.txt')
    if ($control.ParentExit -ne 37 -or !$control.ParentEntered) { throw 'Direct restricted process control did not reach its entry point.' }
    $shell = Join-Path ([Environment]::SystemDirectory) 'WindowsPowerShell\v1.0\powershell.exe'
    $script = Join-Path $folder 'Test-MilanHostedNodeTransport.ps1'
    $control.WorkerExit = [MilanHostedDesktop]::RunStandardUserWorker($shell, ('-NoProfile -NonInteractive -File "{0}" -Worker' -f $script), $folder)
    if (!(Test-Path -LiteralPath (Join-Path $folder 'nested-transport.json'))) { throw 'The nested transport worker did not write its receipt.' }
} finally {
    $control | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath (Join-Path $folder 'direct-transport.json') -Encoding UTF8
}
