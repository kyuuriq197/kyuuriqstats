#!/bin/sh
set -eu

REPO_RAW_URL="${KYUURIQSTATS_RAW_URL:-https://raw.githubusercontent.com/kyuuriq197/kyuuriqstats/main/kyuuriqstats.py}"

# Determine install directory
if [ -n "${PREFIX:-}" ] && [ -d "$PREFIX/bin" ]; then
    # Termux (Android) or standard Unix prefix
    INSTALL_DIR="$PREFIX/bin"
elif [ -d "$HOME/Documents" ] && printf '%s' "$HOME" | grep -qi "a-shell"; then
    # a-Shell / a-Shell mini (iOS)
    INSTALL_DIR="$HOME/Documents/bin"
elif [ -d "$HOME/Documents" ] && [ "$(uname -s)" = "Darwin" ] && uname -m | grep -qE '^(iPhone|iPad)'; then
    # Fallback detection for a-Shell on iOS
    INSTALL_DIR="$HOME/Documents/bin"
else
    # Linux / macOS
    INSTALL_DIR="$HOME/.local/bin"
fi

mkdir -p "$INSTALL_DIR"
TARGET="$INSTALL_DIR/kyuuriqstats"
TMP_FILE="$TARGET.tmp"

echo "Downloading kyuuriqstats from:"
echo "  $REPO_RAW_URL"

if command -v curl >/dev/null 2>&1; then
    curl -fsSL "$REPO_RAW_URL" -o "$TMP_FILE"
elif command -v python3 >/dev/null 2>&1; then
    python3 -c "import urllib.request, sys; urllib.request.urlretrieve(sys.argv[1], sys.argv[2])" "$REPO_RAW_URL" "$TMP_FILE"
else
    echo "Error: neither curl nor python3 is available." >&2
    exit 1
fi

mv "$TMP_FILE" "$TARGET"
chmod +x "$TARGET"

echo "Installed to: $TARGET"
echo "Run with: kyuuriqstats"
if printf '%s' "$INSTALL_DIR" | grep -q "Documents/bin"; then
    echo "(If a-Shell says 'command not found', run: python3 $TARGET)"
fi
