#!/usr/bin/env bash
#
# VortexPlayer One-Click Installer for Linux & macOS
# Usage:
#   curl -fsSL https://raw.githubusercontent.com/sidhantjohnaind/VortexPlayer/main/install.sh | bash
#

set -e

REPO="sidhantjohnaind/VortexPlayer"
VERSION="${1:-latest}"

BOLD='\033[1m'
CYAN='\033[0;36m'
GREEN='\033[0;32m'
YELLOW='\033[0;33m'
RED='\033[0;31m'
NC='\033[0m' # No Color

printf "${CYAN}==========================================================${NC}\n"
printf "${CYAN}        🌌 VortexPlayer One-Click Unix Installer          ${NC}\n"
printf "${CYAN}==========================================================${NC}\n\n"

# 1. OS & Architecture Detection
OS="$(uname -s)"
ARCH="$(uname -m)"

case "$OS" in
  Linux)
    OS_KEY="linux"
    ;;
  Darwin)
    OS_KEY="macos"
    ;;
  *)
    printf "${RED}Unsupported Operating System: %s${NC}\n" "$OS"
    exit 1
    ;;
esac

case "$ARCH" in
  x86_64|amd64)
    ARCH_KEY="x86_64"
    ;;
  aarch64|arm64)
    ARCH_KEY="arm64"
    ;;
  armv7*|armhf)
    ARCH_KEY="armv7"
    ;;
  riscv64)
    ARCH_KEY="riscv64"
    ;;
  *)
    printf "${RED}Unsupported Architecture: %s${NC}\n" "$ARCH"
    exit 1
    ;;
esac

printf "${YELLOW}🔍 Detected System:${NC} %s (%s)\n" "$OS" "$ARCH"

# 2. Resolve Tag
TAG="$VERSION"
if [ "$VERSION" = "latest" ]; then
  printf "${YELLOW}🔍 Resolving latest release version...${NC}\n"
  if command -v curl >/dev/null 2>&1; then
    TAG=$(curl -fsSL --connect-timeout 10 --max-time 30 "https://api.github.com/repos/$REPO/releases/latest" | grep '"tag_name":' | head -n1 | cut -d '"' -f 4 || true)
  fi
  if [ -z "$TAG" ]; then
    printf "${RED}Error: Could not resolve latest release tag from GitHub. Pass a version tag explicitly (e.g. install.sh v1.3.3).${NC}\n"
    exit 1
  fi
fi
printf "${GREEN}✔ Selected Release:${NC} %s\n" "$TAG"

# 3. Determine Asset Name
IS_MUSL=0
ASSET="VortexPlayer-${OS_KEY}-${ARCH_KEY}.tar.gz"
if [ "$OS_KEY" = "linux" ] && [ "$ARCH_KEY" = "x86_64" ]; then
  if [ -e /lib/ld-musl-x86_64.so.1 ] || ldd --version 2>&1 | grep -qi musl; then
    ASSET="VortexPlayer-linux-musl-x86_64.tar.gz"
    IS_MUSL=1
  fi
fi
DOWNLOAD_URL="https://github.com/${REPO}/releases/download/${TAG}/${ASSET}"

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

printf "${YELLOW}⬇ Downloading %s...${NC}\n" "$ASSET"
if command -v curl >/dev/null 2>&1; then
  curl -fSL --connect-timeout 10 --max-time 300 "$DOWNLOAD_URL" -o "${TMP_DIR}/${ASSET}"
  curl -fsSL --connect-timeout 10 --max-time 30 "${DOWNLOAD_URL}.sha256" -o "${TMP_DIR}/${ASSET}.sha256" || true
elif command -v wget >/dev/null 2>&1; then
  wget -q --timeout=30 "$DOWNLOAD_URL" -O "${TMP_DIR}/${ASSET}"
  wget -q --timeout=15 "${DOWNLOAD_URL}.sha256" -O "${TMP_DIR}/${ASSET}.sha256" || true
else
  printf "${RED}Error: curl or wget is required to download.${NC}\n"
  exit 1
fi

