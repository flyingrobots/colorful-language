# colorful-language v0.4.3 — Verification Witness

This witness is append-only release evidence. A step is marked complete only
after its command or public oracle has been observed.

## Status

- Target version: `0.4.3`
- Previous public tag: `v0.4.2`
- Release phase: published.
- Release-preparation issue:
  [#470](https://github.com/flyingrobots/colorful-language/issues/470)
- Annotated `v0.4.3` tag: available. Tag object
  `bd1be07b7897226092bae2415225b2ac226720a1` resolves to commit
  `e19c09f995640ade930c1277911d96efcc0aad78`.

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
- Pre-tag dry run:
  [run 49387809795](https://github.com/flyingrobots/colorful-language/actions/runs/49387809795)
  (`success` on `e19c09f` before pushing `v0.4.3`).
- Publish workflow:
  [run 49389420744](https://github.com/flyingrobots/colorful-language/actions/runs/49389420744)
  (`success` across `Validate release admission`, all three `Native binaries`
  jobs, and `Build and publish release`).
- GitHub Release:
  [v0.4.3](https://github.com/flyingrobots/colorful-language/releases/tag/v0.4.3)
  (13 assets: three native archives + `.sha256`, VSIX + `.sha256`, Zed source
  archive + `.sha256`, `colorful.rb`, and two CycloneDX SBOMs).
- crates.io: all eight crates (`colorful-core`, `colorful-lexicon`,
  `colorful-parse`, `colorful-ir`, `colorful-lint`, `colorful-projection`,
  `colorful-lsp`, `colorful-cli`) published at `0.4.3` inside `Publish to
  crates.io` (`49389420744`).

## Public verification

Evidence state: unavailable.

## Retrospective

Evidence state: unavailable.
