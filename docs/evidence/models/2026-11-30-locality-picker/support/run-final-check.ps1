param(
    [Parameter(Mandatory)][ValidatePattern('^[a-z-]+$')][string]$Name,
    [Parameter(Mandatory)][string[]]$CargoArgs
)
$root = 'C:\Users\scott\Documents\Codex\PatentForgeLite'
$scratch = 'C:\Users\scott\AppData\Local\Temp\pfl-model-picker-review-20261130-d9be'
Set-Location $root
$env:CARGO_TARGET_DIR = Join-Path $root 'target'
$env:CARGO_BUILD_JOBS = '2'
$env:CARGO_NET_OFFLINE = 'true'
$env:PATH = "$env:SystemRoot\System32;C:\Users\scott\.cargo\bin"
$env:GIT_TERMINAL_PROMPT = '0'
$env:GCM_INTERACTIVE = 'Never'
$log = Join-Path $scratch "$Name.log"
& cargo @CargoArgs *> $log
$code = $LASTEXITCODE
Write-Output "Cargo check $Name exited $code. Log: $log"
exit $code
