# Historical proof, not current-candidate acceptance

The original 12/12 result in `upgrade.json` applies to the single-signed installer
SHA-256 `612ab07a13b7293304d1a320a6e9e80aeb7a1ad14a8180baddc63ae982bfe3dc`,
signed by CivicCast run [46227809293](https://github.com/scottconverse/civiccast/actions/runs/46227809293).
Its embedded app was unsigned (`6f4d346d…`); the JSON's replacement hashes are application
hashes, not installer hashes. The local synthetic workspace path has been replaced with a
placeholder; measured outcomes and identifiers have not been relabeled.

This predates app-first signing and the explicit user-doc allowlist. It does **not** apply
to a rebuilt double-signed installer, including rejected run
[46228218492](https://github.com/scottconverse/civiccast/actions/runs/46228218492).
See `docs/RELEASE-MANIFEST.md` for current exact-byte provenance and beta limits.
No interactive harness was rerun for the finishing pass.
