# Editor integrations

Editor adapters start `colorful-lsp` and send it Plain Text or Markdown buffers. The server analyzes the prose and supplies highlighting, hover text and diagnostics.

## Current behavior

`colorful-lsp` speaks the Language Server Protocol (LSP) over stdio. It keeps a copy of each open document and handles full and incremental changes. Semantic tokens, hover text and prose-lint diagnostics share one analysis of each accepted version.

The server processes queued opens, edits and closes in order for each document URI. Closing a document clears its diagnostics before a queued reopen starts a new version sequence. An edit queued after the reopen applies to the new document. Other documents can still receive updates while the server clears diagnostics.

Plain Text uses the complete document as prose. A buffer opened with LSP language ID `markdown` instead passes through the shared `colorful_parse::markdown` format adapter. Fenced and indented code blocks, inline code, opening YAML/TOML front matter, link destinations, and HTML blocks receive a coordinate-equivalent mask before the one parse, classification, and lint pass. Block masks retain one unstyled sentence separator so a finding cannot cross an excluded region. Link labels and ordinary Markdown text remain prose. The replacement preserves byte offsets, line endings, and UTF-16 positions, and the server verifies that compatibility before diagnostics and semantic tokens point into the original source. Incremental generations retain the format selected by `didOpen`; unknown language IDs keep the historical whole-document behavior.