if [ -s "${TMP_DIR}/${ASSET}.sha256" ]; then
  EXPECTED_HASH="$(awk '{print $1}' "${TMP_DIR}/${ASSET}.sha256")"
  ACTUAL_HASH=""
  if command -v sha256sum >/dev/null 2>&1; then
    ACTUAL_HASH="$(sha256sum "${TMP_DIR}/${ASSET}" | awk '{print $1}')"
  elif command -v shasum >/dev/null 2>&1; then
    ACTUAL_HASH="$(shasum -a 256 "${TMP_DIR}/${ASSET}" | awk '{print $1}')"
  fi
  if [ -n "$ACTUAL_HASH" ] && [ -n "$EXPECTED_HASH" ] && [ "$EXPECTED_HASH" != "$ACTUAL_HASH" ]; then
    printf "${RED}Error: SHA-256 verification failed for %s.${NC}\n" "$ASSET"
    exit 1
  fi
  if [ -n "$ACTUAL_HASH" ]; then
    printf "${GREEN}✔ Verified SHA-256 checksum.${NC}\n"
  fi
fi

printf "${YELLOW}📦 Extracting release archive...${NC}\n"
tar -xzf "${TMP_DIR}/${ASSET}" -C "$TMP_DIR"

# 4. Installation Directory
if [ "$(id -u)" -eq 0 ]; then
  INSTALL_DIR="/usr/local/bin"
else
  INSTALL_DIR="${HOME}/.local/bin"
fi
mkdir -p "$INSTALL_DIR"

BIN_SRC="$(find "$TMP_DIR" -type f -name "vortex-player*" | head -n1)"
if [ -z "$BIN_SRC" ]; then
  printf "${RED}Error: Could not locate executable in extracted archive.${NC}\n"
  exit 1
fi

chmod +x "$BIN_SRC"
cp "$BIN_SRC" "${INSTALL_DIR}/vortex-player-egui"
ln -sf "${INSTALL_DIR}/vortex-player-egui" "${INSTALL_DIR}/vortex"

printf "${GREEN}✔ Installed binary:${NC} %s/vortex-player-egui\n" "$INSTALL_DIR"
printf "${GREEN}✔ Created symlink:${NC}  %s/vortex\n" "$INSTALL_DIR"

# 5. Ensure libmpv runtime is installed
printf "${YELLOW}🔍 Checking libmpv runtime...${NC}\n"
if [ "$OS_KEY" = "macos" ]; then
  EXPECTED_ARCH="$ARCH_KEY"
  FOUND_MATCHING=""
  FOUND_MISMATCH=""
  for candidate in "/opt/homebrew/lib/libmpv.2.dylib" "/usr/local/lib/libmpv.2.dylib" "/opt/local/lib/libmpv.2.dylib"; do
    if [ -f "$candidate" ]; then
      if command -v lipo >/dev/null 2>&1; then
        LIB_ARCHS="$(lipo -archs "$candidate" 2>/dev/null || true)"
      else
        LIB_ARCHS="$(file -b "$candidate" 2>/dev/null || true)"
      fi
      if printf '%s' "$LIB_ARCHS" | grep -qw "$EXPECTED_ARCH"; then
        FOUND_MATCHING="$candidate"
        break
      else
        FOUND_MISMATCH="${candidate} (${LIB_ARCHS:-unknown arch})"
      fi
    fi
  done
  if [ -n "$FOUND_MATCHING" ]; then
    printf "${GREEN}✔ libmpv found:${NC} %s (%s)\n" "$FOUND_MATCHING" "$EXPECTED_ARCH"
  else
    if [ -n "$FOUND_MISMATCH" ]; then
      printf "${YELLOW}⚠ Found libmpv with mismatched architecture:${NC} %s (need %s)\n" "$FOUND_MISMATCH" "$EXPECTED_ARCH"
    fi
    BREW_BIN=""
    if [ "$EXPECTED_ARCH" = "arm64" ] && [ -x "/opt/homebrew/bin/brew" ]; then
      BREW_BIN="/opt/homebrew/bin/brew"
    elif [ "$EXPECTED_ARCH" = "x86_64" ] && [ -x "/usr/local/bin/brew" ]; then
      BREW_BIN="/usr/local/bin/brew"
    fi
    if [ -n "$BREW_BIN" ]; then
      printf "${YELLOW}⬇ Installing mpv (libmpv) via %s...${NC}\n" "$BREW_BIN"
      HOMEBREW_NO_AUTO_UPDATE=1 "$BREW_BIN" install mpv || true
    elif command -v brew >/dev/null 2>&1; then
      printf "${YELLOW}⚠ Homebrew at %s may not match %s. Install %s libmpv with the matching Homebrew prefix or MacPorts (sudo port install mpv).${NC}\n" "$(command -v brew)" "$EXPECTED_ARCH" "$EXPECTED_ARCH"
    else
      printf "${YELLOW}⚠ libmpv (%s) not found. Install Homebrew and run: brew install mpv (or MacPorts: sudo port install mpv)${NC}\n" "$EXPECTED_ARCH"
    fi
  fi
