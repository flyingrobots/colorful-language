# colorful-language v0.5.0 — Verification Witness

This record separates checks on a candidate from evidence that requires a public release.

## Status

- Target version: `0.5.0`
- Previous public tag: `v0.4.3`
- Release phase: tagged.
- Release preparation: [#503](https://github.com/flyingrobots/colorful-language/issues/503)
- Annotated `v0.5.0` tag: available.

## Pre-publication evidence

| Check | Oracle | Result |
| --- | --- | --- |
| Scope | `git log --first-parent v0.4.3..origin/main` | Reconciled against `d38ea1d366a97257e2777bd9ee51696b6a681199` on 2026-12-16. The 16 merged changes correspond to the must-ship rows in the [packet](release.md#scoped-slices). |
| Versions | `bash scripts/release-profile-check.sh` and `node scripts/check-editor-version-policy.mjs` | Eight synchronized version sources and the same-minor server policy passed in rehearsal. |
| Package admission | `bash scripts/release-prep.sh` | Passed on `acd32d1` and again during final preflight. All eight packaged crates passed. Tests caught 63 validator mutations. The other 17 could not compile. |
| Publication rehearsal | `cargo publish --dry-run -p colorful-core --locked` | Cargo verified the crate and aborted the upload as requested. Dependent packages use the local package witness until their dependencies exist on crates.io. |
| Pull request | Required CI and review | [Release preparation](https://github.com/flyingrobots/colorful-language/pull/504) merged at `f2b5a1c`. [EXTERNAL] [#490](https://github.com/flyingrobots/colorful-language/pull/490) by @app/dependabot then updated the VS Code bundle to `semver` 7.8.6. [CI](https://github.com/flyingrobots/colorful-language/actions/runs/49861721124) and [Security](https://github.com/flyingrobots/colorful-language/actions/runs/49861721084) passed on the merge. |
| Final preflight | `bash scripts/release-preflight.sh v0.5.0` | Passed on clean `main` at `ca4a812` on 2026-12-16. |
| Release workflow | Manual dry run on main | All five jobs passed in [run 49862959607](https://github.com/flyingrobots/colorful-language/actions/runs/49862959607) at `ca4a812`. |

_Table 1. Release gates in execution order._

## Local rehearsal

The first successful preparation run at `2e492dd` warned that crates.io had withdrawn `pin-project-lite` 0.2.17. A targeted update selected 0.2.19 in the workspace, Zed and fuzz lockfiles. No other dependency version changed in that update.

The complete gate passed again on `88bdb2301d653580ea2d2933b7acb643059efec2` without that warning. The packaged VS Code test observed 3.021 seconds from local installation to the first Plain Text diagnostic and semantic tokens. This single measurement used an Apple M5 with 10 logical CPUs and 16 GiB of RAM. It excludes download time.

The Apple Silicon rehearsal used macOS 26.6, Rust 1.97.1, Node 22.23.1 and VS Code 1.91.0 with an isolated profile. The local release archive, VSIX and Zed source all matched their SHA-256 sidecars. The installer selected 0.5.0, installed the server and VSIX, then staged the Zed sources. A recursive comparison matched the source package. The VSIX exposed five expected hovers in Plain Text and Markdown, including a quoted number and the nested quotation in the packet. Removal succeeded.

The [installer update](https://github.com/flyingrobots/colorful-language/issues/505) follows the latest stable tag. The copy served from `main` at `d38ea1d` matched the release branch script byte for byte. Its `--print-version` returned `0.4.3`. A two-run simulation switched the same saved script from the public 0.4.3 packages to local 0.5.0 packages. Each run resolved the release once. The installed CLI and server, saved VSIX and staged Zed files matched the selected artifacts. The 0.5.0 response in this simulation was local.

The compiled Wasm and CLI passed eight parity tests. Four Chromium cases and fourteen playground unit tests passed. Both local SBOMs parsed as CycloneDX at 0.5.0. The formula generator checks covered both platforms. An isolated Homebrew trial used the two previous public Apple Silicon archive versions to test installation, upgrade and rollback with corrected local metadata. The public v0.4.3 formula remains unchanged.

These observations do not establish a public tap, registry listing, live Cursor or Zed activation, or clean Windows or Linux installation. The hosted native matrix, signed release artifacts and live Pages check require later steps. Keep the site on the existing deployment until a successful stable release requests its replacement.

## Publication evidence

Evidence state: unavailable.

## Public verification

Evidence state: unavailable.

## Retrospective

Evidence state: unavailable.
