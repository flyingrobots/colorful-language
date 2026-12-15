#!/usr/bin/env bash
# Interactive installer for colorful-language CLI, LSP, and editor integrations.
set -euo pipefail

REPO="${COLORFUL_REPO:-flyingrobots/colorful-language}"
VERSION="${COLORFUL_VERSION:-0.4.3}"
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
  neovim    Install colorful-lsp + print Neovim (0.9+) Lua config
  helix     Install colorful-lsp + print Helix languages.toml config
  emacs     Install colorful-lsp + print Emacs Eglot config
  sublime   Install colorful-lsp + print Sublime Text LSP config
  kate      Install colorful-lsp + print Kate LSP config
EOF
}

validate_editor_choice() {
  case "$1" in
    cli|vscode|cursor|zed|neovim|helix|emacs|sublime|kate) return 0 ;;
    *)
      printf 'Unknown --editor choice: %s\n' "$1" >&2
      usage >&2
      return 2
      ;;
  esac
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
      validate_editor_choice "$EDITOR_CHOICE"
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
BASE_URL="${COLORFUL_BASE_URL:-"https://github.com/${REPO}/releases/download/${TAG}"}"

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

binary_matches_version() {
  local bin="$1"
  local candidate=""
  if [[ -x "${BIN_DIR}/${bin}" ]]; then
    candidate="${BIN_DIR}/${bin}"
  elif command -v "$bin" >/dev/null 2>&1; then
    candidate="$(command -v "$bin")"
  else
    return 1
  fi
  [[ "$("$candidate" --version 2>/dev/null || true)" == *"${VER}"* ]]
}

verify_sha256() {
  local file="$1"
  local sha_url="${2}.sha256"
  local expected actual
  local sha_file="${file}.sha256"
  if ! curl -fsSL --connect-timeout 15 --max-time 60 "$sha_url" -o "$sha_file" 2>/dev/null; then
    return 0
  fi
  expected="$(awk '{print $1}' "$sha_file")"
  if [[ -z "$expected" ]]; then
    return 0
  fi
  if command -v sha256sum >/dev/null 2>&1; then
    actual="$(sha256sum "$file" | awk '{print $1}')"
  elif command -v shasum >/dev/null 2>&1; then
    actual="$(shasum -a 256 "$file" | awk '{print $1}')"
  else
    return 0
  fi
  if [[ "$actual" != "$expected" ]]; then
    printf 'SHA-256 mismatch for %s:\n  expected: %s\n  actual:   %s\n' "$file" "$expected" "$actual" >&2
    return 1
  fi
  printf 'Verified SHA-256 (%s)\n' "${actual:0:12}..."
}

install_binaries() {
  if binary_matches_version colorful \
    && [[ -x "${BIN_DIR}/colorful-lsp" ]] \
    && [[ -f "${BIN_DIR}/.colorful-version" ]] \
    && [[ "$(cat "${BIN_DIR}/.colorful-version" 2>/dev/null || true)" == "$VER" ]]; then
    printf 'colorful and colorful-lsp %s are already installed (%s).\n' "$VER" "${BIN_DIR}/colorful"
    return 0
  fi

  local target archive tmp installed_count=0
  target="$(detect_target)"
  mkdir -p "$BIN_DIR"

  if [[ -n "$target" ]]; then
    archive="colorful-language-${TAG}-${target}.tar.gz"
    tmp="$(mktemp -d)"
    trap 'rm -rf "$tmp"' RETURN
    printf 'Downloading %s...\n' "${BASE_URL}/${archive}"
    curl -fsSL --connect-timeout 15 --max-time 120 "${BASE_URL}/${archive}" -o "${tmp}/${archive}"
    verify_sha256 "${tmp}/${archive}" "${BASE_URL}/${archive}"
    tar -xzf "${tmp}/${archive}" -C "$tmp"
    while IFS= read -r -d '' bin_path; do
      install -m 0755 "$bin_path" "$BIN_DIR/"
      installed_count=$((installed_count + 1))
    done < <(find "$tmp" -type f \( -name colorful -o -name colorful-lsp \) -print0)
    if (( installed_count < 2 )); then
      printf 'Expected both colorful and colorful-lsp in %s (found %d)\n' "$archive" "$installed_count" >&2
      return 1
    fi
    printf '%s\n' "$VER" > "${BIN_DIR}/.colorful-version"
    printf 'Installed colorful and colorful-lsp to %s\n' "$BIN_DIR"
  elif command -v cargo >/dev/null 2>&1; then
    local cargo_root
    if [[ "$BIN_DIR" == */bin ]]; then
      cargo_root="${BIN_DIR%/bin}"
      [[ -n "$cargo_root" ]] || cargo_root="/"
    else
      cargo_root="$BIN_DIR"
    fi
    printf 'No prebuilt archive for %s/%s; installing via cargo to %s...\n' "$(uname -s)" "$(uname -m)" "$cargo_root"
    cargo install "colorful-cli@${VER}" "colorful-lsp@${VER}" --locked --root "$cargo_root" --force
    if [[ "$cargo_root" == "$BIN_DIR" && -d "${cargo_root}/bin" ]]; then
      for bin_name in colorful colorful-lsp; do
        if [[ -f "${cargo_root}/bin/${bin_name}" ]]; then
          install -m 0755 "${cargo_root}/bin/${bin_name}" "${BIN_DIR}/${bin_name}"
        fi
      done
    fi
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
  printf 'Downloading %s...\n' "${BASE_URL}/${vsix}"
  curl -fsSL --connect-timeout 15 --max-time 120 "${BASE_URL}/${vsix}" -o "${tmp}/${vsix}"
  verify_sha256 "${tmp}/${vsix}" "${BASE_URL}/${vsix}"
  if command -v "$cli_cmd" >/dev/null 2>&1; then
    printf 'Installing %s via %s...\n' "$vsix" "$cli_cmd"
    "$cli_cmd" --install-extension "${tmp}/${vsix}" </dev/null
  else
    local dest_dir="$HOME"
    if [[ -d "$HOME/Downloads" ]]; then
      dest_dir="$HOME/Downloads"
    fi
    cp "${tmp}/${vsix}" "${dest_dir}/${vsix}"
    printf '%s CLI not found on PATH. Downloaded VSIX to %s/%s — install manually via Extensions -> Install from VSIX...\n' "$cli_cmd" "$dest_dir" "$vsix"
  fi
}

