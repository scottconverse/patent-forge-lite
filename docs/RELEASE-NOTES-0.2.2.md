# PatentForge Lite 0.2.2

Status: **published stable patch release** for Windows x64, Apple Silicon and Linux x64.
Annotated tag `v0.2.2` (object `940c1cca0f10256ee16b0777e7163d7df282ed20`) points at
commit [`f1d74e5`](https://github.com/scottconverse/patent-forge-lite/commit/f1d74e568db3a30b67658d9e5dec39907aabc05d).
The `v0.2.1` and `v0.1.0` releases, their tags and every asset remain published and unchanged.
This release does not replace or recertify an installed copy; upgrading is a separate action.

## What this patch changes

- **Searchable model picker**: the 37-model button wall in Execution setup is replaced by one
  field that is both model name and search, a bounded result list with explicit Configure, and
  a visible pending-versus-applied panel. Selection never configures.
- **Fail-closed Ollama locality**: native `/api/chat` and equivalent `/v1/chat/completions`
  generation require positive local GGUF metadata with no remote or ambiguous markers. Missing,
  malformed, older, changed or non-GGUF metadata is refused before inference; a typed locality
  refusal does not advance fallback.
- **Per-call provider attribution**: a successful stage records the provider that answered, not
  the first configured rung. The allowed plan is an allow-list, not a request ledger.
- **Research preservation**: rebuilding the stage resolver for Start or StartSelected keeps the
  configured research source, so dependent starts make no fresh feasibility query.
- **Setup layout**: the footer row wraps, child panels can shrink below content width, and two
  GPUI in-memory layout tests cover the 37-model and narrow-window cases. They do not exercise
  an OS window, GPU, mouse, focus, IME or accessibility.

## Download and verify

| Asset | Bytes | SHA-256 |
| --- | ---: | --- |
| [Windows x64 installer](https://github.com/scottconverse/patent-forge-lite/releases/download/v0.2.2/patent-forge-lite-0.2.2-x64.exe) | 7,846,968 | `85dda07dfe29811f6b5a5a5225669da2d0f550a1ca2d02202f23a70739b4aa00` |
| [Windows checksum](https://github.com/scottconverse/patent-forge-lite/releases/download/v0.2.2/patent-forge-lite-0.2.2-x64.exe.sha256) | 99 | — |
| [Apple Silicon arm64 .app ZIP](https://github.com/scottconverse/patent-forge-lite/releases/download/v0.2.2/patent-forge-lite-0.2.2-macos-arm64.zip) | 8,194,314 | `467d6b2306707ef2fd543f881ba88dff1dadb88f4b65c1ffd881b48f8fcfc754` |
| [macOS checksum](https://github.com/scottconverse/patent-forge-lite/releases/download/v0.2.2/patent-forge-lite-0.2.2-macos-arm64.zip.sha256) | 106 | — |
| [Linux x64 portable tarball](https://github.com/scottconverse/patent-forge-lite/releases/download/v0.2.2/patent-forge-lite-0.2.2-linux-x64.tar.gz) | 17,275,425 | `208d995ef3672f2c2ebc547f6b2388465324c8f46bddbaa8e6c5083eac21141f` |
| [Linux checksum](https://github.com/scottconverse/patent-forge-lite/releases/download/v0.2.2/patent-forge-lite-0.2.2-linux-x64.tar.gz.sha256) | 107 | — |

The Windows installer is Authenticode `Valid` with the exact Scott Converse publisher and a
Microsoft timestamp; its embedded app is 22,625,040 bytes, SHA-256
`6402c6a88ea64e42805a83ea0523a7d4629b6b72904bc42548c5097b2254a759`.
Compare `Get-FileHash <file> -Algorithm SHA256` with the value above and with the downloaded
checksum; do not execute a download whose checksum differs.

The Linux archive extracts to `patent-forge-lite-0.2.2-linux-x64/` and needs **glibc 2.39** —
Ubuntu 24.04-class or newer; nothing older. It is not a universal-distro package, has no package
signature and creates no menu or PATH entry.

## Verified after publication

- **Windows 11:** the signed installer was run over an existing v0.2.1 installation. The installed
  `pfl-desktop.exe` is 22,625,040 bytes, SHA-256
  `6402c6a88ea64e42805a83ea0523a7d4629b6b72904bc42548c5097b2254a759`, Authenticode `Valid`;
  HKCU registration reads 0.2.2, and both the Start-menu and desktop shortcuts are correct.
- **Linux Mint 22.3 x86_64 (kernel 7.0.0-44-generic, glibc 2.39):** the archive was downloaded
  anonymously, checksum-verified, extracted and executed. With an isolated data directory it
  started headless, created its workspace and stayed alive 90 seconds. No virtual display was
  available on that host, so no window was rendered or interacted with.
- **macOS 27.2.1 (26B131) arm64:** the bundle verified and carried a browser-form quarantine
  attribute on all 68 entries. `open` launched it under App Translocation; it ran 26 seconds and
  quit cleanly. It is ad-hoc signed and not notarized: `spctl` rejects it and no notarization
  ticket is stapled.

## Known limits

- **No live provider, sign-in, paid API, PatentsView or real-invention-data test** was run for
  these bytes. Provider behavior is covered by unit/integration and mock tests only.
- **Windows:** the upgrade over v0.2.1 was verified once on Windows 11. Rollback, uninstall, other
  Windows versions, a clean guest and interactive input/GPU passes remain untested; back up the
  existing installation and its data before upgrading. Valid signatures do not establish
  SmartScreen reputation. The earlier v0.2.1 silent host setup/removal does not transfer to these
  bytes.
- **macOS:** thin arm64, not Intel/universal and not a DMG. The bundle encodes macOS 13.0+, but
  that is metadata, not a validated runtime minimum. The signature is **ad-hoc only, not Developer
  ID signed or notarized**, so Gatekeeper can block the downloaded app and no Apple trust is
  established. A Finder double-click and a real browser download were not tested, and no
  installed or interactive pass ran.
- **Linux:** no window, input, GPU or desktop-integration behavior was tested, and no
  distribution-matrix test is claimed. The CI job kept the identical ELF alive for ten seconds
  under Xvfb/Mesa and created a fresh profile; the headless Mint run exercised the restaged
  archive itself.
- Historical 0.2.1 macOS/Linux proofs and hardware records do not establish acceptance of these bytes.

## Verification boundary

The source gates on the repaired tree were the workspace suite, the native desktop library suite,
formatting, strict clippy at both scopes, the offline documentation checks, the headless
landing-page check and the whitespace check. The workspace suite reported 428 passed / 0 failed /
2 ignored across 54 suites, and the native library suite 57 passed. Native CI run
[46799629477](https://github.com/scottconverse/patent-forge-lite/actions/runs/46799629477)
then passed on Windows, macOS arm64 and Ubuntu 24.04 at tag `v0.2.2`, including the headless Linux
launch and the acceptance matrix.

No real provider, CLI sign-in or real invention data was used. Native-window findings are
recorded separately in the workstream evidence; these notes claim no interactive acceptance,
and the post-publication checks above stay within the hosts and passes they name. Published and
installed v0.2.1 remains exposed to the cloud-backed-Ollama
and older first-rung attribution behaviour described in the current documentation.

## Packaging

The Windows installer and the macOS ZIP were built from `55a9f00`; the annotated tag ended at
`f1d74e5`, whose only later change is release-record documentation, and the installer payload does
not contain those records. The Linux archive is a deterministic restage of the ELF from the
`v0.2.2` CI artifact plus Git-blob resources from `f1d74e5`. Exact hashes, signing runs, payload
inventory and resource pins are in [RELEASE-MANIFEST.md](RELEASE-MANIFEST.md).

The release page hosts six assets: the three platform archives and their three filename-bound
`.sha256` sidecars. All six were downloaded anonymously after publication and matched the sizes
and SHA-256 values above.

The README and manual bundled inside these artifacts were packaged before the documentation
flip, so they still call 0.2.2 a release candidate and describe v0.2.1. The repository
documentation and the release page are canonical. The artifacts are immutable and were not
rebuilt for wording.