[GitHub Releases](https://github.com/flyingrobots/colorful-language/releases) include the server binaries, the VS Code and Cursor `.vsix`, the Zed source archive and their SHA-256 checksums. The [editor installation guide](../../../editors/README.md) also covers building from source and configuring other LSP clients.

- VS Code and Cursor use the source extension in [`editors/vscode/`](../../../editors/vscode/). The extension enables semantic highlighting for **Plain Text** and **Markdown**, declares Colorful-owned semantic token types, maps them to TextMate scopes for theme fallback, and exposes an **Output -> Colorful Language** channel for LSP startup evidence. Its supported language-client release requires VS Code 1.91 or newer. The exact minimum, VS Code 1.91.0, uses Electron 29.4.0 and Node 20.9.0 according to the [Electron release record](https://releases.electronjs.org/release/v29.4.0). The extension pins the TypeScript-5.9-compatible `@types/node` 20.19.43 declarations and separately compiles the extension source against the minimum host's Node 20.9.0 API surface. Dependency automation cannot move either boundary independently of the reviewed editor-host policy.
- Zed uses the source extension in [`editors/zed/`](../../../editors/zed/). The extension registers `colorful-lsp` for Zed's built-in **Plain Text** and **Markdown** languages. Users must enable Zed semantic tokens (`"semantic_tokens": "full"` is clearest for prose), can set `lsp.colorful-lsp.binary.path` when Zed cannot see the shell `PATH`, and may need `global_lsp_settings.semantic_token_rules` for Colorful's custom open-class token types.
- Neovim, Helix, Emacs, Sublime Text, and Kate use the recipes in [`editors/README.md`](../../../editors/README.md).

The editor gate builds one bundled VSIX and installs it into an isolated VS Code 1.91.0 profile. It checks Plain Text, Markdown, incremental diagnostics, theme fallback and the persisted `colorful/server-not-found` error. On a release tag, the workflow publishes that tested VSIX and verifies its public digest. The gate stages Zed's source with its lockfile and license, then compiles it to Wasm in an isolated directory. The [test plan](test-plan.md) covers manual activation because Zed lacks a headless development extension install command.

The package witness also records an observational `installation-to-first-highlight` duration from immediately before the isolated VSIX install through the first Plain Text diagnostic and semantic-token response. It records the host, hardware, Node/Rust toolchain, VS Code, extension, and server versions. The measurement is diagnostic evidence, not a correctness threshold: host load and editor startup are deliberately excluded from the deterministic merge gate.

To use a source adapter, install the matching server from the repository root.

```bash
cargo install --path crates/colorful-lsp --locked
```

Use the matching release of the server when installing a packaged extension. [Issue #154](https://github.com/flyingrobots/colorful-language/issues/154) records the decision to distribute editor packages and server binaries through GitHub Releases.

## Version compatibility

The Rust workspace, VS Code extension, and Zed extension use one synchronized release version. For an adapter release `0.Y.Z`, the supported `colorful-lsp` range is the stable same-minor line:

```text
>=0.Y.0 <0.(Y+1).0
```

Patch-level server updates are therefore compatible with adapters from the same pre-1.0 minor release. A different minor is treated as potentially breaking. Prerelease adapters and servers are unsupported until the release policy defines their channel and ordering semantics.

The repo-local release profile lists all eight version sources. Pull-request CI, release preparation, and tag publication run `scripts/check-editor-version-policy.mjs`, which fails when a manifest, lockfile, policy rule, or gate command drifts.

`npm --prefix editors/vscode run smoke:package` builds the matching release server, packages and clean-installs the VSIX, exercises the installed extension, stages and builds the Zed source package, and writes a machine-readable witness to `target/editor-smoke/witness.json`. VS Code package tooling and the tested editor version are exact and lockfile-backed.

The locked VS Code tooling graph must remain outside known high- and critical-severity advisory ranges. The deterministic dependency policy rejects every locked `brace-expansion` release below 5.0.9 and every locked `fast-uri` release below 3.1.5, plus every locked `js-yaml` release below 4.3.1, including nested copies. Pull-request CI and release preparation also run the registry-backed `npm audit --audit-level=high` gate so new advisories cannot remain hidden behind an outdated reviewed floor.

A blocking 256-case property corpus checks the coordinate seam beneath every adapter. Each generated finding crosses astral code points, combining marks, zero-width characters, and mixed `LF`/`CRLF`/bare-`CR` input. The CLI's 1-based Unicode-scalar location and the LSP diagnostic's 0-based UTF-16 range must resolve to the selected finding's same source line and start offset; the LSP range end must resolve to that finding's byte-span end. A separate manual `coordinates` fuzz target exercises the same public CLI/LSP entry points without making time-dependent fuzzing part of the merge gate.

## Visual demo

The repository demo renders the same deterministic sentence used by the editor theme-fallback fixture. It is an illustration of the documented semantic-token mapping, not a screenshot of a marketplace installation.

![Colorful semantic-role demo with each word labeled by role](assets/semantic-role-demo.svg)

Text equivalent:

| Word | Semantic role | Meaning without color |
| --- | --- | --- |
| The | `keyword` | Structural function word |
| cat | `noun` | Open-class noun |
| writes | `verb` | Open-class verb |
| careful | `adjective` | Open-class adjective |
| prose | `noun` | Open-class noun |
| quickly | `adverb` | Open-class adverb |

Separate diagnostic example: in the editor-smoke fixture, `really` produces the `weak-word` finding “weak word 'really'.” The visual labels it as a separate fixture so it is not mistaken for a finding over the semantic-role sentence.

The custom-role colors use the same starter values documented for Zed and each meets at least 4.5:1 contrast against the demo surface. Role labels and this table are the primary oracle; color is supplementary.

## Token and theme behavior

Highlighting uses LSP semantic tokens. The default skeleton highlighter uses standard token types that existing themes usually understand for structural roles, plus Colorful-owned token types for deterministic open-class words:

| Colorful role | LSP token type |
| --- | --- |
| Structural keyword | `keyword` |
| Noun | `noun` |
| Verb | `verb` |
| Adjective | `adjective` |
| Adverb | `adverb` |
| Proper noun candidate | `class` |
| Literal number | `number` |
| Quotation mark | `string` |

Only the quotation marks themselves carry the `string` role. In `"the bright fox"`, each word keeps its own classification and highlighting.

The default LSP path uses `ContextualOpenClassAnnotator`, so it emits `noun`, `verb`, `adjective`, and `adverb` for the small deterministic seed table and the supported contextual patterns. Unlisted content words remain unstyled.

Themes that do not style the custom token types distinctly may still need explicit user semantic token rules until Colorful ships a theme package. The VS Code source extension declares fallback scopes for those token types. The Zed source extension README carries the current rule block that maps `noun`, `verb`, `adjective`, and `adverb` onto visible starter colors.

## Hover

In a client that supports `textDocument/hover`, hover over a word or number to see its lexical class. When the surrounding prose supports [quotation roles](../open-class-pos/README.md#quoted-spans), a second line lists them. In `“Signalled” is orange.`, the hover over `Signalled` reads `Verb` followed by `Subject · Mention`. In `“Run!” shouted the guard.`, the hover over `Run` reads `Verb` followed by `Utterance`. Nested quotations contribute labels from the outside in, with each label shown once.

The server advertises `hoverProvider` and returns plain text with the token’s half-open UTF-16 range. Punctuation, quotation marks, whitespace and excluded Markdown regions have no hover. The server returns `null` when the document is closed, exceeds the 5 MiB analysis limit or has no accepted analysis yet.

Hover also returns `null` while the server publishes diagnostics for that document. This keeps a queued edit or close from exposing the previous reading. A newer edit clears the old hover until the new analysis is ready. Older or repeated versions leave the current result intact.

## Boundaries

Editor adapters must not duplicate parser, lexicon, annotator, lint, or IR logic. They should call the language server and let `colorful-lsp` own behavior.

Marketplace publication is an optional discovery-channel slice, not a release prerequisite. Theme packages and editor-specific settings UX are also separate delivery slices. They must not be documented as current behavior until they exist in committed code and have evidence.

See the [test plan](test-plan.md) for the cases that pin this behavior.
