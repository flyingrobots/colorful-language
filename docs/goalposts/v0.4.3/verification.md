# colorful-language v0.4.3 — Verification Witness

This witness is append-only release evidence. A step is marked complete only
after its command or public oracle has been observed.

## Status

- Target version: `0.4.3`
- Previous public tag: `v0.4.2`
- Release phase: pre-publication.
- Release-preparation issue:
  [#470](https://github.com/flyingrobots/colorful-language/issues/470)
- Annotated `v0.4.3` tag: unavailable (not created yet).

## Pre-publication evidence

| Evidence | Oracle | Result |
| --- | --- | --- |
| Scope reconciliation | `git log --oneline v0.4.2..origin/main` | Reconciled on 2026-12-14 against `main` at `dc16811` (delivering `#458`, `#326`, `#461`, `#462`, `#468`). |
| Version sources | `bash scripts/release-profile-check.sh`; `node scripts/check-editor-version-policy.mjs` | Synchronized all eight version sources in `.continuum/release.yml` to `0.4.3`. |
| Release packet policy | `node --test scripts/check-release-packet.test.mjs`; `node scripts/check-release-packet.mjs` | Pending run on `release/v0.4.3`. |
| Pull-request CI | Required CI and security check rollup | Pending pull-request run. |
| Final preflight | `bash scripts/release-preflight.sh v0.4.3` on clean, aligned `main` | Not run; follows merge to `main`. |
| Release workflow dry run | `gh workflow run release.yml --repo flyingrobots/colorful-language --ref main` | Not run; follows final preflight and precedes the tag. |

## Publication evidence

Evidence state: unavailable.

- Tag target commit: unavailable; pending merge, preflight, and tag push.
- Publish workflow: unavailable; pending tag push.
- GitHub Release: unavailable; pending tag workflow.
- crates.io: unavailable; pending tag workflow.

## Public verification

Evidence state: unavailable.

## Retrospective

Evidence state: unavailable.
