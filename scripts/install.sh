#!/usr/bin/env bash
# Interactive installer for colorful-language CLI, LSP, and editor integrations.
# Requires Bash 3.2+, curl, tar, cmp and sha256sum or shasum for release files.
# Every target installs the binaries. A successful manual handoff exits zero.
# Clean up private downloads on exit, retaining only the stated destinations.

usage() {
  cat <<EOF
Usage: install.sh [--version X.Y.Z] [--print-version] [--bin-dir DIR] [--editor CHOICE] [--help]

Interactive single-entry installer for colorful-language.
Every choice installs colorful and colorful-lsp. Choices for --editor:
  cli       Install colorful + colorful-lsp binaries only
  vscode    Install via code or save the VSIX for manual installation
  cursor    Install via cursor or save the VSIX for manual installation
  zed       Stage Zed source for Install Dev Extension
  neovim    Install colorful-lsp + print Neovim (0.9+) Lua config
  helix     Install colorful-lsp + print Helix languages.toml config
  emacs     Install colorful-lsp + print Emacs Eglot config
  sublime   Install colorful-lsp + print Sublime Text LSP config
  kate      Install colorful-lsp + print Kate LSP config
By default, install the latest stable GitHub release.
Use --version X.Y.Z or COLORFUL_VERSION to pin a release. The flag wins.
Use --print-version to print the selected version without installing.
COLORFUL_BIN_DIR defaults to ~/.local/bin.
Set COLORFUL_NO_BIJOU=1 for the numbered menu. COLORFUL_REPO and
COLORFUL_BASE_URL override the repository and release download URL.
Downloads require matching .sha256 files. Setup errors exit nonzero.
EOF
}

validate_editor_choice() {
  case "$1" in
    cli | vscode | cursor | zed | neovim | helix | emacs | sublime | kate) return 0 ;;
    *)
      printf 'Unknown --editor choice: %s\n' "$1" >&2
      usage >&2
      return 2
      ;;
  esac
}

# Match the canonical stable components accepted by scripts/pages-release.mjs.
stable_version() {
  local component='(0|[1-9][0-9]*)'
  local pattern="^${component}[.]${component}[.]${component}$"
  [[ "$1" =~ $pattern ]]
}

# Follow the public release pointer once, before creating files or starting the
# wizard. Match the complete destination so a redirect cannot select a foreign tag.
latest_version() {
  local releases="https://github.com/${REPO}/releases" response version
  if response="$(curl -q -gfsSIL --proto '=https' --max-redirs 5 \
    --connect-timeout 15 --max-time 30 -o /dev/null \
    -w '%{http_code} %{url_effective}' "$releases/latest")" &&
    [[ "$response" == "200 $releases/tag/v"* ]]; then
    version="${response#"200 $releases/tag/v"}"
    if stable_version "$version"; then
      printf '%s\n' "$version"
      return 0
    fi
  fi
  printf 'Could not resolve the latest stable release. Check %s/latest or pass --version X.Y.Z.\n' "$releases" >&2
  return 1
}

parse_options() {
  REPO="${COLORFUL_REPO:-flyingrobots/colorful-language}"
  VERSION="${COLORFUL_VERSION:-}"
  PRINT_VERSION=0
  BIN_DIR="${COLORFUL_BIN_DIR:-"$HOME/.local/bin"}"
  EDITOR_CHOICE=""

  while [[ $# -gt 0 ]]; do
    case "$1" in
      --version)
        VERSION="${2:?--version requires X.Y.Z}"
        shift 2
        ;;
      --print-version)
        PRINT_VERSION=1
        shift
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
      -h | --help)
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

  if [[ -z "$VERSION" ]]; then
    VERSION="$(latest_version)" || return 1
  fi
  TAG="v${VERSION#v}"
  VER="${VERSION#v}"
  BASE_URL="${COLORFUL_BASE_URL:-"https://github.com/${REPO}/releases/download/${TAG}"}"
  if ! stable_version "$VER"; then
    printf 'Expected a stable release version X.Y.Z.\n' >&2
    return 2
  fi
  if [[ "$PRINT_VERSION" == 1 ]]; then
    printf '%s\n' "$VER"
    exit 0
  fi
}

detect_target() {
  local os arch
  os="$(uname -s)"
  arch="$(uname -m)"
  case "${os}:${arch}" in
    Darwin:arm64 | Darwin:aarch64) printf 'aarch64-apple-darwin' ;;
    Linux:x86_64 | Linux:amd64) printf 'x86_64-unknown-linux-gnu' ;;
    *) printf '' ;;
  esac
}

# The wizard owns fd 3. Keep this private result separate from human output.
report_result() {
  if [[ "${COLORFUL_WIZARD_RESULT:-}" == 1 ]]; then
    printf '%s\n' "$1" >&3
  fi
}

