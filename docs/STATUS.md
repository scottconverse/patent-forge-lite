# Product status

Updated 2026-11-29 UTC (after Windows publication and the silent host setup/removal check).

**[Windows x64 v0.2.1 is public and stable](https://github.com/scottconverse/patent-forge-lite/releases/tag/v0.2.1), with a signed app and installer.**
macOS arm64/Linux x64 remain on older public **v0.1.0 unsigned archives**, not 0.2.1 binaries.
Exact app/installer bytes, distinct source and packaging revisions, signing runs and remaining
limits are in [RELEASE-MANIFEST.md](RELEASE-MANIFEST.md).
[ACCEPTANCE.md](ACCEPTANCE.md) is the evidence inventory, not a promise that every historical
test was rerun on the candidate.

## Source documentation versus signed bytes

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
Current source corrects the tagged manual/API/README publication wording; the copies inside the
signed installer are immutable. Verify that payload against the clean `v0.2.1` snapshot,
not newer source docs. The strict live comparator must reject both stale historical payloads
and an unchanged release checked against newer shipped-doc inputs; no exception is added.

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
- Current-candidate installed or interactive acceptance on macOS and Linux. Their historical build/test,
  Mac hardware and Linux headless proofs are separate and do not certify this Windows release.
- Real-data migration and any API cutover require their own authorization.

Scott authorized publication as-is without the proposed human beta. This later documentation
task changes no release tag/body/assets and launches neither the desktop nor installer.

## Watch items

- Exact model rates were recorded 2026-11-27 and need provider-source verification before paid use.
- Polling/storage contention and long-editor memory use are not load-tested.
- Soft-wrap vertical cursor navigation and remaining editor/accessibility limits are recorded
  in the acceptance history; a green count does not close them.
