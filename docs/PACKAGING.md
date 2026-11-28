# Packaging

Packaging source exists for all three platforms. The **Windows installer is built and
install-accepted**; the 0.2.1 candidate is unsigned, while the published v0.1.0 release was
signed. macOS and Linux were built and published for v0.1.0 by the release workflow, but **no
installed or interactive acceptance has been performed on either**, and this machine cannot
build them.

| Platform | Source | Tooling | State |
| --- | --- | --- | --- |
| Windows x64 | `packaging/windows/patent-forge-lite.iss` | Inno Setup 6 (`%LOCALAPPDATA%\Programs\Inno Setup 6\ISCC.exe`) | **Built from `a7e4656`**: `dist\patent-forge-lite-0.2.1-x64.exe`, SHA-256 in `docs/RELEASE-MANIFEST.md`, install/upgrade/rollback/uninstall verified. Unsigned. |
| macOS arm64 | `packaging/macos/Info.plist` + `bundle.sh` | A real macOS host | Not built; no runner available |
| Linux x86_64 | `packaging/linux/pfl-desktop.desktop` | A real Linux host | Not built; no runner available |

## Windows build

```powershell
cargo build -p pfl-desktop --features native --release --locked
& "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe" /DAppVersion=0.2.1 packaging\windows\patent-forge-lite.iss
Get-FileHash dist\patent-forge-lite-0.2.1-x64.exe -Algorithm SHA256
```

`/DAppVersion` is not optional in a recipe: without it the installer is named and versioned
0.1.0, so following this page used to overwrite the published reference artifact that the
upgrade proof uses as its old installer. Always state the version, and record the hash in
`docs/RELEASE-MANIFEST.md`.

The installer is per-user (`PrivilegesRequired=lowest`, installs to
`%LOCALAPPDATA%\Programs\PatentForge Lite`), matching the application's own
per-user data model. It never touches `%LOCALAPPDATA%\patent-forge-lite`, so
uninstalling and reinstalling keeps project history. `dist/` is a build output and
is git-ignored; record the SHA-256 of any artifact you publish.

## Decisions deliberately not made here

1. **Signing a new revision.** The release workflow signs the Windows installer with Azure
   Trusted Signing when the credentials are present and withholds an unsigned installer rather
   than publishing one; that is what signed v0.1.0. A local build from this page is unsigned,
   and signing any new revision needs Scott's approval.
2. **macOS notarization.** The legacy DMG was unsigned; Lite makes no trust claim.
3. **macOS support floor.** `Info.plist` declares 13.0 — Lite's own floor, to be
   verified on a real runner rather than inherited from the legacy tray.
4. **Upgrades.** Exercised and recorded in `docs/evidence/upgrade/`: install, upgrade to the
   candidate, roll back, and the workspace inventory unchanged at each step. The proof refuses
   to run on a machine that already has Patent Forge Lite installed, installs without shortcuts
   or tasks, and removes its own install on failure as well as success.
5. **Distribution of prompts and fonts.** The installer ships `prompts/` with its
   CC-BY-SA notices and `fonts/` with the SIL OFL text, because dropping either
   would break the licence obligations.

## What packaging does not cover

- Automatic updates.
- A tray-resident background lifecycle (not implemented; closing the window exits, and a second instance is refused with exit code 3).
- OS integration beyond shortcuts and the uninstall entry.
- Any migration of existing PatentForge installations.

## Signing the Windows installer (Azure Trusted Signing)

The installer is signed in CI, not on this machine: the private key is held in Microsoft's HSM and no
certificate file exists locally. There is one pipeline, `release.yml`, and it is the process CivicCast
uses (`civiccast/CODE_SIGNING_POLICY.md`): the same service principal, the same signing account and
the same certificate profile. Nothing is created for this project in Azure.

