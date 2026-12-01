#!/usr/bin/env bash
# ============================================================================
# VortexPlayer AppImage Builder
# Assembles an AppDir from the release binary and bundles libmpv + deps
# Usage: ./appimage/build-appimage.sh [path-to-binary]
# ============================================================================
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
ARCH="${ARCH:-x86_64}"
APP_NAME="VortexPlayer"
APP_ID="io.github.vortexplayer"
VERSION="${VERSION:-$(grep '^version' "$PROJECT_ROOT/Cargo.toml" | head -1 | sed 's/.*"\(.*\)".*/\1/')}"

BIN_PATH="${1:-$PROJECT_ROOT/target/release/vortex-player-egui}"
if [ ! -f "$BIN_PATH" ]; then
    echo "ERROR: Binary not found at $BIN_PATH"
    echo "Build it first: cargo build --release"
    exit 1
fi

echo "=== Building VortexPlayer AppImage v${VERSION} (${ARCH}) ==="

# ---------------------------------------------------------------------------
# 1. Create AppDir structure
# ---------------------------------------------------------------------------
APPDIR="$PROJECT_ROOT/AppDir"
rm -rf "$APPDIR"
mkdir -p "$APPDIR/usr/bin"
mkdir -p "$APPDIR/usr/lib"
mkdir -p "$APPDIR/usr/share/applications"
mkdir -p "$APPDIR/usr/share/icons/hicolor/256x256/apps"
mkdir -p "$APPDIR/usr/share/icons/hicolor/scalable/apps"
mkdir -p "$APPDIR/usr/share/metainfo"

# ---------------------------------------------------------------------------
# 2. Copy binary
# ---------------------------------------------------------------------------
cp "$BIN_PATH" "$APPDIR/usr/bin/vortex-player-egui"
chmod +x "$APPDIR/usr/bin/vortex-player-egui"

# ---------------------------------------------------------------------------
# 3. Copy icons
# ---------------------------------------------------------------------------
if [ -f "$PROJECT_ROOT/assets/icon.png" ]; then
    cp "$PROJECT_ROOT/assets/icon.png" "$APPDIR/usr/share/icons/hicolor/256x256/apps/vortex-player.png"
    # Root icon and .DirIcon for AppImage thumbnail / file manager icon
    cp "$PROJECT_ROOT/assets/icon.png" "$APPDIR/vortex-player.png"
    ln -sf vortex-player.png "$APPDIR/.DirIcon"
fi
if [ -f "$PROJECT_ROOT/assets/icon.svg" ]; then
    cp "$PROJECT_ROOT/assets/icon.svg" "$APPDIR/usr/share/icons/hicolor/scalable/apps/vortex-player.svg"
fi

# ---------------------------------------------------------------------------
# 4. Desktop file (root symlink required by AppImage spec)
# ---------------------------------------------------------------------------
cat > "$APPDIR/usr/share/applications/vortex-player.desktop" << 'DESKTOP'
[Desktop Entry]
Name=VortexPlayer
Comment=High-Performance Modern Rust Media Player
Exec=vortex-player-egui %U
Icon=vortex-player
Terminal=false
Type=Application
Categories=AudioVideo;Player;Video;Audio;
MimeType=video/mp4;video/mkv;video/x-matroska;video/webm;video/quicktime;video/x-msvideo;video/x-flv;video/3gpp;audio/flac;audio/mpeg;audio/mp3;audio/aac;audio/ogg;audio/wav;audio/x-wav;audio/opus;
StartupWMClass=vortex-player
DESKTOP
ln -sf usr/share/applications/vortex-player.desktop "$APPDIR/vortex-player.desktop"

# ---------------------------------------------------------------------------
# 5. AppStream metainfo (optional but recommended)
# ---------------------------------------------------------------------------
cat > "$APPDIR/usr/share/metainfo/${APP_ID}.appdata.xml" << APPDATA
<?xml version="1.0" encoding="UTF-8"?>
<component type="desktop-application">
  <id>${APP_ID}</id>
  <name>VortexPlayer</name>
  <summary>High-Performance Modern Rust Media Player</summary>
  <metadata_license>MIT</metadata_license>
  <project_license>MIT</project_license>
  <description>
    <p>VortexPlayer is a high-quality modern media player built in Rust with egui,
    powered by libmpv for best-in-class codec support and hardware acceleration.</p>
  </description>
  <launchable type="desktop-id">vortex-player.desktop</launchable>
  <provides>
    <binary>vortex-player-egui</binary>
  </provides>
  <releases>
    <release version="${VERSION}" />
  </releases>
</component>
APPDATA

# ---------------------------------------------------------------------------
# 6. Bundle libmpv and its dependencies
# ---------------------------------------------------------------------------
echo "--- Bundling libmpv and multimedia libraries ---"

# Find and copy libmpv
LIBMPV_PATH=$(ldconfig -p 2>/dev/null | grep 'libmpv.so' | head -1 | awk '{print $NF}') || true
if [ -z "$LIBMPV_PATH" ] && [ -f "/usr/lib/x86_64-linux-gnu/libmpv.so.2" ]; then
    LIBMPV_PATH="/usr/lib/x86_64-linux-gnu/libmpv.so.2"
