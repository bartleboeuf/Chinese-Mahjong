#!/usr/bin/env bash
# Build Chinese Mahjong and package it as a macOS application bundle.
#
# Usage:
#   scripts/package-macos.sh                 native build for this Mac
#   scripts/package-macos.sh --universal     arm64 + x86_64 universal binary
#   scripts/package-macos.sh --target TRIPLE build for one macOS target
#   scripts/package-macos.sh --skip-build    package binaries already built
#
# Output (in dist/macos/):
#   Chinese Mahjong.app
#   Chinese-Mahjong-<version>-macos-<arch>.zip
#
# Must be run on macOS (needs the Apple SDK, lipo, ditto and codesign).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APP_NAME="Chinese Mahjong"
BIN_NAME="chinese-mahjong"
ICON="$ROOT/crates/mahjong-app/resources/chinese-mahjong.icns"
PLIST_TEMPLATE="$ROOT/packaging/macos/Info.plist"
OUT_DIR="$ROOT/dist/macos"

# Deployment targets used when the caller does not set MACOSX_DEPLOYMENT_TARGET.
# They match the defaults of current Rust macOS targets; raise them if a
# dependency ever requires a newer macOS.
ARM_MIN_MACOS="11.0"
X86_MIN_MACOS="10.12"

# version_lt A B: true when dotted version A is lower than B (portable, no sort -V).
version_lt() {
  [ "$1" != "$2" ] && [ "$(printf '%s\n%s\n' "$1" "$2" | sort -t . -k 1,1n -k 2,2n | head -n 1)" = "$1" ]
}

usage() {
  sed -n '2,13p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'
}

UNIVERSAL=0
SKIP_BUILD=0
TARGET=""
while [ $# -gt 0 ]; do
  case "$1" in
    --universal) UNIVERSAL=1 ;;
    --skip-build) SKIP_BUILD=1 ;;
    --target)
      shift
      [ $# -gt 0 ] || { echo "error: --target needs a value" >&2; exit 2; }
      TARGET="$1"
      ;;
    -h|--help) usage; exit 0 ;;
    *) echo "error: unknown argument: $1" >&2; usage >&2; exit 2 ;;
  esac
  shift
done

if [ "$UNIVERSAL" -eq 1 ] && [ -n "$TARGET" ]; then
  echo "error: --universal and --target cannot be combined" >&2
  exit 2
fi

if [ "$(uname -s)" != "Darwin" ]; then
  echo "error: scripts/package-macos.sh must be run on macOS" >&2
  exit 1
fi

for tool in rustc lipo ditto codesign; do
  command -v "$tool" >/dev/null 2>&1 || { echo "error: $tool not found" >&2; exit 1; }
done
if [ "$SKIP_BUILD" -eq 0 ] && ! command -v cargo >/dev/null 2>&1; then
  echo "error: cargo not found" >&2
  exit 1
fi

HOST="$(rustc -vV | sed -n 's/^host: //p')"

VERSION="$(sed -n '/^\[workspace\.package\]/,/^\[/s/^version *= *"\(.*\)"/\1/p' "$ROOT/Cargo.toml" | head -n 1)"
if [ -z "$VERSION" ]; then
  echo "error: could not read workspace version from Cargo.toml" >&2
  exit 1
fi

if [ "$UNIVERSAL" -eq 1 ]; then
  TARGETS="aarch64-apple-darwin x86_64-apple-darwin"
  ARCH_LABEL="universal"
elif [ -n "$TARGET" ]; then
  TARGETS="$TARGET"
  case "$TARGET" in
    aarch64-apple-darwin) ARCH_LABEL="arm64" ;;
    x86_64-apple-darwin) ARCH_LABEL="x86_64" ;;
    *) echo "error: unsupported macOS target: $TARGET" >&2; exit 2 ;;
  esac
else
  TARGETS="$HOST"
  case "$HOST" in
    aarch64-apple-darwin) ARCH_LABEL="arm64" ;;
    x86_64-apple-darwin) ARCH_LABEL="x86_64" ;;
    *) echo "error: host $HOST is not a macOS target" >&2; exit 1 ;;
  esac
fi

binaries=()
min_macos=""
for target in $TARGETS; do
  case "$target" in
    aarch64-apple-darwin) default_min="$ARM_MIN_MACOS" ;;
    x86_64-apple-darwin) default_min="$X86_MIN_MACOS" ;;
    *) echo "error: unsupported macOS target: $target" >&2; exit 2 ;;
  esac
  deploy="${MACOSX_DEPLOYMENT_TARGET:-$default_min}"

  if [ "$SKIP_BUILD" -eq 0 ]; then
    echo "==> Building $BIN_NAME $VERSION for $target (MACOSX_DEPLOYMENT_TARGET=$deploy)"
    (cd "$ROOT" && MACOSX_DEPLOYMENT_TARGET="$deploy" \
      cargo build --release -p mahjong-app --target "$target")
  fi

  bin="$ROOT/target/$target/release/$BIN_NAME"
  # A plain `cargo build --release` (no --target) writes to target/release/.
  if [ ! -f "$bin" ] && [ "$target" = "$HOST" ]; then
    bin="$ROOT/target/release/$BIN_NAME"
  fi
  [ -f "$bin" ] || { echo "error: $bin not found" >&2; exit 1; }
  binaries+=("$bin")

  # The bundle minimum is the lowest minimum among the included slices: on a
  # universal bundle the arm64 slice only ever runs on macOS 11 or later, so
  # the x86_64 slice's lower minimum is the right value for Intel Macs.
  if [ -z "$min_macos" ] || version_lt "$deploy" "$min_macos"; then
    min_macos="$deploy"
  fi
done

APP="$OUT_DIR/$APP_NAME.app"
echo "==> Creating $APP"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"

if [ "${#binaries[@]}" -eq 1 ]; then
  cp "${binaries[0]}" "$APP/Contents/MacOS/$BIN_NAME"
else
  lipo -create "${binaries[@]}" -output "$APP/Contents/MacOS/$BIN_NAME"
fi
chmod 755 "$APP/Contents/MacOS/$BIN_NAME"

cp "$ICON" "$APP/Contents/Resources/$BIN_NAME.icns"
sed -e "s/@VERSION@/$VERSION/g" -e "s/@MIN_MACOS@/$min_macos/g" \
  "$PLIST_TEMPLATE" > "$APP/Contents/Info.plist"
printf 'APPL????' > "$APP/Contents/PkgInfo"

# Ad-hoc signature: required for arm64 code to run, and it seals the bundle.
# This is not a Developer ID signature, so Gatekeeper still warns on download.
echo "==> Ad-hoc signing"
codesign --force --sign - "$APP/Contents/MacOS/$BIN_NAME"
codesign --force --sign - "$APP"
codesign --verify --strict "$APP"

ZIP="$OUT_DIR/Chinese-Mahjong-$VERSION-macos-$ARCH_LABEL.zip"
echo "==> Creating $ZIP"
rm -f "$ZIP"
# ditto keeps the bundle structure, permissions and signature intact.
ditto -c -k --sequesterRsrc --keepParent "$APP" "$ZIP"

echo
echo "App bundle: $APP"
echo "Archive:    $ZIP"
lipo -info "$APP/Contents/MacOS/$BIN_NAME" || true
