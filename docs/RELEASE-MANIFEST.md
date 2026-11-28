# Release manifest

Built from one revision. Every hash below was computed on this machine; re-run the
commands in *Reproducing* to check them.

| Field | Value |
| --- | --- |
| Revision | `917bda3` |
| Branch | `main` |
| Candidate version | `0.2.1` |
| Licence | MIT (application); prompts CC BY-SA 4.0 |

## Artifacts

| Platform | File | Version | SHA-256 | Bytes | Signed |
| --- | --- | --- | --- | --- | --- |
| Windows x64 | `patent-forge-lite-0.2.1-x64.exe` | 0.2.1 release candidate | `16f761c1db61db6bbeebb97b925cf63f4e63a6f31201e929e076b5a6f93fd747` | 12370467 | **no** |
| Windows x64 | `patent-forge-lite-0.1.0-x64.exe` | 0.1.0 released artifact, unchanged | `624f731cea661176ae9989bbba6234ee633af3d8b49314e0c151307b340c7f37` | 7,837,495 | **no** (the signed copy is `dist/signed/`) |
| Linux x86_64 | `patent-forge-lite-v0.2.1-linux-x64.tar.gz` | 0.2.1 release candidate, built in CI from `3535022` | `7e9046edaa7a112a6915ecdd19423ff7d2817cefe54a9ef3aba66ef3fdcd3a07` | not recorded | **yes** (CI only, no signing key involved) |

macOS and Linux now have artifacts, both built away from this Windows machine: Linux in CI
(tarball above, launched under Xvfb), macOS on the Mac mini (`docs/evidence/macos/20261125T023619Z/`,
unsigned because there is no Apple certificate). What neither has is a human using the window.

## One installer, two profiles

The Windows installer carries both profiles. The operator chooses Full or Lean at first
run; Lean refuses a local runtime and Full offers both a local runtime and the paid Cloud
provider. There is no separate Lean package.

## Version skew, stated plainly

The installer is named **0.2.1** from `AppVersion`
(`ISCC /DAppVersion=0.2.1`), and `crates/*/Cargo.toml` declares `0.2.1` too, so the artifact name and the crate version agree. The v0.1.0
release and tag are kept as an accepted decision, and re-issuing an artifact called 0.1.0
from a later revision would silently replace a published file. Choosing the next release
version, and bumping the crates to match, is Scott's decision; until it is made this
manifest is the record of the skew rather than a claim that it does not exist.

## Signature status

The 0.2.1 candidate above is unsigned, because this machine has no signing certificate: signing
happens in CI with Azure Trusted Signing, in the `windows` job of `.github/workflows/release.yml`.
That job is skipped while `AZURE_CLIENT_ID`, `AZURE_TENANT_ID` and `AZURE_CLIENT_SECRET` are unset,
and `gh secret list` is empty as this is written, so no signed 0.2.1 artifact exists yet. Once the
secrets are set, a `workflow_dispatch` run with `no_publish` builds and signs a candidate without
creating a release, and publishes the signature receipt and the signed hash beside it.

The v0.1.0 copy that is actually published is signed. The release asset's digest
(`sha256:84da4443f0929a9f12ae7148b397acc150d96c6442185cd9acbe780aa194edbb`, 7,856,696 bytes)
equals the local `dist/signed/patent-forge-lite-0.1.0-x64.exe`, which is a different file from the
unsigned build listed in the table above.

## Reproducing

```sh
cargo build -p pfl-desktop --features native --release
cp target/native/release/pfl-desktop.exe target/release/pfl-desktop.exe
"%LOCALAPPDATA%\Programs\Inno Setup 6\ISCC.exe" /DAppVersion=0.2.1 packaging\windows\patent-forge-lite.iss
Get-FileHash dist\patent-forge-lite-0.2.1-x64.exe -Algorithm SHA256
```

The build is not bit-reproducible across machines (Rust does not promise that), so the
hash identifies *this* artifact, not a recipe that will always produce it.