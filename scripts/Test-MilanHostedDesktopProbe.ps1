$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\MilanDriveGuard.ps1"

if ($env:GITHUB_ACTIONS -ne 'true' -or $env:MILAN_RUNTIME_VM -ne 'github-hosted' -or
    (git rev-parse HEAD) -ne $env:GITHUB_SHA) {
    throw 'The desktop probe requires the dedicated GitHub-hosted job and exact source.'
}

$out = Resolve-MilanDriveDPath 'D:\MilanTools\desktop-probe' -CreateDirectory
$env:TEMP = $out
$env:TMP = $out
$assembly = Join-Path $out 'MilanHostedDesktop.dll'
Add-Type -Path (Resolve-MilanDriveDPath (Join-Path $PSScriptRoot 'MilanHostedDesktop.cs')) -OutputAssembly $assembly
[void][Reflection.Assembly]::LoadFrom($assembly)

$worker = Join-Path $out 'worker.ps1'
@'
param([string]$Receipt, [string]$Assembly)
$ErrorActionPreference = 'Stop'
[ordered]@{ Entered = $true } | ConvertTo-Json | Set-Content -LiteralPath $Receipt -Encoding UTF8
[void][Reflection.Assembly]::LoadFrom($Assembly)
$principal = [Security.Principal.WindowsPrincipal]::new([Security.Principal.WindowsIdentity]::GetCurrent())
$integrity = [regex]::Match((& whoami.exe /groups /fo csv /nh | Out-String), 'S-1-16-(\d+)').Groups[1].Value
[ordered]@{
    Entered = $true
    Completed = $true
    Session = (Get-Process -Id $PID).SessionId
    WindowStation = [MilanHostedDesktop]::WindowStationName()
    Desktop = [MilanHostedDesktop]::ThreadDesktopName()
    Interactive = [Environment]::UserInteractive
    Administrator = $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
    Integrity = $integrity
    ProfileDirectoryExists = !!($env:USERPROFILE -and (Test-Path -LiteralPath $env:USERPROFILE -PathType Container))
    TempOnD = [IO.Path]::GetPathRoot($env:TEMP) -eq 'D:\'
} | ConvertTo-Json | Set-Content -LiteralPath $Receipt -Encoding UTF8
exit 23
'@ | Set-Content -LiteralPath $worker -Encoding UTF8

$shell = Join-Path ([Environment]::SystemDirectory) 'WindowsPowerShell\v1.0\powershell.exe'
$whoami = Join-Path ([Environment]::SystemDirectory) 'whoami.exe'
$caller = [Security.Principal.WindowsPrincipal]::new([Security.Principal.WindowsIdentity]::GetCurrent())
$notepad = Join-Path ([Environment]::SystemDirectory) 'notepad.exe'
$editor = if (Test-Path -LiteralPath $notepad -PathType Leaf) {
    $signature = Get-AuthenticodeSignature -LiteralPath $notepad
    $digest = (Get-FileHash -LiteralPath $notepad).Hash
    [ordered]@{
        FileVersion = (Get-Item -LiteralPath $notepad).VersionInfo.FileVersion
        ImageSha256 = $digest
        SignedByMicrosoft = $signature.Status -eq 'Valid' -and $signature.SignerCertificate.Subject -match 'O=Microsoft Corporation'
        ApprovedProfile = $digest -eq '468FFE129C395ABF6B21A09EFDF261910A95FB98AA982EAD73CAA7B2B684577E'
    }
}
$results = [Collections.Generic.List[object]]::new()
$tokenResults = [Collections.Generic.List[object]]::new()
$bootstrapResults = [Collections.Generic.List[object]]::new()
$report = [ordered]@{
    Source = $env:GITHUB_SHA
    Build = (Get-CimInstance Win32_OperatingSystem).BuildNumber
    WorkerVersion = (Get-Item -LiteralPath $shell).VersionInfo.FileVersion
    WorkerSha256 = (Get-FileHash -LiteralPath $shell).Hash
    ParentSession = (Get-Process -Id $PID).SessionId
    ParentWindowStation = [MilanHostedDesktop]::WindowStationName()
    ParentDesktop = [MilanHostedDesktop]::ThreadDesktopName()
    ParentInteractive = [Environment]::UserInteractive
    ParentAdministrator = $caller.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
    Editor = $editor
    DesktopProbes = $results
    TokenProbes = $tokenResults
    BootstrapProbes = $bootstrapResults
}

