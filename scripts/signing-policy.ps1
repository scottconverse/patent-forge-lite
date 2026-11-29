# SPDX-License-Identifier: MIT
# Pure policy shared by the read-only checker and its synthetic tests. No signature bypass
# parameter is exposed by the executable checker.
function Get-SigningFailures {
    param(
        [System.Collections.IDictionary]$Record, $Signature,
        [string]$Sha256, [long]$Bytes, [string]$FileName, [string]$Checksum,
        [string]$ExpectedRun, [string]$ExpectedAsset,
        [string]$ExpectedUnsignedSha256, [string]$ExpectedSignedSha256, [long]$ExpectedBytes
    )
    $hex = '\A[0-9a-fA-F]{64}\z'
    if ($ExpectedRun -cnotmatch '\A[1-9][0-9]*\z') { 'invalid expected run id' }
    if ([string]::IsNullOrWhiteSpace($ExpectedAsset) -or $ExpectedAsset -match '[/\\]') { 'invalid expected asset name' }
    if ($ExpectedUnsignedSha256 -cnotmatch $hex -or $ExpectedSignedSha256 -cnotmatch $hex -or $ExpectedBytes -le 0) { 'invalid independent hash/size expectations' }
    foreach ($key in @('file','unsigned_sha256','signed_sha256','signed_bytes','signer_subject','signer_thumb','timestamp','workflow_run','status')) {
        if ($null -eq $Record -or @($Record.Keys) -cnotcontains $key -or [string]::IsNullOrWhiteSpace([string]$Record[$key])) {
            "receipt missing exact field: $key"
        }
    }
    if ($null -eq $Record) { return }
    if ($Record.file -cne $ExpectedAsset) { 'receipt asset differs from the known intake' }
    if ([string]$Record.workflow_run -cne $ExpectedRun) { 'receipt run differs from the known signing run' }
    if ([string]$Record.unsigned_sha256 -cnotmatch $hex -or $Record.unsigned_sha256 -ine $ExpectedUnsignedSha256) { 'unsigned intake hash mismatch' }
    if ([string]$Record.signed_sha256 -cnotmatch $hex -or $Record.signed_sha256 -ine $ExpectedSignedSha256 -or $Sha256 -ine $ExpectedSignedSha256) { 'signed file hash mismatch' }
    [long]$receiptBytes = 0
    if (-not [long]::TryParse([string]$Record.signed_bytes, [ref]$receiptBytes) -or $receiptBytes -ne $ExpectedBytes -or $Bytes -ne $ExpectedBytes) { 'signed size mismatch' }
    if ($Record.signed_sha256 -ieq $Record.unsigned_sha256) { 'signed bytes equal unsigned intake' }
    if ($Record.status -cne 'Valid' -or [string]$Signature.Status -cne 'Valid') { 'signature status is not Valid' }
    $subject = [string]$Signature.SignerCertificate.Subject
    if ($subject -cne 'CN=Scott Converse, O=Scott Converse, L=Longmont, S=co, C=US') { 'signer is not the exact expected publisher subject' }
    # Decode the X.500 subject so CN=Scott Converse Evil, OU=CN=Scott Converse, escaped
    # commas and substring matches cannot impersonate the expected common name.
    try {
        $dn = [System.Security.Cryptography.X509Certificates.X500DistinguishedName]::new($subject)
        $cn = @($dn.Decode([System.Security.Cryptography.X509Certificates.X500DistinguishedNameFlags]::UseNewLines) -split '\r?\n' |
            Where-Object { $_ -cmatch '^CN=' })
        if ($cn.Count -ne 1 -or $cn[0] -cne 'CN=Scott Converse') { 'publisher is not exactly Scott Converse' }
    } catch { 'signer subject is not a valid distinguished name' }
    if ($Record.signer_subject -cne $subject) { 'receipt signer subject mismatch' }
    $thumb = [string]$Signature.SignerCertificate.Thumbprint
    if ($thumb -cnotmatch '\A[0-9a-fA-F]{40,64}\z' -or $Record.signer_thumb -ine $thumb) { 'receipt signer thumbprint mismatch' }
    $timestamp = [string]$Signature.TimeStamperCertificate.Subject
    if ([string]::IsNullOrWhiteSpace($timestamp) -or $Record.timestamp -cne $timestamp) { 'missing or mismatched timestamp' }
    # Exactly one sha256sum line naming the publication filename, never a substring.
    $line = '\A(?i:' + [regex]::Escape($Sha256) + ') [ *]' + [regex]::Escape($FileName) + '(?:\r?\n)?\z'
    if ($Checksum -cnotmatch $line) { 'checksum must be one exact hash/filename line' }
}
