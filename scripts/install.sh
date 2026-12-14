#!/usr/bin/env bash
# Interactive installer for colorful-language CLI, LSP, and editor integrations.
set -euo pipefail

REPO="${COLORFUL_REPO:-flyingrobots/colorful-language}"
VERSION="${COLORFUL_VERSION:-0.4.2}"
BIN_DIR="${COLORFUL_BIN_DIR:-"$HOME/.local/bin"}"
EDITOR_CHOICE=""

usage() {
  cat <<EOF
Usage: install.sh [--version X.Y.Z] [--bin-dir DIR] [--editor CHOICE] [--help]

Interactive single-entry installer for colorful-language.
Choices for --editor:
  cli       Install colorful + colorful-lsp binaries only
  vscode    Install colorful-lsp + VS Code extension (.vsix)
  cursor    Install colorful-lsp + Cursor extension (.vsix)
  zed       Install colorful-lsp + Zed dev extension source
  neovim    Install colorful-lsp + print Neovim (0.8+) Lua config
  helix     Install colorful-lsp + print Helix languages.toml config
  emacs     Install colorful-lsp + print Emacs Eglot config
  sublime   Install colorful-lsp + print Sublime Text LSP config
  kate      Install colorful-lsp + print Kate LSP config
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --version)
      VERSION="${2:?--version requires X.Y.Z}"
      shift 2
      ;;
    --bin-dir)
      BIN_DIR="${2:?--bin-dir requires DIR}"
      shift 2
      ;;
    --editor)
      EDITOR_CHOICE="${2:?--editor requires a choice}"
      shift 2
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      printf 'Unknown option: %s\n' "$1" >&2
      usage >&2
      exit 2
      ;;
  esac
done

TAG="v${VERSION#v}"
VER="${VERSION#v}"
BASE_URL="https://github.com/${REPO}/releases/download/${TAG}"

detect_target() {
  local os arch
  os="$(uname -s)"
  arch="$(uname -m)"
  case "${os}:${arch}" in
    Darwin:arm64|Darwin:aarch64) printf 'aarch64-apple-darwin' ;;
    Linux:x86_64|Linux:amd64)    printf 'x86_64-unknown-linux-gnu' ;;
    *)                           printf '' ;;
  esac
}

install_binaries() {
  if command -v colorful-lsp >/dev/null 2>&1 && command -v colorful >/dev/null 2>&1; then
    printf 'colorful and colorful-lsp are already on PATH (%s).\n' "$(command -v colorful-lsp)"
    return 0
  fi

  local target archive tmp
  target="$(detect_target)"
  mkdir -p "$BIN_DIR"

  if [[ -n "$target" ]]; then
    archive="colorful-language-${TAG}-${target}.tar.gz"
    tmp="$(mktemp -d)"
    trap 'rm -rf "$tmp"' RETURN
    printf 'Downloading %s...\n' "${BASE_URL}/${archive}"
    curl -fsSL "${BASE_URL}/${archive}" -o "${tmp}/${archive}"
    tar -xzf "${tmp}/${archive}" -C "$tmp"
    find "$tmp" -type f \( -name colorful -o -name colorful-lsp \) -exec install -m 0755 {} "$BIN_DIR/" \;
    printf 'Installed colorful and colorful-lsp to %s\n' "$BIN_DIR"
  elif command -v cargo >/dev/null 2>&1; then
    printf 'No prebuilt archive for %s/%s; installing via cargo...\n' "$(uname -s)" "$(uname -m)"
    cargo install "colorful-cli@${VER}" "colorful-lsp@${VER}" --locked
    return 0
  else
    printf 'No prebuilt archive for %s/%s and cargo is not installed.\n' "$(uname -s)" "$(uname -m)" >&2
    exit 1
  fi

  case ":${PATH}:" in
    *":${BIN_DIR}:"*) ;;
    *)
      printf '\nAdd %s to your PATH:\n  export PATH="%s:$PATH"\n' "$BIN_DIR" "$BIN_DIR"
      ;;
  esac
}

