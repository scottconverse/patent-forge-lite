#!/usr/bin/env bash
# Test version and binary selection without executing a packaged program or needing a Mac.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
fixture="$(mktemp -d)"
trap 'rm -rf -- "$fixture"' EXIT
cd "$fixture"
mkdir -p packaging/macos docs/evidence prompts helpers
cp "$root/packaging/macos/"{bundle.sh,Info.plist} packaging/macos/
touch README.md LICENSE LICENSE-PROMPTS LEGAL_NOTICE.md THIRD_PARTY_NOTICES.md
touch docs/USER-MANUAL.md docs/evidence/private.txt prompts/manual-test.md
cat > Cargo.toml <<'TOML'
[package]
version = "1.0.0"
[workspace.package] # Bundled product version
version = "9.8.7" # fixture, intentionally not today's product version
[workspace.dependencies]
version = "4.0.0"
TOML

# Git Bash on Windows doesn't provide rsync. Check its expected arguments, then
# emulate only the docs copy used by the bundler. On macOS/Linux prefer real rsync.
if ! command -v rsync >/dev/null; then
  cat > helpers/rsync <<'SH'
#!/usr/bin/env bash
set -euo pipefail
[[ $# == 5 && "$1" == "-a" && "$2" == "--exclude" && "$3" == "evidence" ]]
cp "$4/USER-MANUAL.md" "$5/"
SH
  chmod +x helpers/rsync
  export PATH="$PWD/helpers:$PATH"
fi
unset CARGO_BUILD_TARGET CARGO_TARGET_DIR
export PFL_VERSION="0.1.0" # the retired override must not silently win
bash -n packaging/macos/bundle.sh

output='packaging/macos/Patent Forge Lite.app/Contents'
test_bundle() {
  local expected="$1"
  shift
  bash packaging/macos/bundle.sh "$@"
  cmp "$expected" "$output/MacOS/pfl-desktop"
  [[ $(grep -c '<string>9\.8\.7</string>' "$output/Info.plist") == 2 ]]
  ! grep -q __PFL_VERSION__ "$output/Info.plist"
  [[ -f "$output/Resources/docs/USER-MANUAL.md" && ! -e "$output/Resources/docs/evidence" ]]
}

refuse() {
  local expected_error="$1"
  shift
  if bash packaging/macos/bundle.sh "$@" > failure.log 2>&1; then
    echo "expected failure: $expected_error" >&2
    exit 1
  fi
  grep -F -- "$expected_error" failure.log
}

triple=aarch64-apple-darwin
mkdir -p target/release "target/$triple/release" "custom target/$triple/release"
printf 'native fixture, not executable' > target/release/pfl-desktop
test_bundle target/release/pfl-desktop
refuse "missing target/$triple/release/pfl-desktop" --target "$triple"
cmp target/release/pfl-desktop "$output/MacOS/pfl-desktop"
printf 'explicit target fixture, not executable' > "target/$triple/release/pfl-desktop"
test_bundle "target/$triple/release/pfl-desktop" --target "$triple"
CARGO_BUILD_TARGET="$triple" test_bundle "target/$triple/release/pfl-desktop"
printf 'custom dir fixture, not executable' > "custom target/$triple/release/pfl-desktop"
CARGO_TARGET_DIR='custom target' test_bundle "custom target/$triple/release/pfl-desktop" --target "$triple"
rm target/release/pfl-desktop
refuse "missing target/release/pfl-desktop"
refuse "not a supported macOS target triple" --target ../linux
refuse "usage:" --target

printf '[workspace.package]\nversion = "not-a-version"\n' > Cargo.toml
refuse "Cargo.toml must declare one numeric major.minor.patch version" --target "$triple"
printf '[workspace.package]\nversion = "9.8.7"\nversion = "1.2.3"\n' > Cargo.toml
refuse "Cargo.toml must declare one numeric major.minor.patch version" --target "$triple"
cmp "custom target/$triple/release/pfl-desktop" "$output/MacOS/pfl-desktop"
echo 'PASS: native, explicit and environment target paths, no stale fallback, workspace version and bundle layout'
