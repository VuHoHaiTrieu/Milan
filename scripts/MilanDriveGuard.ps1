# Dot-source on a Windows workstation. Changes are scoped to this process.

function Resolve-MilanDriveDPath {
    param([Parameter(Mandatory)][string]$Path, [switch]$CreateDirectory)
    if ($Path -notmatch '^D:\\' -or $Path.Substring(2).Contains(':')) {
        throw 'Milan requires an absolute path on drive D.'
    }
    $full = [IO.Path]::GetFullPath($Path)
    $volume = [IO.DriveInfo]::new('D')
    if (!$volume.IsReady -or $volume.DriveType -ne 'Fixed' -or $volume.DriveFormat -ne 'NTFS') {
        throw 'Milan requires a fixed, mounted NTFS drive D.'
    }
    $parent = 'D:\'
    foreach ($part in $full.Substring(3).Split('\', [StringSplitOptions]::RemoveEmptyEntries)) {
        $parent = Join-Path $parent $part
        # Get-Item reports dangling junctions as reparse points. Check every parent before using a child.
        $item = Get-Item -LiteralPath $parent -Force -ErrorAction SilentlyContinue
        if (!$item -and $CreateDirectory) {
            $item = New-Item -ItemType Directory -Path $parent -ErrorAction Stop
        }
        if (!$item) { throw "Missing Milan path: $parent" }
        if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw "Redirected Milan path: $parent" }
        if (($parent -ne $full -or $CreateDirectory) -and !$item.PSIsContainer) { throw "Expected a Milan directory: $parent" }
    }
    if ($full.Length -eq 3) { return $full }
    return $full.TrimEnd('\')
}

function Get-MilanDriveSpace {
    $c = [IO.DriveInfo]::new('C')
    $d = [IO.DriveInfo]::new('D')
    [pscustomobject]@{ At = [DateTimeOffset]::Now.ToString('o'); FreeC = $c.AvailableFreeSpace; FreeD = $d.AvailableFreeSpace }
}

function Get-MilanDevTaskReserve {
    param([Parameter(Mandatory)][string]$Task)
    $minimumC = if ($Task -eq 'FrontendLint') { 2GB } else { 5GB }
    $minimumD = if ($Task -in 'WindowsPackage','AndroidBuild') { 10GB } else { 5GB }
    [pscustomobject]@{ MinimumC = $minimumC; MinimumD = $minimumD }
}

function Get-MilanDrivePressure {
    param($Space, $Reserve)
    if ($Space.FreeC -lt $Reserve.MinimumC) { return 'CReserve' }
    if ($Space.FreeD -lt $Reserve.MinimumD) { return 'DReserve' }
}

function Assert-MilanDriveReserve {
    param($Space, $Reserve)
    switch (Get-MilanDrivePressure $Space $Reserve) {
        'CReserve' { throw "Milan guard needs $($Reserve.MinimumC) bytes available on C for Windows. Found $($Space.FreeC)." }
        'DReserve' { throw "Milan guard needs $($Reserve.MinimumD) bytes available on D. Found $($Space.FreeD)." }
    }
}

function New-MilanDevWorkerStartInfo {
    $worker = Resolve-MilanDriveDPath (Join-Path $PSScriptRoot 'Start-MilanDevWorker.ps1')
    # Use the Windows PowerShell installed with Windows. All task output goes to D.
    $powershell = Join-Path ([Environment]::SystemDirectory) 'WindowsPowerShell\v1.0\powershell.exe'
    $info = [Diagnostics.ProcessStartInfo]::new($powershell, ('-NoProfile -NonInteractive -File "{0}"' -f $worker))
    $info.WorkingDirectory = Resolve-MilanDriveDPath $env:MILAN_REPO_ROOT
    $info.UseShellExecute = $false
    $info.CreateNoWindow = $true
    $info.RedirectStandardInput = $true
    $info.RedirectStandardOutput = $true
    $info.RedirectStandardError = $true
    return $info
}

function Get-MilanWritablePaths {
    param([Parameter(Mandatory)][string]$ToolsRoot, [Parameter(Mandatory)][string]$RepoRoot)
    $paths = [ordered]@{
        TEMP = 'temp'; TMP = 'temp'; CARGO_HOME = 'cargo-home'; RUSTUP_HOME = 'rustup'; CARGO_TARGET_DIR = 'cargo-target'
        NPM_CONFIG_CACHE = 'npm-cache'; NPM_CONFIG_PREFIX = 'npm-global'; NPM_CONFIG_LOGS_DIR = 'npm-cache\_logs'; NODE_COMPILE_CACHE = 'node-compile-cache'
        COREPACK_HOME = 'corepack'; PNPM_HOME = 'pnpm'; npm_config_store_dir = 'pnpm-store'; npm_config_cache_dir = 'pnpm-cache'
        YARN_CACHE_FOLDER = 'yarn-cache'; YARN_GLOBAL_FOLDER = 'yarn-global'
        PIP_CACHE_DIR = 'pip-cache'; UV_CACHE_DIR = 'uv-cache'; UV_TOOL_DIR = 'uv-tools'; UV_TOOL_BIN_DIR = 'uv-bin'
        UV_PYTHON_INSTALL_DIR = 'uv-python'; PYTHONPYCACHEPREFIX = 'python-bytecode'; PYTHONUSERBASE = 'python-user'
        GRADLE_USER_HOME = 'gradle-home'; ANDROID_HOME = 'android\sdk'; ANDROID_SDK_ROOT = 'android\sdk'
        ANDROID_USER_HOME = 'android\user-home'; ANDROID_AVD_HOME = 'android-avd'
        HF_HOME = 'ai\huggingface'; HF_HUB_CACHE = 'ai\huggingface\hub'; HF_ASSETS_CACHE = 'ai\huggingface\assets'
        TORCH_HOME = 'ai\torch-cache'; PLAYWRIGHT_BROWSERS_PATH = 'playwright-browsers'
        MILAN_PROFILE_ROOT = 'milan-data'; WEBVIEW2_USER_DATA_FOLDER = 'milan-data\webview'
    }
    $full = [ordered]@{}
    foreach ($name in $paths.Keys) { $full[$name] = Join-Path $ToolsRoot $paths[$name] }
    $full['UV_PROJECT_ENVIRONMENT'] = Join-Path $RepoRoot '.venv'
    return $full
}

function Assert-MilanDevGuard {
    param([long]$ReserveD = 5GB, [long]$ReserveC = 0)
    $roots = Get-MilanWritablePaths -ToolsRoot $env:MILAN_TOOLS_ROOT -RepoRoot $env:MILAN_REPO_ROOT
    foreach ($name in $roots.Keys) {
        $value = [Environment]::GetEnvironmentVariable($name, 'Process')
        if ($value -ne $roots[$name]) { throw "Milan guard rejected $name. Load Use-MilanDevEnvironment.ps1 before running the task." }
        # A venv can legitimately be absent until its first use.
        if ($name -eq 'UV_PROJECT_ENVIRONMENT' -and !(Test-Path -LiteralPath $value)) { continue }
        $null = Resolve-MilanDriveDPath $value
    }
    foreach ($name in 'RUSTC_WRAPPER','RUSTC_WORKSPACE_WRAPPER','CARGO_BUILD_RUSTC_WRAPPER','CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER') {
        if ([Environment]::GetEnvironmentVariable($name,'Process')) { throw "Milan guard cannot verify the inherited $name." }
    }
    foreach ($name in 'NODE_OPTIONS','WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS','WEBVIEW2_BROWSER_EXECUTABLE_FOLDER') {
        if ([Environment]::GetEnvironmentVariable($name,'Process')) { throw "Milan guard cannot verify the inherited $name." }
    }
    foreach ($path in @($env:MILAN_REPO_ROOT, "$env:MILAN_TOOLS_ROOT\artifacts", "$env:MILAN_TOOLS_ROOT\ai", "$env:MILAN_PROFILE_ROOT\storage", $env:JAVA_HOME, $env:NDK_HOME)) {
        $null = Resolve-MilanDriveDPath $path
    }
    foreach ($relative in 'dist','node_modules','src-tauri\gen\android\.gradle','src-tauri\gen\android\app\build','src-tauri\target') {
        $path = Join-Path $env:MILAN_REPO_ROOT $relative
        if (Get-Item -LiteralPath $path -Force -ErrorAction SilentlyContinue) { $null = Resolve-MilanDriveDPath $path }
    }
    $outputs = @(
        "$env:CARGO_TARGET_DIR\.tauri", "$env:CARGO_TARGET_DIR\debug", "$env:CARGO_TARGET_DIR\release",
        "$env:CARGO_TARGET_DIR\aarch64-linux-android", "$env:NPM_CONFIG_CACHE\_cacache", "$env:NPM_CONFIG_CACHE\_logs",
        "$env:GRADLE_USER_HOME\caches", "$env:GRADLE_USER_HOME\wrapper", "$env:WEBVIEW2_USER_DATA_FOLDER\EBWebView",
        "$env:MILAN_TOOLS_ROOT\ai\models", "$env:MILAN_TOOLS_ROOT\ai\runtime"
    )
    foreach ($path in $outputs) {
        if (Get-Item -LiteralPath $path -Force -ErrorAction SilentlyContinue) { $null = Resolve-MilanDriveDPath $path }
    }
    if ($env:TAURI_CONFIG) { throw 'Milan guard rejected the inherited TAURI_CONFIG override.' }
    $bundleConfig = Resolve-MilanDriveDPath (Join-Path $env:MILAN_REPO_ROOT 'src-tauri\tauri.conf.json')
    if ((Get-Content -LiteralPath $bundleConfig -Raw | ConvertFrom-Json).bundle.useLocalToolsDir -ne $true) {
        throw 'Milan guard needs bundle.useLocalToolsDir in the Tauri configuration.'
    }
    $windowsConfig = Join-Path $env:MILAN_REPO_ROOT 'src-tauri\tauri.windows.conf.json'
    if (Get-Item -LiteralPath $windowsConfig -Force -ErrorAction SilentlyContinue) {
        $windowsConfig = Resolve-MilanDriveDPath $windowsConfig
        if ((Get-Content -LiteralPath $windowsConfig -Raw | ConvertFrom-Json).bundle.useLocalToolsDir -eq $false) {
            throw 'Milan guard rejected the Windows bundler cache override.'
        }
    }
    $mavenRepository = Join-Path $env:MILAN_TOOLS_ROOT 'maven-repository'
    if ($env:JAVA_TOOL_OPTIONS -ne "-Djava.io.tmpdir=$env:TEMP" -or $env:MAVEN_OPTS -ne "-Dmaven.repo.local=$mavenRepository") {
        throw 'Milan guard rejected the Java temporary or Maven repository configuration.'
    }
    foreach ($name in 'JAVA_OPTS','_JAVA_OPTIONS','JDK_JAVA_OPTIONS','GRADLE_OPTS') {
        $extra = [Environment]::GetEnvironmentVariable($name, 'Process')
        if ($extra -match '-D(?:java\.io\.tmpdir|user\.home|org\.gradle\.projectcachedir|gradle\.user\.home|maven\.repo\.local)\b') {
            throw "Milan guard cannot verify the directory override in $name. Prepare a scoped environment first."
        }
    }
    $space = Get-MilanDriveSpace
    Assert-MilanDriveReserve $space ([pscustomobject]@{ MinimumC = $ReserveC; MinimumD = $ReserveD })
    return $space
}
