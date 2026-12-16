# colorful-language v0.4.3 — Verification Witness

This witness is append-only release evidence. A step is marked complete only after its command or public oracle has been observed.

## Status

- Target version: `0.4.3`
- Previous public tag: `v0.4.2`
- Release phase: retrospected.
- Release-preparation issue: [#470](https://github.com/flyingrobots/colorful-language/issues/470)
- Release-preparation pull request: [#471](https://github.com/flyingrobots/colorful-language/pull/471)
- Annotated `v0.4.3` tag: available. Tag object `bd1be07b7897226092bae2415225b2ac226720a1` resolves to commit `e19c09f995640ade930c1277911d96efcc0aad78`.

## Pre-publication evidence

| Evidence | Oracle | Result |
| --- | --- | --- |
| Scope reconciliation | `git log --oneline v0.4.2..origin/main` | Reconciled on 2026-12-14 against `main` at `dc16811` (delivering `#458`, `#326`, `#461`, `#462`, `#468`). |
| Version sources | `bash scripts/release-profile-check.sh`; `node scripts/check-editor-version-policy.mjs` | Synchronized all eight version sources in `.continuum/release.yml` to `0.4.3`. |
| Release packet policy | `node --test scripts/check-release-packet.test.mjs`; `node scripts/check-release-packet.mjs` | Pending run on `release/v0.4.3`. |
| Pull-request CI | Required CI and security check rollup | Pending pull-request run. |
| Final preflight | `bash scripts/release-preflight.sh v0.4.3` on clean, aligned `main` | Not run; follows merge to `main`. |
| Release workflow dry run | `gh workflow run release.yml --repo flyingrobots/colorful-language --ref main` | Historical pre-tag row: not run at packet preparation; subsequently succeeded in `49387809795` on `e19c09f` before pushing `v0.4.3`. |

## Publication evidence

Evidence state: completed.

- Tag target commit: e19c09f995640ade930c1277911d96efcc0aad78
- Publish workflow: [run 49389420744](https://github.com/flyingrobots/colorful-language/actions/runs/49389420744) (`success` across `Validate release admission`, all three `Native binaries` jobs, and `Build and publish release`).
- GitHub Release: [v0.4.3](https://github.com/flyingrobots/colorful-language/releases/tag/v0.4.3) (13 assets: three native archives + `.sha256`, VSIX + `.sha256`, Zed source archive + `.sha256`, `colorful.rb`, and two CycloneDX SBOMs).
- crates.io: all eight crates (`colorful-core`, `colorful-lexicon`, `colorful-parse`, `colorful-ir`, `colorful-lint`, `colorful-projection`, `colorful-lsp`, `colorful-cli`) published at `0.4.3` inside `Publish to
  crates.io` (`49389420744`).

## Public verification

Evidence state: completed.

Verification result: passed on 2026-12-16. Rollback result: passed on 2026-12-16.

The checks below used isolated profiles and install directories on an existing Mac. A clean OS installation and public Homebrew and registry channels remain unverified.

| Release asset | Verified SHA-256 |
| --- | --- |
| [Apple Silicon](https://github.com/flyingrobots/colorful-language/releases/download/v0.4.3/colorful-language-v0.4.3-aarch64-apple-darwin.tar.gz) | `2d2e512be03582c1e95b76aeff7ab1ed4fd8c06d450598d332953bacb44560f9` |
| [Linux x86-64](https://github.com/flyingrobots/colorful-language/releases/download/v0.4.3/colorful-language-v0.4.3-x86_64-unknown-linux-gnu.tar.gz) | `ad9edd36e8859f82ae1932675824cadf9490ad528e24c3df2be0fbda29d505fd` |
| [Windows x86-64](https://github.com/flyingrobots/colorful-language/releases/download/v0.4.3/colorful-language-v0.4.3-x86_64-pc-windows-msvc.tar.gz) | `7f79c5ff04c00688427048b006843c11fe20ea57571111c68fb33da01fa5bcbe` |
| [VSIX](https://github.com/flyingrobots/colorful-language/releases/download/v0.4.3/colorful-language-0.4.3.vsix) | `37484baf9b2b3b35a312ce96ce2aeb7511abf8e3cc95bbea1520d739d7ff79ad` |
| [Zed source](https://github.com/flyingrobots/colorful-language/releases/download/v0.4.3/colorful-language-v0.4.3-zed-source.tar.gz) | `d26bd890bc7f8074b7eba2dc1fff9089b5cd6a6b24f2fabcf56de57eb6c9cf26` |

_Table 2. Checksummed assets from the public v0.4.3 release._

- `shasum -a 256 -c` matched all five published sidecars for the Apple Silicon, Linux x86-64 and Windows x86-64 archives, the VSIX and the Zed source archive. `gh attestation verify` confirmed all five, `colorful.rb` and both SBOMs against `refs/tags/v0.4.3` at `e19c09f995640ade930c1277911d96efcc0aad78`.
- `colorful-language-v0.4.3-colorful-sbom.cdx.json` and `colorful-language-v0.4.3-colorful-lsp-sbom.cdx.json` each parsed as CycloneDX JSON with a nonempty component list. Both attestations passed. `ruby -c colorful.rb` passed. The published formula declares MIT in error. The repository license is Apache-2.0. No public tap was tested.
- `cargo info` resolved every crate listed above at `0.4.3`. A locked, version-pinned `cargo install` into an empty prefix produced `colorful 0.4.3`. The CLI returned 173 tokens and zero diagnostics for `crates/colorful-cli/fixtures/editor-smoke-prose.txt` with `diagnose --json`.
- On macOS 26.6 arm64, the Apple Silicon archive (`2d2e512be03582c1e95b76aeff7ab1ed4fd8c06d450598d332953bacb44560f9`) reported CLI and LSP `0.4.3` through `--version` and `initialize` respectively. Linux and Windows execution remains unobserved. The host had an Apple M5, 10 logical CPUs, 16 GiB RAM, Node 22.23.1 and Rust 1.97.1.
- The GitHub Release VSIX verifier matched SHA-256 `37484baf9b2b3b35a312ce96ce2aeb7511abf8e3cc95bbea1520d739d7ff79ad`. In a fresh VS Code 1.91.0 profile, extension and server `0.4.3` passed Plain Text and Markdown diagnostics, semantic tokens, incremental edits, shutdown and missing-server checks. Installation-to-first-highlight took 4.470 seconds from local VSIX installation to the first Plain Text diagnostic and token response. The timing excludes the download.
- After uninstalling the VSIX, the same profile loaded the v0.4.2 Apple Silicon server (archive SHA-256 `e46ac69011e7c8f08384a94ccbba1b666c525bc9707c91362af3ceee75198d22`) and the verified release VSIX (`0f8877d88708a272be10730e26e36c30c0ee60c04c645902a94e2be5b040e49e`). The CLI, server and extension reported `0.4.2`. Highlighting returned in 3.398 seconds. Both document checks and the final uninstall passed.
- The Zed source archive contained `LICENSE`, `README.md`, `Cargo.toml`, `Cargo.lock`, `extension.toml` and `src/lib.rs`. An isolated `cargo build --release --locked --target wasm32-wasip1` produced the extension Wasm. These checks cover the source archive only. No editor registry or live Zed profile was used.

## Retrospective

Evidence state: completed.

Retrospective status: completed on 2026-12-16.

- Planned versus actual: The eight crates, three native archives, editor artifacts, formula and SBOMs shipped. The playground later moved ahead of this tag as changes landed on `main`. The VSIX and Zed source remained direct downloads.
- Fallout: The public formula still names MIT. [Issue #495](https://github.com/flyingrobots/colorful-language/issues/495) corrects future generation. [Issue #494](https://github.com/flyingrobots/colorful-language/issues/494) ties the next site deployment to a verified release. Keep the current site live until that release.
- Repeatable wins: Match attestations to the tag commit, test the local VSIX with an empty profile and reinstall the previous pair in that profile. A short profile path avoids the macOS socket limit that interrupted an initial test launch.
- Next recommendation: Rehearse the candidate on each native runner and verify the deployed build manifest against the release after publication. Keep public tap and editor registry claims separate until those channels resolve.