sha256() {
  local digest
  if command -v sha256sum >/dev/null 2>&1; then
    digest="$(sha256sum <"$1")" || return 1
  elif command -v shasum >/dev/null 2>&1; then
    digest="$(shasum -a 256 <"$1")" || return 1
  else
    printf 'SHA-256 verification requires sha256sum or shasum.\n' >&2
    return 1
  fi
  digest="${digest%% *}"
  [[ "$digest" =~ ^[0-9a-f]{64}$ ]] || return 1
  printf '%s' "$digest"
}

download_release_asset() {
  local name="$1" file="$WORK_DIR/$1" url="$BASE_URL/$1" digest
  printf 'Downloading %s...\n' "$url"
  curl -fsSL --connect-timeout 15 --max-time 120 "$url" -o "$file" || return 1
  if ! curl -fsSL --connect-timeout 15 --max-time 60 --max-filesize 4096 \
    "$url.sha256" -o "$file.sha256"; then
    printf 'Could not download the SHA-256 checksum for %s.\n' "$name" >&2
    return 1
  fi
  # Compare the complete release record, including filename and final newline.
  if ! digest="$(sha256 "$file")" ||
    ! printf '%s  %s\n' "$digest" "$name" | cmp -s - "$file.sha256"; then
    printf 'Invalid or mismatched SHA-256 checksum for %s.\n' "$name" >&2
    return 1
  fi
  printf 'Verified SHA-256 (%s...)\n' "${digest:0:12}"
}

# Detect a partial replacement between invocations, including wizard targets.
# This local record is only a reuse check. Downloads require release sidecars.
binary_receipt() {
  local cli_digest lsp_digest
  cli_digest="$(sha256 "$BIN_DIR/colorful")" || return 1
  lsp_digest="$(sha256 "$BIN_DIR/colorful-lsp")" || return 1
  printf '%s %s %s\n' "$VER" "$cli_digest" "$lsp_digest"
}

install_binaries() {
  local target archive source cargo_root bin_name receipt
  for bin_name in colorful colorful-lsp .colorful-version; do
    if [[ -L "$BIN_DIR/$bin_name" || (-e "$BIN_DIR/$bin_name" && ! -f "$BIN_DIR/$bin_name") ]]; then
      printf 'Expected a regular file at %s. Choose another --bin-dir.\n' "$BIN_DIR/$bin_name" >&2
      return 1
    fi
  done
  if [[ -s "$BIN_DIR/colorful" && -x "$BIN_DIR/colorful" &&
    -s "$BIN_DIR/colorful-lsp" && -x "$BIN_DIR/colorful-lsp" && -f "$BIN_DIR/.colorful-version" ]] &&
    receipt="$(binary_receipt)" &&
    [[ "$(<"$BIN_DIR/.colorful-version")" == "$receipt" ]]; then
    printf 'colorful and colorful-lsp %s are already installed (%s).\n' "$VER" "$BIN_DIR/colorful"
    return 0
  fi

  target="$(detect_target)"

  if [[ -n "$target" ]]; then
    archive="colorful-language-${TAG}-${target}.tar.gz"
    download_release_asset "$archive"
    tar -xzf "$WORK_DIR/$archive" -C "$WORK_DIR"
    source="$WORK_DIR/${archive%.tar.gz}"
    if [[ ! -e "$source" && ! -L "$source" ]]; then
      source="$WORK_DIR"
    fi
    # Check both members before replacing either existing executable.
    for bin_name in colorful colorful-lsp; do
      if [[ -L "$source" || -L "$source/$bin_name" || ! -f "$source/$bin_name" || ! -s "$source/$bin_name" ]]; then
        printf 'Expected a nonempty regular file for %s in %s.\n' "$bin_name" "$archive" >&2
        return 1
      fi
    done
    mkdir -p "$BIN_DIR"
    install -m 0755 "$source/colorful" "$source/colorful-lsp" "$BIN_DIR/"
  elif command -v cargo >/dev/null 2>&1; then
    mkdir -p "$BIN_DIR"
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
  else
    printf 'No prebuilt archive for %s/%s and cargo is not installed.\n' "$(uname -s)" "$(uname -m)" >&2
    return 1
  fi
  for bin_name in colorful colorful-lsp; do
    if [[ -L "$BIN_DIR/$bin_name" || ! -f "$BIN_DIR/$bin_name" || ! -s "$BIN_DIR/$bin_name" || ! -x "$BIN_DIR/$bin_name" ]]; then
      printf 'Expected a nonempty executable at %s.\n' "$BIN_DIR/$bin_name" >&2
      return 1
    fi
    if [[ -n "$target" ]] && ! cmp -s "$source/$bin_name" "$BIN_DIR/$bin_name"; then
      printf 'Installed %s does not match the verified archive.\n' "$bin_name" >&2
      return 1
    fi
  done
  if command -v sha256sum >/dev/null || command -v shasum >/dev/null; then
    receipt="$(binary_receipt)"
    printf '%s\n' "$receipt" >"$BIN_DIR/.colorful-version"
  fi
  printf 'Installed colorful and colorful-lsp to %s\n' "$BIN_DIR"

  case ":${PATH}:" in
    *":${BIN_DIR}:"*) ;;
    *)
      printf "\nAdd %s to your PATH:\n  export PATH=%q:\"\$PATH\"\n" "$BIN_DIR" "$BIN_DIR"
      ;;
  esac
}

