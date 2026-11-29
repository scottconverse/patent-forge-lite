# SPDX-License-Identifier: MIT
# No app/installer execution, network, UI or Authenticode trust-store changes. Synthetic policy tests
# do not claim that a real candidate is signed; check-signed-installer.ps1 does that.
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/signing-policy.ps1"
$good = @{
    Record = @{
        file='intake-UNSIGNED.exe'; unsigned_sha256=('a'*64); signed_sha256=('b'*64)
        signed_bytes=123; signer_subject='CN=Scott Converse, O=Scott Converse, L=Longmont, S=co, C=US'
        signer_thumb=('C'*40); timestamp='CN=Microsoft Public RSA Time Stamping Authority'
        workflow_run='123456789'; status='Valid'
    }
    Signature = @{
        Status='Valid'
        SignerCertificate=@{Subject='CN=Scott Converse, O=Scott Converse, L=Longmont, S=co, C=US'; Thumbprint=('C'*40)}
        TimeStamperCertificate=@{Subject='CN=Microsoft Public RSA Time Stamping Authority'}
    }
    Sha256=('b'*64); Bytes=123; FileName='published.exe'; Checksum=(('b'*64)+"  published.exe`n")
    ExpectedRun='123456789'; ExpectedAsset='intake-UNSIGNED.exe'
    ExpectedUnsignedSha256=('a'*64); ExpectedSignedSha256=('b'*64); ExpectedBytes=123
}
$count=0
function Case([string]$Name, [scriptblock]$Change, [bool]$Accept=$false) {
    $args = $good | ConvertTo-Json -Depth 10 | ConvertFrom-Json -AsHashtable
    & $Change $args
    $errors = @(Get-SigningFailures @args)
    if (($errors.Count -eq 0) -ne $Accept) { throw "$Name failed: $($errors -join '; ')" }
    $script:count++
    Write-Output "PASS: $Name"
}
Case 'known intake and renamed publication file' {} $true
Case 'uppercase receipt hashes and thumbprint' {param($a) $a.Record.signed_sha256=$a.Record.signed_sha256.ToUpperInvariant(); $a.Record.unsigned_sha256=$a.Record.unsigned_sha256.ToUpperInvariant(); $a.Record.signer_thumb=$a.Record.signer_thumb.ToLowerInvariant()} $true
Case 'binary checksum marker' {param($a) $a.Checksum=('b'*64)+' *published.exe'} $true
Case 'missing receipt' {param($a) $a.Record=$null}
foreach ($key in @('file','unsigned_sha256','signed_sha256','signed_bytes','signer_subject','signer_thumb','timestamp','workflow_run','status')) {
    Case "missing $key" {param($a) $a.Record.Remove($key)}
}
Case 'wrong-case schema key' {param($a) $a.Record.Remove('file'); $a.Record['File']='intake-UNSIGNED.exe'}
Case 'wrong exact asset' {param($a) $a.Record.file='other.exe'}
Case 'wrong run' {param($a) $a.Record.workflow_run='1'}
Case 'wrong unsigned intake' {param($a) $a.Record.unsigned_sha256='d'*64}
Case 'malformed hash' {param($a) $a.Record.signed_sha256='bad'}
Case 'file hash mismatch' {param($a) $a.Sha256='d'*64}
Case 'receipt and file agree but independent hash differs' {param($a) $a.ExpectedSignedSha256='d'*64}
Case 'wrong receipt size' {param($a) $a.Record.signed_bytes=124}
Case 'wrong file size' {param($a) $a.Bytes=124}
Case 'non-integer size' {param($a) $a.Record.signed_bytes='123.5'}
Case 'same unsigned and signed bytes' {param($a) $a.Record.unsigned_sha256='b'*64; $a.ExpectedUnsignedSha256='b'*64}
Case 'Windows invalid signature' {param($a) $a.Signature.Status='HashMismatch'}
Case 'receipt invalid signature' {param($a) $a.Record.status='UnknownError'}
Case 'prefix publisher impersonation' {param($a) $a.Signature.SignerCertificate.Subject='CN=Scott Converse Evil, C=US'; $a.Record.signer_subject=$a.Signature.SignerCertificate.Subject}
Case 'publisher in OU not CN' {param($a) $a.Signature.SignerCertificate.Subject='CN=Someone Else, OU=CN=Scott Converse'; $a.Record.signer_subject=$a.Signature.SignerCertificate.Subject}
Case 'same CN but different organization' {param($a) $a.Signature.SignerCertificate.Subject='CN=Scott Converse, O=Other, C=US'; $a.Record.signer_subject=$a.Signature.SignerCertificate.Subject}
Case 'no signer' {param($a) $a.Signature.SignerCertificate=$null}
Case 'receipt subject mismatch' {param($a) $a.Record.signer_subject='CN=Other'}
Case 'thumbprint mismatch' {param($a) $a.Record.signer_thumb='D'*40}
Case 'no timestamp certificate' {param($a) $a.Signature.TimeStamperCertificate=$null}
Case 'receipt timestamp mismatch' {param($a) $a.Record.timestamp='CN=Other'}
Case 'checksum substring is not a line' {param($a) $a.Checksum='prefix '+$a.Checksum}
Case 'checksum wrong filename' {param($a) $a.Checksum=('b'*64)+'  other.exe'}
Case 'checksum extra line' {param($a) $a.Checksum+="anything`n"}
Case 'empty expectations' {param($a) $a.ExpectedRun=''; $a.ExpectedAsset=''; $a.ExpectedUnsignedSha256=''; $a.ExpectedSignedSha256=''; $a.ExpectedBytes=0}
Write-Output "RESULT: $count policy cases passed"
. "$PSScriptRoot/candidate-source-policy.ps1"
Assert-CandidateVersion '0.2.1' '0.2.1' 'v0.2.1'
foreach ($triple in @(@('0.2.1','0.2.1','v0.2.0'),@('0.2.1','0.2.0','v0.2.1'),@('','','v'),@('0.2.1','0.2.1','0.2.1'))) {
    $refused=$false
    try { Assert-CandidateVersion $triple[0] $triple[1] $triple[2] } catch { $refused=$true }
    if (-not $refused) { throw 'invalid version/tag accepted' }
}
$root=Split-Path -Parent $PSScriptRoot
$changes=@(Get-CandidateSourceChanges -Root $root -Baseline HEAD)
if ($changes.Count) { throw "unexpected dirty runtime source: $($changes -join ', ')" }
$refused=$false
try { Get-CandidateSourceChanges -Root $root -Baseline 'not-a-real-commit' | Out-Null } catch { $refused=$true }
if (-not $refused) { throw 'unknown source baseline accepted' }
$roots=@(& git -C $root rev-list --max-parents=0 HEAD)
if ($LASTEXITCODE -ne 0) { throw 'cannot inspect historical source fixture' }
$first=$roots[0].Trim()
$historical=@(Get-CandidateSourceChanges -Root $root -Baseline $first)
if ($historical.Count -eq 0) { throw 'changed historical runtime source was accepted as equivalent' }
$refused=$false
try { Get-CandidateSourceChanges -Root $root -Baseline HEAD -Target $first | Out-Null } catch { $refused=$true }
if (-not $refused) { throw 'nonancestor candidate source accepted' }
Write-Output 'RESULT: 9 version/tag/source policy cases passed'
# The intentional unknown-commit probe above leaves git's nonzero native exit code.
# Do not let the hosted pwsh wrapper mistake that expected refusal for test failure.
$global:LASTEXITCODE=0
exit 0
