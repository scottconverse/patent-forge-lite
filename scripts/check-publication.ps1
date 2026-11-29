# SPDX-License-Identifier: MIT
# Read-only, Windows pre-publication gate. Does not create a tag, release, draft or signature.
# CandidateRecord must contain independently reviewed intake values and separate app/package
# source-equivalence/packaging revisions, not values inferred from an arbitrary receipt.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$CandidateRecord,
    [Parameter(Mandatory)][string]$Application,
    [Parameter(Mandatory)][string]$Installer,
    [Parameter(Mandatory)][string]$AppReceipt,
    [Parameter(Mandatory)][string]$InstallerReceipt,
    [Parameter(Mandatory)][string]$ExtractedPayload,
    [Parameter(Mandatory)][string]$IntendedTag,
    [string]$SourceRef='HEAD'
)
$ErrorActionPreference='Stop'
. "$PSScriptRoot/candidate-source-policy.ps1"
try {
    $root=Split-Path -Parent $PSScriptRoot
    $target=(& git -C $root rev-parse --verify "$SourceRef^{commit}").Trim()
    if ($LASTEXITCODE -ne 0) { throw 'unknown intended source ref' }
    $head=(& git -C $root rev-parse HEAD).Trim()
    if ($LASTEXITCODE -ne 0 -or $target -cne $head) { throw 'intended source ref must resolve to current HEAD' }
    $dirty=@(& git -C $root status --porcelain=v1)
    if ($LASTEXITCODE -ne 0 -or $dirty.Count) { throw 'publication requires a clean source tree' }
    $record=Get-Content -LiteralPath $CandidateRecord -Raw | ConvertFrom-Json -AsHashtable
    $cargo=Get-Content (Join-Path $root 'Cargo.toml') -Raw
    $version=[regex]::Match($cargo,'(?m)^version\s*=\s*"(\d+\.\d+\.\d+)"').Groups[1].Value
    Assert-CandidateVersion $version $record.version $IntendedTag
    $installerVersion=(Get-Item -LiteralPath $Installer).VersionInfo
    $parts=$version.Split('.')
    if ($installerVersion.ProductMajorPart -ne [int]$parts[0] -or $installerVersion.ProductMinorPart -ne [int]$parts[1] -or
        $installerVersion.ProductBuildPart -ne [int]$parts[2] -or $installerVersion.ProductPrivatePart -ne 0) {
        throw 'installer product version differs from intended tag'
    }
    $changes=@(Get-CandidateSourceChanges $root $record.source_revision $SourceRef)
    if ($changes.Count) { throw "runtime source differs from candidate baseline: $($changes -join ', ')" }
    $packageChanges=@(Get-CandidateSourceChanges -Root $root -Baseline $record.packaging_revision -Target $SourceRef -Paths @('packaging/windows'))
    if ($packageChanges.Count) { throw "packaging source differs: $($packageChanges -join ', ')" }
    foreach ($pair in @(@('application',$Application,$AppReceipt), @('installer',$Installer,$InstallerReceipt))) {
        $asset=$record[$pair[0]]
        & "$PSScriptRoot/check-signed-installer.ps1" -Installer $pair[1] -Receipt $pair[2] `
            -ExpectedRun $asset.run -ExpectedAsset $asset.asset -ExpectedUnsignedSha256 $asset.unsigned_sha256 `
            -ExpectedSignedSha256 $asset.signed_sha256 -ExpectedBytes $asset.bytes
        if ($LASTEXITCODE -ne 0) { throw "$($pair[0]) verification failed" }
    }
    $embedded=Join-Path $ExtractedPayload 'pfl-desktop.exe'
    if ((Get-FileHash -LiteralPath $embedded -Algorithm SHA256).Hash -ine $record.application.signed_sha256) { throw 'payload does not contain the exact signed app' }
    # This proves every allowed payload file, not just filenames or maintainer-doc exemptions.
    # Extract the exact independently pinned installer nonexecutingly before calling this gate.
    & python "$PSScriptRoot/check-windows-package.py" --payload $ExtractedPayload
    if ($LASTEXITCODE -ne 0) { throw 'extracted package differs from reviewed source; repackage and re-sign' }
    Write-Output "PASS: pre-publication checks for $IntendedTag at $SourceRef; no tag or release created"
    exit 0
} catch { Write-Error "REFUSED: $($_.Exception.Message)" -ErrorAction Continue; exit 1 }