try {
    $control = Join-Path $out 'parent-control.json'
    & $shell -NoProfile -NonInteractive -File $worker -Receipt $control -Assembly $assembly
    $report.ParentControlExit = $LASTEXITCODE
    if (Test-Path -LiteralPath $control) {
        $report.ParentControl = Get-Content -LiteralPath $control -Raw | ConvertFrom-Json
    }
    if ($report.ParentControlExit -ne 23 -or !$report.ParentControl.Completed) { throw 'The parent worker control failed.' }

    foreach ($inheritDesktop in $false, $true) {
        foreach ($tokenEnvironment in $false, $true) {
            $prefix = 'desktop-{0}-environment-{1}' -f $inheritDesktop, $tokenEnvironment
            $receipt = Join-Path $out "$prefix.json"
            $argsForWorker = '-NoProfile -NonInteractive -File "{0}" -Receipt "{1}" -Assembly "{2}"' -f $worker, $receipt, $assembly
            $row = [ordered]@{ InheritDesktop = $inheritDesktop; TokenEnvironment = $tokenEnvironment }
            try {
                $row.PowerShellExit = '0x{0:X8}' -f [MilanHostedDesktop]::ProbeStandardUserProcess($shell, $argsForWorker, $out, $inheritDesktop, $tokenEnvironment)
            } catch { $row.PowerShellError = $_.Exception.GetBaseException().Message }
            try {
                $row.NativeExit = '0x{0:X8}' -f [MilanHostedDesktop]::ProbeStandardUserProcess($whoami, '/user', $out, $inheritDesktop, $tokenEnvironment)
            } catch { $row.NativeError = $_.Exception.GetBaseException().Message }
            if (Test-Path -LiteralPath $receipt) {
                $row.Worker = Get-Content -LiteralPath $receipt -Raw | ConvertFrom-Json
            }
            $results.Add($row)
        }
    }
    $variants = [ordered]@{
        OriginalPrimaryToken = -1
        DuplicateWithoutChanges = 0
        DisableAdministrators = 1
        StripPrivileges = 2
        MediumIntegrity = 4
        DisableAdministratorsAndStripPrivileges = 3
        DisableAdministratorsAndMediumIntegrity = 5
        StripPrivilegesAndMediumIntegrity = 6
        AllRestrictions = 7
    }
    foreach ($variant in $variants.Keys) {
        $row = [ordered]@{ Variant = $variant }
        try {
            $row.NativeExit = '0x{0:X8}' -f [MilanHostedDesktop]::ProbeTokenRestriction($whoami, $out, $variants[$variant])
        } catch { $row.NativeError = $_.Exception.GetBaseException().Message }
        $tokenResults.Add($row)
    }

    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    $vs = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
    if ($LASTEXITCODE -ne 0 -or !$vs) { throw 'The hosted C toolchain is unavailable.' }
    Import-Module (Join-Path $vs 'Common7\Tools\Microsoft.VisualStudio.DevShell.dll')
    Enter-VsDevShell -VsInstallPath $vs -SkipAutomaticLocation -DevCmdArguments '-arch=amd64 -host_arch=amd64'
    $env:TEMP = $out
    $env:TMP = $out
    $source = Join-Path $out 'bootstrap.c'
    $object = Join-Path $out 'bootstrap.obj'
    @'
#include <windows.h>
void MilanEntry(void) { ExitProcess(42); }
'@ | Set-Content -LiteralPath $source -Encoding Ascii
    & cl.exe /nologo /c /GS- /Zl "/Fo$object" $source
    if ($LASTEXITCODE -ne 0) { throw 'Compiling the bootstrap fixture failed.' }
    foreach ($subsystem in 'CONSOLE', 'WINDOWS') {
        $image = Join-Path $out "bootstrap-$subsystem.exe"
        & link.exe /nologo /NODEFAULTLIB /ENTRY:MilanEntry "/SUBSYSTEM:$subsystem" "/OUT:$image" $object kernel32.lib
        if ($LASTEXITCODE -ne 0) { throw "Linking the $subsystem bootstrap fixture failed." }
        foreach ($noWindow in $true, $false) {
            $row = [ordered]@{ Subsystem = $subsystem; NoWindow = $noWindow }
            $bootstrapResults.Add($row)
            $controlExit = [MilanHostedDesktop]::ProbeBootstrap($image, $out, $false, $noWindow)
            $row.OriginalTokenExit = '0x{0:X8}' -f $controlExit
            if ($controlExit -ne 42) { throw 'The original-token bootstrap control did not reach its entry point.' }
            try {
                $row.DenyOnlyAdministratorsExit = '0x{0:X8}' -f [MilanHostedDesktop]::ProbeBootstrap($image, $out, $true, $noWindow)
            } catch { $row.DenyOnlyAdministratorsError = $_.Exception.GetBaseException().Message }
        }
    }
} finally {
    $report | ConvertTo-Json -Depth 6 | Tee-Object -Variable json
    $json | Set-Content -LiteralPath (Join-Path $out 'desktop-probe.json') -Encoding UTF8
}
# The probe succeeded at collecting results. Individual worker exits remain in the receipt.
exit 0