elif [ -z "$LIBMPV_PATH" ] && [ -f "/usr/lib/x86_64-linux-gnu/libmpv.so.1" ]; then
    LIBMPV_PATH="/usr/lib/x86_64-linux-gnu/libmpv.so.1"
fi

if [ -n "$LIBMPV_PATH" ]; then
    echo "  Found libmpv: $LIBMPV_PATH"
    cp -L "$LIBMPV_PATH" "$APPDIR/usr/lib/"
    # Create all standard symlinks
    REAL_NAME=$(basename "$LIBMPV_PATH")
    (cd "$APPDIR/usr/lib" && ln -sf "$REAL_NAME" libmpv.so.2 2>/dev/null || true)
    (cd "$APPDIR/usr/lib" && ln -sf "$REAL_NAME" libmpv.so.1 2>/dev/null || true)
    (cd "$APPDIR/usr/lib" && ln -sf "$REAL_NAME" libmpv.so 2>/dev/null || true)

    # Recursively resolve and bundle shared library dependencies of libmpv
    # Exclude core system libs that must come from the host
    EXCLUDE_LIBS="linux-vdso|ld-linux|libpthread|libdl|librt|libm\.so|libc\.so|libstdc\+\+|libgcc_s|libGL\.so|libEGL|libGLX|libGLdispatch|libX11\.so|libxcb\.so|libwayland|libdrm|libnvidia|libcuda|libvdpau\.so\b|libva\.so\b|libva-drm|libva-x11|libva-wayland|libasound|libpulse|libpipewire|libsystemd|libdbus"

    # Gather transitive deps
    DEPS=$(ldd "$LIBMPV_PATH" 2>/dev/null | grep "=> /" | awk '{print $3}' | sort -u) || true
    for dep in $DEPS; do
        base=$(basename "$dep")
        if echo "$base" | grep -qE "$EXCLUDE_LIBS"; then
            continue
        fi
        if [ ! -f "$APPDIR/usr/lib/$base" ]; then
            echo "  Bundling: $base"
            cp -L "$dep" "$APPDIR/usr/lib/" 2>/dev/null || true
        fi
    done
else
    echo "  WARNING: libmpv not found on this system."
    echo "  The AppImage will rely on the host system's libmpv."
    echo "  Install libmpv-dev to bundle it: apt install libmpv-dev"
fi

# Also bundle libdbus (the binary links to it directly)
for syslib in libdbus-1.so.3; do
    SYSPATH=$(ldconfig -p 2>/dev/null | grep "$syslib" | head -1 | awk '{print $NF}') || true
    if [ -n "$SYSPATH" ] && [ ! -f "$APPDIR/usr/lib/$syslib" ]; then
        echo "  Bundling: $syslib"
        cp -L "$SYSPATH" "$APPDIR/usr/lib/"
    fi
done

# ---------------------------------------------------------------------------
# 7. AppRun entry point
# ---------------------------------------------------------------------------
cat > "$APPDIR/AppRun" << 'APPRUN'
#!/usr/bin/env bash
# AppRun for VortexPlayer AppImage
SELF_DIR="$(dirname "$(readlink -f "$0")")"

# Prepend our bundled libs so libmpv and its deps are found first
export LD_LIBRARY_PATH="${SELF_DIR}/usr/lib:${LD_LIBRARY_PATH:-}"

# XDG data dirs for .desktop / icon discovery
export XDG_DATA_DIRS="${SELF_DIR}/usr/share:${XDG_DATA_DIRS:-/usr/local/share:/usr/share}"

# Prefer host GPU drivers (Mesa/NVIDIA) over anything we might accidentally bundle
if [ -d "/usr/lib/x86_64-linux-gnu/dri" ]; then
    export LIBGL_DRIVERS_PATH="${LIBGL_DRIVERS_PATH:-/usr/lib/x86_64-linux-gnu/dri}"
fi
if [ -d "/usr/lib/x86_64-linux-gnu/vdpau" ]; then
    export VDPAU_DRIVER_PATH="${VDPAU_DRIVER_PATH:-/usr/lib/x86_64-linux-gnu/vdpau}"
fi

exec "${SELF_DIR}/usr/bin/vortex-player-egui" "$@"
APPRUN
chmod +x "$APPDIR/AppRun"

# ---------------------------------------------------------------------------
# 8. Download appimagetool and build the AppImage
# ---------------------------------------------------------------------------
echo "--- Downloading appimagetool ---"
TOOL_PATH="$PROJECT_ROOT/appimagetool"
if [ ! -f "$TOOL_PATH" ]; then
    curl -fsSL "https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-${ARCH}.AppImage" \
        -o "$TOOL_PATH"
    chmod +x "$TOOL_PATH"
fi

echo "--- Building AppImage ---"
APPIMAGE_NAME="${APP_NAME}-${VERSION}-${ARCH}.AppImage"

# appimagetool in CI (no FUSE) needs --appimage-extract-and-run
export ARCH
"$TOOL_PATH" --appimage-extract-and-run "$APPDIR" "$PROJECT_ROOT/dist-appimage/$APPIMAGE_NAME" \
    || "$TOOL_PATH" "$APPDIR" "$PROJECT_ROOT/dist-appimage/$APPIMAGE_NAME"

echo ""
echo "=== AppImage created: dist-appimage/$APPIMAGE_NAME ==="
ls -lh "$PROJECT_ROOT/dist-appimage/$APPIMAGE_NAME"
