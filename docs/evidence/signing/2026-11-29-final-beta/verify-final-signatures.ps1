# Read-only verification of the two exact recovered signing outputs.
# Never launches either executable. Writes only the evidence output requested.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$RecoveryRoot,
    [Parameter(Mandatory)][string]$OutputPath
)
$ErrorActionPreference = 'Stop'
$publisher = 'CN=Scott Converse, O=Scott Converse, L=Longmont, S=co, C=US'
$specs = @(
    @{
        kind = 'application'
        folder = 'app'
        file = 'pfl-desktop-0.2.1-UNSIGNED.exe'
        run = '46228096460'
        unsigned = '6f4d346d54be5326a511ccb8cfa0bfa4ae14cc7001ead6c47e881e5fa13ce838'
        signed = 'fcca311785bd973edddcc975c7e6d2c2759e5e3edf7b96f3722604b0a0e15bf8'
        signed_bytes = 22299408
    },
    @{
        kind = 'installer'
        folder = 'installer'
        file = 'patent-forge-lite-0.2.1-UNSIGNED.exe'
        run = '46228218492'
        unsigned = '0043955f54d664cc934e08042c1913942858c4b6e43105ffcf1c6a8c981ff9b2'
        signed = '3bc95cc06738b3c933050bc62633b9b204fd4ce722a24f8d439b07c08b6267ac'
        signed_bytes = 12396200
    }
)
$results = foreach ($spec in $specs) {
    $dir = Join-Path $RecoveryRoot $spec.folder
    $exe = Join-Path $dir $spec.file
    $receipt = Get-Content -LiteralPath (Join-Path $dir 'signing-receipt.json') -Raw | ConvertFrom-Json
    $files = @(Get-ChildItem -LiteralPath $dir -File)
    if ($files.Count -ne 2 -or @(Get-ChildItem -LiteralPath $dir -Filter '*.exe').Count -ne 1) {
        throw "Unexpected artifact members for $($spec.kind)"
    }
    $file = Get-Item -LiteralPath $exe
    $hash = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant()
    $sig = Get-AuthenticodeSignature -LiteralPath $exe
    $checks = [ordered]@{
        exact_intake_filename = $receipt.file -ceq $spec.file
        exact_workflow_run = "$($receipt.workflow_run)" -ceq $spec.run
        expected_unsigned_sha256 = $receipt.unsigned_sha256 -ceq $spec.unsigned
        pinned_signed_sha256 = $hash -ceq $spec.signed
        signed_hash_matches_receipt = $hash -ceq $receipt.signed_sha256
        size_matches_receipt = $file.Length -eq [int64]$receipt.signed_bytes
        size_matches_pin = $file.Length -eq $spec.signed_bytes
        receipt_valid = $receipt.status -ceq 'Valid'
        authenticode_valid = "$($sig.Status)" -ceq 'Valid'
        exact_publisher = $sig.SignerCertificate.Subject -ceq $publisher
        receipt_publisher_matches = $receipt.signer_subject -ceq $sig.SignerCertificate.Subject
        signer_thumbprint_matches = $receipt.signer_thumb -ceq $sig.SignerCertificate.Thumbprint
        timestamp_present = $null -ne $sig.TimeStamperCertificate
        timestamp_matches_receipt = $receipt.timestamp -ceq $sig.TimeStamperCertificate.Subject
        microsoft_timestamp_authority = $sig.TimeStamperCertificate.Subject.StartsWith('CN=Microsoft Public RSA Time Stamping Authority,')
        signed_differs_from_unsigned = $hash -cne $spec.unsigned
    }
    foreach ($entry in $checks.GetEnumerator()) {
        if (-not $entry.Value) { throw "$($spec.kind): $($entry.Key) failed" }
    }
    [ordered]@{
        kind = $spec.kind
        recovered_artifact_filename = $spec.file
        unsigned_sha256 = $spec.unsigned
        signed_sha256 = $hash
        signed_bytes = $file.Length
        signing_run_id = $spec.run
        signing_run_url = "https://github.com/scottconverse/civiccast/actions/runs/$($spec.run)"
        authenticode_status = "$($sig.Status)"
        signer_subject = $sig.SignerCertificate.Subject
        signer_thumbprint = $sig.SignerCertificate.Thumbprint
        timestamper_subject = $sig.TimeStamperCertificate.Subject
        timestamper_thumbprint = $sig.TimeStamperCertificate.Thumbprint
        checks = $checks
    }
}
$evidence = [ordered]@{
    checked_at_utc = [DateTime]::UtcNow.ToString('o')
    method = 'SHA-256, exact receipt pins, Get-AuthenticodeSignature; neither executable launched'
    checks_passed = ($results | ForEach-Object { $_.checks.Count } | Measure-Object -Sum).Sum
    results = @($results)
}
$evidence | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath $OutputPath -Encoding utf8NoBOM
$results | ForEach-Object { "$($_.kind): $($_.signed_sha256), $($_.signed_bytes) bytes, $($_.authenticode_status)" }
"PASS: $($evidence.checks_passed) signature/receipt assertions"
