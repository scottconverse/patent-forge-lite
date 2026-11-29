# Signing validation record

The old same-repository Azure credential preflight and its synthetic release checker are
superseded by the CivicCast app-first signing intake. No credentials are required here.

The source checks now exercise receipt provenance, exact publisher/timestamp/hash/size,
checksum-line matching, intended version/tag/source rules, manual read-only workflow
semantics, and the explicit Windows payload allowlist. These are policy tests, not evidence
that a particular installer was installed or accepted interactively.

Only reviewed clean-candidate evidence belongs here. Recovery artifacts and rejected
payload files are deliberately excluded. Exact final signing runs and hashes belong in
`docs/RELEASE-MANIFEST.md`; final live and interactive verification is beta-deferred.
