# Dot-source this file. Process-only: no registry or user/machine environment writes.
$milanRepo = Split-Path -Parent $PSScriptRoot
$milanTools = 'D:\MilanTools'
foreach ($required in @("$milanTools\cargo-home", "$milanTools\rustup", "$milanTools\android\sdk", "$milanRepo\.gradle-home")) {
    if (-not (Test-Path -LiteralPath $required -PathType Container)) { throw "Missing existing tool directory: $required" }
}
$projectTemp = Join-Path $milanRepo '.milan-test-temp'
New-Item -ItemType Directory -Path $projectTemp -Force | Out-Null
$env:TEMP = $projectTemp
$env:TMP = $env:TEMP
$env:CARGO_HOME = "$milanTools\cargo-home"
$env:RUSTUP_HOME = "$milanTools\rustup"
$env:CARGO_TARGET_DIR = "$milanRepo\.cargo-target"
$env:npm_config_cache = Join-Path $milanRepo '.npm-cache'
$env:GRADLE_USER_HOME = "$milanRepo\.gradle-home"
$env:ANDROID_HOME = "$milanTools\android\sdk"
$env:ANDROID_SDK_ROOT = $env:ANDROID_HOME
$env:ANDROID_USER_HOME = "$milanTools\android\user-home"
$env:ANDROID_AVD_HOME = "$milanTools\android\avd"
$env:NDK_HOME = "$env:ANDROID_HOME\ndk\28.1.13356709"
$env:JAVA_HOME = 'D:\JDK 21'
$env:Path = "$env:CARGO_HOME\bin;$env:RUSTUP_HOME\toolchains\stable-x86_64-pc-windows-msvc\bin;$env:JAVA_HOME\bin;D:\Node;" + $env:Path