install_vsix() {
  local cli_cmd="$1" label="$2" vsix="colorful-language-${VER}.vsix"
  download_release_asset "$vsix"
  if command -v "$cli_cmd" >/dev/null 2>&1; then
    printf 'Installing %s via %s...\n' "$vsix" "$cli_cmd"
    local status
    "$cli_cmd" --install-extension "$WORK_DIR/$vsix" </dev/null 3>&- || {
      status=$?
      printf '%s extension installation failed (exit %d).\n' "$label" "$status" >&2
      return "$status"
    }
    printf '%s extension installed.\n' "$label"
    report_result installed
  else
    local dest_dir="$HOME" dest
    if [[ -d "$HOME/Downloads" ]]; then
      dest_dir="$HOME/Downloads"
    fi
    dest="$dest_dir/$vsix"
    if [[ -L "$dest" || (-e "$dest" && ! -f "$dest") ]]; then
      printf 'Expected a regular file at the VSIX destination %s.\n' "$dest" >&2
      return 1
    fi
    cp "$WORK_DIR/$vsix" "$dest"
    if [[ -L "$dest" || ! -f "$dest" ]] || ! cmp -s "$WORK_DIR/$vsix" "$dest"; then
      printf 'Could not verify the saved VSIX at %s.\n' "$dest" >&2
      return 1
    fi
    printf '%s CLI unavailable. %s VSIX saved for manual installation at %s.\n' "$cli_cmd" "$label" "$dest"
    printf 'Choose Extensions -> Install from VSIX... and select that file.\n'
    report_result saved
  fi
}

install_zed() {
  local archive="colorful-language-${TAG}-zed-source.tar.gz"
  local parent="${XDG_DATA_HOME:-"$HOME/.local/share"}/colorful-language"
  local dest="$parent/zed-${TAG}" source special
  download_release_asset "$archive"
  if [[ -L "$parent" || -L "$dest" || (-e "$dest" && ! -d "$dest") ]]; then
    printf 'Expected a directory without symbolic links at %s.\n' "$dest" >&2
    return 1
  fi
  # Inspect the current archive separately. A previous installation may have
  # left a manifest in the destination even if this archive lacks one.
  source="$(mktemp -d "$WORK_DIR/zed.XXXXXXXX")"
  tar -xzf "$WORK_DIR/$archive" -C "$source" --strip-components=1
  if [[ ! -f "$source/extension.toml" || ! -s "$source/extension.toml" ]]; then
    printf 'Missing Zed extension.toml in %s.\n' "$archive" >&2
    return 1
  fi
  mkdir -p "$dest"
  special="$(find "$source" "$dest" ! -type d ! -type f -print -quit)"
  if [[ -n "$special" ]]; then
    printf 'Expected only directories and regular files in the Zed source tree. Check %s.\n' "$special" >&2
    return 1
  fi
  cp -R "$source/." "$dest/"
  if ! cmp -s "$source/extension.toml" "$dest/extension.toml"; then
    printf 'Could not verify the Zed manifest in %s.\n' "$dest" >&2
    return 1
  fi
  cat <<EOF

Zed source staged at:
  ${dest}

In Zed:
  1. Open Extensions (Cmd+Shift+X / Ctrl+Shift+X)
  2. Click "Install Dev Extension"
  3. Select: ${dest}
  4. Ensure semantic tokens are enabled in Zed settings.json:
     "semantic_tokens": "full"
EOF
  report_result staged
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

install_target() {
  validate_editor_choice "$EDITOR_CHOICE"
  WORK_DIR="$(mktemp -d)"
  trap 'rm -rf -- "${WORK_DIR:?}"' EXIT
  install_binaries

  case "$EDITOR_CHOICE" in
    cli) report_result binaries ;;
    vscode) install_vsix code 'VS Code' ;;
    cursor) install_vsix cursor 'Cursor' ;;
    zed) install_zed ;;
    neovim | helix | emacs | sublime | kate)
      "print_$EDITOR_CHOICE"
      report_result config
      ;;
  esac
}

