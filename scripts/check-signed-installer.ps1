# SPDX-License-Identifier: MIT
# Read-only check for either a signed app or installer. Expected values must come from the
# independently identified CivicCast intake/run, not be copied blindly from the receipt.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Installer,
    [Parameter(Mandatory)][string]$Receipt,
    [Parameter(Mandatory)][string]$ExpectedRun,
    [Parameter(Mandatory)][string]$ExpectedAsset,
    [Parameter(Mandatory)][string]$ExpectedUnsignedSha256,
    [Parameter(Mandatory)][string]$ExpectedSignedSha256,
    [Parameter(Mandatory)][long]$ExpectedBytes
)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/signing-policy.ps1"
try {
    $file = Get-Item -LiteralPath $Installer
    if ($file.PSIsContainer) { throw 'expected an executable file' }
    $record = Get-Content -LiteralPath $Receipt -Raw | ConvertFrom-Json -AsHashtable
    $sha = (Get-FileHash -LiteralPath $file.FullName -Algorithm SHA256).Hash
    $signature = Get-AuthenticodeSignature -LiteralPath $file.FullName
    $checksum = Get-Content -LiteralPath "$($file.FullName).sha256" -Raw
    $failures = @(Get-SigningFailures -Record $record -Signature $signature -Sha256 $sha `
        -Bytes $file.Length -FileName $file.Name -Checksum $checksum `
        -ExpectedRun $ExpectedRun -ExpectedAsset $ExpectedAsset `
        -ExpectedUnsignedSha256 $ExpectedUnsignedSha256 -ExpectedSignedSha256 $ExpectedSignedSha256 `
        -ExpectedBytes $ExpectedBytes)
    if ($failures.Count) { throw ($failures -join '; ') }
    Write-Output "PASS: $($file.Name), $($file.Length) bytes, SHA-256 $($sha.ToLowerInvariant()), CivicCast run $ExpectedRun; receipt, exact publisher, timestamp and checksum agree"
    exit 0
} catch {
    Write-Error "REFUSED: $($_.Exception.Message)" -ErrorAction Continue
    exit 1
}
