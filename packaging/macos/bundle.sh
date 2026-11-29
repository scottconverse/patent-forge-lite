#!/usr/bin/env bash
# Assemble an UNSIGNED Patent Forge Lite .app bundle on macOS.
#
# Nothing here signs or notarizes. Run only on a real macOS host:
#   cargo build -p pfl-desktop --features native --release --locked
#   bash packaging/macos/bundle.sh
# For a build using --target aarch64-apple-darwin, pass the same --target here.
#
# Output: packaging/macos/Patent Forge Lite.app
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
app_dir="$root/packaging/macos/Patent Forge Lite.app"
cd "$root"

usage() {
  echo "usage: bash packaging/macos/bundle.sh [--target <aarch64-apple-darwin|x86_64-apple-darwin>]" >&2
}

target="${CARGO_BUILD_TARGET:-}"
if [[ $# -ne 0 ]]; then
  if [[ $# -ne 2 || "$1" != "--target" || -z "$2" ]]; then
    usage
    exit 2
  fi
  target="$2"
fi
case "$target" in
  ""|aarch64-apple-darwin|x86_64-apple-darwin) ;;
  *) echo "not a supported macOS target triple: $target" >&2; usage; exit 2 ;;
esac

# Read only [workspace.package], not dependency or crate version declarations.
if ! version="$(awk '
  /^[[:space:]]*\[/ {
    workspace_package = ($0 ~ /^[[:space:]]*\[workspace\.package\][[:space:]]*(#.*)?$/)
  }
  workspace_package && /^[[:space:]]*version[[:space:]]*=/ {
    count++
    if ($0 ~ /^[[:space:]]*version[[:space:]]*=[[:space:]]*"[0-9]+\.[0-9]+\.[0-9]+"[[:space:]]*(#.*)?$/) {
      split($0, fields, "\"")
      version = fields[2]
    }
  }
  END {
    if (count != 1 || version == "") exit 1
    print version
  }
' Cargo.toml)"; then
  echo 'Cargo.toml must declare one numeric major.minor.patch version in [workspace.package]' >&2
  exit 1
fi

target_dir="${CARGO_TARGET_DIR:-target}"
# Cargo uses a separate release directory for explicit targets. Never fall back to
# the other layout: it can contain an older binary or one for a different target.
binary="$target_dir/${target:+$target/}release/pfl-desktop"

if [[ ! -f "$binary" ]]; then
  echo "missing $binary; build first from the repository root:" >&2
  echo "  cargo build -p pfl-desktop --features native --release --locked${target:+ --target $target}" >&2
  echo 'Use the same CARGO_TARGET_DIR and target (if any) for the build and bundler.' >&2
  exit 1
fi

rm -rf "$app_dir"
mkdir -p "$app_dir/Contents/MacOS" "$app_dir/Contents/Resources/docs"

sed "s/__PFL_VERSION__/${version}/g" "$root/packaging/macos/Info.plist" > "$app_dir/Contents/Info.plist"
cp "$binary" "$app_dir/Contents/MacOS/pfl-desktop"
chmod +x "$app_dir/Contents/MacOS/pfl-desktop"
cp "$root/README.md" "$root/LICENSE" "$root/LICENSE-PROMPTS" \
   "$root/LEGAL_NOTICE.md" "$root/THIRD_PARTY_NOTICES.md" "$app_dir/Contents/Resources/"
# Proof evidence records absolute paths from the machine that produced it; ship the docs only.
rsync -a --exclude evidence "$root/docs/." "$app_dir/Contents/Resources/docs/"
cp -R "$root/prompts" "$app_dir/Contents/Resources/"

echo "assembled (UNSIGNED): $app_dir"
echo "signing and notarization require an explicit policy decision; none was made here."