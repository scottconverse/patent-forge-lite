# Product status

Updated for the three-platform v0.2.2 publication authorized 2026-12-02 (local date).

**[Windows x64, Apple Silicon and Linux x64 v0.2.2 are public and stable](https://github.com/scottconverse/patent-forge-lite/releases/tag/v0.2.2).**
Windows has a separately signed app and installer; Mac is ad-hoc, not Developer ID signed or
notarized; Linux has no package signature. The v0.2.1 release, its eight assets and its tag remain
published and unchanged; historical v0.1.0 assets also remain unchanged.
Exact archive/app/installer bytes, distinct source and resource revisions, signing runs and remaining
limits are in [RELEASE-MANIFEST.md](RELEASE-MANIFEST.md).
[ACCEPTANCE.md](ACCEPTANCE.md) is the evidence inventory, not a promise that every historical
test was rerun on the 0.2.2 bytes.

## Shipped model-picker and locality repair

**2026-12-02, published from annotated tag `v0.2.2` (commit `f1d74e5`).** The repair now ships
in the 0.2.2 Windows installer and Mac/Linux archives. An installed or earlier v0.2.1 copy is
not replaced by that publication and remains exposed to the Ollama cloud-on-local-address bug:
loopback identifies the server address, not where its selected model executes. An older fallback
checkpoint can also record the first configured rung instead of the answering rung. Neither the
0.2.1 Local label nor that historical receipt is a privacy attestation. Keep confidential
invention data away from cloud or unverified models, and upgrade deliberately.

The shipped contracts require positive Ollama local GGUF metadata without
remote/ambiguous markers, rechecked before each native or equivalent `/v1`
generation. Cloud/unverified Ollama refusals send no inference request and
do not silently try a fallback. Metadata probes contain the model identifier,
not invention prompts. Arbitrary local proxies can still forward traffic or
misreport metadata; a loopback URL is not an end-to-end locality guarantee.
Older/incomplete Ollama metadata and non-GGUF formats are intentionally blocked.
Distinct generic loopback adapters retain their trusted adapter/address policy;
they are not GGUF-verified by that exception. The
[provider policy](PROVIDERS.md#the-rules-that-are-enforced-and-where) states the
exact fields and bounded discovery behavior.

The picker adds bounded searchable selection and explicit configuration,
with textual Local, Cloud/off-device, Unverified and Replay distinctions. Configured
baseline, selected override, permitted plan and successful checkpoint provider are
different facts. A Local fallback result does not prove an earlier Cloud attempt
sent nothing; older runs cannot be repaired by relabeling their saved snapshots.
Unknown historical provider kinds also decode as Replay for safe compatibility;
that lossy normalization is not evidence that the old run used fixtures or made
no live call. Explicit Replay configured now is a separate no-model-inference choice.

Automated source integration checks passed on the frozen repair tree: **428
workspace tests passed, 2 live-machine probes ignored; 55 native-feature unit tests
passed at gate time, 57 in the final pre-release rerun**. Formatting, workspace/native
strict Clippy and the Windows native dev build also passed; CI repeated the suites on all
three platforms at the release tag. See the
[source-only verification record](evidence/models/2026-11-30-locality-picker/summary.md)
for exact commands and limits. These are not distinct-test totals to add together.

No native window or real model/service was opened for the source gates, and no installed
profile was touched by the build, signing or publication. Native interaction remains
unobserved. The acceptance checker now reads the 0.2.2 records and fails if runtime sources
drift from the pinned baseline; it adds no installed-acceptance row.

## Source documentation versus immutable packages

The [current online manual](https://github.com/scottconverse/patent-forge-lite/blob/main/docs/USER-MANUAL.md)
supersedes older platform/publication instructions in bundled copies. The 0.2.2 Windows installer
and macOS bundle carry their documentation from `55a9f00`; the Linux archive pins its 52 user
resources at `f1d74e5`.
Those bundled copies predate this flip and can still call 0.2.2 unreleased or carry older
v0.1.0 wording. Publication changed none of those bytes or proof limits. It did not rebuild,
replace or recertify the earlier v0.2.1 archive, its six offline figures or the original 47-file beta.

The v0.2.1 Windows installer has corrected beginner/technical/provider guidance, architecture and six
offline manual figures. The v0.2.1 Windows source allowlist still has **53 files**. The original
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

## Exact 0.2.2 Mac/Linux scope

- **Apple Silicon:** `patent-forge-lite-0.2.2-macos-arm64.zip` (8,194,314 bytes,
  `467d6b23…`) contains a `.app`, not a DMG. Runtime source is `55a9f00`; the tag commit is
  `f1d74e5`, which differs from it only in release records. Built on macOS 27.2.1 with Rust
  1.98.1; archive extraction, 54-file inventory, hashes, versions and ad-hoc sealing were checked.
  **No app launch**, installed pass or Gatekeeper acceptance ran. It is not Developer ID signed
  or notarized. The plist/Mach-O floor **13.0** is metadata, **not validated runtime support**.
- **Linux:** `patent-forge-lite-0.2.2-linux-x64.tar.gz` (17,275,425 bytes, `208d995e…`).
  The root is `patent-forge-lite-0.2.2-linux-x64/`. The archive is a deterministic restage of
  the ELF from exact-tag CI run 46799629477 plus 52 Git-blob resources; the ELF is 52,437,656
  bytes, `659df5dd…`, and was not recompiled or edited. The 53-file allowlist requires
  **glibc 2.39+ / Ubuntu 24.04-class**, not Ubuntu 22.04 or Debian 12.
  Exact-tag Ubuntu CI exercised the **identical ELF** under Xvfb/Mesa for ten seconds and
  observed a fresh profile; **no fresh clean-desktop test** or launch of this restaged archive ran.
  Extraction does not install menu/PATH/icon integration. There is no package signature.
- The v0.2.1 Mac/Linux archives remain published under their original names and bytes; their
  proof does not transfer to the 0.2.2 files.
- See [PLATFORM-RUNBOOK.md](PLATFORM-RUNBOOK.md) for runtime/dependency and acceptance limits.
  Package/static checks, historical Mac launches and native CI are not interactive acceptance.

## Exact Windows 0.2.2 result

The public installer is **7,846,968 bytes**, SHA-256 `85dda07d…`; its embedded app is
**22,625,040 bytes**, SHA-256 `6402c6a8…`. Both are Authenticode `Valid` with the exact
Scott Converse publisher and a Microsoft timestamp. Nonexecuting extraction found the
expected **53-file payload** (inventory `c7400bae…`), including the signed app and no
maintainer evidence.

This installer was **not installed, upgraded or launched**. No install wizard, rollback,
clean-guest or interactive acceptance pass ran. The earlier v0.2.1
[silent host record](evidence/install/2026-11-29-windows-host/summary.md) reports
**setup exit 0 and uninstall exit 0** for the 7,791,928-byte v0.2.1 installer, no app launch,
and user-data folder presence only, not project contents. Those results belong to the older
bytes and do not transfer to 0.2.2.

The Rust workspace provides the GPUI desktop, CLI and compatibility API, four workflows,
immutable runs/checkpoints, revisions and exports. Consent, local-only real data, cancellation
and persistence have automated coverage. Test counts and platform proofs belong to their
dated records, not another stale summary on this page.

## Signing and packaging

The established CivicCast draft intake signs the **app first**, then a rebuilt installer
containing that signed app. Each executable has an exact run/asset/unsigned-hash receipt,
signed hash/size, valid Scott Converse Authenticode signature and timestamp. For 0.2.2 the
app came from CivicCast run `46797961000`; the installer from run `46798694957`.
No Azure credentials or setup are required here or from Scott.

`release.yml` is a manual, read-only **unsigned diagnostic builder**. It cannot create tags,
drafts or public releases. Publication is a separate authorized decision, after the exact
candidate checks in [PACKAGING.md](PACKAGING.md). The 0.2.2 publication used the existing
annotated tag `v0.2.2` and created one release; it did not move a tag or overwrite an asset.

The Windows source recipe explicitly allowlists the manual, API guide, six named offline
figures and legal/font/prompt notices. No maintainer evidence is admitted.
Historical packages using a recursive docs wildcard included evidence despite an exclusion;
those bytes are rejected, not relabeled ready. Historical 12/12 upgrade evidence for the
single-signed installer is not evidence for any rebuilt candidate.

## Still unverified for the exact release

- Interactive installation, app first launch, upgrade/rollback and interactive uninstall for
  0.2.2. The older v0.2.1 silent host setup/removal does not close these or establish
  project-content preservation.
- Isolated native-window input, clipboard, IME, save dialogs and GPU/driver behavior.
- Live local-model journeys, paid calls T17–T19, Gemini sign-in T8 and live PatentsView use.
- Exact-release installed or interactive acceptance on macOS and Linux. Their build/package,
  historical Mac hardware and identical-ELF Linux headless proofs retain their separate scopes.
- Real-data migration and any API cutover require their own authorization.

The 0.2.2 archives and installer were authorized as-is without new app tests. Publication
changed no tag, no earlier archive and no installed copy, and launched neither desktop nor installer.

## Watch items

- Exact model rates were recorded 2026-11-27 and need provider-source verification before paid use.
- Polling/storage contention and long-editor memory use are not load-tested.
- Soft-wrap vertical cursor navigation and remaining editor/accessibility limits are recorded
  in the acceptance history; a green count does not close them.
