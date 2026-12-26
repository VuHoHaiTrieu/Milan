[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:MILAN_INSTALLER_VM -ne 'github-hosted' -or
    $env:RUNNER_OS -ne 'Windows' -or !$env:RUNNER_TEMP) {
    throw 'Installer effects require the dedicated GitHub-hosted Windows job.'
}
$revision = (git rev-parse HEAD).Trim()
if ($LASTEXITCODE -ne 0 -or $revision -ne $env:GITHUB_SHA) {
    throw 'Checkout does not match the acceptance revision.'
}
$repo = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
$runnerTemp = (Resolve-Path -LiteralPath $env:RUNNER_TEMP).Path
$fixture = Join-Path $runnerTemp ('milan-installers-' + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $fixture | Out-Null
$env:CARGO_TARGET_DIR = Join-Path $fixture 'build'
$env:TEMP = $fixture
$env:TMP = $fixture
$active = Get-Content -Raw -Encoding utf8 -LiteralPath (Join-Path $repo 'src-tauri/tauri.conf.json') | ConvertFrom-Json
$version = [version]$active.version
$older = [version]'0.0.1'
if ($version -le $older -or $active.productName -ne 'Milan' -or $active.identifier -ne 'com.vuhohaitrieu.milan') {
    throw 'Unexpected Milan installer identity.'
}
$nsisKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Milan'
if (Test-Path -LiteralPath $nsisKey) { throw 'The hosted runner already has Milan registered.' }

function New-BundleConfig([string]$name, [string]$packageVersion) {
    $path = Join-Path $fixture $name
    $config = @{ bundle = @{ useLocalToolsDir = $true } }
    if ($packageVersion) { $config.version = $packageVersion }
    $config | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath $path -Encoding ascii
    return $path
}

function Find-Package([version]$packageVersion, [string]$kind) {
    $relative = if ($kind -eq 'msi') {
        "release/bundle/msi/Milan_${packageVersion}_x64_en-US.msi"
    } else {
        "release/bundle/nsis/Milan_${packageVersion}_x64-setup.exe"
    }
    return (Get-Item -LiteralPath (Join-Path $env:CARGO_TARGET_DIR $relative)).FullName
}

function Invoke-Installer([string]$path, [string[]]$arguments) {
    $process = Start-Process -FilePath $path -ArgumentList $arguments -WindowStyle Hidden -PassThru
    if (!$process.WaitForExit(120000)) { throw "Installer exceeded the 120-second limit: $(Split-Path -Leaf $path)" }
    if ($process.ExitCode -ne 0) { throw "Installer exit code $($process.ExitCode): $(Split-Path -Leaf $path)" }
}

function Read-Msi([string]$path, [version]$expectedVersion) {
    $database = $installer.OpenDatabase($path, 0)
    $view = $database.OpenView('SELECT `Property`, `Value` FROM `Property`')
    $view.Execute()
    $properties = @{}
    while ($row = $view.Fetch()) { $properties[$row.StringData(1)] = $row.StringData(2) }
    if ($properties.ProductName -ne 'Milan' -or [version]$properties.ProductVersion -ne $expectedVersion -or
        $properties.ProductCode -notmatch '^\{[0-9a-f-]{36}\}$' -or
        $properties.UpgradeCode -notmatch '^\{[0-9a-f-]{36}\}$') {
        throw 'MSI metadata did not match the fixture.'
    }
    return $properties
}

function Assert-InstalledFile([string]$folder) {
    $file = Get-Item -LiteralPath (Join-Path $folder 'milan.exe')
    if ($file.Length -le 0 -or $file.Attributes -band [IO.FileAttributes]::ReparsePoint) {
        throw 'Installed Milan EXE was not a regular file.'
    }
    return (Get-FileHash -LiteralPath $file.FullName).Hash
}

function Assert-NsisVersion([string]$folder, [version]$expectedVersion) {
    $entry = Get-ItemProperty -LiteralPath $nsisKey
    if ($entry.DisplayName -ne 'Milan' -or [version]$entry.DisplayVersion -ne $expectedVersion -or
        $entry.InstallLocation.Trim('"') -ne $folder) {
        throw 'NSIS registration did not match the installed version and location.'
    }
}

function Assert-MsiRemoved([string]$product, [string]$folder) {
    if ($installer.ProductState($product) -ne -1 -or (Test-Path -LiteralPath (Join-Path $folder 'milan.exe')) -or
        (Get-FileHash -LiteralPath $sentinel).Hash -ne $sentinelHash) { throw 'MSI uninstall verification failed.' }
}

function Uninstall-Nsis([string]$folder) {
    $uninstaller = Get-Item -LiteralPath (Join-Path $folder 'uninstall.exe')
    if ($uninstaller.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw 'Invalid NSIS uninstaller.' }
    Invoke-Installer $uninstaller.FullName @('/S')
    $image = Join-Path $folder 'milan.exe'
    $deadline = (Get-Date).AddSeconds(16)
    while (((Test-Path -LiteralPath $nsisKey) -or (Test-Path -LiteralPath $image)) -and (Get-Date) -lt $deadline) {
        Start-Sleep -Milliseconds 200
    }
    if ((Test-Path -LiteralPath $nsisKey) -or (Test-Path -LiteralPath $image) -or
        (Get-FileHash -LiteralPath $sentinel).Hash -ne $sentinelHash) { throw 'NSIS uninstall verification failed.' }
}

$currentOverride = New-BundleConfig 'bundle-current.json' ''
$olderOverride = New-BundleConfig 'bundle-older-fixture.json' "$older"
npm.cmd run tauri build -- --ci --no-sign --bundles msi,nsis --config $currentOverride
if ($LASTEXITCODE -ne 0) { throw 'Current Windows bundle failed.' }
npm.cmd run tauri bundle -- --ci --no-sign --bundles msi,nsis --config $olderOverride
if ($LASTEXITCODE -ne 0) { throw 'Older installer fixture failed.' }

$installer = New-Object -ComObject WindowsInstaller.Installer
$msiexec = Join-Path $env:SystemRoot 'System32/msiexec.exe'
$baseMsi = Find-Package $older 'msi'
$nextMsi = Find-Package $version 'msi'
$baseMsiProduct = Read-Msi $baseMsi $older
$nextMsiProduct = Read-Msi $nextMsi $version
if ($baseMsiProduct.ProductCode -eq $nextMsiProduct.ProductCode -or $baseMsiProduct.UpgradeCode -ne $nextMsiProduct.UpgradeCode) {
    throw 'MSI versions do not describe a major upgrade.'
}
$msiFolder = Join-Path $fixture 'msi-install'
$nsisFolder = Join-Path $fixture 'nsis-install'
$appDataFixture = Join-Path $env:APPDATA $active.identifier
if (Test-Path -LiteralPath $appDataFixture) { throw 'A Milan app-data directory already exists on the runner.' }
New-Item -ItemType Directory -Path $appDataFixture | Out-Null
$sentinel = Join-Path $appDataFixture 'installer-fixture.txt'
Set-Content -LiteralPath $sentinel -Value 'Milan installer acceptance fixture' -Encoding ascii
$sentinelHash = (Get-FileHash -LiteralPath $sentinel).Hash

Invoke-Installer $msiexec @('/i', ('"{0}"' -f $baseMsi), '/qn', '/norestart', ('INSTALLDIR="{0}"' -f $msiFolder))
if ($installer.ProductState($baseMsiProduct.ProductCode) -ne 5) { throw 'MSI baseline did not register.' }
$null = Assert-InstalledFile $msiFolder
Invoke-Installer $msiexec @('/i', ('"{0}"' -f $nextMsi), '/qn', '/norestart', ('INSTALLDIR="{0}"' -f $msiFolder))
if ($installer.ProductState($baseMsiProduct.ProductCode) -ne -1 -or $installer.ProductState($nextMsiProduct.ProductCode) -ne 5) {
    throw 'MSI upgrade did not replace the previous product.'
}
$msiImage = Assert-InstalledFile $msiFolder
Invoke-Installer $msiexec @('/x', $nextMsiProduct.ProductCode, '/qn', '/norestart')
Assert-MsiRemoved $nextMsiProduct.ProductCode $msiFolder
Invoke-Installer $msiexec @('/i', ('"{0}"' -f $nextMsi), '/qn', '/norestart', ('INSTALLDIR="{0}"' -f $msiFolder))
if ($installer.ProductState($nextMsiProduct.ProductCode) -ne 5 -or (Assert-InstalledFile $msiFolder) -ne $msiImage) {
    throw 'MSI clean installation did not match the upgraded package.'
}
Invoke-Installer $msiexec @('/x', $nextMsiProduct.ProductCode, '/qn', '/norestart')
Assert-MsiRemoved $nextMsiProduct.ProductCode $msiFolder

$baseNsis = Find-Package $older 'nsis'
$nextNsis = Find-Package $version 'nsis'
Invoke-Installer $baseNsis @('/S', "/D=$nsisFolder")
Assert-NsisVersion $nsisFolder $older
$null = Assert-InstalledFile $nsisFolder
Invoke-Installer $nextNsis @('/S', '/UPDATE', "/D=$nsisFolder")
Assert-NsisVersion $nsisFolder $version
$nsisImage = Assert-InstalledFile $nsisFolder
Uninstall-Nsis $nsisFolder
Invoke-Installer $nextNsis @('/S', "/D=$nsisFolder")
Assert-NsisVersion $nsisFolder $version
if ((Assert-InstalledFile $nsisFolder) -ne $nsisImage) { throw 'NSIS clean installation did not match the upgraded package.' }
Uninstall-Nsis $nsisFolder

$receipt = [ordered]@{
    sourceSha = $revision
    baseline = "$older"
    baselineUsesSamePayload = $true
    current = "$version"
    msi = @{ fresh = $true; upgrade = $true; uninstall = $true; installedSha256 = $msiImage; packageSha256 = (Get-FileHash -LiteralPath $nextMsi).Hash }
    nsis = @{ fresh = $true; upgrade = $true; uninstall = $true; installedSha256 = $nsisImage; packageSha256 = (Get-FileHash -LiteralPath $nextNsis).Hash }
    appDataPreserved = $true
}
$evidence = Join-Path $runnerTemp 'milan-windows-acceptance'
if (Test-Path -LiteralPath $evidence) { throw 'Expected a new artifact directory.' }
New-Item -ItemType Directory -Path $evidence | Out-Null
$files = @(
    (Join-Path $env:CARGO_TARGET_DIR 'release/milan.exe'),
    $nextMsi,
    $nextNsis
)
$receipt['files'] = @(
    foreach ($path in $files) {
        $entry = Get-Item -LiteralPath $path
        $digest = (Get-FileHash -LiteralPath $entry.FullName).Hash
        $destination = Join-Path $evidence $entry.Name
        Copy-Item -LiteralPath $entry.FullName -Destination $destination
        if ((Get-FileHash -LiteralPath $destination).Hash -ne $digest) {
            throw 'The artifact copy does not match the built package.'
        }
        [ordered]@{ name = $entry.Name; bytes = $entry.Length; sha256 = $digest }
    }
)
$receiptJson = $receipt | ConvertTo-Json -Depth 5
[IO.File]::WriteAllText((Join-Path $evidence 'windows-packages.json'), $receiptJson)
Write-Output $receiptJson
