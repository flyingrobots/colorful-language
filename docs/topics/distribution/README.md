# Distribution

Distribution covers how users and downstream tools get the `colorful` CLI and the `colorful-lsp` language server.

## Current install paths

Install both tools from crates.io.

```bash
cargo install colorful-cli
cargo install colorful-lsp
```

_Listing 1. Cargo installs the two published packages._

For the latest code from `main`, install from Git.

```bash
cargo install --git https://github.com/flyingrobots/colorful-language.git colorful-cli
cargo install --git https://github.com/flyingrobots/colorful-language.git colorful-lsp
```

_Listing 2. These commands build the current development versions._

## Prebuilt downloads

The [v0.4.3 release](https://github.com/flyingrobots/colorful-language/releases/tag/v0.4.3) includes an archive for each platform below. Each archive contains both executables, the license, notices, README and changelog. Download the matching `.tar.gz` and its `.sha256` file into an empty directory.

| Platform | Archive |
| --- | --- |
| Linux x86-64 | `colorful-language-v0.4.3-x86_64-unknown-linux-gnu.tar.gz` |
| macOS on Apple Silicon | `colorful-language-v0.4.3-aarch64-apple-darwin.tar.gz` |
| Windows x86-64 | `colorful-language-v0.4.3-x86_64-pc-windows-msvc.tar.gz` |

_Table 1. Each native archive pairs the CLI and language server from the same build._

From that directory, verify the checksum and GitHub attestation before extracting the archive. This example uses Bash, `shasum` and the GitHub CLI on Linux x86-64. On Apple Silicon, substitute the macOS archive name.

```bash
archive=colorful-language-v0.4.3-x86_64-unknown-linux-gnu.tar.gz
shasum -a 256 -c "$archive.sha256" &&
  gh attestation verify "$archive" --repo flyingrobots/colorful-language --source-ref refs/tags/v0.4.3
```

_Listing 3. Both checks must succeed for the selected release archive._

Stop if either check fails. Extract into a fresh directory and put the directory containing both executables on your `PATH`. Run `colorful --version` and check for `0.4.3`. A language server client can verify the same version in the `initialize` response at `serverInfo.version`. The [publication record](../../goalposts/v0.4.3/verification.md) lists the release artifacts, including a CycloneDX software bill of materials for each binary.

## Homebrew formula

The release includes the [Homebrew formula](https://github.com/flyingrobots/colorful-language/releases/download/v0.4.3/colorful.rb), `colorful.rb`. The [release profile](../../../.continuum/release.yml) declares no public tap. Use the native archives or Cargo for installation.

The formula selects the checksummed Linux x86-64 or Apple Silicon archive and installs only `colorful` and `colorful-lsp`. The published v0.4.3 formula incorrectly says `MIT`. Both archives contain the [Apache-2.0 license](../../../LICENSE) declared by the [workspace](../../../Cargo.toml). The [generator](../../../scripts/generate-homebrew-formula.mjs) now emits `Apache-2.0` and leaves the published asset unchanged.

The formula leaves extensions and settings untouched. Choose an [editor integration](../../../editors/README.md) separately.

## Source checkout

For development with Graft or jedit, use a stable user directory for the local CLI.

```bash
scripts/install-local.sh
export PATH="$HOME/.colorful-language/bin:$PATH"
```

_Listing 4. Only the local CLI goes into this prefix._

`scripts/install-local.sh` installs `colorful` under `$COLORFUL_HOME/bin/colorful`; when `COLORFUL_HOME` is unset, the default is `$HOME/.colorful-language`.

## Editor setup

Before replacing either binary from a native archive, the installer checks that both members are nonempty regular files. It then compares each installed executable with its extracted source. If the copies differ, setup fails without recording the pair. Retry the installation before using the affected binaries.

The installer records the version and SHA-256 hashes of both installed binaries in `.colorful-version` when a verifier is available. It reuses a pair only if both files remain nonempty and executable and the record matches. A changed file or a version-only record triggers reinstallation. The wizard colors its own messages without running either binary. For a directory or symbolic link at a binary destination, choose a different `--bin-dir`.

When you run `bash scripts/install.sh`, the installer follows GitHub’s [latest release](https://github.com/flyingrobots/colorful-language/releases/latest) link once. It accepts a stable `vX.Y.Z` tag from that repository. It uses that version for the CLI, server and every selected editor. A saved copy checks again on its next run.

Run `bash scripts/install.sh --print-version` to see the selected version without installing anything. To repeat a specific installation, pass `--version v0.4.3` or set `COLORFUL_VERSION=0.4.3`. The flag takes precedence. Either pin skips discovery.

`COLORFUL_REPO` selects the GitHub repository. `COLORFUL_BASE_URL` overrides the asset directory only. Pin a version when using an offline mirror. Without a mirror, the interactive installer can download a missing wizard or its dependencies. With a mirror, it uses only local wizard files. If wizard setup fails in either mode, the installer displays the numbered menu. If discovery fails or returns an unexpected tag, the installer stops before changing the destination. Retry when GitHub is reachable or supply a known release version.

The [interactive installer](../../../scripts/install.sh) installs or reuses `colorful` and `colorful-lsp`. It checks each native archive, VSIX and Zed source archive against its release `.sha256` file before using it. The checksum must match the downloaded bytes and the exact filename. Missing checksums, failed verification and editor command failures stop setup with a nonzero exit status.

VS Code and Cursor report an installed extension only after their editor command succeeds. If the command is absent the installer saves the VSIX for manual installation. Zed receives staged source. Other editor targets print configuration. Follow the [editor instructions](../../../editors/README.md) to finish those steps. The [installer test plan](test-plan.md#editor-installer-outcomes) records the offline checks.

## Package boundaries

The workspace publishes eight crates in lock-step:

- `colorful-core`
- `colorful-lexicon`
- `colorful-parse`
- `colorful-ir`
- `colorful-lint`
- `colorful-projection`
- `colorful-cli`
- `colorful-lsp`

`colorful-cli` provides the `colorful` command. `colorful-lsp` provides the language server. Library crates are internal building blocks but still publish as ordinary crates.io packages.

## Experimental WASM playground

The `playground/` workspace builds a static Vite + Vue + TypeScript application that runs `colorful-wasm` (`colorful.ir()`) locally inside a Web Worker with `base: '/colorful-language/'` for static hosting. Build the WASM module and static bundle from a clean checkout:

```bash
rustup target add wasm32-unknown-unknown
cargo build --locked --release -p colorful-wasm --target wasm32-unknown-unknown
npm --prefix playground ci
npm --prefix playground run build
```

The [public playground](https://flyingrobots.github.io/colorful-language/) follows stable GitHub Releases. Check the [build manifest](https://flyingrobots.github.io/colorful-language/build.json) for the deployed commit. Deployments from a release also record the tag and version. Changes on `main` can appear locally before they reach the public site.

In builds with **Install & About**, the dialog uses the loaded engine's version for the installer command, Cargo packages and release link. The [v0.4.3 playground](https://github.com/flyingrobots/colorful-language/blob/v0.4.3/playground/src/App.vue) predates that dialog. If you see only the version badge, use [GitHub Releases](https://github.com/flyingrobots/colorful-language/releases) to find matching downloads.

Run `npm --prefix playground run test:browser` against the build with Chrome or Chromium installed. See `crates/colorful-wasm/examples/browser/index.html` for the minimal zero-build integration example and the [release runbook](../../RELEASING.md#playground-deployment) for deployment checks and recovery.

## Known gaps

Public Homebrew installation, upgrade and rollback remain unverified. [Issue #37](https://github.com/flyingrobots/colorful-language/issues/37) tracks the channel and the [operator checks](../../RELEASING.md#homebrew-install-verification) describe the evidence required.

See the [test plan](test-plan.md) for the cases that pin this behavior.
