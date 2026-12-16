<div align="center">
  <img alt="Colorful Language" src="https://github.com/user-attachments/assets/94c48976-9b6d-49fa-a634-7aab2d302592" />
    <h3><strong><i>“Easier said than done.”</i></strong></h3>
<h3><code>IDE-grade syntax highlighting for English prose.</code></h3>
<p><strong><a href="https://flyingrobots.github.io/colorful-language/">Try it now, in your browser!</a></strong></p>
</div>

_Open a `.txt`, essay draft, novel chapter, or design doc and watch the grammar light up, just like your editor does for code. Function words become **keywords**, proper nouns pop as **types**, quotation marks glow as **strings** while the words inside keep their own roles, and the skeleton of every sentence becomes visible._

## Why?

Programmers get rich feedback from their editors because code has visible structure. Prose usually gets spellcheck, grammar guesses, or a wall of plain text. That leaves the structure of a sentence — the little words that carry logic, emphasis, negation, scope, and rhythm — harder to see than it should be.

Colorful makes English visible as a local, deterministic syntax surface. No cloud, no opaque model: every token's classification comes from an inspectable, local pipeline — a [lexicon](docs/topics/lexicon/) of closed-class words plus the deterministic [classification rules](docs/topics/coloring/) layered on top (a proper-noun heuristic, contextual disambiguation for a small ambiguous set) — and the separate [lint rules](docs/topics/linting/) that flag prose issues from that already-classified stream are equally local and inspectable. Nothing here is a black box. It shows the shape of prose the way a code highlighter shows the shape of a program. The same parser, tree, classification model, and analyzer ports underlie CLI highlighting, lint warnings, and LSP diagnostics. `colorful-projection` turns that shared analysis into the separate `colorful.syntax/v1` wire contract for external consumers.

That is the current contract. Future phases are tracked in the [roadmap](ROADMAP.md), not promised by this README.

## Requirements

Rust 1.97.1 is the reviewed compiler for repository and release evidence. The checked-in `rust-toolchain.toml` selects it automatically in a source checkout. Published crates intentionally do not declare a minimum supported Rust version (MSRV): 1.97.1 is the reproducibility oracle, not a claimed lower compatibility bound, and older compilers are unverified.

Contributors running JavaScript evidence or building the VS Code adapter use Node 22.23.1 and TypeScript 5.9.3. Version managers can read `.node-version`; `npm ci` at the repository root and in `editors/vscode/` reproduces the two locked dependency graphs. See the [evidence-toolchain workflow](docs/workflows/evidence-toolchains/) for version ownership and forward-compatibility policy.

## Try it now (30 seconds)

