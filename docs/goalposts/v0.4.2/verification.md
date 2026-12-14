# colorful-language v0.4.2 — Verification Witness

This witness is append-only release evidence. A step is marked complete only
after its command or public oracle has been observed.

## Status

- Target version: `0.4.2`
- Previous public tag: `v0.4.1`
- Previous tag status: `v0.4.1` was tagged at
  `3cd27722cf63e2abc8843f977124859ac682f59a` and never published (its publish
  run
  [45793654064](https://github.com/flyingrobots/colorful-language/actions/runs/45793654064)
  failed during `cargo publish -p colorful-core --locked` because
  `crates/colorful-core/sbom.json` was left untracked), and `v0.4.0` was
  likewise tagged and never published; the last published release is `v0.3.0`.
  The `v0.4.1` witness is at the terminal `abandoned` phase with `v0.4.2`
  named as its forward version
  ([v0.4.1 witness](../v0.4.1/verification.md)).
- Release phase: retrospected.
- Release-preparation issue:
  [#455](https://github.com/flyingrobots/colorful-language/issues/455)
- Release tracker:
  [#457](https://github.com/flyingrobots/colorful-language/issues/457) (`#283`
  closed as superseded).
- Annotated `v0.4.2` tag: available. Tag object
  `0c895db780a20ff24c6973795197e89e1aff7f28` resolves to commit
  `40362470d1802e0643fcdb6217fd21f3e07b8b5a`.

## Pre-publication evidence

| Evidence | Oracle | Result |
| --- | --- | --- |
| Scope reconciliation | `git log --first-parent v0.4.1..origin/main`; `git diff --stat v0.4.1 origin/main`; open issue and PR inventory; `CHANGELOG.md` ledger | Reconciled on 2026-12-13 against `main` at `c34cc9b` (10 first-parent commits since `v0.4.1`, merging PRs #445, #448, #446, #396, #449, #354, #398, #451, #452, #454; no changes under `crates/`, `contracts/`, or `consumers/`; 1 open PR #325). |
| Version sources | `bash scripts/release-profile-check.sh`; `node scripts/check-editor-version-policy.mjs` | Synchronized all eight version sources in `.continuum/release.yml` to `0.4.2`; `check-editor-version-policy` passed at `0.4.2` (`colorful-lsp >=0.4.0 <0.5.0`). |
| Release packet policy | `node --test scripts/check-release-packet.test.mjs`; `node scripts/check-release-packet.mjs` | Pending run on `release/v0.4.2`. |
| Pull-request CI | Required CI and security check rollup | Pending pull-request run. |
| Final preflight | `bash scripts/release-preflight.sh v0.4.2` on clean, aligned `main` | Not run; owner action after merge. |
| Release workflow dry run | `gh workflow run release.yml --repo flyingrobots/colorful-language --ref main` | Not run; follows final preflight and precedes the tag. |

## Publication evidence

Evidence state: completed.

- Tag target commit: 40362470d1802e0643fcdb6217fd21f3e07b8b5a
- Publish workflow:
  [run 49232959625](https://github.com/flyingrobots/colorful-language/actions/runs/49232959625)
  (`success` across `Validate release admission`, all three `Native binaries`
  jobs, and `Build and publish release`).
- GitHub Release:
  [v0.4.2](https://github.com/flyingrobots/colorful-language/releases/tag/v0.4.2)
  (13 assets: three native archives + `.sha256`, VSIX + `.sha256`, Zed source
  archive + `.sha256`, `colorful.rb`, and two CycloneDX SBOMs).
- crates.io: all eight crates (`colorful-core`, `colorful-lexicon`,
  `colorful-parse`, `colorful-ir`, `colorful-lint`, `colorful-projection`,
  `colorful-lsp`, `colorful-cli`) published at `0.4.2` inside `Publish to
  crates.io` (`49232959625`).

## Public verification

Evidence state: completed.

Verification result: passed on 2026-12-14.
Patch-forward result: passed on 2026-12-14.

- **crates.io:** `cargo info --quiet "<crate>@0.4.2" --registry crates-io`
  resolved all eight crates (`colorful-core`, `colorful-lexicon`,
  `colorful-parse`, `colorful-ir`, `colorful-lint`, `colorful-projection`,
  `colorful-lsp`, `colorful-cli`) on 2026-12-14.
- **Checksums (`shasum -a 256 -c`):** passed on 2026-12-14 for all three
  native archives (`colorful-language-v0.4.2-aarch64-apple-darwin.tar.gz`,
  `colorful-language-v0.4.2-x86_64-unknown-linux-gnu.tar.gz`, and
  `colorful-language-v0.4.2-x86_64-pc-windows-msvc.tar.gz`),
  `colorful-language-0.4.2.vsix`, and
  `colorful-language-v0.4.2-zed-source.tar.gz`.
- **GitHub/Sigstore attestations (`gh attestation verify`):** passed on
  2026-12-14 for all three native archives
  (`aarch64-apple-darwin`, `x86_64-unknown-linux-gnu`,
  `x86_64-pc-windows-msvc`), `colorful-language-0.4.2.vsix`
  (`sha256:0f8877d88708a272be10730e26e36c30c0ee60c04c645902a94e2be5b040e49e`),
  and `colorful-language-v0.4.2-zed-source.tar.gz`
  (`sha256:2f8993ef7d90e59c375fe20c8c7a35753fee09bc78da9e22c2894c1998b3dae3`),
  all signed by `.github/workflows/release.yml@refs/tags/v0.4.2`.
- **VSIX and Zed archive inventory:** `unzip -l colorful-language-0.4.2.vsix`
  confirmed the 6 expected files (`extension/dist/extension.js`,
  `extension/package.json`, `extension/LICENSE.txt`, `extension/readme.md`,
  `extension.vsixmanifest`, `[Content_Types].xml`; `1004443` bytes) and
  `Verify GitHub Release VSIX` passed in `49232959625` (`code` CLI is not
  installed on this macOS host). `tar -tzf
  colorful-language-v0.4.2-zed-source.tar.gz` confirmed
  `zed-source/{LICENSE,Cargo.lock,src/lib.rs,README.md,Cargo.toml,extension.toml}`
  (isolated `wasm32-wasip1` Zed build ran in CI `Editor integrations`).
- **Clean-machine CLI install (`scripts/install.sh`):** downloaded
  `colorful-language-v0.4.2-aarch64-apple-darwin.tar.gz` into a fresh
  temporary directory on macOS Apple Silicon, ran `colorful --version`
  (`colorful 0.4.2`), and verified `colorful --no-color` output (Linux and
  Windows native binary execution were not run on this macOS host).
- **Patch-forward:** `v0.4.0` (`bc17f09`) and `v0.4.1` (`3cd2772`) were
  patched forward cleanly via `v0.4.2` (`4036247`), proved by the green dry
  run (`49199621253`) and tag publication (`49232959625`).

## Retrospective

Evidence state: completed.

Retrospective status: completed.

- Planned versus actual: all eight crates, three native archives, VSIX, Zed
  source archive, `colorful.rb` formula, and two CycloneDX SBOMs published on
  GitHub Release `v0.4.2` and crates.io (`49232959625`), delivering the `0.4`
  line to users; optional Homebrew tap (`#37`) and external registry/marketplace
  listings (`#154`) remain deferred.
- Fallout: initial `v0.4.2` tag run failed at `Publish to crates.io` with
  `403 Forbidden` due to an expired `CARGO_REGISTRY_TOKEN` secret; rotating the
  token and rerunning failed jobs (`49232959625`) succeeded without touching
  the tag. The release notes were also updated to prepend Quick Install steps,
  and `scripts/install.sh` was added for single-entry editor/CLI setup.
- Repeatable wins: `release.yml` dry run (`49199621253`) and the `rm -f
  crates/*/sbom.json` fix (`#447`) caught and prevented tree-dirtiness before
  publication, and `gh attestation verify` confirmed provenance on all checked
  public assets.
- Next recommendation: rebase and finish the WebAssembly `colorful ir` spike
  (`PR #325` / `#442`) and run M4 user-value discovery (`#155`, `#158`) before
  resuming Phase 5.
