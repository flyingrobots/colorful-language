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
- Release phase: published.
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

Evidence state: unavailable.

Public verification is not available. After publication, record clean-machine
CLI/LSP installation, `--version` and LSP transcript, VSIX installation and
first-highlight timing, Zed source archive verification, checksum/attestation
verification, and one bounded patch-forward rehearsal.

## Retrospective

Evidence state: unavailable.

The release retrospective is pending and therefore not available.