| Setting | Value |
| --- | --- |
| Workflow | `.github/workflows/release.yml` (`workflow_dispatch`) |
| Signing run | `no_publish: true`, `source_ref: <branch or commit>` — builds and signs, publishes nothing |
| Publishing run | `tag: vX.Y.Z`, `no_publish: false`, or a pushed `v*` tag |
| Endpoint | `https://wcus.codesigning.azure.net` |
| Signing account | `scottconverse-signing` |
| Certificate profile | `ScottConversePublic` |
| Timestamp | RFC3161, `http://timestamp.acs.microsoft.com` |
| Credentials | three repository secrets, the same names and service principal CivicCast signs with |

The `windows` job builds the native release, builds the installer with `/DAppVersion` (from the tag
when publishing, from `Cargo.toml` when not), records the unsigned hash, and signs it. It then
**fails closed** unless `Get-AuthenticodeSignature` reports `Valid`, the signer subject names
`CN=Scott Converse`, the signature carries a timestamp, and the signed bytes differ from the unsigned
intake — a chain that validates to a certificate naming someone else is not this project's installer,
and a signing step that did nothing would otherwise leave a "signed" file with the intake's own hash.
It uploads the signed installer, its SHA-256, and `signing-receipt.json`: app version, unsigned and
signed hash, signed size, signer subject and thumbprint, timestamp, run id, commit and the
`no_publish` flag. A `no_publish` dispatch skips the `publish` job, so it cannot create or touch a
release.

### The three secrets

The credentials belong to the CivicCast service principal (that account has no Azure subscription and
no OIDC federated credential, so the action authenticates with the client secret). Set the same three
values once in this repository — GitHub secrets are per repository and cannot be read from or shared
with another one:

```powershell
gh secret set AZURE_CLIENT_ID     --repo scottconverse/patent-forge-lite
gh secret set AZURE_TENANT_ID     --repo scottconverse/patent-forge-lite
gh secret set AZURE_CLIENT_SECRET --repo scottconverse/patent-forge-lite
```

`AZURE_SIGNING_ENDPOINT` also exists in the CivicCast repository but is not needed here: the endpoint
is written into the workflow beside the account and profile.

A run that would publish **refuses to start** without them. `preflight` fails with
`Refusing to publish: no installer can be signed without …`, Linux and macOS never build, and the
release is not created — so a tag pushed in that state goes red instead of finishing green with no
release. A `no_publish` dispatch without them still runs, builds an unsigned candidate, and warns.

### Publishing a signed release

1. Dispatch a signing run on the commit to release:
   `gh workflow run release.yml --repo scottconverse/patent-forge-lite -f no_publish=true -f source_ref=main`
2. Download the run's `windows` artifact: the signed installer, its `.sha256`, and `signing-receipt.json`.
3. Install that installer and re-run the upgrade proof against it before publishing anything.
4. Publish: push the tag (`git tag -a v0.2.1 && git push origin v0.2.1`) or dispatch
   `gh workflow run release.yml -f tag=v0.2.1`.
5. Check the release against the receipt: the published exe's SHA-256 must equal `signed_sha256`, and
   the published `.sha256` file must be the one written after signing.

As of 2026-11-28 the three secrets are **not set** in this repository (`gh secret list` is empty), so
setting them is the operator's first act. Until then the build in `dist/` is a local unsigned
artifact, SmartScreen reports an unknown publisher, and `docs/RELEASE-MANIFEST.md` says so.

### Checking this workflow without Azure

Everything the workflow decides before and after signing can be checked on this machine, because
`scripts/check-release-workflow.py` reads `release.yml` itself and runs its own `run:` blocks under
bash with the credentials and `curl` stubbed: the job graph, the pinned actions, the fail-closed
signature checks, the receipt, the tag-versus-`Cargo.toml` agreement, five credential-preflight
cases, five token-endpoint answers, and five receipt-gate cases against an installer (a synthetic
one when `dist/` holds none, which is the case in CI). Run it after editing the workflow. What it
cannot answer is whether the secret is current and whether Azure signs the file — that is the first
`no_publish` dispatch.

