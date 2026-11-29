# SPDX-License-Identifier: MIT
# Exercise the real checker's entry point with altered copies, never edit repo evidence.
$ErrorActionPreference='Stop'
$root=Split-Path -Parent $PSScriptRoot
$body=Get-Content (Join-Path $root 'docs/ACCEPTANCE.md') -Raw
$temp=Join-Path ([IO.Path]::GetTempPath()) ("pfl-matrix-policy-"+[guid]::NewGuid().ToString('N'))
[void][IO.Directory]::CreateDirectory($temp)
$count=0
function Case([string]$Name,[string]$Text,[int]$Exit,[string]$Reason='') {
    $file=Join-Path $temp 'matrix.md'
    [IO.File]::WriteAllText($file,$Text)
    $output=(& pwsh -NoLogo -NoProfile -File "$PSScriptRoot/acceptance-check.ps1" -Acceptance $file 2>&1 | Out-String)
    $code=$LASTEXITCODE
    if ($code -ne $Exit -or ($Reason -and $output -notmatch [regex]::Escape($Reason))) { throw "$Name failed: exit $code; $output" }
    $script:count++
    Write-Output "PASS: $Name"
}
try {
    Case 'current matrix, manifest and runtime source agree' $body 0
    Case 'matrix cannot cite a different revision' ([regex]::Replace($body,'\| Revision \| `[0-9a-f]+` \|','| Revision | `deadbeef` |')) 1 'FAIL  matrix and manifest name the same candidate source revision'
    Case 'matrix version must match Cargo and manifest' ([regex]::Replace($body,'\| Candidate version \|[^\r\n]+','| Candidate version | 99.99.99 |')) 1 'FAIL  matrix, manifest and Cargo agree on the version'
    Case 'summary must match actual rows' ([regex]::Replace($body,'\| pass \| \d+ \|','| pass | 99999 |')) 1 'FAIL  the summary matches the rows'
    $missing=[regex]::new('docs/evidence/[A-Za-z0-9_\-/]+(?:\.[A-Za-z0-9]+)?').Replace($body,'docs/evidence/__missing_policy_fixture__.json',1)
    if ($missing -ceq $body) { throw 'no evidence citation found for negative fixture' }
    Case 'a missing evidence file fails closed' $missing 1 'FAIL  every evidence path named exists'
    Write-Output "RESULT: $count acceptance entry-point cases passed"
} finally {
    # Only this test's known temporary file/directory, never a repository or installer.
    Remove-Item -LiteralPath (Join-Path $temp 'matrix.md') -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath $temp
}
$global:LASTEXITCODE=0
exit 0
