# Product status

Updated 2026-11-29 UTC (documentation refresh).

**0.2.1 is an unpublished Windows candidate; v0.1.0 remains the only published release.**
Exact app/installer bytes, distinct source and packaging revisions, signing runs and remaining
limits are in [RELEASE-MANIFEST.md](RELEASE-MANIFEST.md).
[ACCEPTANCE.md](ACCEPTANCE.md) is the evidence inventory, not a promise that every historical
test was rerun on the candidate.

## Source documentation versus signed bytes

Current source includes corrected beginner/technical/provider guidance, architecture and six
offline manual figures. The current Windows source allowlist has **53 files**. The original
double-signed beta has **47 files**, older documentation and no offline figures; it is preserved
with its original hashes and evidence, not relabeled as refreshed.

The separately authorized private documentation-refresh installer/ZIP is now built, double-signed,
freshly extracted and independently verified from packaging commit `0bf6050`: 53/53 pre/post
hashes, 52 source-file byte matches and six offline figures. Its installer starts `61a14231…`;
the new ZIP is `patent-forge-lite-0.2.1-windows-x64-docs-refresh.zip`.
The manifest records full identities/receipts and distinguishes the unchanged original ZIP.
This is private delivery, not installed acceptance or public publication. The old payload is
expected to fail today's exact current-source check; the pinned historical packaging snapshot
verifies its historical identity.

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

## Deliberately deferred to beta

- Interactive install/upgrade/rollback/uninstall of the final signed Windows bytes.
- Isolated native-window input, clipboard, IME, save dialogs and GPU/driver behavior.
- Live local-model journeys, paid calls T17–T19, Gemini sign-in T8 and live PatentsView use.
- Current-candidate installed or interactive acceptance on macOS and Linux. Their historical build/test,
  Mac hardware and Linux headless proofs are separate and do not certify this Windows candidate.
- Real-data migration and any API cutover require their own authorization.

No tag or public release is created by this documentation task. Its checks are windowless;
they do not launch the desktop or installer.

## Watch items

- Exact model rates were recorded 2026-11-27 and need provider-source verification before paid use.
- Polling/storage contention and long-editor memory use are not load-tested.
- Soft-wrap vertical cursor navigation and remaining editor/accessibility limits are recorded
  in the acceptance history; a green count does not close them.
