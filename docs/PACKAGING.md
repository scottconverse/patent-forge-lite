# Packaging and signing runbook

The Windows app is signed **before** it is embedded; the installer is signed **after**
packaging. Both must verify independently. Signing only the outer installer is insufficient.
`docs/RELEASE-MANIFEST.md` identifies exact bytes and their separate build/signing provenance.
Windows x64, Apple Silicon and Linux x64 [v0.2.2 are published](https://github.com/scottconverse/patent-forge-lite/releases/tag/v0.2.2).
The v0.2.1 release and historical v0.1.0 release remain published; preserve their immutable
bytes and tags.
No new tag or public release is authorized by this runbook.

## Public Mac/Linux archives and frozen resources

The public `.app` ZIP is `patent-forge-lite-0.2.2-macos-arm64.zip`, not a DMG.
It is **ad-hoc**, **not Developer ID signed or notarized**; no Gatekeeper acceptance is claimed,
and `spctl` rejects it with no ticket stapled. After publication the bundle launched under App
Translocation on macOS 27.2.1 and quit cleanly after 26 seconds. Built on macOS 27.2.1;
plist/Mach-O floor **13.0** is metadata, **not validated runtime support**.

The Linux archive is `patent-forge-lite-0.2.2-linux-x64.tar.gz`; its root is
`patent-forge-lite-0.2.2-linux-x64/`. It has no package signature and needs
**glibc 2.39 — Ubuntu 24.04-class or newer**. It restages the exact tag CI **identical ELF**,
not a recompile; after publication it ran headless on Linux Mint 22.3 for 90 seconds with no
window rendered, and **no fresh clean-desktop test** is claimed.

The historical v0.2.1 Mac ZIP and Linux `-candidate` tarball keep their original names and
`519ad6b` runtime tag with separately pinned `d814613` user resources. Both generations use
explicit allowlists and six unchanged offline figures. Source recipes/workflows that broadly copy docs
are development assembly, **not the audited release payload**; do not publish their output
unchanged. See [the manifest](RELEASE-MANIFEST.md) for exact identities and
[platform runbook](PLATFORM-RUNBOOK.md) for trust, dependency and acceptance limits.
The current online manual supersedes publication/setup wording in frozen docs only; it does
not replace the bundled Windows docs, Mac/Linux snapshots or older archive READMEs.

## Responsibility and credentials

Use the established [CivicCast signing intake](https://github.com/scottconverse/civiccast/blob/main/.github/workflows/sign-native-installer.yml).
**No Azure secrets, service principal, signing action or credential setup is needed in this
repository or from Scott.** This supersedes earlier instructions to copy three Azure secrets,
run a token preflight here, or set `no_publish=true` on this repository's old release workflow.
Historical commits and logs describe that obsolete design, not an operator task.

CivicCast owns its signing configuration: account `scottconverse-signing`, profile
`ScottConversePublic`, SHA-256, RFC3161 timestamp at `http://timestamp.acs.microsoft.com`.
Do not copy or print credentials. Its receipt is evidence to validate, not an authority to trust
without independently knowing the intake asset, unsigned hash and exact signing run.

## Manual diagnostic builder

`.github/workflows/release.yml` has **only** `workflow_dispatch`, read-only permissions, no
secrets, no signing action, no tag trigger and no publish job. Native tests/lint and the
workspace gates precede artifact creation. It emits:

- an unsigned app and an installer containing that unsigned app;
- exact SHA-256/size, source SHA, Rust/Inno versions and doc fingerprints;
- the unmistakable artifact label `windows-UNSIGNED-DIAGNOSTIC-NOT-FOR-PUBLICATION`.

These are diagnostics, **not** release-ready bytes. CI artifacts do not imply interactive
acceptance. Linux/macOS proofs remain separate; this Windows candidate establishes nothing
about their install, signing or live-provider behavior.

## Windows payload contract

`packaging/windows/patent-forge-lite.iss` uses an explicit allowlist:

- `pfl-desktop.exe`, the verified signed app;
- `README.txt` from `packaging/windows/README.txt`;
- `docs/USER-MANUAL.md` and `docs/API.md` (the manual's relative API link resolves);
- exactly `docs/figures/manual-01.svg` through `docs/figures/manual-06.svg`, named individually
  in the recipe (not `manual-*.svg`, which would admit `00`, `07` or other unreviewed files);
- root MIT/CC licences, legal notice and third-party notices;
- prompt templates with their attribution, icons and Barlow fonts with `fonts/OFL.txt`.

No recursive docs wildcard is permitted. Maintainer handoffs, manifests, signing instructions,
screenshots and **all `docs/evidence`** stay out of the installer. The old Inno `Excludes`
pattern did not exclude evidence; source inspection alone was not proof. Verify extraction.

The current source payload is **53 files**. The original double-signed beta's **47 files**
and packaging revision `7e7d069c4774f2f81e48595415a94881718d5c71` remain a historical
exact-byte record. That installer has older docs and no figures. Verify its historical
identity with the validator/source at that pinned revision; it is supposed to fail the
live current-source check after this refresh. Never add a comparator exception to bless it.

The separately named refreshed private ZIP was independently verified; its exact installer
remains the public Windows v0.2.1 asset, recorded in [RELEASE-MANIFEST.md](RELEASE-MANIFEST.md).
The 0.2.2 installer is a different 53-file payload from the repair.
Do not overwrite any release, the original ZIP, receipts,
candidate record or verification summary. Freeze the reviewed manual/API/figures and installer
inputs in a clean packaging commit before building; later source-doc commits do not rebuild them.

**Published bytes versus current docs:** publication-status corrections in source
`USER-MANUAL.md`, `API.md` and `packaging/windows/README.txt` do not update the copies inside a
signed installer. Run published-payload verification from a **clean checkout of that release's tag**
with its reviewed candidate record and `-SourceRef HEAD`. Newer `main` docs are not that
payload. The current exact-payload/publication gate is expected to reject older bytes
against changed shipped-doc inputs; do not weaken the comparator, relabel the packaging
revision or rebuild/sign just to make that comparison pass.

```powershell
python scripts/check-windows-package.py --self-test
python scripts/check-windows-package.py
# After nonexecuting extraction of the exact candidate (innounp -x into a fresh temp directory):
python scripts/check-windows-package.py --payload '<extracted-app-directory>'
```

The payload check requires the exact file set and byte equality with reviewed source for every
non-app file. The signed app is checked by its independently pinned hash and Authenticode.
Nothing is installed or launched by these checks. Do not run the old interactive upgrade harness
in a no-windows session. The separately authorized
[silent host setup/removal](evidence/install/2026-11-29-windows-host/summary.md) passed, exit 0/0,
without an app launch or project-content comparison. It is not a clean-guest or interactive pass.
Interactive install/upgrade/rollback and live-provider use remain unverified.

## App-first signing sequence (only when separately authorized)

1. Build the app from a recorded clean source commit with pinned Rust and `--locked`:
   `cargo build -p pfl-desktop --features native --release --locked`.
   Keep the unsigned app under a unique `-UNSIGNED.exe` intake name and record hash and size.
   Never overwrite the published v0.1.0 reference or reuse an arbitrary `target/` binary.
2. Send that exact app to CivicCast's **draft** intake, named
   `patentforgelite-app-intake-<sha8>-<unique-time>` with title `DO NOT PUBLISH`.
   Dispatch `sign-native-installer.yml` with the exact `release_tag`, `asset_name`,
   `expected_sha256`. The workflow name is historical; it can sign the native app too.
3. Identify the **exact run**, confirm its repo/workflow/revision and successful conclusion,
   and download artifact `signed-native-installer` from that run ID. Never select
   `gh run list --limit 1` or an artifact called “latest”. Inspect the receipt's run, exact
   case-sensitive intake filename and unsigned hash against the values recorded before dispatch.
4. Verify the signed app with `scripts/check-signed-installer.ps1` (despite its historical name,
   it handles either executable). Supply independent expectations, not values blindly extracted
   from the receipt:

   ```powershell
   pwsh -NoProfile -File scripts/check-signed-installer.ps1 `
     -Installer '<signed-app.exe>' -Receipt '<app-signing-receipt.json>' `
     -ExpectedRun '<exact-app-run>' -ExpectedAsset '<exact-app-UNSIGNED.exe>' `
     -ExpectedUnsignedSha256 '<known-unsigned-app-sha256>' `
     -ExpectedSignedSha256 '<reviewed-signed-app-sha256>' -ExpectedBytes <signed-app-bytes>
   ```

   A `.sha256` sidecar must contain exactly one sha256sum line naming that local file.
   Hash hex is case-insensitive; receipt field names and intake filenames are exact.
   The checker requires independent hash/size agreement, `Valid` from Windows and receipt,
   exact X.500 CN `Scott Converse`, matching signer subject/thumbprint, a nonempty matching
   timestamp certificate subject and signed bytes different from the unsigned intake.
5. Place **only that verified app** at the recipe's app input, then compile a new installer
   with an explicit version and a **unique output directory**:

   ```powershell
   & '<ISCC.exe>' /DAppVersion=0.2.2 /O'<unique-output-directory>' `
     packaging/windows/patent-forge-lite.iss
   ```

   Record the packaging commit separately from the app build commit. A later source-equivalent
   commit does not change where an existing binary was built. Record shipped file hashes at
   packaging time; source equivalence of Rust code alone says nothing about embedded docs.
6. Nonexecutingly extract the new unsigned installer. Require the exact signed app hash, both
   user docs and six figures, all notices/fonts/prompts, and **no evidence/unlisted file** before signing.
7. Send this exact rebuilt installer to a **different** CivicCast draft intake, record its
   unsigned hash, dispatch the same workflow and identify its exact run. Verify the returned
   signed installer with the same checker, independent installer expectations and its own receipt.
   Renaming is safe only when hashes are unchanged; the receipt keeps the intake filename.
8. Re-extract the signed result and repeat the content checks. Verify app and installer with
   Windows Authenticode and, when available, `signtool verify /pa /all /v`.
   Preserve both receipts, exact checksum lines, intake/run identifiers and extraction proof.
   A signature does not establish SmartScreen reputation or interactive acceptance.

Signing or deleting draft intakes is an external write and requires authorization. This pass
does not create a tag or public release. The receipt artifact has short retention: keep the
verified bytes and receipts together rather than depending on a future re-download.

## Read-only pre-publication gate

The independently reviewed candidate record names the version, `source_revision`,
`packaging_revision`, and `application`/`installer` entries. Each entry has `run`, `asset`,
`unsigned_sha256`, `signed_sha256` and `bytes`. Keep it with the proof, not with credentials.

```powershell
pwsh -NoProfile -File scripts/check-publication.ps1 `
  -CandidateRecord '<reviewed-candidate.json>' -IntendedTag v0.2.2 -SourceRef HEAD `
  -Application '<verified-signed-app.exe>' -Installer '<verified-installer.exe>' `
  -AppReceipt '<application-signing-receipt.json>' `
  -InstallerReceipt '<installer-signing-receipt.json>' `
  -ExtractedPayload '<fresh-extraction-of-that-exact-installer>'
```

It fails closed on tag/version/source disagreement, unknown or nonancestor build revisions,
runtime or packaging drift (including dirty/untracked source), wrong receipt provenance, invalid
signatures/checksums, a different embedded app, extra evidence or stale shipped docs.
It reads artifacts and the extracted directory; it does not sign, install, tag or publish.

`acceptance-check.ps1` is narrower: matrix and manifest must name the same **app source baseline**
revision, their version must agree with Cargo, and runtime source must remain equivalent.
Maintainer-only updates are allowed without pretending to rebuild. A passing acceptance check
is **not** artifact hash verification, packaging-doc freshness or publication approval.

## Publication is a separate authorized action

Windows v0.2.1 was separately authorized and published as-is on 2026-11-29 without the
proposed human beta. The later Mac/Linux additions were separately authorized as-is under
the same stable tag, without replacing existing Windows assets or changing any archive.
This documentation update does not edit the tag, archive bytes or release assets.
The instructions below govern any future separately authorized publication, not a command
to republish or overwrite the existing release.

Before any authorized publication, require a clean source tree, successful CI on the exact intended
commit, the pre-publication gate above, versioned release notes and both signature receipts.
For a new Windows release, use a new matching tag and refuse an existing release; do not use
`--clobber`, replace v0.1.0 or infer permission from this runbook. The Windows pre-publication
gate is not an additive multi-platform publisher and still rejects mismatched source/payloads.
Separately authorized additions must independently verify each exact archive and name-bound
checksum, preserve the tag/existing assets and add no unrelated or rejected artifacts.

The historical `612ab07a…` installer and its 12/12 interactive upgrade proof apply only to those
older single-signed bytes. The later rejected double-signed `3bc95cc0…` installer contained
maintainer docs/evidence. Neither establishes acceptance of a newly packaged candidate.
