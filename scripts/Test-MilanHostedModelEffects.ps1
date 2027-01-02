param(
    [Parameter(Mandatory)][ValidateSet('qwen1.5b','qwen4b','qwen1.7b','qwen3.5-2b','smollm3-3b','planner')][string]$Model,
    [ValidateSet('effects','public-research')][string]$Suite='effects'
)

$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:MILAN_MODEL_FIXTURE_RUNNER -ne 'github-hosted' -or
    (git rev-parse HEAD) -ne $env:GITHUB_SHA) {
    throw 'This benchmark provisions model assets only on a disposable GitHub-hosted runner.'
}
if (($Suite -eq 'public-research' -and $Model -notin @('qwen1.7b', 'smollm3-3b', 'planner')) -or
    ($Suite -eq 'effects' -and $Model -eq 'planner')) {
    throw 'Unsupported planner for the selected fixture suite.'
}

$root = 'D:\MilanTools\ai'
if ((Test-Path -LiteralPath 'D:\MilanTools') -or (Get-PSDrive D).Free -lt 8GB) {
    throw 'Expected a clean D drive with enough space for the pinned test model.'
}
$memory = Get-CimInstance Win32_OperatingSystem
if ($memory.FreePhysicalMemory -lt (6GB / 1KB)) {
    throw 'The disposable runner must have at least 6 GiB of free physical memory.'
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
$env:TEMP = Join-Path $root 'temp'
$env:TMP = $env:TEMP
if ($Model -ne 'planner') {
    $zip = Join-Path $root 'llama-b13171.zip'
    Save-VerifiedAsset 'https://github.com/ggml-org/llama.cpp/releases/download/b13171/llama-b13171-bin-win-cpu-x64.zip' $zip 25741203 '5d91f747a77f5418ba825ec7f6b7a51c31fdbada720a51ad6ba3c3982525fbef'
    Expand-Archive -LiteralPath $zip -DestinationPath $runtime
}
switch ($Model) {
    'qwen1.5b' {
        Save-VerifiedAsset 'https://huggingface.co/Qwen/Qwen2.5-1.5B-Instruct-GGUF/resolve/91cad51170dc346986eccefdc2dd33a9da36ead9/qwen2.5-1.5b-instruct-q4_k_m.gguf' (Join-Path $models 'qwen2.5-1.5b-instruct-q4_k_m.gguf') 1117320736 '6a1a2eb6d15622bf3c96857206351ba97e1af16c30d7a74ee38970e434e9407e'
    }
    'qwen4b' {
        Save-VerifiedAsset 'https://huggingface.co/bartowski/Qwen_Qwen3-4B-Instruct-2507-GGUF/resolve/ae44f08e1392f39c0e474af10c3ff8355c8b6688/Qwen_Qwen3-4B-Instruct-2507-Q3_K_M.gguf' (Join-Path $models 'Qwen_Qwen3-4B-Instruct-2507-Q3_K_M.gguf') 2075618016 '35295e9a0a42eff5ebc592412c754991c0b6cc36bf4f282b2a491b211476752d'
    }
    'qwen1.7b' {
        Save-VerifiedAsset 'https://huggingface.co/Qwen/Qwen3-1.7B-GGUF/resolve/90862c4b9d2787eaed51d12237eafdfe7c5f6077/Qwen3-1.7B-Q8_0.gguf' (Join-Path $models 'Qwen3-1.7B-Q8_0.gguf') 1834426016 '061b54daade076b5d3362dac252678d17da8c68f07560be70818cace6590cb1a'
    }
    'qwen3.5-2b' {
        Save-VerifiedAsset 'https://huggingface.co/bartowski/Qwen_Qwen3.5-2B-GGUF/resolve/7d26695454df6de5fbcce2e58681e62dae06ce43/Qwen_Qwen3.5-2B-Q4_K_M.gguf' (Join-Path $models 'Qwen_Qwen3.5-2B-Q4_K_M.gguf') 1396198496 '57a1085840f497d764a7fc5d346922dbde961efb54cc792ea81d694fd846a1d8'
    }
    'smollm3-3b' {
        Save-VerifiedAsset 'https://huggingface.co/bartowski/HuggingFaceTB_SmolLM3-3B-GGUF/resolve/86b3536ed1ca0dcb4716745642db4e6804bf3d32/HuggingFaceTB_SmolLM3-3B-Q4_K_M.gguf' (Join-Path $models 'HuggingFaceTB_SmolLM3-3B-Q4_K_M.gguf') 1915305792 '519732558d5fa7420ab058e1b776dcfe73da78013c2fe59c7ca43c325ef89132'
    }
}

$env:MILAN_FIXTURE_MODEL = $Model
$log = Join-Path $env:RUNNER_TEMP 'milan-scoped-model-effects.log'
$cpu = Get-CimInstance Win32_Processor
$machine = [ordered]@{
    processor = @($cpu | ForEach-Object { $_.Name.Trim() })
    cores = ($cpu | Measure-Object NumberOfCores -Sum).Sum
    logicalProcessors = [Environment]::ProcessorCount
    visibleMemoryKiB = $memory.TotalVisibleMemorySize
    freeMemoryKiB = $memory.FreePhysicalMemory
}
"MILAN_MODEL_HOST $($machine | ConvertTo-Json -Compress)" | Tee-Object -FilePath $log
$test = if ($Suite -eq 'public-research') {
    'assistant::agent::public_research::tests::hosted_public_topic_research_verifies_sources_and_report'
} else {
    'assistant::agent::desktop_goal::execution_lab::compare_local_planners_on_scoped_win32_goals'
}
& cargo test --locked --manifest-path src-tauri/Cargo.toml --lib $test -- --ignored --exact --nocapture | Tee-Object -FilePath $log -Append
exit $LASTEXITCODE
