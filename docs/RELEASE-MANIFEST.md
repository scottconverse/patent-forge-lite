# Release manifest: three-platform v0.2.2 and immutable historical releases

This is exact-byte provenance, not a claim that every artifact was built from the current HEAD.
**[Windows x64, Apple Silicon and Linux x64 v0.2.2 are public and stable](https://github.com/scottconverse/patent-forge-lite/releases/tag/v0.2.2).**
The v0.2.1 release (eight assets) and v0.1.0 release (six assets), their tags and their proof
remain published and unchanged. Stable publication does not turn package/static checks into
installed or interactive acceptance.

## Published v0.2.2, 2026-12-02

| Field | Value |
| --- | --- |
| Revision | `ef84e79` |
| Branch | `main` |
| Candidate version | `0.2.2` |
| Release tag | `v0.2.2`, annotated object `940c1cca0f10256ee16b0777e7163d7df282ed20`, commit `f1d74e568db3a30b67658d9e5dec39907aabc05d` |

The `Candidate version` row name is retained because the acceptance checker reads it; the value is
the released version. `Revision` is the runtime-source baseline: the 0.2.2 runtime sources are
identical to `ef84e79`, and later commits are documentation only. It is not a binary-build
attestation.

### Published assets

All six were downloaded anonymously after publication; sizes and SHA-256 values matched the
staged files and the GitHub asset digests.

| Asset | Bytes | SHA-256 |
| --- | ---: | --- |
| [patent-forge-lite-0.2.2-x64.exe](https://github.com/scottconverse/patent-forge-lite/releases/download/v0.2.2/patent-forge-lite-0.2.2-x64.exe) | 7,846,968 | `85dda07dfe29811f6b5a5a5225669da2d0f550a1ca2d02202f23a70739b4aa00` |
| [patent-forge-lite-0.2.2-x64.exe.sha256](https://github.com/scottconverse/patent-forge-lite/releases/download/v0.2.2/patent-forge-lite-0.2.2-x64.exe.sha256) | 99 | `0515c66b0e2ec56b270c1687e0297cb8b38a42ec50b72011137f505b35ff611c` |
| [patent-forge-lite-0.2.2-macos-arm64.zip](https://github.com/scottconverse/patent-forge-lite/releases/download/v0.2.2/patent-forge-lite-0.2.2-macos-arm64.zip) | 8,194,314 | `467d6b2306707ef2fd543f881ba88dff1dadb88f4b65c1ffd881b48f8fcfc754` |
| [patent-forge-lite-0.2.2-macos-arm64.zip.sha256](https://github.com/scottconverse/patent-forge-lite/releases/download/v0.2.2/patent-forge-lite-0.2.2-macos-arm64.zip.sha256) | 106 | `1781e9128363165fd45fef6d9bc2ccbfb6c6b0124b90661695c95efb68f03e55` |
| [patent-forge-lite-0.2.2-linux-x64.tar.gz](https://github.com/scottconverse/patent-forge-lite/releases/download/v0.2.2/patent-forge-lite-0.2.2-linux-x64.tar.gz) | 17,275,425 | `208d995ef3672f2c2ebc547f6b2388465324c8f46bddbaa8e6c5083eac21141f` |
| [patent-forge-lite-0.2.2-linux-x64.tar.gz.sha256](https://github.com/scottconverse/patent-forge-lite/releases/download/v0.2.2/patent-forge-lite-0.2.2-linux-x64.tar.gz.sha256) | 107 | `53b8d1cdf2207e6c518345c1e2eeea94dae485d3ebf746fcb7eb28bb409528d7` |

### Artifact provenance

- **Windows app:** `pfl-desktop-0.2.2.exe`, built at `ef84e79`, CivicCast signing run
  `46797961000`. **22,625,040 bytes**, SHA-256
  `6402c6a88ea64e42805a83ea0523a7d4629b6b72904bc42548c5097b2254a759`, Authenticode `Valid`,
  exact Scott Converse publisher, thumbprint `63DAE023D0919FED55833695B6B56B864A8ECEEA`,
  Microsoft timestamp.
- **Windows installer:** built at `55a9f00` with Inno Setup `/DAppVersion=0.2.2`, embedding that
  signed app; CivicCast signing run `46798694957`. Unsigned 7,831,335 bytes,
  `708543a5…`; signed 7,846,968 bytes, `85dda07d…`, Authenticode `Valid` with the same publisher.
  Nonexecuting extraction found exactly **53 files** with no evidence or unlisted file; payload
  inventory `c7400bae675229de48464a1de30ef8984b45e6c1046806bf2b47b9a2e371a846`, identical
  before and after signing. The payload does not contain this manifest or `ACCEPTANCE.md`.
  After publication the signed installer was run over an existing v0.2.1 installation on
  Windows 11 (see [Post-publication verification](#post-publication-verification)).
- **macOS:** built at `55a9f00` on macOS 27.2.1 with Rust 1.98.1. Thin arm64 `.app` ZIP, not a DMG
  or Intel/universal build; 54 regular bundle files, 21,826,403 bytes unpacked; both plist versions
  `0.2.2`; packaged executable 21,247,840 bytes,
  `1d592d58b2f864d912bfd1c8da779f0cb4b1b791384c9fbe2613c8bb70715c9d`. Extraction, 50-resource
  byte comparison, safe archive members and strict ad-hoc seal verification passed.
  **Ad-hoc, not Developer ID signed or notarized**, no Gatekeeper acceptance. After publication
  the bundle was verified on macOS 27.2.1 (26B131) arm64, carried a browser-form quarantine
  attribute on all 68 entries, and launched under App Translocation for 26 seconds before
  quitting cleanly; `spctl` rejects it and no ticket is stapled.
  Plist/Mach-O floor **13.0** is metadata, **not validated runtime support**.
- **Linux:** deterministic restage from manual native run
  [46799629477](https://github.com/scottconverse/patent-forge-lite/actions/runs/46799629477),
  artifact `15566442753`, ELF member 52,437,656 bytes,
  `659df5dd692975fc7fc78a218ca8e6f3436da551019b96b50ee68e808f105514`, plus 52 Git-blob resources
  from `f1d74e5`. Root `patent-forge-lite-0.2.2-linux-x64/`, 53 files and 10 directories.
  The ELF was not recompiled or edited; it is byte-identical to the CI member. Requires
  **glibc 2.39** — Ubuntu 24.04-class or newer, nothing older — has no package signature, and
  was executed after publication on Linux Mint 22.3 x86_64 (kernel 7.0.0-44-generic), headless
  with an isolated data directory, staying alive 90 seconds with no window rendered. CI kept the
  identical ELF alive for ten seconds under Xvfb/Mesa and observed a fresh profile;
  **no fresh clean-desktop test** ran.
- **CI:** run `46799629477` passed all three jobs at tag `v0.2.2` (Windows 15m50s, macOS 14m26s,
  Ubuntu 21m34s), including the Linux headless launch and the acceptance matrix. CI artifacts are
  build evidence, not installed acceptance.

The 0.2.2 installer and macOS ZIP were built before the final docs-only commits, so their bundled
copies still call 0.2.2 a release candidate and describe v0.2.1; this manifest and the online
manual supersede that wording without changing the bytes. No tag was moved during publication, no
earlier asset was overwritten, and the release remained published (not a draft or prerelease).

### Post-publication verification

These checks ran after the release was published and changed no asset, tag or signature.

| Check | Record |
| --- | --- |
| Windows 11 install over v0.2.1 | Signed installer run; installed version 0.2.2; `pfl-desktop.exe` 22,625,040 bytes, SHA-256 `6402c6a88ea64e42805a83ea0523a7d4629b6b72904bc42548c5097b2254a759`, Authenticode `Valid` with the Scott Converse publisher; HKCU registration 0.2.2; both Start-menu and desktop shortcuts correct. Rollback and uninstall were not exercised. |
| Linux Mint 22.3 x86_64 (kernel 7.0.0-44-generic) | Archive downloaded anonymously, checksum verified, extracted and executed headless with an isolated data directory; workspace created; process alive 90 seconds; no window rendered or interacted with because no virtual display was available. No GPU, input or distribution-matrix test. |
| macOS 27.2.1 (26B131) arm64 | Bundle verified; browser-form quarantine attribute on all 68 entries; launched with `open` under App Translocation, ran 26 seconds and quit cleanly. Ad-hoc signed, not notarized; `spctl` rejects it and no ticket is stapled. No Finder double-click or real browser download. |

No live provider, sign-in, paid API, PatentsView or real-invention-data use was part of these
checks.

## Public Apple Silicon and Linux additions, same v0.2.1 tag

These exact archives were authorized as-is, with their name-bound checksum files.
The Linux `-candidate` filename and bundled private-candidate wording are inherited packaging
facts, not a separate release version. No tag or existing Windows asset was replaced.

| Asset | Bytes | SHA-256 |
| --- | ---: | --- |
| [patent-forge-lite-0.2.1-macos-arm64.zip](https://github.com/scottconverse/patent-forge-lite/releases/download/v0.2.1/patent-forge-lite-0.2.1-macos-arm64.zip) | 8,108,229 | `2094f59957310e48ac21e93d3580e1c6e936f3250ebed1d91a7953faa0379c0b` |
| [patent-forge-lite-0.2.1-linux-x64-candidate.tar.gz](https://github.com/scottconverse/patent-forge-lite/releases/download/v0.2.1/patent-forge-lite-0.2.1-linux-x64-candidate.tar.gz) | 17,188,464 | `429594ed537810c4cd0f3df5c0fd9828dcf07a9ff847b41cee39d9f09d589191` |

Matching checksum files:
[Mac `.zip.sha256`](https://github.com/scottconverse/patent-forge-lite/releases/download/v0.2.1/patent-forge-lite-0.2.1-macos-arm64.zip.sha256),
[Linux `.tar.gz.sha256`](https://github.com/scottconverse/patent-forge-lite/releases/download/v0.2.1/patent-forge-lite-0.2.1-linux-x64-candidate.tar.gz.sha256).

- **Runtime source:** immutable tag `v0.2.1` peeled commit
  `519ad6b8195a4708f085e0e2ad7fd3e7689d1ddc`, not the later docs HEAD.
- **Resources:** separately pinned Git blobs from
  `d814613b6002b898233849bd2ddcc89f99d7aa26`, explicit user-doc/figure/legal/prompt/font/icon
  allowlists, not recursive maintainer-doc copies. Linux additionally has a new platform README.
- **Mac:** thin arm64, both plist versions 0.2.1; 54 regular bundle files, 50 canonical
  source-resource comparisons. Rust 1.98.1 release build on macOS 27.2.1 with deployment target
  13.0 and nonpersonal source-path remapping. Packaged executable SHA-256
  `d2c71125e2882a1dceda2acffee7c6e47628cad9dc124e74ad8c3d90b80986ce`,
  21,024,640 bytes. Archive extraction and strict ad-hoc seal verification passed.
  **Ad-hoc, not Developer ID signed or notarized**, no Apple-trusted identity or Gatekeeper
  acceptance. `.app` ZIP, not a DMG; no Intel/universal build. Plist/Mach-O floor **13.0**
  is metadata, **not validated runtime support**. **No app launch** or installed/interactive pass ran.
- **Linux:** 53 files/10 directories; all 51 source resources equal pinned Git blobs,
  all 53 file hashes/modes and safe names checked; fresh packaging processes produced identical
  tar and ZIP bytes. Actual root: `patent-forge-lite-0.2.1-linux-x64/`.
  Reused ELF SHA-256 `13f5fcf213b718cf883200d0383faf51e87cb56fa537accc2fa49c1d44f2261f`,
  52,195,888 bytes, from exact tag CI run
  [46285214532](https://github.com/scottconverse/patent-forge-lite/actions/runs/46285214532),
  artifact `15320282525`; no recompile or edit. Strong **GLIBC_2.39** requirement,
  glibc 2.39+ / Ubuntu 24.04-class baseline, no package signature.
  Exact-tag Xvfb/Mesa proof observed this **identical ELF** alive ten seconds and a fresh profile;
  **no fresh clean-desktop test** or launch of the newly assembled archive ran.
- **Scope:** checksums, content/privacy heuristics, metadata and local integrity checks are
  not unknown-secret guarantees, a complete SBOM/license clearance or native/GPU/provider acceptance.

Use the [current online manual](https://github.com/scottconverse/patent-forge-lite/blob/main/docs/USER-MANUAL.md)
and [platform runbook](PLATFORM-RUNBOOK.md) for current setup. The Windows tagged docs,
Mac/Linux `d814613` snapshots and Linux README keep their original wording and bytes.
Online corrections do not rebuild, replace or recertify these immutable archives/figures.

## Public Windows release, 2026-11-29

Published at **2026-11-29T16:39:56Z**, release ID **462498086**, not a draft or prerelease.
The annotated `v0.2.1` tag dereferences to
[519ad6b8195a4708f085e0e2ad7fd3e7689d1ddc](https://github.com/scottconverse/patent-forge-lite/commit/519ad6b8195a4708f085e0e2ad7fd3e7689d1ddc).
Scott explicitly chose publication of the exact refreshed installer as-is without the proposed
human beta. No rebuild or re-sign was performed for publication.

At the initial Windows publication, these four assets were independently downloaded anonymously with HTTP 200;
their local hashes/sizes matched the approved candidate and GitHub digests:

| Asset | Bytes | SHA-256 |
| --- | ---: | --- |
| [patent-forge-lite-0.2.1-x64.exe](https://github.com/scottconverse/patent-forge-lite/releases/download/v0.2.1/patent-forge-lite-0.2.1-x64.exe) | 7,791,928 | `61a142318cff555eae0881222bcbbf57cde6fbf34facc53b830709aade81e388` |
| [patent-forge-lite-0.2.1-x64.exe.sha256](https://github.com/scottconverse/patent-forge-lite/releases/download/v0.2.1/patent-forge-lite-0.2.1-x64.exe.sha256) | 98 | `41f8b25aa385aa73d9a70811d6ac86f013dc373abc867b2da02258895818bd34` |
| [application-signing-receipt.json](https://github.com/scottconverse/patent-forge-lite/releases/download/v0.2.1/application-signing-receipt.json) | 651 | `5f57dede5e072a823597b73a9833e66c7f3efbee7b0c25f933714f681d302f44` |
| [installer-signing-receipt.json](https://github.com/scottconverse/patent-forge-lite/releases/download/v0.2.1/installer-signing-receipt.json) | 673 | `4cadeff78a3d9e024db310e03c53df5dca3859360f5e582a9775c54b99d00660` |

The [separate host record](evidence/install/2026-11-29-windows-host/summary.md) later verified
silent setup and uninstall, exit **0/0**, without launching the app. It checked the
pre-existing user-data folder's presence only, not project contents. The Sandbox attempt
was inconclusive; neither a clean-guest nor interactive acceptance pass is claimed.

## Frozen documentation-refresh packaging, 2026-11-29

The published recipe carries **53 files**, including six offline manual SVGs and corrected
manual/API content. The original signed installer and ZIP recorded below contain **47 files**
with older docs and no figures. Their hashes, receipts, candidate pins and evidence are
preserved unchanged as historical proof, not reassigned to the refreshed source.

A separate private documentation-refresh bundle was verified and delivered, as recorded below.
Its exact installer is now the public Windows release above; the private ZIP itself was not uploaded.
Current source publication wording in the manual/API/README can be newer than the tagged copies.
The signed installer, candidate pins and original verification evidence are unchanged.
To verify published payload bytes, use a clean checkout of `v0.2.1`, not newer `main` docs.
The live exact-byte comparator must reject a mismatch; it has no published-release exemption.
The original payload is expected to fail today's exact current-source validator. For historical
verification use its pinned `7e7d069` packaging source/validator, not a weakened live comparator.

## Verified 53-file documentation-refresh delivery

| Item | Exact value |
| --- | --- |
| Version / variant | `0.2.1` / `docs-refresh` |
| Packaging commit | `0bf6050556b58523cfade075ee8a4fae34e37bca` |
| Application | Reused exact signed `fcca3117…` app below, run [46228096460](https://github.com/scottconverse/civiccast/actions/runs/46228096460); no app rebuild or new build-commit attestation |
| Installer intake | `patent-forge-lite-0.2.1-x64-docs-refresh-UNSIGNED.exe` |
| Unsigned SHA-256 / bytes | `e2aa7b2a1017e912d5c468e548425c972d92b635e177e0045f57d26a65a9f72c` / 7,776,293 |
| Installer signing run | [46279550689](https://github.com/scottconverse/civiccast/actions/runs/46279550689), successful |
| Signing workflow revision | `d5ef02d87a55ba5d19850dfa6f63fdcdb7a79bac` |
| Delivery installer | `patent-forge-lite-0.2.1-x64.exe` |
| Signed SHA-256 / bytes | `61a142318cff555eae0881222bcbbf57cde6fbf34facc53b830709aade81e388` / 7,791,928 |
| PE file / product version | `0.2.1` / `0.2.1` |
| Returned signing artifact | `15317805816`, archive SHA-256 `65aefdcda871231d64586455dbd359c54936c4e1ca8dff709120cb8e141977d5` |
| Signatures | App and installer independently Authenticode `Valid`, exact Scott Converse publisher, matching per-file receipt certificate and Microsoft timestamp; SignTool zero errors/warnings |

Independent fresh nonexecuting extraction of the exact unsigned and signed installers found
**53/53 identical payload hashes**, also equal to the pre-signing inventory. The signed app is
the independently pinned app; **52/52 non-app files equal the frozen packaging source**.
All six standalone SVGs opened offline headlessly with JavaScript disabled and zero non-file
requests. No evidence/unlisted file shipped. The privacy heuristic found zero hits in 48
text/SVG files; it is not a scan of binaries or unknown secret formats.

The full read-only `check-publication.ps1` passed with independent run/asset/hash/size pins,
actual signatures, checksums and a fresh extraction. The old 47-file candidate is refused
against current packaging; no freshness comparison was weakened.

Shared File Space: **`patent-forge-lite/patent-forge-lite-0.2.1-windows-x64-docs-refresh.zip`**,
revision 1, **7,284,551 bytes**, SHA-256
`a0c82dfce9f42dc900aa77017a852a1a066be28d1533d7c187dd9211fadf9d8d`.
Its five entries are the installer, its checksum, both raw signing receipts and the verification
summary. Shared ZIP hash/size, exact entry set, contained installer hash/size and support-file
bytes were independently verified. The original ZIP below remains unchanged.

Pins: [RELEASE-CANDIDATE-0.2.1-DOCS-REFRESH.json](RELEASE-CANDIDATE-0.2.1-DOCS-REFRESH.json).
Sanitized evidence: [verification summary](evidence/signing/2026-11-29-docs-refresh/verification-summary.json)
and [installer checksum](evidence/signing/2026-11-29-docs-refresh/patent-forge-lite-0.2.1-x64.exe.sha256).
Those signing/extraction checks installed or ran neither executable. The later silent-host
setup/removal is separately scoped above; it did not launch the app.
Later documentation commits do not change this packaging commit or the delivered bytes.

## Original 47-file beta provenance (immutable)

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

## Original verified signed application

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

## Original verified clean installer

| Item | Exact value |
| --- | --- |
| Delivery filename | `patent-forge-lite-0.2.1-x64.exe` |
| Intake asset | `patent-forge-lite-0.2.1-x64-UNSIGNED.exe` |
| CivicCast run | [46233688635](https://github.com/scottconverse/civiccast/actions/runs/46233688635) |
| Signing workflow revision | `31be16ab8769853fc91679e9cdc4befdbeedb44d` |
| Packaging revision | `7e7d069c4774f2f81e48595415a94881718d5c71` |
| Unsigned SHA-256 | `6123789d0146564b79ae40246b5e582c4a7c933eed6d9892ee0d46d5a5983ba9` |
| Unsigned bytes | 7,753,409 |
| Signed SHA-256 | `ed2a1f3636ee3a78c61acef1afe611a3f66b45c952a4cc2088ae064b1545f3cc` |
| Signed bytes | 7,769,048 |
| Signature | Authenticode `Valid`, same exact Scott Converse publisher as the app, matching Microsoft timestamp; SignTool reported zero warnings/errors |

Nonexecuting extraction before and after signing found exactly 47 payload files with 47/47
identical hashes. All 46 non-app files equal the exact packaging revision, and the embedded app
equals the signed `fcca3117…` bytes above. The only docs are API.md and USER-MANUAL.md; required
notices, prompts, icon and licensed fonts are present; evidence and maintainer docs are absent.
The privacy heuristic found zero hits in 42 text files, not a general proof of absence of
private data or unknown secret formats.

Evidence: `docs/evidence/signing/2026-11-29-clean-beta/verification-summary.json` and the adjacent
installer `.sha256`. Both raw signing receipts are retained in the delivery ZIP. Independently
reviewed machine-readable pins are in [RELEASE-CANDIDATE-0.2.1.json](RELEASE-CANDIDATE-0.2.1.json).
The exact-payload check is run against a fresh clean checkout: a Git-equivalent older working
copy can still have different physical line endings. Neither executable was installed or run.

## Original workstream delivery (not a public release)

Shared File Space path: `patent-forge-lite/patent-forge-lite-0.2.1-windows-x64.zip`, revision 1,
7,261,530 bytes, SHA-256 `c624ec1ea03f7adf49407a0ab8afee0225d301ba279d6bda743851953045b0e1`.
It contains the installer, its checksum, application/installer signing receipts and the
verification summary. The installer remains unpublished and untagged; human/live beta checks
below remain open. This original ZIP does not contain the documentation refresh.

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
- Silent host setup/removal of the v0.2.1 public installer passed without an app launch.
  The v0.2.2 installer was installed once over v0.2.1 on Windows 11, and the restaged Linux
  archive ran headless on Linux Mint 22.3; rollback, uninstall, a clean guest, native input/GPU
  behavior, Gatekeeper acceptance and live-provider use remain unverified.
- No local model, paid provider, sign-in or live PatentsView query is exercised by these checks.
- Historical Windows proof only: the older Linux tarball `7e9046edaa7a112a6915ecdd19423ff7d2817cefe54a9ef3aba66ef3fdcd3a07`
  was built from `3535022` and launched headlessly; the Mac hardware record is at
  `docs/evidence/macos/20261125T023619Z/`. Neither proves equivalence to this Windows candidate.
- Builds are not claimed bit-reproducible across machines. Hashes identify actual measured bytes.

Build/signing instructions: [PACKAGING.md](PACKAGING.md). No Azure setup or credential
copy is required in this repository; the established CivicCast intake supersedes old advice.
