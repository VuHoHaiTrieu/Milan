# Lightweight JVM fixture tests; NOT Android instrumentation or APK validation.
param([switch]$CompileActivity)
$ErrorActionPreference = 'Stop'
$milanRepo = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
. "$PSScriptRoot\Use-MilanDevEnvironment.ps1"
function Get-CachedJar([string]$group, [string]$artifact, [string]$version) {
    $base = Join-Path $env:GRADLE_USER_HOME "caches\modules-2\files-2.1\$group\$artifact\$version"
    $jar = Get-ChildItem -LiteralPath $base -Filter "$artifact-$version.jar" -Recurse | Select-Object -First 1
    if (!$jar) { throw "Required existing cache missing: $artifact $version" }
    return $jar.FullName
}
$compiler = Get-CachedJar 'org.jetbrains.kotlin' 'kotlin-compiler-embeddable' '2.2.10'
$stdlib = Get-CachedJar 'org.jetbrains.kotlin' 'kotlin-stdlib' '2.2.10'
$runtime = Get-CachedJar 'org.jetbrains.kotlin' 'kotlin-script-runtime' '2.2.10'
$reflect = Get-CachedJar 'org.jetbrains.kotlin' 'kotlin-reflect' '1.6.10'
$coroutines = Get-CachedJar 'org.jetbrains.kotlinx' 'kotlinx-coroutines-core-jvm' '1.8.0'
$annotations = Get-CachedJar 'org.jetbrains' 'annotations' '13.0'
$junit = 'D:\MilanTools\downloads\phase2-test-jars\junit-4.13.2.jar'
$hamcrest = 'D:\MilanTools\downloads\phase2-test-jars\hamcrest-core-1.3.jar'
foreach ($jar in @($junit,$hamcrest)) { if (!(Test-Path -LiteralPath $jar)) { throw "Missing preverified test dependency: $jar" } }
$output = Join-Path $env:TEMP ('milan-saf-tests-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $output | Out-Null
$classpath = @($stdlib,$annotations,$junit,$hamcrest) -join ';'
$compilerClasspath = @($compiler,$stdlib,$runtime,$reflect,$coroutines,$annotations) -join ';'
$source = Join-Path $milanRepo 'src-tauri\gen\android\app\src'
& "$env:JAVA_HOME\bin\java.exe" '-Xmx256m' "-Djava.io.tmpdir=$env:TEMP" -cp $compilerClasspath org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -no-stdlib -no-reflect -jvm-target 1.8 -classpath $classpath -d $output "$source\main\java\com\vuhohaitrieu\milan\SafScanner.kt" "$source\test\java\com\vuhohaitrieu\milan\SafScannerTest.kt"
if ($LASTEXITCODE -ne 0) { throw 'SAF core/test compilation failed' }
& "$env:JAVA_HOME\bin\java.exe" '-Xmx128m' "-Djava.io.tmpdir=$env:TEMP" -cp "$output;$classpath" org.junit.runner.JUnitCore com.vuhohaitrieu.milan.SafScannerTest
if ($LASTEXITCODE -ne 0) { throw 'SAF fixture tests failed' }
Write-Output "Fixture classes retained at $output"
if ($CompileActivity) {
    # Use real SDK/classes already built at the checkpoint, never framework mocks.
    $baseClasses = Join-Path $milanRepo 'src-tauri\gen\android\app\build\tmp\kotlin-classes\arm64Release'
    if (!(Test-Path -LiteralPath "$baseClasses\com\vuhohaitrieu\milan\TauriActivity.class")) { throw 'Checkpoint TauriActivity classes missing' }
    $apiJars = Get-ChildItem "$env:GRADLE_USER_HOME\caches\9.9.2\transforms" -Filter '*-api.jar' -Recurse |
        Group-Object { $_.Name -replace '-[0-9].*$', '' } | ForEach-Object {
            ($_.Group | Sort-Object { try { [version]($_.Name -replace '^.*?-(\d+(\.\d+){1,3}).*$', '$1') } catch { [version]'0.0' } } -Descending | Select-Object -First 1).FullName
        }
    $androidAnnotations = Get-CachedJar 'androidx.annotation' 'annotation-jvm' '1.9.1'
    $lifecycle = Get-CachedJar 'androidx.lifecycle' 'lifecycle-common-jvm' '2.10.0'
    $platformJar = "$env:ANDROID_HOME\platforms\android-37.0\android.jar"
    if (!(Test-Path -LiteralPath $platformJar)) { throw 'Existing SDK platform 37.0 is required for this compile-only check' }
    $bridgeCp = (@($classpath,$output,$baseClasses,$platformJar,$androidAnnotations,$lifecycle) + $apiJars) -join ';'
    & "$env:JAVA_HOME\bin\java.exe" '-Xmx256m' "-Djava.io.tmpdir=$env:TEMP" -cp $compilerClasspath org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -no-stdlib -no-reflect -jvm-target 1.8 -classpath $bridgeCp -d $output "$source\main\java\com\vuhohaitrieu\milan\MainActivity.kt" "$source\main\java\com\vuhohaitrieu\milan\SafScanner.kt"
    if ($LASTEXITCODE -ne 0) { throw 'Activity compile check failed' }
    Write-Output 'MainActivity compile-only check passed; not a full Gradle/APK build.'
}
