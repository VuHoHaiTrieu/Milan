$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:MILAN_MODEL_FIXTURE_RUNNER -ne 'github-hosted') {
    throw 'This benchmark provisions model assets only on a disposable GitHub-hosted runner.'
}

$root = 'D:\MilanTools\ai'
if ((Test-Path -LiteralPath 'D:\MilanTools') -or (Get-PSDrive D).Free -lt 8GB) {
    throw 'Expected a clean D drive with enough space for the pinned test models.'
}

function Save-VerifiedAsset($Url, $Path, $ExpectedBytes, $ExpectedHash) {
    & curl.exe --fail --location --proto '=https' --proto-redir '=https' --retry 2 --max-time 300 --no-progress-meter --output $Path $Url
    if ($LASTEXITCODE -ne 0) { throw 'Pinned asset download failed.' }
    if ((Get-Item -LiteralPath $Path).Length -ne $ExpectedBytes -or (Get-FileHash -LiteralPath $Path).Hash -ne $ExpectedHash) {
        throw 'Pinned asset did not match its expected size and SHA-256.'
    }
}

$runtime = Join-Path $root 'runtime\llama-b13171-win-cpu-x64'
$models = Join-Path $root 'models'
$null = New-Item -ItemType Directory -Path $runtime, $models, "$root\cache", "$root\temp"
$zip = Join-Path $root 'llama-b13171.zip'
Save-VerifiedAsset 'https://github.com/ggml-org/llama.cpp/releases/download/b13171/llama-b13171-bin-win-cpu-x64.zip' $zip 25741203 '5d91f747a77f5418ba825ec7f6b7a51c31fdbada720a51ad6ba3c3982525fbef'
Expand-Archive -LiteralPath $zip -DestinationPath $runtime
Save-VerifiedAsset 'https://huggingface.co/Qwen/Qwen2.5-1.5B-Instruct-GGUF/resolve/91cad51170dc346986eccefdc2dd33a9da36ead9/qwen2.5-1.5b-instruct-q4_k_m.gguf' (Join-Path $models 'qwen2.5-1.5b-instruct-q4_k_m.gguf') 1117320736 '6a1a2eb6d15622bf3c96857206351ba97e1af16c30d7a74ee38970e434e9407e'
Save-VerifiedAsset 'https://huggingface.co/bartowski/Qwen_Qwen3-4B-Instruct-2507-GGUF/resolve/ae44f08e1392f39c0e474af10c3ff8355c8b6688/Qwen_Qwen3-4B-Instruct-2507-Q3_K_M.gguf' (Join-Path $models 'Qwen_Qwen3-4B-Instruct-2507-Q3_K_M.gguf') 2075618016 '35295e9a0a42eff5ebc592412c754991c0b6cc36bf4f282b2a491b211476752d'

$env:MILAN_FIXTURE_MODEL = 'all'
$env:TEMP = Join-Path $root 'temp'
$env:TMP = $env:TEMP
$log = Join-Path $env:RUNNER_TEMP 'milan-scoped-model-effects.log'
$cpu = Get-CimInstance Win32_Processor
$memory = Get-CimInstance Win32_OperatingSystem
$machine = [ordered]@{
    processor = @($cpu | ForEach-Object { $_.Name.Trim() })
    cores = ($cpu | Measure-Object NumberOfCores -Sum).Sum
    logicalProcessors = [Environment]::ProcessorCount
    visibleMemoryKiB = $memory.TotalVisibleMemorySize
    freeMemoryKiB = $memory.FreePhysicalMemory
}
"MILAN_MODEL_HOST $($machine | ConvertTo-Json -Compress)" | Tee-Object -FilePath $log
& cargo test --locked --manifest-path src-tauri/Cargo.toml --lib assistant::agent::desktop_goal::execution_lab::compare_local_planners_on_scoped_win32_goals -- --ignored --exact --nocapture | Tee-Object -FilePath $log -Append
exit $LASTEXITCODE
