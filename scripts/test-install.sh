#!/usr/bin/env bash
# Deterministic offline test suite for scripts/install.sh.
set -euo pipefail

# The unpinned fixture must select its own release even in a configured shell.
unset COLORFUL_VERSION COLORFUL_REPO

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
TMP="$(mktemp -d)"
trap 'rm -rf -- "${TMP:?}"' EXIT

bash -n "$ROOT/scripts/install.sh"
bash "$ROOT/scripts/install.sh" --help | grep -Fq "Interactive single-entry installer"

# Reject unknown --editor before touching network or filesystem.
if bash "$ROOT/scripts/install.sh" --editor bogus --bin-dir "$TMP/never-created" 2>/dev/null; then
  echo "expected invalid --editor to fail" >&2
  exit 1
fi
if [[ -d "$TMP/never-created" ]]; then
  echo "invalid --editor should fail before creating --bin-dir" >&2
  exit 1
fi

# Build mock release archive and VSIX fixtures.
MOCK_DIST="$TMP/dist"
MOCK_BIN="$TMP/mock-tools"
mkdir -p "$MOCK_DIST" "$MOCK_BIN" "$TMP/archive-src"

cat <<'EOF' >"$TMP/archive-src/colorful"
#!/usr/bin/env bash
echo "colorful 0.4.2"
EOF
cat <<'EOF' >"$TMP/archive-src/colorful-lsp"
#!/usr/bin/env bash
echo "colorful-lsp 0.4.2"
EOF
chmod +x "$TMP/archive-src/colorful" "$TMP/archive-src/colorful-lsp"

OS="$(uname -s)"
ARCH="$(uname -m)"
case "${OS}:${ARCH}" in
  Darwin:arm64 | Darwin:aarch64) TARGET="aarch64-apple-darwin" ;;
  Linux:x86_64 | Linux:amd64) TARGET="x86_64-unknown-linux-gnu" ;;
  *) TARGET="" ;;
esac

if [[ -n "$TARGET" ]]; then
  tar -czf "$MOCK_DIST/colorful-language-v0.4.2-${TARGET}.tar.gz" -C "$TMP/archive-src" colorful colorful-lsp
  tar -czf "$MOCK_DIST/colorful-language-v0.4.3-${TARGET}.tar.gz" -C "$TMP/archive-src" colorful colorful-lsp
fi
printf 'fake-vsix' >"$MOCK_DIST/colorful-language-0.4.2.vsix"
printf 'fake-vsix' >"$MOCK_DIST/colorful-language-0.4.3.vsix"
(
  cd "$MOCK_DIST"
  for asset in colorful-language-*; do
    if command -v sha256sum >/dev/null; then
      sha256sum "$asset" >"$asset.sha256"
    else
      shasum -a 256 "$asset" >"$asset.sha256"
    fi
  done
)

cat <<EOF >"$MOCK_BIN/curl"
#!/usr/bin/env bash
set -euo pipefail
url=""
out=""
while [[ \$# -gt 0 ]]; do
  case "\$1" in
    -o) out="\$2"; shift 2 ;;
    -*) shift ;;
    *) url="\$1"; shift ;;
  esac
done
if [[ \$url == https://github.com/flyingrobots/colorful-language/releases/latest ]]; then
  printf '200 https://github.com/flyingrobots/colorful-language/releases/tag/v0.4.3'
  printf 'lookup\\n' >>"${TMP}/lookups"
  exit 0
fi
file="\${url##*/}"
if [[ -n "\$out" ]]; then
  cp "${MOCK_DIST}/\$file" "\$out"
else
  cat "${MOCK_DIST}/\$file"
fi
EOF
cat <<EOF >"$MOCK_BIN/code"
#!/usr/bin/env bash
echo "\$*" >"${TMP}/code-invoked"
EOF
chmod +x "$MOCK_BIN/curl" "$MOCK_BIN/code"

if [[ -n "$TARGET" ]]; then
  INSTALL_BIN="$TMP/installed/bin"
  HOME="$TMP" PATH="$MOCK_BIN:/usr/bin:/bin" \
    COLORFUL_BASE_URL="https://example.invalid/v0.4.2" \
    bash "$ROOT/scripts/install.sh" --version 0.4.2 --bin-dir "$INSTALL_BIN" --editor vscode

  [[ -x "$INSTALL_BIN/colorful" ]]
  [[ -x "$INSTALL_BIN/colorful-lsp" ]]
  grep -Fq -- "--install-extension" "$TMP/code-invoked"

  # Interactive menu choice 5 -> Neovim (0.9+) via shell fallback
  OUTPUT="$(printf '5\n' | HOME="$TMP" COLORFUL_NO_BIJOU=1 PATH="$INSTALL_BIN:$MOCK_BIN:/usr/bin:/bin" \
    COLORFUL_BASE_URL="https://example.invalid/v0.4.2" \
    bash "$ROOT/scripts/install.sh" --version 0.4.2 --bin-dir "$INSTALL_BIN")"
  grep -Fq "Where do you want to install this thing?" <<<"$OUTPUT"
  grep -Fq "Neovim init.lua (0.9+)" <<<"$OUTPUT"

  # Both explicit pins bypass discovery. An unpinned run resolves the fixture release.
  [[ ! -e "$TMP/lookups" ]]
  DEFAULT_BIN="$TMP/default-installed/bin"
  HOME="$TMP" PATH="$MOCK_BIN:/usr/bin:/bin" \
    COLORFUL_BASE_URL="https://example.invalid/v0.4.3" \
    bash "$ROOT/scripts/install.sh" --bin-dir "$DEFAULT_BIN" --editor cli
  [[ -x "$DEFAULT_BIN/colorful" ]]
  [[ -f "$TMP/lookups" && "$(<"$TMP/lookups")" == lookup ]] || {
    echo "expected one latest release lookup" >&2
    exit 1
  }
fi

echo "install.sh tests passed"
