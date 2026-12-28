# The runner puts this waiting worker in its private job before sending the payload.
$ErrorActionPreference = 'Stop'
$request = [Console]::ReadLine()
if (!$request) { exit 74 }
$task = ConvertFrom-Json -InputObject ([Text.Encoding]::UTF8.GetString([Convert]::FromBase64String($request)))
. "$PSScriptRoot\MilanDriveGuard.ps1"

try {
    $null = Assert-MilanDevGuard -ReserveC $task.MinimumC -ReserveD $task.MinimumD
    foreach ($path in $task.Inputs) { $null = Resolve-MilanDriveDPath $path }
    $program = Resolve-MilanDriveDPath $task.Program
    $info = [Diagnostics.ProcessStartInfo]::new($program, [string]$task.Arguments)
    $info.WorkingDirectory = Resolve-MilanDriveDPath $env:MILAN_REPO_ROOT
    $info.UseShellExecute = $false
    $info.CreateNoWindow = $true
    $info.RedirectStandardOutput = $true
    $info.RedirectStandardError = $true
    $process = [Diagnostics.Process]::Start($info)
    try {
        $stdout = $process.StandardOutput.BaseStream.CopyToAsync([Console]::OpenStandardOutput())
        $stderr = $process.StandardError.BaseStream.CopyToAsync([Console]::OpenStandardError())
        $process.WaitForExit()
        $null = $stdout.GetAwaiter().GetResult()
        $null = $stderr.GetAwaiter().GetResult()
        exit $process.ExitCode
    } finally { $process.Dispose() }
} catch {
    [Console]::Error.WriteLine($_.Exception.Message)
    exit 74
}