elif [ "$OS_KEY" = "linux" ]; then
  if ! ldconfig -p 2>/dev/null | grep -q "libmpv\.so" \
     && [ ! -f "/usr/lib64/libmpv.so.2" ] \
     && [ ! -f "/usr/lib/libmpv.so.2" ] \
     && [ ! -f "/run/current-system/sw/lib/libmpv.so.2" ]; then
    printf "${YELLOW}⬇ Installing libmpv and core runtime dependencies...${NC}\n"
    SUDO=""
    if [ "$(id -u)" -ne 0 ]; then
      if command -v sudo >/dev/null 2>&1; then
        SUDO="sudo"
      elif command -v doas >/dev/null 2>&1; then
        SUDO="doas"
      fi
    fi
    if command -v apt-get >/dev/null 2>&1; then
      $SUDO apt-get update -qq && ($SUDO apt-get install -y libmpv2 || $SUDO apt-get install -y libmpv1) || true
      $SUDO apt-get install -y libxkbcommon0 libegl1 libgl1 xdg-desktop-portal || true
    elif command -v dnf >/dev/null 2>&1; then
      $SUDO dnf install -y mpv-libs libxkbcommon mesa-libEGL mesa-libGL xdg-desktop-portal || \
        $SUDO dnf install -y mpv libxkbcommon mesa-libEGL mesa-libGL xdg-desktop-portal || \
        printf "${YELLOW}⚠ On Fedora/RHEL/Rocky/Alma, enable RPM Fusion for mpv-libs/ffmpeg codecs.${NC}\n"
    elif command -v pacman >/dev/null 2>&1; then
      $SUDO pacman -Sy --noconfirm mpv libxkbcommon mesa xdg-desktop-portal || true
    elif command -v zypper >/dev/null 2>&1; then
      $SUDO zypper install -y libmpv2 libxkbcommon0 Mesa-libEGL1 Mesa-libGL1 xdg-desktop-portal || true
    elif command -v apk >/dev/null 2>&1; then
      $SUDO apk add mpv-libs libxkbcommon mesa-egl mesa-gl xdg-desktop-portal || true
      if [ "$IS_MUSL" -eq 1 ]; then
        printf "${GREEN}✔ Selected native musl build for Alpine/musl.${NC}\n"
      else
        printf "${YELLOW}⚠ Note: Prebuilt non-x86_64 Linux releases link glibc; on Alpine/musl use a native musl build or Flatpak.${NC}\n"
      fi
    elif command -v xbps-install >/dev/null 2>&1; then
      $SUDO xbps-install -Sy mpv libxkbcommon mesa-dri xdg-desktop-portal || true
    elif command -v emerge >/dev/null 2>&1; then
      $SUDO emerge --noreplace media-video/mpv x11-libs/libxkbcommon sys-apps/xdg-desktop-portal || true
    elif command -v eopkg >/dev/null 2>&1; then
      $SUDO eopkg install -y mpv libxkbcommon mesalib xdg-desktop-portal || true
    elif command -v nix-env >/dev/null 2>&1; then
      printf "${YELLOW}⚠ NixOS detected: run with mpv, libxkbcommon, libGL, and xdg-desktop-portal in your shell/profile.${NC}\n"
    elif [ -f "/run/ostree-booted" ]; then
      printf "${YELLOW}⚠ Immutable distro detected (Silverblue/Bazzite/etc.): layer mpv via rpm-ostree or use Flatpak/AppImage.${NC}\n"
    else
      printf "${YELLOW}⚠ Please install libmpv2 / mpv, libxkbcommon, EGL/GL, and xdg-desktop-portal via your distro package manager.${NC}\n"
    fi
  else
    printf "${GREEN}✔ libmpv found.${NC}\n"
  fi
fi

