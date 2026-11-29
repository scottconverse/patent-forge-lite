# Windows candidate manifest

This is exact-byte provenance, not a claim that every artifact was built from the current HEAD.
The only public release remains **v0.1.0**, unchanged. No new tag/release is created by this pass.

| Field | Value |
| --- | --- |
| Revision | `a7e4656` |
| App source-equivalence baseline (full) | `a7e4656d7c83252a2c7793666352a5ffff5bd8d6` |
| Packaging source | `7e7d069` — explicit Windows user-doc allowlist |
| Branch | `main` |
| Candidate version | `0.2.1` |
| Licence | MIT application; CC BY-SA 4.0 prompts; SIL OFL Barlow fonts |

The app's unsigned bytes were reused, not rebuilt during this pass. Its signing receipt identifies
those bytes, not a Git build commit or compiler invocation. `a7e4656` is the inherited source
baseline, checked for runtime-source equivalence; it is not a new binary-build attestation.
Later workflow, checker, evidence and maintainer-document commits do not rebuild this app.
The acceptance gate checks runtime-source equivalence, not identity of the installer build tree.
`check-publication.ps1` additionally checks packaging revision, exact extracted payload bytes,
intended tag/version and both signatures against independently known intake values.

## Verified signed application

| Item | Exact value |
| --- | --- |
| Intake asset | `pfl-desktop-0.2.1-UNSIGNED.exe` |
| CivicCast run | [46228096460](https://github.com/scottconverse/civiccast/actions/runs/46228096460) |
| Signing workflow revision | `2933460e6bbe1b2f0c6c8272929eff67be9c822f` |
| Unsigned SHA-256 | `6f4d346d54be5326a511ccb8cfa0bfa4ae14cc7001ead6c47e881e5fa13ce838` |
| Signed SHA-256 | `fcca311785bd973edddcc975c7e6d2c2759e5e3edf7b96f3722604b0a0e15bf8` |
| Signed bytes | 22,299,408 |
| Signature | Windows Authenticode `Valid`; exact subject `CN=Scott Converse, O=Scott Converse, L=Longmont, S=co, C=US`; timestamped by Microsoft Public RSA Time Stamping Authority |

The final clean-installer handoff must retain both receipts and its extraction proof.
The signed app is reusable only
after the exact run, intake asset, unsigned hash, signed hash/size, receipt and live
Authenticode checks agree. A newer HEAD must never be substituted as its build revision.

## Clean installer

The replacement uses packaging commit `7e7d069`, embeds the verified signed app above, and
ships only user docs plus required legal/prompt/font files. Its unsigned intake is
`patent-forge-lite-0.2.1-x64-UNSIGNED.exe`, 7,753,409 bytes, SHA-256
`6123789d0146564b79ae40246b5e582c4a7c933eed6d9892ee0d46d5a5983ba9`.
Nonexecuting preflight found exactly 47 payload files (46 byte-compared with packaging commit
`7e7d069c4774f2f81e48595415a94881718d5c71`, plus the exact signed app); the two user docs
and required notices are present, evidence is absent, and the privacy heuristic found zero hits
in 42 text files. A heuristic is not a general proof of absence of private data.
Its own exact signing receipt and
post-sign extraction must be recorded before it is called ready. Earlier signed installers
below are not substitutes.

## Superseded or rejected installers (never publish)

| Installer | SHA-256 | Bytes | Disposition |
| --- | --- | --- | --- |
| Single-signed, run [46227809293](https://github.com/scottconverse/civiccast/actions/runs/46227809293) | `612ab07a13b7293304d1a320a6e9e80aeb7a1ad14a8180baddc63ae982bfe3dc` | 12,386,104 | Outer signature valid, embedded app unsigned; historical 12/12 upgrade proof applies **only** here |
| Its unsigned intake | `16f761c1db61db6bbeebb97b925cf63f4e63a6f31201e929e076b5a6f93fd747` | 12,370,467 | Historical build, not a final candidate |
| Double-signed but rejected, run [46228218492](https://github.com/scottconverse/civiccast/actions/runs/46228218492) | `3bc95cc06738b3c933050bc62633b9b204fd4ce722a24f8d439b07c08b6267ac` | 12,396,200 | Exact signed app embedded, but extraction found maintainer docs/evidence and obsolete signing/acceptance claims |
| Rejected installer's unsigned intake | `0043955f54d664cc934e08042c1913942858c4b6e43105ffcf1c6a8c981ff9b2` | 12,380,564 | Same rejected payload, never ready for publication |

The old Inno evidence exclusion was ineffective. These artifacts are not relabeled or reused as
clean candidates. `docs/evidence/upgrade/HISTORICAL-20261129.md` scopes the historical claim;
no interactive upgrade proof was run on a rebuilt double-signed candidate.

## Preserved published reference

The published v0.1.0 signed Windows asset remains SHA-256
`84da4443f0929a9f12ae7148b397acc150d96c6442185cd9acbe780aa194edbb`,
7,856,696 bytes. The distinct historical unsigned local reference is
`624f731cea661176ae9989bbba6234ee633af3d8b49314e0c151307b340c7f37`,
7,837,495 bytes. Do not overwrite or reissue either as a newer build.

## Scope and limits

- Signature/receipt checks and nonexecuting extraction are not installed or interactive acceptance.
- Final install/upgrade/rollback, native input/GPU behavior and live-provider use are beta-deferred.
- No local model, paid provider, sign-in or live PatentsView query is exercised by these checks.
- Windows only. The Linux tarball `7e9046edaa7a112a6915ecdd19423ff7d2817cefe54a9ef3aba66ef3fdcd3a07`
  was built from `3535022` and launched headlessly; the Mac hardware record is at
  `docs/evidence/macos/20261125T023619Z/`. Neither proves equivalence to this Windows candidate.
- Builds are not claimed bit-reproducible across machines. Hashes identify actual measured bytes.

Build/signing instructions: [PACKAGING.md](PACKAGING.md). No Azure setup or credential
copy is required in this repository; the established CivicCast intake supersedes old advice.
