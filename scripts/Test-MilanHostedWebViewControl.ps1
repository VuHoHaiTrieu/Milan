param([switch]$WithoutDevTools)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\MilanDriveGuard.ps1"
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:MILAN_RUNTIME_VM -ne 'github-hosted' -or (git rev-parse HEAD) -ne $env:GITHUB_SHA) {
    throw 'The WebView control requires its exact dedicated GitHub-hosted job.'
}
$out = Resolve-MilanDriveDPath 'D:\MilanTools\webview-control' -CreateDirectory
$env:TEMP = $out
$env:TMP = $out
$profile = Resolve-MilanDriveDPath (Join-Path $out 'profile') -CreateDirectory
foreach ($name in 'local', 'roaming', 'webview') { $null = Resolve-MilanDriveDPath (Join-Path $profile $name) -CreateDirectory }
$report = [ordered]@{ Source = $env:GITHUB_SHA; Build = (Get-CimInstance Win32_OperatingSystem).BuildNumber; Scope = 'independent WebView2 control'; Sdk = '1.0.2792.45'; DevTools = !$WithoutDevTools }
try {
    $bundle = Join-Path $out 'webview2.nupkg'
    & curl.exe --fail --location --proto '=https' --proto-redir '=https' --max-time 35 --no-progress-meter --output $bundle `
        'https://api.nuget.org/v3-flatcontainer/microsoft.web.webview2/1.0.2792.45/microsoft.web.webview2.1.0.2792.45.nupkg'
    if ($LASTEXITCODE -or (Get-Item -LiteralPath $bundle).Length -ne 8474494 -or
        (Get-FileHash -LiteralPath $bundle).Hash -ne '02FFD77440C09B5FF60F5F06DEFDC3FB07FB5630077C7CF6115BF6BE793F91E3') {
        throw 'The pinned Microsoft WebView2 SDK package did not verify.'
    }
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $archive = [IO.Compression.ZipFile]::OpenRead($bundle)
    try {
        foreach ($part in 'lib/net462/Microsoft.Web.WebView2.Core.dll','lib/net462/Microsoft.Web.WebView2.WinForms.dll','build/native/x64/WebView2Loader.dll') {
            $entry = $archive.GetEntry($part)
            [IO.Compression.ZipFileExtensions]::ExtractToFile($entry, (Join-Path $out $entry.Name))
        }
    } finally { $archive.Dispose() }
    $target = Join-Path $out 'MilanWebViewControl.exe'
    $references = @('System.dll','System.Core.dll','System.Drawing.dll','System.Windows.Forms.dll','System.Net.Http.dll',
        (Join-Path $out 'Microsoft.Web.WebView2.Core.dll'), (Join-Path $out 'Microsoft.Web.WebView2.WinForms.dll'))
    Add-Type -Path (Join-Path $PSScriptRoot 'MilanHostedWebViewProbe.cs') -ReferencedAssemblies $references -OutputAssembly $target -OutputType WindowsApplication
    Add-Type -Path (Join-Path $PSScriptRoot 'MilanHostedDesktop.cs')
    $report.DirectoryIsolated = $true
    $port = if ($WithoutDevTools) { 0 } else { 9685 }
    $report.Exit = '0x{0:X8}' -f [MilanHostedDesktop]::RunStandardUserApplication($target, $profile, (Join-Path $out 'ready.json'), (Join-Path $out 'stop'), $port)
} catch {
    $cause = $_.Exception.GetBaseException()
    $report.Error = $cause.Message
    $report.ErrorType = $cause.GetType().Name
    throw
} finally {
    $report | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath (Join-Path $out 'control.json') -Encoding UTF8
}
