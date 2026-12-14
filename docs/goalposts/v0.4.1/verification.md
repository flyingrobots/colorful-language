# colorful-language v0.4.1 — Verification Witness

This witness is append-only release evidence. A step is marked complete only
after its command or public oracle has been observed.

## Status

- Target version: `0.4.1`
- Previous public tag: `v0.4.0`
- Previous tag status: `v0.4.0` was tagged and never published, and
  the last published release is `v0.3.0`. The annotated `v0.4.0` tag points at
  `bc17f09d6dec7a5fd7418a26c8f5d7066795583f`; its publish workflow failed at
  admission validation, and its witness is at the terminal `abandoned` phase
  with `v0.4.1` named as the version that carries its work forward
  ([v0.4.0 witness](../v0.4.0/verification.md)). Scope is reconciled against
  `v0.4.0`; the user-facing notes and the changelog preface describe the
  upgrade from `v0.3.0`, as the owner decided on
  [#380](https://github.com/flyingrobots/colorful-language/issues/380).
- Release phase: abandoned. Publication of `v0.4.1` was abandoned: the tag
  is kept, neither moved nor rerun, because its publish workflow run
  [45793654064](https://github.com/flyingrobots/colorful-language/actions/runs/45793654064)
  failed in `Build and publish release` during `cargo publish -p colorful-core
  --locked` when `crates/colorful-core/sbom.json` was left uncommitted in the
  working directory, and the fix
  ([PR #448](https://github.com/flyingrobots/colorful-language/pull/448)) landed
  on `main` after `v0.4.1`. `v0.4.2` carries this work forward.
- Release-preparation issue:
  [#388](https://github.com/flyingrobots/colorful-language/issues/388)
- Release tracker: `[release] v0.4.1` does not exist yet. It is created from
  the reviewed packet after merge, and the `v0.4.0` tracker
  [#283](https://github.com/flyingrobots/colorful-language/issues/283) is then
  closed as superseded, as the owner decided on
  [#381](https://github.com/flyingrobots/colorful-language/issues/381).
- Annotated `v0.4.1` tag: available. Tag object
  `7de36ea46386fb8b04ae670d12ac7789afb78c1a` resolves to commit
  `3cd27722cf63e2abc8843f977124859ac682f59a`.
- Tag workflow: publish workflow run
  [45793654064](https://github.com/flyingrobots/colorful-language/actions/runs/45793654064)
  failed in the `Build and publish release` job during `cargo publish -p
  colorful-core --locked` because `crates/colorful-core/sbom.json` was left
  uncommitted in the working directory. No crate, archive, VSIX, or GitHub
  Release was published for `v0.4.1`.

## Pre-publication evidence

| Evidence | Oracle | Result |
| --- | --- | --- |
| Scope reconciliation | `git log --first-parent v0.4.0..origin/main`; `git diff --stat v0.4.0 origin/main`; open issue and PR inventory; `CHANGELOG.md` ledger | Pass on 2026-11-26 against `main` at `f37f5fd3f469201768f20fa639445995778da822`. Since `v0.4.0` there are 10 first-parent commits, the merges of PRs #369, #373, #372, #377, #389, #376, #391, #390, #392, and #393, carrying 51 non-merge commits that change 23 files and work for issues #345, #370, #371, #375, #384, #374, #385, #386, #383, and #387. No file under `crates/`, `contracts/`, `consumers/`, `editors/`, or `fuzz/` changed, so the released source is the `v0.4.0` source apart from the version lines this preparation changes. There are 26 open issues, including #388 and the `v0.4.0` tracker #283, and seven open pull requests: this release preparation, the draft spike [PR #325](https://github.com/flyingrobots/colorful-language/pull/325), and Dependabot PRs #354 through #358, which stay held until after the tag. The `Unreleased` entries for #371, #384, #385, #387, #374, #386, #370, and #383 move into the dated `0.4.1` ledger; only the coverage-baseline note stays under `Unreleased`. |
| Version sources | `bash scripts/release-profile-check.sh`; `node scripts/check-editor-version-policy.mjs`; `git diff --stat` of the version change | Pass on 2026-11-26: `Release profile OK for workspace version 0.4.1` and `check-editor-version-policy passed: 8 source(s) at 0.4.1; colorful-lsp >=0.4.0 <0.5.0`. The lockfiles were regenerated with `cargo update -w --offline` (root and Zed), `cargo metadata --manifest-path fuzz/Cargo.toml --offline`, and `npm version 0.4.1 --no-git-tag-version` (VS Code); across the eight files the diff is 24 changed lines, each a workspace package's own version moving from 0.4.0 to 0.4.1, and no dependency moved. The internal dependency requirements stay `version = "0.4.0"`, which Cargo reads as `^0.4.0` and 0.4.1 satisfies. |
| Release packet policy | `node --test scripts/check-release-packet.test.mjs`; `node scripts/check-release-packet.mjs` | Pass on 2026-11-26 at preparation-branch commit `a4fbc1c229978c4f8daa27052e741eb7d3830909`: 66/66 tests, and `check-release-packet: v0.4.1 pre-publication packet satisfied (3 goalposts, 18 scoped issues)`, with the `v0.4.0` witness admitted as an `abandoned` predecessor. |
| Coverage policy | `node --test scripts/check-coverage-policy.test.mjs` | Pass on 2026-11-26: 40/40 tests. `.github/coverage-policy.json` is unchanged, and the coverage-baseline note is the only entry left under `Unreleased`. |
| Roadmap inventory | `node scripts/check-roadmap-inventory.mjs`; `node scripts/check-roadmap-inventory.mjs --live --repo flyingrobots/colorful-language --closing-pr 394` | Pass on 2026-11-26: 67 primary markers are structurally valid, and the live check finds 14 open slices and 67 primary markers in agreement for [PR #394](https://github.com/flyingrobots/colorful-language/pull/394). #388 carries no `slice` label, so its roadmap entry has no primary marker; #283 keeps its active marker until it is closed. |
| Unified release preparation | `mise exec node@22.23.1 -- bash scripts/release-prep.sh` | Pass on 2026-11-26 at preparation-branch commit `a4fbc1c229978c4f8daa27052e741eb7d3830909` under Node 22.23.1: `Release profile OK for workspace version 0.4.1`, 66/66 release-packet cases, eight version sources at 0.4.1, 80 IR-validator mutants tested with zero survivors (63 caught, 17 unviable), 56 `test result: ok` lines with no failed test binary, `PACKAGE WITNESS PASSED`, the cross-language, independent-consumer, local VSIX install, and Zed compile witnesses, 76 Markdown files with zero errors, and `RELEASE PREP PASSED`. |
| Pull-request CI | Required CI and security check rollup | Recorded for the final head of the release-preparation pull request. |
| Release tracker | `[release] v0.4.1`, created from the reviewed packet after merge | Not created; it follows the merge of this packet. |
| Final preflight | `bash scripts/release-preflight.sh v0.4.1` on clean, aligned `main` | Not run; it is an owner action after merge, from clean, aligned `main`. |
| Release workflow dry run | `gh workflow run release.yml --repo flyingrobots/colorful-language --ref main` on the commit that passed final preflight | Not run; it follows final preflight and precedes the tag. |

## Publication evidence

Evidence state: not applicable.

Publication of `v0.4.1` was abandoned, so no publication evidence will be
recorded here. The Status section records the failed tag workflow run, and the
Retrospective section records what happened. Evidence for each surface below
belongs to the `v0.4.2` witness instead.

| Surface | Result for `v0.4.1` |
| --- | --- |
| crates.io | Not applicable. |
| Native archives | Not applicable. |
| VS Code VSIX | Not applicable. |
| Zed source archive | Not applicable. |
| Homebrew formula | Not applicable. |
| Software bill of materials | Not applicable. |
| GitHub Release | Not applicable. |

## Public verification

Evidence state: not applicable.

Nothing from `v0.4.1` reached a public channel, so there is nothing to verify
publicly. Clean installation, checksum and provenance checks, and the
patch-forward rehearsal belong to the `v0.4.2` witness.

## Retrospective

Evidence state: completed.

Retrospective status: completed.

Recorded on 2026-12-13 for
[#453](https://github.com/flyingrobots/colorful-language/issues/453), after
the publication was abandoned.

- Planned versus actual: the plan was to publish the reconciled v0.4.1 scope
  from the annotated tag `v0.4.1` (`3cd27722cf63e2abc8843f977124859ac682f59a`).
  Its publish workflow run
  [45793654064](https://github.com/flyingrobots/colorful-language/actions/runs/45793654064)
  failed in `Build and publish release` during `cargo publish -p colorful-core
  --locked` because `Generate SBOM` ran `cargo cyclonedx --all` and left
  `crates/*/sbom.json` untracked in the working directory. Nothing was
  published: `v0.3.0` remains the latest published release.
- Fallout: `v0.4.1` could not be rerun from its immutable tag. After `v0.4.1`,
  `PR #445` advanced this witness to `tagged` and bumped `serde_json` to
  `1.0.157` across the Cargo lockfiles, and `PR #448` cleaned up
  `crates/*/sbom.json` before `cargo publish` in `.github/workflows/release.yml`.
- Repeatable wins: `cargo publish --locked` failed closed on the dirty tree
  before any crate or GitHub Release was published.
- Next recommendation: prepare and publish `v0.4.2` from current `main`.
- Forward version: v0.4.2.