install_vsix() {
  local cli_cmd="$1"
  local vsix="colorful-language-${VER}.vsix"
  local tmp
  tmp="$(mktemp -d)"
  trap 'rm -rf "$tmp"' RETURN
  curl -fsSL "${BASE_URL}/${vsix}" -o "${tmp}/${vsix}"
  if command -v "$cli_cmd" >/dev/null 2>&1; then
    "$cli_cmd" --install-extension "${tmp}/${vsix}"
  else
    printf '%s CLI not found on PATH. Downloaded VSIX to %s/%s — install manually via Extensions -> Install from VSIX...\n' "$cli_cmd" "$PWD" "$vsix"
    cp "${tmp}/${vsix}" "./${vsix}"
  fi
}

install_zed() {
  local archive="colorful-language-${TAG}-zed-source.tar.gz"
  local dest="${XDG_DATA_HOME:-"$HOME/.local/share"}/colorful-language/zed-${TAG}"
  mkdir -p "$dest"
  curl -fsSL "${BASE_URL}/${archive}" | tar -xz -C "$dest" --strip-components=1
  cat <<EOF

Extracted Zed extension source to:
  ${dest}

In Zed:
  1. Open Extensions (Cmd+Shift+X / Ctrl+Shift+X)
  2. Click "Install Dev Extension"
  3. Select: ${dest}
EOF
}

print_neovim() {
  cat <<'EOF'

Add to your Neovim init.lua (0.8+):

  vim.api.nvim_create_autocmd("FileType", {
    pattern = { "text", "markdown" },
    callback = function()
      vim.lsp.start({
        name = "colorful",
        cmd = { "colorful-lsp" },
        root_dir = vim.fn.getcwd(),
      })
    end,
  })
EOF
}

print_helix() {
  cat <<'EOF'

Add to ~/.config/helix/languages.toml:

  [language-server.colorful]
  command = "colorful-lsp"

  [[language]]
  name = "markdown"
  language-servers = ["colorful"]

  [[language]]
  name = "text"
  scope = "text.plain"
  file-types = ["txt"]
  language-servers = ["colorful"]
EOF
}

print_emacs() {
  cat <<'EOF'

Add to your Emacs config (Eglot):

  (with-eval-after-load 'eglot
    (add-to-list 'eglot-server-programs
                 '((text-mode markdown-mode) . ("colorful-lsp"))))
EOF
}

print_sublime() {
  cat <<'EOF'

Add to Sublime Text LSP package settings:

  {
    "clients": {
      "colorful": {
        "enabled": true,
        "command": ["colorful-lsp"],
        "selector": "text.plain | text.html.markdown"
      }
    }
  }
EOF
}

print_kate() {
  cat <<'EOF'

Add to Kate -> Settings -> LSP Client -> User Server Settings:

  {
    "servers": {
      "text": {
        "command": ["colorful-lsp"],
        "highlightingModeRegex": "^(Normal|Markdown)$"
      }
    }
  }
EOF
}

if [[ -z "$EDITOR_CHOICE" ]]; then
  cat <<'EOF'
Where do you want to install this thing?
  1) CLI + LSP only (colorful & colorful-lsp)
  2) VS Code
  3) Cursor
  4) Zed
  5) Neovim / Vim
  6) Helix
  7) Emacs (Eglot)
  8) Sublime Text
  9) Kate
EOF
  printf 'Choose [1-9]: '
  read -r reply
  case "$reply" in
    1) EDITOR_CHOICE="cli" ;;
    2) EDITOR_CHOICE="vscode" ;;
    3) EDITOR_CHOICE="cursor" ;;
    4) EDITOR_CHOICE="zed" ;;
    5) EDITOR_CHOICE="neovim" ;;
    6) EDITOR_CHOICE="helix" ;;
    7) EDITOR_CHOICE="emacs" ;;
    8) EDITOR_CHOICE="sublime" ;;
    9) EDITOR_CHOICE="kate" ;;
    *)
      printf 'Invalid choice: %s\n' "$reply" >&2
      exit 2
      ;;
  esac
fi

install_binaries

case "$EDITOR_CHOICE" in
  cli)     ;;
  vscode)  install_vsix code ;;
  cursor)  install_vsix cursor ;;
  zed)     install_zed ;;
  neovim)  print_neovim ;;
  helix)   print_helix ;;
  emacs)   print_emacs ;;
  sublime) print_sublime ;;
  kate)    print_kate ;;
  *)
    printf 'Unknown --editor choice: %s\n' "$EDITOR_CHOICE" >&2
    usage >&2
    exit 2
    ;;
esac
