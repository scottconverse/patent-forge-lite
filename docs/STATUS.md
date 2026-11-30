# Product status

Updated for the three-platform v0.2.1 publication authorized 2026-11-29 (local date).

**[Windows x64, Apple Silicon and Linux x64 v0.2.1 are public and stable](https://github.com/scottconverse/patent-forge-lite/releases/tag/v0.2.1).**
Windows has a separately signed app and installer; Mac is ad-hoc, not Developer ID signed or
notarized; Linux has no package signature. Historical v0.1.0 assets remain unchanged.
Exact archive/app/installer bytes, distinct source and resource revisions, signing runs and remaining
limits are in [RELEASE-MANIFEST.md](RELEASE-MANIFEST.md).
[ACCEPTANCE.md](ACCEPTANCE.md) is the evidence inventory, not a promise that every historical
test was rerun on the candidate.

## Source documentation versus immutable packages

The [current online manual](https://github.com/scottconverse/patent-forge-lite/blob/main/docs/USER-MANUAL.md)
supersedes older platform/publication instructions in bundled copies. Windows contains the tagged
manual; Mac/Linux user docs were pinned at `d814613`, and the Linux archive/README retains its
original private-candidate filename/wording. Stable publication changed none of those bytes or
proof limits. It did not rebuild, replace or recertify any archive or the six offline figures.

The published Windows installer has corrected beginner/technical/provider guidance, architecture and six
offline manual figures. The Windows source allowlist still has **53 files**. The original
double-signed beta has **47 files**, older documentation and no offline figures; it is preserved
with its original hashes and evidence, not relabeled as refreshed.

The separately authorized documentation-refresh installer/ZIP was built, double-signed,
freshly extracted and independently verified from packaging commit `0bf6050`: 53/53 pre/post
hashes, 52 source-file byte matches and six offline figures. Its installer starts `61a14231…`;
the new ZIP is `patent-forge-lite-0.2.1-windows-x64-docs-refresh.zip`.
The exact installer was published at tag `v0.2.1`, source commit
[519ad6b](https://github.com/scottconverse/patent-forge-lite/commit/519ad6b8195a4708f085e0e2ad7fd3e7689d1ddc).
The manifest records public links, full identities/receipts and the unchanged original ZIP.
Current source corrects publication wording; copies inside the signed installer are immutable.
Verify that Windows payload against the clean `v0.2.1` snapshot,
not newer source docs. The strict live comparator must reject both stale historical payloads
and an unchanged release checked against newer shipped-doc inputs; no exception is added.

## Exact Mac/Linux scope

- **Apple Silicon:** `patent-forge-lite-0.2.1-macos-arm64.zip` contains a `.app`, not a DMG.
  Runtime source is tag `519ad6b`; separate reviewed user resources are `d814613`.
  Built on macOS 27.2.1; archive extraction, hashes, versions and ad-hoc sealing were checked.
  **No app launch**, installed pass or Gatekeeper acceptance ran. It is not Developer ID signed
  or notarized. The plist/Mach-O floor **13.0** is metadata, **not validated runtime support**.
- **Linux:** `patent-forge-lite-0.2.1-linux-x64-candidate.tar.gz` keeps its original name
  under stable v0.2.1. The root is `patent-forge-lite-0.2.1-linux-x64/`. The 53-file allowlist
  reuses the unchanged tag ELF and separately pins user resources at `d814613`.
  It requires **glibc 2.39+ / Ubuntu 24.04-class**, not Ubuntu 22.04 or Debian 12.
  Exact-tag Ubuntu CI exercised the **identical ELF** under Xvfb/Mesa for ten seconds and
  observed a fresh profile; **no fresh clean-desktop test** or launch of this new archive ran.
  Extraction does not install menu/PATH/icon integration. There is no package signature.
- See [PLATFORM-RUNBOOK.md](PLATFORM-RUNBOOK.md) for runtime/dependency and acceptance limits.
  Package/static checks, historical Mac launches and native CI are not interactive acceptance.

## Exact Windows host result

The [silent host record](evidence/install/2026-11-29-windows-host/summary.md) reports
**setup exit 0 and uninstall exit 0** for the public 7,791,928-byte installer. Both actual
signatures and the installed app hash matched; user registration/shortcuts were created
and removed. No app or interactive wizard was launched. The pre-existing user-data
folder remained present; its project contents were not read or compared.
This is **not a clean-guest or interactive acceptance pass**. The Sandbox attempt was inconclusive.

The Rust workspace provides the GPUI desktop, CLI and compatibility API, four workflows,
immutable runs/checkpoints, revisions and exports. Consent, local-only real data, cancellation
and persistence have automated coverage. Test counts and platform proofs belong to their
dated records, not another stale summary on this page.

## Signing and packaging

The established CivicCast draft intake signs the **app first**, then a rebuilt installer
containing that signed app. Each executable has an exact run/asset/unsigned-hash receipt,
signed hash/size, valid Scott Converse Authenticode signature and timestamp.
No Azure credentials or setup are required here or from Scott.

`release.yml` is a manual, read-only **unsigned diagnostic builder**. It cannot create tags,
drafts or public releases. Publication is a separate authorized decision, after the exact
candidate checks in [PACKAGING.md](PACKAGING.md).

The Windows source recipe explicitly allowlists the manual, API guide, six named offline
figures and legal/font/prompt notices. No maintainer evidence is admitted.
Historical packages using a recursive docs wildcard included evidence despite an exclusion;
those bytes are rejected, not relabeled ready. Historical 12/12 upgrade evidence for the
single-signed installer is not evidence for the rebuilt double-signed candidate.

## Still unverified for the exact release

- Interactive installation, app first launch, upgrade/rollback and interactive uninstall.
  Silent host setup/removal above does not close these or establish project-content preservation.
- Isolated native-window input, clipboard, IME, save dialogs and GPU/driver behavior.
- Live local-model journeys, paid calls T17–T19, Gemini sign-in T8 and live PatentsView use.
- Exact-release installed or interactive acceptance on macOS and Linux. Their build/package,
  historical Mac hardware and identical-ELF Linux headless proofs retain their separate scopes.
- Real-data migration and any API cutover require their own authorization.

Scott authorized all three platforms as-is without new app tests. This later source-documentation
task changes no archive, tag or published Windows asset and launches neither desktop nor installer.

## Watch items

- Exact model rates were recorded 2026-11-27 and need provider-source verification before paid use.
- Polling/storage contention and long-editor memory use are not load-tested.
- Soft-wrap vertical cursor navigation and remaining editor/accessibility limits are recorded
  in the acceptance history; a green count does not close them.
