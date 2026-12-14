# colorful-language v0.4.2 — Release Packet

## Release thesis

`v0.4.2` delivers the reviewed `0.4` line to users after both `v0.4.0`
(`bc17f09`) and `v0.4.1` (`3cd2772`) were tagged and never published. The
`v0.4.1` publish workflow run
([45793654064](https://github.com/flyingrobots/colorful-language/actions/runs/45793654064))
failed in `Build and publish release` during `cargo publish -p colorful-core
--locked` because `Generate SBOM` ran `cargo cyclonedx --all` and left
`crates/*/sbom.json` untracked in the working directory. `v0.4.2` carries the
`crates/` Rust source unchanged while landing the SBOM working-tree cleanup,
security/dependency refreshes (`serde_json 1.0.157`, `proptest 1.12.0`,
`editors/vscode` `vscode-languageclient 11.0.1` / `@vscode/vsce 4.1.1` /
`esbuild 0.28.2` with `minimatch ^11.0.9`), and CI policy updates.

## Version decision

Release `0.4.2` after `v0.4.1`. Measured against `v0.4.1`, the change is a
patch: workflow fixes, dependency/lockfile refreshes, witnesses, and
documentation changed, with no public API or language-behavior change under
`crates/`, `contracts/`, or `consumers/`. The version cannot be `0.4.1`,
because that tag is public and immutable.

Measured against `v0.3.0`, the last published release and the baseline for
user-facing notes, `0.4.2` is the first installable release of the 0.4 line
and carries the pre-1.0 breaking API changes recorded under `0.4.0` in
`CHANGELOG.md`. The synchronized editor adapters stay on `colorful-lsp`
`>=0.4.0 <0.5.0`.

## Upgrading from v0.3.0

Neither `0.4.0` nor `0.4.1` reached users, so these notes describe the upgrade
from `v0.3.0`. `CHANGELOG.md` keeps the full ledger: `0.4.0` holds the
product changes, `0.4.1` holds the initial post-`v0.4.0` release-process
changes, and `0.4.2` holds the SBOM cleanup, dependency refreshes, and
release-preparation updates.

Breaking API changes for Rust callers, all recorded under `0.4.0`:

- `colorful_ir::vocabulary::{visual_role, visual_role_for, projection}` return
  `Option`; callers must handle the `None` case.
- `colorful_ir::from_classification` takes two more parameters, the parser and
  annotator `PassIdentity` values.
- `colorful_ir::ValidationError` carries a structured `path` on every variant
  in place of the old `what` and `index` fields, and renders through
  `Display`.
- `Rule` can carry an owned external diagnostic code, so it is no longer
  `Copy`, and `Rule::code` borrows from the rule.

## Scope

### Must ship

- All eight crates (`colorful-core`, `colorful-lexicon`, `colorful-parse`,
  `colorful-ir`, `colorful-lint`, `colorful-projection`, `colorful-lsp`,
  `colorful-cli`) and synchronized editor adapters (`0.4.2`)
  ([#455](https://github.com/flyingrobots/colorful-language/issues/455)).
- Clean `crates/*/sbom.json` removal before `cargo publish --locked` in
  `.github/workflows/release.yml`
  ([#447](https://github.com/flyingrobots/colorful-language/issues/447)).
- Security and dependency updates landed on `main` since `v0.4.1`:
  `serde_json 1.0.157`, `proptest =1.12.0`, `editors/vscode`
  `vscode-languageclient 11.0.1` / `@vscode/vsce 4.1.1` / `esbuild 0.28.2`,
  and workflow/maintenance policy alignment
  ([#444](https://github.com/flyingrobots/colorful-language/issues/444),
  [#440](https://github.com/flyingrobots/colorful-language/issues/440),
  [#450](https://github.com/flyingrobots/colorful-language/issues/450), and
  [#335](https://github.com/flyingrobots/colorful-language/issues/335)).
- Honest record of abandoned `v0.4.1` with `v0.4.2` as its forward version
  ([#453](https://github.com/flyingrobots/colorful-language/issues/453)).

### May slip

- A public first-party Homebrew tap, with clean-machine install, upgrade, and
  rollback evidence, may follow the tagged release
  ([#37](https://github.com/flyingrobots/colorful-language/issues/37)).
- External Zed registry acceptance, and VS Code Marketplace or Open VSX
  listings, may follow as discovery channels; they do not gate the GitHub
  Release VSIX or the Zed source archive
  ([#154](https://github.com/flyingrobots/colorful-language/issues/154)).

### Not included

- No Rust product behavior changes under `crates/`, `contracts/`, or
  `consumers/`. Market validation and user discovery remain gated on
  distribution
  ([#155](https://github.com/flyingrobots/colorful-language/issues/155) and
  [#158](https://github.com/flyingrobots/colorful-language/issues/158)).
- The WebAssembly build of `colorful ir` remains in draft spike PR #325
  ([#326](https://github.com/flyingrobots/colorful-language/issues/326)).
- Contract English and Intent English remain future moonshot phases
  ([#13](https://github.com/flyingrobots/colorful-language/issues/13) and
  [#14](https://github.com/flyingrobots/colorful-language/issues/14)).

## Goalposts

- **Installable 0.4 line:** the reviewed `0.4` source reaches users as
  `0.4.2`, with all eight version sources synchronized at `0.4.2`
  ([#455](https://github.com/flyingrobots/colorful-language/issues/455)).
- **Clean release publish tree:** `Generate SBOM` removes `crates/*/sbom.json`
  after copying `dist/*.cdx.json` so `cargo publish --locked` sees a clean
  working directory
  ([#447](https://github.com/flyingrobots/colorful-language/issues/447)).
- **Honest release history:** `v0.4.1` stands at `abandoned` with forward
  version `v0.4.2`, and the predecessor rule admits `v0.4.2` through that phase
  ([#453](https://github.com/flyingrobots/colorful-language/issues/453)).

## Scoped slices

| Disposition | Slices |
| --- | --- |
| Installable 0.4 line | [#455](https://github.com/flyingrobots/colorful-language/issues/455) |
| Clean release publish tree | [#447](https://github.com/flyingrobots/colorful-language/issues/447) |
| Honest release history | [#453](https://github.com/flyingrobots/colorful-language/issues/453), [#444](https://github.com/flyingrobots/colorful-language/issues/444) |
| Dependency & policy maintenance | [#440](https://github.com/flyingrobots/colorful-language/issues/440), [#450](https://github.com/flyingrobots/colorful-language/issues/450), [#335](https://github.com/flyingrobots/colorful-language/issues/335) |
| May slip | [#37](https://github.com/flyingrobots/colorful-language/issues/37), [#154](https://github.com/flyingrobots/colorful-language/issues/154) |
| Explicitly excluded | [#155](https://github.com/flyingrobots/colorful-language/issues/155), [#158](https://github.com/flyingrobots/colorful-language/issues/158), [#326](https://github.com/flyingrobots/colorful-language/issues/326), [#13](https://github.com/flyingrobots/colorful-language/issues/13), [#14](https://github.com/flyingrobots/colorful-language/issues/14) |

## Explicit non-claims

- This packet does not mean `v0.4.2` has been tagged, published, or publicly
  verified, and it does not mean final preflight or the release dry run has
  passed on the commit to be tagged.
- Both `v0.4.0` (`bc17f09`) and `v0.4.1` (`3cd2772`) were never published;
  their tags are kept and their witnesses remain at `abandoned`.
- The `[release] v0.4.2` tracker does not exist yet; it is created from this
  reviewed packet after merge, and `#283` is then closed as superseded.
- `v0.4.2` GitHub Release URLs and public verification results remain absent
  until public bytes resolve.

## Risks and rollback

- **Tag-time failure:** run final preflight and a green `release.yml` dry run
  on `main` at the exact commit to be tagged before pushing `v0.4.2`.
- **No earlier compatible 0.4 release:** patch forward from `v0.4.2` on any
  post-tag defect; users needing the previous release reinstall `v0.3.0`.

Publication and rollback owner: `@flyingrobots`.

## Acceptance evidence

- **Installable 0.4 line:** `bash scripts/release-profile-check.sh` and
  `node scripts/check-editor-version-policy.mjs` pass at `0.4.2`, and
  `mise exec node@22.23.1 -- bash scripts/release-prep.sh` passes on the
  reviewed preparation branch.
- **Clean release publish tree:** `node --test scripts/check-release-distribution.test.mjs`
  passes and enforces `rm -f crates/*/sbom.json` in `Generate SBOM`, and a
  `release.yml` dry run is green on `main` before tagging.
- **Honest release history:** `node --test scripts/check-release-packet.test.mjs`
  and `node scripts/check-release-packet.mjs` admit `v0.4.2` with `v0.4.1`
  at `abandoned`.

See [`verification.md`](verification.md) for the staged witness.