**[Try it now, in your browser!](https://flyingrobots.github.io/colorful-language/)** — analysis runs locally via WebAssembly after the page loads.

```bash
# Install the CLI
cargo install colorful-cli

# Color a file (or pipe stdin)
colorful my-essay.txt
cat README.md | colorful

# Lint it for weak words, run-ons, and passives (exits non-zero on findings)
colorful lint my-essay.txt

# Inspect the exact token roles and editor projections
colorful diagnose --json my-essay.txt | python3 -m json.tool
```

Or just:

```bash
colorful --help
colorful --version
```

It works on any valid UTF-8 text file and respects `NO_COLOR`. A file with invalid UTF-8 bytes is rejected with a clear error, not silently mangled — see [`docs/topics/coloring/`](docs/topics/coloring/) for the exact contract. Use `colorful diagnose --json` when comparing terminal, Zed, jedit, or another editor against the classes Colorful actually produced for format-neutral or Plain Text input. The current diagnostic report and canonical IR deliberately remain whole-source projections; `.md`/`.markdown` region selection applies to file coloring, linting, and LSP analysis.

For a compact, screenshot-ready view of the complete built-in palette, run the full-spectrum demo:

```bash
colorful crates/colorful-cli/fixtures/colorful-demo.txt
```

Every word in that five-line scene is styled. It uses every seed noun, verb, adjective, and adverb exactly once, emits all eight LSP semantic-token types, and produces no built-in lint findings.

For exhaustive conformance, run the canonical language showcase through the terminal, diagnostic, IR, and lint surfaces:

```bash
colorful crates/colorful-cli/fixtures/language-showcase.txt
colorful diagnose --json crates/colorful-cli/fixtures/language-showcase.txt \
  | python3 -m json.tool
colorful ir crates/colorful-cli/fixtures/language-showcase.txt \
  | python3 -m json.tool
colorful lint crates/colorful-cli/fixtures/language-showcase.txt
```

The showcase covers every current presentation role and LSP token type, the supported contextual decisions for `book`, `record`, `lead`, and `fast`, quoted prose, deliberate non-findings, and all four built-in lint rules. The final command intentionally prints four findings and exits `1`; specialized Unicode, invalid-UTF-8, Markdown-region, editor-lifecycle, external-analyzer, and performance fixtures remain their own conformance authorities.

<div align="center"><img width="739" height="817" alt="A terminal running `cat README.md | colorful`: this file's own prose rendered with function words in bold magenta, proper nouns and acronyms in bold yellow, quotation marks in green, numbers in cyan, punctuation in dim gray, and unlisted content words left in the default color." src="https://github.com/user-attachments/assets/ed433423-aa53-4da1-98fc-148b26213fa1" /></div>

The screenshot above pipes this README through `colorful` itself. The visible token-role mapping (see [`docs/topics/coloring/`](docs/topics/coloring/) for the exact contract):

| What's highlighted | Example | Terminal color |
| --- | --- | --- |
| Closed-class function words | `and`, `for`, `the`, `is`, `with` | bold magenta |
| Proper nouns and capitalized acronyms | `English`, `NLP`, `CLI`, `LSP` | bold yellow |
| Quotation marks | `"`, `"` | green (enclosed words keep their own styling) |
| Numbers | `0.1.0` | cyan |
| Punctuation | `,`, `.`, `:` | dim gray |
| Everything else (unlisted content words) | — | default terminal color |

---

## Editor Support (LSP)

The **Language Server** (`colorful-lsp`) provides live grammatical highlighting — and live lint diagnostics — in any LSP editor:

- **VS Code** / **Cursor** — packaged `.vsix` on each [GitHub Release](https://github.com/flyingrobots/colorful-language/releases) starting with `v0.4.2` (source in [`editors/vscode/`](editors/vscode/))
- **Zed** — packaged source archive on each [GitHub Release](https://github.com/flyingrobots/colorful-language/releases) starting with `v0.4.2` (source in [`editors/zed/`](editors/zed/))
- **Neovim**, **Helix**, **Emacs**, **Sublime**, **Kate** — copy-paste config recipes in [`editors/README.md`](editors/README.md)

The [installer](#installation) sets up `colorful` and `colorful-lsp`. It can install the VS Code or Cursor extension, save a package for manual installation, stage Zed source or print configuration. Follow the [editor setup instructions](editors/README.md) for the remaining steps. See the [editor integration reference](docs/topics/editor-integrations/) for timing, a text-equivalent visual demo and theme caveats.

---

## Use with jedit and graft

jedit receives prose structure through Graft. Graft discovers Colorful by finding a `colorful` CLI on `PATH`, checking that `colorful --version` reports version `0.3.0` or newer, and then projecting `.txt` buffers through `colorful ir -`. The floor is `0.3.0`, not `0.2.1`: the `--version` flag itself did not exist until after the `v0.2.1` tag, so a version-probing discovery mechanism cannot detect `v0.2.1` as compatible in the first place. See [`docs/topics/downstream-consumers/`](docs/topics/downstream-consumers/) for the executable compatibility matrix that proves this.

For source-checkout development, install the local CLI into a stable user directory:

```bash
scripts/install-local.sh
export PATH="$HOME/.colorful-language/bin:$PATH"
colorful --version
```

Re-run `scripts/install-local.sh` after pulling new Colorful commits. The script uses `cargo install --force`, so install and upgrade are the same operation.

Then launch jedit with that `PATH`:

```bash
cd ~/git/jim/jedit
PATH="$HOME/.colorful-language/bin:$PATH" npm run dev
```

Open a `.txt` file in jedit. When Graft can find the CLI, the buffer is projected from the same `colorful.syntax/v1` IR that `colorful ir` prints at the terminal. See [`docs/topics/downstream-consumers/`](docs/topics/downstream-consumers/) for the consumer boundary.

---

## What it does (v0 = "English lights up")

- **Closed-class words** (the, of, and, is, not, etc.) → highlighted like keywords
- **Seed open-class words** → representative nouns, verbs, adjectives, and adverbs get distinct roles
- **Contextual open-class words** → supported ambiguous words such as `book` and `fast` disambiguate from local sentence context
- **Proper nouns** (mid-sentence capitalized words) → highlighted
- **Numbers** → highlighted
- **Quotation marks** → highlighted as strings; the words they enclose keep their own roles
- **Sentence structure** made visible
- Unlisted content words stay clean (skeleton mode; no color overload)

No cloud. No ML. 100% local. Measured, release-mode CLI and LSP latency — hardware, corpus, toolchain, and date — lives in [`docs/topics/coloring/`](docs/topics/coloring/), not a marketing adjective.

---

## Lint your prose (Goalpost 1)

`colorful lint` turns the same parse into a writing linter that flags what a shallow read can already see:

- **Weak / filler words** — `very`, `really`, `just`, `actually`, …
- **Run-on sentences** — past a word-count threshold
- **Length outliers** — sentences far longer than the document's average
- **Passive-voice candidates** — `was reviewed`, `was carefully cleaned`, …

Run:

```bash
colorful lint draft.txt
```

Representative output:

```text
draft.txt:3:12: warning [run-on]: sentence runs to 47 words
draft.txt:5:1: info [weak-word]: weak word 'really'
```

It exits non-zero when it finds anything, so you can drop it straight into a CI gate. The same findings show up live as editor diagnostics through `colorful-lsp`.

---

## Why this actually works

Most "parse English" projects go straight to heavy NLP. We took a smarter shortcut:

English has a small, finite set of **closed-class words** (function words) that act exactly like programming keywords. By focusing on those, a small deterministic open-class seed table, local contextual disambiguation, and a light proper-noun heuristic, we get something _immediately useful_ without the complexity.

It's deterministic, auditable, and built to grow.

---

## Architecture (for the curious)

Built as a **Rust hexagon** (ports & adapters). `colorful-core` defines four pure, I/O-free ports:

- `Parser` — text to a structural tree (sentences, words, punctuation spans).
- `Lexicon` — a single word, in isolation, to a part-of-speech class.
- `Annotator` — a parsed tree to a classified token stream, with context.
- `Analyzer` — source, tree, and tokens to prose findings (the linter's port).

The CLI and LSP are adapters: both reuse the same `Parser`/`Lexicon`/ `Annotator`/`Analyzer` implementations directly — they do not consume the serialized `colorful.syntax/v1` IR. Building that IR (for graft, jedit, or any external consumer) is a separate concern, `colorful-projection`'s job, layered on top of the same ports rather than replacing them.

See [`docs/design/`](docs/design/) for the original ports-and-adapters decision record, [`docs/topics/linting/`](docs/topics/linting/) for the `Analyzer` port and its rule pack, and [`docs/topics/ir/architecture.md`](docs/topics/ir/architecture.md) for the IR producer/consumer boundary.

---

## Project Status

**[Latest published release](https://github.com/flyingrobots/colorful-language/releases/latest)** · [Live playground build](https://flyingrobots.github.io/colorful-language/build.json)

Colorful ships deterministic open-class noun/verb/adjective/adverb roles through the CLI, IR, LSP, and editor adapters. The [v0.5.0 preparation record](docs/goalposts/v0.5.0/verification.md) tracks the candidate. See the [v0.4.3 witness](docs/goalposts/v0.4.3/verification.md) for a tested installation and rollback. The 0.4 line adds the IR hardening pass (producer `PassIdentity`, the `colorful-projection` crate, and structured, path-aware `ValidationError`s) together with an attested CycloneDX bill of materials for every tagged release. The breaking API changes it carries are recorded under **0.4.0** in the changelog. Both `v0.4.0` (`bc17f09`) and `v0.4.1` (`3cd2772`) were tagged and never published; `v0.4.2` is the first published release of the 0.4 line. See the [v0.4.2 verification witness](docs/goalposts/v0.4.2/verification.md) for the publication record.

See the [Releases](https://github.com/flyingrobots/colorful-language/releases) page for downloads, the [CHANGELOG](CHANGELOG.md) for the ledger, and the full [ROADMAP.md](ROADMAP.md) for the preserved moonshot phases and the product maturity runway that orders current work.

---

## Installation

The interactive installer writes `colorful` and `colorful-lsp` to `~/.local/bin` by default, replacing earlier versions there. Choose a different directory with `--bin-dir` to keep an existing installation. Run it from the repository root after reviewing [the installer](scripts/install.sh).

The script defaults to the version in its source, which can be ahead of the public downloads. Both examples read the [latest published release](https://github.com/flyingrobots/colorful-language/releases/latest) from GitHub and pass its tag to the installer. To select a specific version, replace `"${release_url##*/}"` with a published tag such as `v0.4.3`.

```bash
release_url=$(curl -fsSIL -o /dev/null -w '%{url_effective}' \
  https://github.com/flyingrobots/colorful-language/releases/latest) &&
  bash scripts/install.sh --version "${release_url##*/}"
```

_Listing 1. Select one or more targets in the wizard or one target in the numbered menu._

For a standalone copy, save the [installer from main](https://raw.githubusercontent.com/flyingrobots/colorful-language/main/scripts/install.sh) as `install.sh` in an empty directory and review it before running the next command. To skip the menu, use `--editor` with `cli`, `vscode`, `cursor`, `zed`, `neovim`, `helix`, `emacs`, `sublime` or `kate`.

```bash
release_url=$(curl -fsSIL -o /dev/null -w '%{url_effective}' \
  https://github.com/flyingrobots/colorful-language/releases/latest) &&
  bash install.sh --editor vscode --version "${release_url##*/}"
```

_Listing 2. The standalone installer uses `code` to install the VSIX or saves it for manual installation._

Each release download needs a matching SHA-256 checksum. After setup, check `colorful --version` and finish any [manual editor steps](editors/README.md).

**Cargo (crates.io):**

```bash
cargo install colorful-cli colorful-lsp
```

**Prebuilt binaries & editor packages:** each [GitHub Release](https://github.com/flyingrobots/colorful-language/releases) from `v0.4.2` onward includes checksummed, provenance-attested archives for `colorful` and `colorful-lsp` (`aarch64-apple-darwin`, `x86_64-pc-windows-msvc`, `x86_64-unknown-linux-gnu`), the VS Code / Cursor `.vsix`, the Zed source archive, and a `colorful.rb` Homebrew formula asset (no public Homebrew tap exists yet).

**From git** (latest `main`):

```bash
cargo install --git https://github.com/flyingrobots/colorful-language.git colorful-cli
cargo install --git https://github.com/flyingrobots/colorful-language.git colorful-lsp
```

**From a local checkout** (best for Graft or jedit development):

```bash
scripts/install-local.sh
export PATH="$HOME/.colorful-language/bin:$PATH"
```

See [`docs/topics/distribution/`](docs/topics/distribution/) for install-path boundaries and packaging evidence.

---

## Contributing

This project has high documentation and testing standards. See [`CONTRIBUTING.md`](CONTRIBUTING.md).

The **prose linter** and deterministic **open-class POS** path have landed on `main`. The active contribution priorities are boundary integrity, LSP freshness and capacity, executable public-contract evidence, and editor distribution. The deeper controlled-English, provenance, Edict, and Ouroboros phases remain in the roadmap; new surface area there follows the roadmap's evidence gate rather than outrunning the current product.

For the full documentation corpus — every topic's current behavior and test plan, design records, and release packets — start at the [documentation spine](docs/README.md). Contributor-facing repository operations, including the release process, are indexed in [`docs/workflows/`](docs/workflows/README.md).

---

## License

[Apache License 2.0](LICENSE)

---

<div align="center"><h4>Made by <a href="https://github.com/flyingrobots">FLYING ROBOTS</a></h4></div>
