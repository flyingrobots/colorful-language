# Editor integrations

Colorful colors English prose by part of speech in your editor. Every integration drives **one engine** — the `colorful-lsp` language server — so the analysis is identical everywhere; each editor just needs a thin adapter pointing its LSP client at the server for `plaintext`/`markdown` buffers.

Use the [installer](../README.md#installation) from the repository root to set up `colorful` and `colorful-lsp`. It replaces earlier binaries in `~/.local/bin` by default. Use `--bin-dir` to select a separate destination.

```bash
release_url=$(curl -fsSIL -o /dev/null -w '%{url_effective}' \
  https://github.com/flyingrobots/colorful-language/releases/latest) &&
  bash scripts/install.sh --version "${release_url##*/}"
```

_Listing 1. Select editor targets in the wizard or choose one from the numbered menu._

The installer verifies each release download with `sha256sum` or `shasum`. If a checksum is missing, invalid or mismatched, or neither verifier works, setup stops before using that download. Check the selected version and its [release files](https://github.com/flyingrobots/colorful-language/releases), then retry. Earlier successful steps remain in place.

| Target | Result | Finish setup |
| --- | --- | --- |
| VS Code or Cursor | When `code` or `cursor` succeeds, the extension is installed. If the command fails, the installer exits with an error. | Check **Extensions** in the selected editor. |
| VS Code or Cursor without its command on `PATH` | The installer saves the verified VSIX in `~/Downloads` if that directory exists, otherwise in your home directory. | Choose **Extensions → Install from VSIX...** and select the printed path. |
| Zed | The installer stages the extension source and prints its location. | Choose **Install Dev Extension** in Zed and select the printed directory. See [Zed settings](zed/) for semantic tokens and the server path. |
| Neovim, Helix, Emacs, Sublime Text or Kate | The installer prints configuration and leaves your preferences unchanged. | Apply the snippet to your editor settings. |

_Table 1. A successful run can leave a manual installation or configuration step._

The installer checks that the saved VSIX is a regular file with the same bytes as the download. It also checks that the staged Zed manifest matches the one in the current archive. If setup reports a directory or symbolic link at the VSIX path, or a link in the Zed source tree, inspect the conflicting item and move it aside before trying again.

Make sure your editor can find `colorful-lsp` on `PATH`, then open a Plain Text or Markdown file to check highlighting.

You can also install `colorful-lsp` directly from crates.io, a [GitHub Release](https://github.com/flyingrobots/colorful-language/releases) archive or a local checkout.

```bash
# From crates.io
cargo install colorful-lsp

# From a local checkout
cargo install --path crates/colorful-lsp --locked
```

_Listing 2. Choose one Cargo command to install the server separately._

Public `colorful-lsp` binaries, the VS Code / Cursor `.vsix`, and the Zed source archive are published on [GitHub Releases](https://github.com/flyingrobots/colorful-language/releases). Marketplace/Open VSX/Zed registry listings are tracked in [#154](https://github.com/flyingrobots/colorful-language/issues/154).

The VS Code and Zed adapters share the repository release version. Use a stable `colorful-lsp` from the same pre-1.0 minor line; for adapter `0.Y.Z`, the supported server range is `>=0.Y.0 <0.(Y+1).0`.

| Editor | Integration |
| --- | --- |
| **VS Code** / Cursor | the [`vscode`](vscode/) extension |
| **Zed** | the [`zed`](zed/) extension |
| **Neovim**, **Helix**, **Emacs**, **Sublime**, **Kate** | config recipes below |

_Table 2. Editor adapters use the same language server._

The repository package gate builds one bundled VSIX for the future GitHub Release, installs it in an isolated minimum-version VS Code profile, and stages the Zed source package for an isolated Wasm build. Run it from the repository root:

```bash
npm --prefix editors/vscode run smoke:package
```

It writes the artifact identities, shared VSIX digest, Zed source digest, Wasm digest, and stable missing-server evidence to `target/editor-smoke/witness.json`. This is pre-publication evidence, not a public release-asset URL.

> Highlighting uses **LSP semantic tokens**. The default skeleton highlighter uses standard token types (`keyword`, `class`, `number`, `string`) for structure and Colorful-owned open-class types (`noun`, `verb`, `adjective`, `adverb`) for seeded content words. Unlisted content stays unstyled. Themes may need explicit rules for custom token types until Colorful ships a theme package.

## Neovim (0.8+)

Attach the server to text and Markdown buffers:

```lua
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
-- Ensure semantic tokens are on (default in 0.9+):
-- :lua vim.lsp.semantic_tokens.start(0, client_id)
```

## Helix (`languages.toml`)

```toml
[language-server.colorful]
command = "colorful-lsp"

[[language]]
name = "markdown"
language-servers = ["colorful"]

# Plain text isn't a built-in Helix language; define one:
[[language]]
name = "text"
scope = "text.plain"
file-types = ["txt"]
language-servers = ["colorful"]
```

## Emacs (Eglot)

```elisp
(with-eval-after-load 'eglot
  (add-to-list 'eglot-server-programs
               '((text-mode markdown-mode) . ("colorful-lsp"))))
;; then run `M-x eglot` in a text or Markdown buffer
```

## Sublime Text (LSP package)

In the `LSP` package settings:

```json
{
  "clients": {
    "colorful": {
      "enabled": true,
      "command": ["colorful-lsp"],
      "selector": "text.plain | text.html.markdown"
    }
  }
}
```

## Kate

Add to **Settings → LSP Client → User Server Settings**:

```json
{
  "servers": {
    "text": {
      "command": ["colorful-lsp"],
      "highlightingModeRegex": "^(Normal|Markdown)$"
    }
  }
}
```

---

These recipes are starting points; adjust paths and language names to your setup. The server is the same one the [VS Code](vscode/) and [Zed](zed/) extensions drive — so if highlighting works in one editor, the engine is fine and any difference is in that editor's LSP wiring.