# 6. Desktop / App Bundle Integration
if [ "$OS_KEY" = "macos" ]; then
  APP_SRC="$(find "$TMP_DIR" -maxdepth 3 -type d -name "VortexPlayer.app" | head -n1)"
  if [ -n "$APP_SRC" ]; then
    APP_DEST="/Applications/VortexPlayer.app"
    if [ ! -w "/Applications" ]; then
      APP_DEST="${HOME}/Applications/VortexPlayer.app"
      mkdir -p "${HOME}/Applications"
    fi
    # Stage copy first so a failed cp does not destroy an existing app bundle
    APP_STAGE="${APP_DEST}.new.$$"
    rm -rf "$APP_STAGE"
    cp -R "$APP_SRC" "$APP_STAGE"
    rm -rf "$APP_DEST"
    mv "$APP_STAGE" "$APP_DEST"
    # The release bundle is ad-hoc signed, not notarized. Clear the download
    # quarantine flag so Gatekeeper does not block the first launch.
    xattr -dr com.apple.quarantine "$APP_DEST" 2>/dev/null || true
    ESCAPED_APP_DEST="${APP_DEST//\'/\'\\\'\'}"
    rm -f "${INSTALL_DIR}/vortex"
    cat > "${INSTALL_DIR}/vortex" <<EOF
#!/usr/bin/env bash
APP_BUNDLE='${ESCAPED_APP_DEST}'
if [ "\$#" -eq 0 ]; then
  exec open -a "\$APP_BUNDLE"
fi
ARGS=()
for arg in "\$@"; do
  if [ -e "\$arg" ] && [ "\$arg" != "/" ]; then
    ARGS+=("\$(cd -- "\$(dirname -- "\$arg")" && pwd)/\$(basename -- "\$arg")")
  else
    ARGS+=("\$arg")
  fi
done
exec open -a "\$APP_BUNDLE" --args "\${ARGS[@]}"
EOF
    chmod +x "${INSTALL_DIR}/vortex"
    printf "${GREEN}✔ Installed macOS App Bundle:${NC} %s\n" "$APP_DEST"
    printf "${GREEN}✔ Updated CLI launcher:${NC} %s/vortex -> %s\n" "$INSTALL_DIR" "$APP_DEST"
  fi
elif [ "$OS_KEY" = "linux" ]; then
  DESKTOP_DIR="${HOME}/.local/share/applications"
  mkdir -p "$DESKTOP_DIR"
  rm -f "${DESKTOP_DIR}/vortexplayer.desktop"
  cat > "${DESKTOP_DIR}/vortex-player.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=VortexPlayer
GenericName=Media Player
Comment=High-Performance Modern Media Player
Exec=${INSTALL_DIR}/vortex %U
Icon=vortex-player
Terminal=false
Categories=AudioVideo;Player;Video;Audio;
MimeType=video/mp4;video/mkv;video/x-matroska;video/webm;video/quicktime;video/x-msvideo;video/x-flv;video/x-ms-wmv;video/mp2t;video/mpeg;video/3gpp;audio/mpeg;audio/mp3;audio/flac;audio/x-flac;audio/wav;audio/x-wav;audio/aac;audio/ogg;audio/opus;audio/mp4;audio/x-ms-wma;audio/x-mpegurl;application/vnd.apple.mpegurl;audio/x-scpls;application/xspf+xml;
StartupWMClass=vortex-player
EOF
  chmod 644 "${DESKTOP_DIR}/vortex-player.desktop"
  if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$DESKTOP_DIR" 2>/dev/null || true
  fi
  printf "${GREEN}✔ Desktop launcher created:${NC} %s/vortex-player.desktop\n" "$DESKTOP_DIR"
fi

# 6. Check PATH
case ":$PATH:" in
  *":$INSTALL_DIR:"*) ;;
  *)
    printf "\n${YELLOW}⚠ Note: %s is not currently in your \$PATH.${NC}\n" "$INSTALL_DIR"
    printf "  Add it by running:\n"
    printf "    ${BOLD}export PATH=\"\$HOME/.local/bin:\$PATH\"${NC}\n"
    printf "  to your ~/.bashrc or ~/.zshrc\n"
    ;;
esac

printf "\n${GREEN}🎉 Installation successful!${NC}\n"
printf "Run ${BOLD}vortex${NC} or launch VortexPlayer from your application menu.\n\n"
