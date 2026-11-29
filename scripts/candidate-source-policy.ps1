# SPDX-License-Identifier: MIT
# Source equivalence, not a claim that an old artifact was rebuilt at HEAD.
function Get-CandidateSourceChanges(
    [string]$Root, [string]$Baseline, [string]$Target = 'HEAD',
    [string[]]$Paths = @('crates','Cargo.toml','Cargo.lock','rust-toolchain.toml','.cargo','.gitattributes','assets','prompts','fixtures')
) {
    if ([string]::IsNullOrWhiteSpace($Baseline) -or [string]::IsNullOrWhiteSpace($Target)) { throw 'missing candidate source revision' }
    & git -C $Root merge-base --is-ancestor $Baseline $Target 2>$null
    if ($LASTEXITCODE -ne 0) { throw 'candidate source revision must be a known ancestor of the intended source ref' }
    $changed = @(& git -C $Root diff --name-only $Baseline $Target -- $Paths)
    if ($LASTEXITCODE -ne 0) { throw 'cannot compare candidate source' }
    $dirty = @(& git -C $Root diff --name-only $Target -- $Paths)
    if ($LASTEXITCODE -ne 0) { throw 'cannot compare working source' }
    $untracked = @(& git -C $Root ls-files --others --exclude-standard -- $Paths)
    if ($LASTEXITCODE -ne 0) { throw 'cannot inspect untracked source' }
    @($changed + $dirty + $untracked) | Where-Object { $_ -notmatch '[\\/]tests?[\\/]|[\\/]examples?[\\/]' } | Sort-Object -Unique
}

function Assert-CandidateVersion([string]$Version, [string]$CandidateVersion, [string]$IntendedTag) {
    if ($Version -cnotmatch '\A\d+\.\d+\.\d+\z' -or $CandidateVersion -cne $Version -or $IntendedTag -cne "v$Version") {
        throw 'intended tag, Cargo and candidate versions must match exactly'
    }
}