install_zed() {
  local archive="colorful-language-${TAG}-zed-source.tar.gz"
  local dest="${XDG_DATA_HOME:-"$HOME/.local/share"}/colorful-language/zed-${TAG}"
  mkdir -p "$dest"
  printf 'Downloading %s...\n' "${BASE_URL}/${archive}"
  local tmp_zed
  tmp_zed="$(mktemp -d)"
  trap 'rm -rf "$tmp_zed"' RETURN
  curl -fsSL --connect-timeout 15 --max-time 120 "${BASE_URL}/${archive}" -o "${tmp_zed}/${archive}"
  verify_sha256 "${tmp_zed}/${archive}" "${BASE_URL}/${archive}"
  tar -xzf "${tmp_zed}/${archive}" -C "$dest" --strip-components=1
  cat <<EOF

Extracted Zed extension source to:
  ${dest}

In Zed:
  1. Open Extensions (Cmd+Shift+X / Ctrl+Shift+X)
  2. Click "Install Dev Extension"
  3. Select: ${dest}
  4. Ensure semantic tokens are enabled in Zed settings.json:
     "semantic_tokens": "full"
EOF
}

print_neovim() {
  cat <<'EOF'

Add to your Neovim init.lua (0.9+):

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

run_bijou_wizard() {
  local cache_dir wizard_script self_script
  cache_dir="${XDG_CACHE_HOME:-"$HOME/.cache"}/colorful-language/installer"
  mkdir -p "$cache_dir"

  if [[ ! -d "$cache_dir/node_modules/@flyingrobots/bijou-node" ]]; then
    printf 'Preparing interactive installer...\n' >&2
    if [[ ! -f "$cache_dir/package.json" ]]; then
      printf '{"name":"colorful-installer","private":true,"type":"module"}\n' >"$cache_dir/package.json"
    fi
    npm --prefix "$cache_dir" install --no-save --silent --no-audit --no-fund \
      "@flyingrobots/bijou@7.2.0" "@flyingrobots/bijou-node@7.2.0" >/dev/null 2>&1 || return 1
  fi

  local script_dir=""
  if [[ -n "${BASH_SOURCE[0]:-}" && -f "${BASH_SOURCE[0]}" ]]; then
    script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
  fi

  if [[ -n "$script_dir" && -f "$script_dir/install-wizard.mjs" ]]; then
    cp "$script_dir/install-wizard.mjs" "$cache_dir/install-wizard.mjs"
    wizard_script="$cache_dir/install-wizard.mjs"
    self_script="$script_dir/$(basename "${BASH_SOURCE[0]}")"
  else
    local ref="$TAG"
    if ! curl -fsSL "https://raw.githubusercontent.com/${REPO}/${ref}/scripts/install-wizard.mjs" \
      -o "$cache_dir/install-wizard.mjs" 2>/dev/null; then
      ref="main"
      curl -fsSL "https://raw.githubusercontent.com/${REPO}/${ref}/scripts/install-wizard.mjs" \
        -o "$cache_dir/install-wizard.mjs" 2>/dev/null || return 1
    fi
    curl -fsSL "https://raw.githubusercontent.com/${REPO}/${ref}/scripts/install.sh" \
      -o "$cache_dir/install.sh" 2>/dev/null || return 1
    chmod +x "$cache_dir/install.sh"
    wizard_script="$cache_dir/install-wizard.mjs"
    self_script="$cache_dir/install.sh"
  fi

  exec node "$wizard_script" \
    --version "$VER" \
    --bin-dir "$BIN_DIR" \
    --repo "$REPO" \
    --install-sh "$self_script" </dev/tty
}

if [[ -z "$EDITOR_CHOICE" ]]; then
  if [[ -z "${COLORFUL_NO_BIJOU:-}" ]] \
    && command -v node >/dev/null 2>&1 \
    && command -v npm >/dev/null 2>&1 \
    && (: < /dev/tty) 2>/dev/null; then
    run_bijou_wizard || printf 'Interactive wizard unavailable; falling back to numbered menu.\n' >&2
  fi

  cat <<'EOF'
Where do you want to install this thing?
  1) CLI + LSP only (colorful & colorful-lsp)
  2) VS Code
  3) Cursor
  4) Zed
  5) Neovim (0.9+)
  6) Helix
  7) Emacs (Eglot)
  8) Sublime Text
  9) Kate
EOF
  printf 'Choose [1-9]: '
  reply=""
  if [[ -z "${BASH_SOURCE[0]:-}" ]] && (: < /dev/tty) 2>/dev/null; then
    read -r reply </dev/tty || true
  else
    read -r reply || true
  fi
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

validate_editor_choice "$EDITOR_CHOICE"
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
esac