# A piped installer has no file to pass back to the wizard. Serialize just
# these definitions so child targets use this installer, even for old tags.
write_target_script() {
  declare -f usage stable_version latest_version parse_options validate_editor_choice detect_target \
    sha256 download_release_asset binary_receipt install_binaries install_vsix install_zed \
    print_neovim print_helix print_emacs print_sublime print_kate \
    report_result install_target || return 1
  printf '%s\n' 'set -euo pipefail' 'parse_options "$@"' 'install_target'
}

prepare_wizard() {
  local cache_dir script_dir="" ref digest=""
  # Keep this pin in sync with scripts/install-wizard.mjs. The downloaded
  # installer test exercises this pairing without trusting a second shell.
  local wizard_sha256="9164e4ebd3bc92d7dae4c1fe45d1da8ae7d31ff6906f812e00332b923eb176ed"
  cache_dir="${XDG_CACHE_HOME:-"$HOME/.cache"}/colorful-language/installer"
  mkdir -p "$cache_dir" || return 1
  WIZARD_DIR="$(mktemp -d "$cache_dir/run.XXXXXXXX")" || return 1
  trap 'rm -rf -- "${WIZARD_DIR:?}"' EXIT

  if [[ -n "${BASH_SOURCE[0]:-}" && -f "${BASH_SOURCE[0]}" ]]; then
    script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)" || return 1
  fi
  if [[ -n "$script_dir" && -f "$script_dir/install-wizard.mjs" ]]; then
    cp "$script_dir/install-wizard.mjs" "$WIZARD_DIR/install-wizard.mjs" || return 1
    digest="$(sha256 "$WIZARD_DIR/install-wizard.mjs")" || return 1
  else
    # A mirror can run offline. Fall back to the built-in numbered menu.
    [[ -z "${COLORFUL_BASE_URL:-}" ]] || return 1
    # The release tag may predate this wizard. Use only the pinned bytes.
    for ref in "$TAG" main; do
      if curl -fsSL --connect-timeout 15 --max-time 60 \
        "https://raw.githubusercontent.com/${REPO}/${ref}/scripts/install-wizard.mjs" \
        -o "$WIZARD_DIR/install-wizard.mjs" 2>/dev/null &&
        digest="$(sha256 "$WIZARD_DIR/install-wizard.mjs")" &&
        [[ "$digest" == "$wizard_sha256" ]]; then
        break
      fi
    done
  fi
  if [[ "$digest" != "$wizard_sha256" ]]; then
    printf 'Could not verify the interactive wizard SHA-256 checksum.\n' >&2
    return 1
  fi
  write_target_script >"$WIZARD_DIR/install.sh" || return 1

  if [[ ! -d "$cache_dir/node_modules/@flyingrobots/bijou-node" ]]; then
    [[ -z "${COLORFUL_BASE_URL:-}" ]] || return 1
    printf 'Preparing interactive installer...\n' >&2
    if [[ ! -f "$cache_dir/package.json" ]]; then
      printf '{"name":"colorful-installer","private":true,"type":"module"}\n' >"$cache_dir/package.json" || return 1
    fi
    npm --prefix "$cache_dir" install --no-save --silent --no-audit --no-fund \
      "@flyingrobots/bijou@7.2.0" "@flyingrobots/bijou-node@7.2.0" >/dev/null 2>&1 || return 1
  fi
}

choose_target() {
  local reply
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
  if [[ -z "${BASH_SOURCE[0]:-}" ]] && (: </dev/tty) 2>/dev/null; then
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
}

main() {
  set -euo pipefail
  unset CDPATH WIZARD_DIR
  parse_options "$@"
  if [[ -z "$EDITOR_CHOICE" ]]; then
    if [[ -z "${COLORFUL_NO_BIJOU:-}" ]] &&
      command -v node >/dev/null 2>&1 &&
      command -v npm >/dev/null 2>&1 &&
      (: </dev/tty) 2>/dev/null; then
      if prepare_wizard; then
        node "$WIZARD_DIR/install-wizard.mjs" --version "$VER" \
          --bin-dir "$BIN_DIR" --repo "$REPO" --install-sh "$WIZARD_DIR/install.sh" </dev/tty
        return
      fi
      printf 'Interactive wizard unavailable. Falling back to numbered menu.\n' >&2
      if [[ -n "${WIZARD_DIR:-}" ]]; then
        rm -rf -- "${WIZARD_DIR:?}"
        trap - EXIT
      fi
    fi
    choose_target
  fi
  install_target
}

main "$@"
