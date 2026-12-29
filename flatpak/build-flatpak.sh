#!/usr/bin/env bash
# ============================================================================
# VortexPlayer Flatpak Bundle Builder
# Vendors Cargo dependencies for offline sandboxed build, builds libmpv + app
# against org.freedesktop.Platform//26.08, and exports a .flatpak bundle.
# Usage: ./flatpak/build-flatpak.sh
# ============================================================================
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
APP_ID="io.github.vortexplayer"
MANIFEST="${SCRIPT_DIR}/${APP_ID}.yml"
ARCH="${ARCH:-$(uname -m)}"
BUILD_DIR="${PROJECT_ROOT}/flatpak-build"
REPO_DIR="${PROJECT_ROOT}/flatpak-repo"
DIST_DIR="${PROJECT_ROOT}/dist-flatpak"
VENDOR_DIR="${PROJECT_ROOT}/.flatpak-vendor"
CARGO_CFG="${PROJECT_ROOT}/.flatpak-cargo-config.toml"
OUT_BUNDLE="${DIST_DIR}/VortexPlayer-${ARCH}.flatpak"

for tool in flatpak flatpak-builder cargo; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "ERROR: Required tool '$tool' not found." >&2
        exit 1
    fi
done

cleanup() {
    rm -rf "$VENDOR_DIR" "$CARGO_CFG"
}
trap cleanup EXIT

cd "$PROJECT_ROOT"
echo "=== Building VortexPlayer Flatpak (${APP_ID}, ${ARCH}) ==="

echo "--- Vendoring Cargo dependencies (offline sandbox build) ---"
rm -rf "$VENDOR_DIR" "$CARGO_CFG"
cargo vendor --locked .flatpak-vendor > "$CARGO_CFG"
sed -i 's|^directory = .*|directory = "/run/build/vortex-player/.flatpak-vendor"|' "$CARGO_CFG"

mkdir -p "$DIST_DIR"
rm -rf "$BUILD_DIR" "$REPO_DIR" "$OUT_BUNDLE"

echo "--- Running flatpak-builder ---"
flatpak-builder \
    --user \
    --force-clean \
    --disable-rofiles-fuse \
    --repo="$REPO_DIR" \
    "$BUILD_DIR" \
    "$MANIFEST"

echo "--- Exporting single-file bundle ---"
flatpak build-bundle \
    "$REPO_DIR" \
    "$OUT_BUNDLE" \
    "$APP_ID" \
    --runtime-repo=https://flathub.org/repo/flathub.flatpakrepo

if command -v sha256sum >/dev/null 2>&1; then
    (cd "$DIST_DIR" && sha256sum "$(basename "$OUT_BUNDLE")" > "$(basename "$OUT_BUNDLE").sha256")
fi

echo "=== Done: ${OUT_BUNDLE} ==="
echo "Install with: flatpak install --user ${OUT_BUNDLE}"
