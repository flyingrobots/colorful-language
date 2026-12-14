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
- Release phase: pre-publication.
- Release-preparation issue:
  [#455](https://github.com/flyingrobots/colorful-language/issues/455)
- Release tracker: `[release] v0.4.2` does not exist yet. It is created from
  the reviewed packet after merge, and `#283` is then closed as superseded.
- Annotated `v0.4.2` tag: not available.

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

Evidence state: unavailable.

Publication evidence is not available. The following rows are filled from
the immutable tag workflow; this packet does not authorize or claim those
side effects.

| Surface | Required evidence | Result |
| --- | --- | --- |
| Tag | Annotated `v0.4.2` tag and target commit | Not available. |
| Publish workflow | GitHub Actions run URL and final conclusion | Not available. |
| crates.io | All eight `cargo info <crate>@0.4.2` registry oracles | Not available. |
| Native archives | Three archive URLs, SHA-256 sidecars, and GitHub attestation verification | Not available. |
| VS Code VSIX | GitHub Release asset URL, SHA-256 sidecar, attestation, and downloaded-byte parity with the smoke witness | Not available. |
| Zed | Versioned GitHub Release source archive and attestation; optional registry pull-request state | Not available. |
| Homebrew formula | Attested GitHub Release formula asset | Not available. |
| Software bill of materials | Two CycloneDX assets, one per shipped binary, with JSON well-formedness and GitHub attestation verification | Not available. |
| GitHub Release | Release URL and full asset inventory | Not available. |

## Public verification

Evidence state: unavailable.

Public verification is not available. After publication, record clean-machine
CLI/LSP installation, `--version` and LSP transcript, VSIX installation and
first-highlight timing, Zed source archive verification, checksum/attestation
verification, and one bounded patch-forward rehearsal.

## Retrospective

Evidence state: unavailable.

The release retrospective is pending and therefore not available.
