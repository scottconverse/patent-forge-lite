# Platform runbook: 0.2.1 source and versioned distribution

**Windows x64 v0.2.1 is [public and signed](https://github.com/scottconverse/patent-forge-lite/releases/tag/v0.2.1).**
The older public macOS arm64/Linux x64 binaries remain **v0.1.0 and unsigned**; no 0.2.1
release binaries exist for them. The Windows silent-host install/removal, historical Mac
bundle/launch and Linux CI smoke test are different evidence, not equivalent interactive passes.
The [host record](evidence/install/2026-11-29-windows-host/summary.md) reports setup/removal
exit 0/0, no app launch and user-data folder presence only, not a clean-guest pass.

## What CI does and does not prove

CI (`.github/workflows/native-manual.yml`) builds the desktop on Windows x64, `macos-15`
(Apple silicon), and `ubuntu-24.04` (x86_64), runs workspace and native tests, and treats
Clippy warnings as errors. macOS CI does not produce an installed result. Linux CI also
builds and uploads a release tarball, runs its binary under Xvfb with Mesa, and requires
the process to stay up for ten seconds. Profile creation is logged, not required to pass.
This checks start-up in a virtual display, not installation, interaction, or GPU support
on a user's desktop.

## macOS (built and launched; interactive pass outstanding)

Build a bundle from the repository root on an Apple silicon Mac with the Xcode command-line
tools and `rsync`. For the same explicit target used in native CI:

```sh
cargo build -p pfl-desktop --features native --release --locked --target aarch64-apple-darwin
bash packaging/macos/bundle.sh --target aarch64-apple-darwin
```

This reads `target/aarch64-apple-darwin/release/pfl-desktop`. For a native build with no target
override, omit `--target` in both commands; both use `target/release/`. If you set
`CARGO_BUILD_TARGET` or `CARGO_TARGET_DIR`, use the same values for both commands. The bundler
rejects a missing binary rather than using the other target directory. Both bundle version fields
come from `[workspace.package].version` in `Cargo.toml` (currently 0.2.1).

`bundle.sh` assembles `packaging/macos/Patent Forge Lite.app` from the binary, `Info.plist`,
licences, docs (without evidence), and prompts. It does not apply Developer ID signing or
notarization; macOS can block downloaded copies. Review the source and checksum before opening
one, and follow the OS approval path only for a copy you trust. The public v0.1.0 Mac artifact
`patent-forge-lite-v0.1.0-macos-arm64.zip` extracts to `Patent Forge Lite.app`, not a disk image.

**Historical evidence only:** the Mac mini transcript in
`docs/evidence/macos/20261125T023619Z/transcript.txt` records an Apple M4 build and bundle with
product version 0.2.0, no `Resources/docs/evidence`, ad-hoc signing status, a zipped-bundle hash,
and two launches that tested profile creation and preservation. That is not a result for 0.2.1
or an interactive acceptance pass.

Still to do on that machine, and **not** yet marked pass anywhere:

1. The app launches from `Applications` and shows the first-run profile prompt.
2. Choosing Full allows a loopback Ollama endpoint; choosing Lean refuses it.
3. A run completes against `scripts/mock-ollama.ps1`'s macOS equivalent, or a real local
   runtime, and the run summary shows the checkpoint count.
4. Data lives under `~/Library/Application Support/patent-forge-lite/`; deleting the app
   leaves it in place.
5. Reinstalling the newer build over the older one keeps that data. Record the exact
   versions/hashes tested; older Windows upgrade results do not transfer to a new candidate.

## Linux (tarball and virtual-display smoke test; interactive pass outstanding)

For a native build from source, run
`cargo build -p pfl-desktop --features native --release --locked --target x86_64-unknown-linux-gnu`.
The CI tarball contains a `patent-forge-lite-v<version>-linux-x64/` directory; extract it and
follow the Linux section of the [user manual](USER-MANUAL.md#macos-and-linux).
The public v0.1.0 artifact is `patent-forge-lite-v0.1.0-linux-x64.tar.gz`, containing
`patent-forge-lite-v0.1.0-linux-x64/pfl-desktop`.

For interactive acceptance use an X11 or Wayland session with a working GPU and driver.
A successful Xvfb run is not a substitute for native input, clipboard, graphics, or upgrade checks.

Checks to run, same shape as macOS:

1. Launches from the desktop entry, first-run prompt appears.
2. Full permits a loopback runtime, Lean refuses it.
3. A run completes and the summary reports its checkpoints.
4. Data lives under `${XDG_DATA_HOME:-~/.local/share}/patent-forge-lite/` and survives
   removal of the package.
5. Upgrade in place from the previous build keeps the data.

## Signature status

Published macOS and Linux artifacts do not have distribution signatures; macOS has no
Developer ID signature or notarization. The **public Windows v0.2.1 release** contains a
separately Authenticode-signed app and installer. The [release manifest](RELEASE-MANIFEST.md)
identifies the exact release and its signature/payload and bounded host verification. Windows CI's manual
diagnostic output is unsigned and cannot substitute for those exact bytes.

## What would unblock these rows

An authorized interactive session on each platform, using pinned artifacts and a separate QA
profile, is still needed. Record install, launch, input, workflow, and upgrade checks separately
from the CI and historical results above. Do not reuse a live profile or infer distribution
approval from a successful check.
