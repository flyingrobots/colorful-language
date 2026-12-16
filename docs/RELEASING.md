# Releasing

This repository follows the Continuum release lifecycle adapted for `colorful-language`. The shared doctrine is: plan deliberately, publish immutably, verify publicly, and learn immediately.

A release is not a version bump. A release is a visible promise: source, metadata, docs, package artifacts, GitHub Release, registry state, verification, and retrospective evidence must agree.

## Repo profile

Repo-local release mechanics are declared in [`../.continuum/release.yml`](../.continuum/release.yml). The profile carries the boring facts automation can check:

- fixed SemVer versioning from `Cargo.toml`'s `workspace.package.version`;
- synchronized VS Code and Zed adapter versions with stable same-pre-1.0-minor `colorful-lsp` compatibility;
- tag format `v{version}`;
- release branch format `release/v{version}`;
- release-tracking issue format `[release] v{version}`;
- the eight crates published to crates.io;
- native Linux x86-64, Apple Silicon, and Windows x86-64 server/CLI distribution targets;
- the one-smoke-tested-VSIX policy for the GitHub Release asset;
- GitHub/Sigstore provenance, Zed registry-source packaging, and the named publication/rollback owner;
- release signposts such as `CHANGELOG.md`, `README.md`, `ROADMAP.md`, `docs/topics/`, `docs/workflows/`, and maintainer docs;
- validation entrypoints in `scripts/release-profile-check.sh`, `scripts/check-release-packet.mjs`, `scripts/check-editor-version-policy.mjs`, `scripts/release-prep.sh`, and `scripts/release-preflight.sh`;
- current publication by pushing a `v*` tag, which triggers [`.github/workflows/release.yml`](../.github/workflows/release.yml); a manual run of the same workflow on `main` is a dry run that publishes nothing.

The profile is enforced by CI and by the release workflow through:

```bash
bash scripts/release-profile-check.sh
```

Each planned release packet is admitted before release work can become a versioned tracking issue. The policy derives the target from the workspace version and the previous public release from fetched repository tags reachable from the current history with corresponding goalpost packets, then checks packet identity, required sections, scope buckets, bounded goalposts, slice inventory, staged evidence, and release-gate wiring. The version decision begins with the exact target and previous-tag tokens. Goalpost labels are unique and each has a same-label acceptance item carrying an inline command or non-issue URL; inline and reference-style slice links share one exhaustive inventory. The parser reads GFM tables structurally:

```bash
node --test scripts/check-release-packet.test.mjs
node scripts/check-release-packet.mjs
```

The self-test must run first. Missing required files and invalid packet invariants fail with stable `E_RELEASE_PACKET_*` categories; unexpected programmer errors remain visible.

## Current release shape

Colorful currently uses:

```text
release branch -> PR -> merge to main -> final preflight -> release dry run
-> manual annotated tag -> tag workflow
-> native/editor build and attestation -> crates.io publication
-> GitHub Release with editor packages -> public VSIX verification
-> Pages request -> public verification -> retrospective
```

There is no autotag workflow yet. Manual tagging is the normal path for now, but it must not bypass failed gates. The tag must point at the reviewed `main` commit that passed release prep.

## Non-negotiables

- No planned release without a release thesis.
- No version targeting by moving slices between goalpost milestones; use the versioned release-tracking issue and packet.
- No release-prep PR without scope reconciliation against the previous public tag.
- No tag that does not point at the reviewed `main` commit.
- No moving public tags. Patch forward.
- No publishing from untagged or moving source.
- No silent registry, package, or channel mismatch.
- No release without public verification.
- No planned release train after publication without a retrospective.

## Required artifacts

| Artifact | Purpose |
| --- | --- |
| `docs/goalposts/vX.Y.Z/release.md` | Release packet: thesis, scope, version justification, non-claims, acceptance. |
| `docs/goalposts/vX.Y.Z/verification.md` | Witness: commands, results, tag/commit SHAs, workflow URL, registry evidence, release URL. |
| `CHANGELOG.md` | Historical ledger of externally meaningful change. |
| Git tag `vX.Y.Z` | Immutable public source anchor. |
| GitHub Release | Public release surface for checksummed native archives, the exact smoke-tested VSIX, and Zed source. |
| Homebrew formula | Attested GitHub Release asset derived from the exact Linux x86-64 and Apple Silicon archives; not a public tap claim. |
| GitHub attestations | Sigstore-backed provenance for every native archive, the Homebrew formula, the VSIX, and the Zed source archive. |
| Retrospective | Plan-versus-actual record, fallout issues, next recommendation. |

`README.md` may link to durable release surfaces, but it must not become a per-version release log.

## Lifecycle

Colorful planned releases move through this lifecycle:

```text
planned -> active -> release-prep -> merged -> tagged -> published
-> verified -> retrospectived -> closed
```

### planned

A planned release exists when its versioned tracking issue and packet exist, the release thesis exists, must-ship / may-slip / not-included scope is recorded, two to five goalposts are defined, and acceptance evidence is clear.

### active

A release is active when its versioned tracking issue is the current train, at least one scoped issue is in progress, and exactly one slice, tracking issue, or workstream is marked active unless the maintainer explicitly allows parallel release lanes.

### release-prep

Release prep begins after implementation scope is reconciled. The release branch format is:

```text
release/vX.Y.Z
```

The branch should contain only release-prep work unless the release owner explicitly approves a narrow late fix.

### merged

The release-prep PR is merged only after review, green CI, and local or CI release-prep validation. The merge commit becomes the candidate release commit.

### tagged

The release is tagged when final preflight passes from aligned `main`, a [release workflow dry run](#release-workflow-dry-run) on that commit is green, and an annotated tag is created at the candidate commit:

```bash
git tag -a vX.Y.Z -m "release: vX.Y.Z"
```

Public tags are immutable. If a pushed tag is wrong, do not move it; patch forward.

### published

Publication happens from the tag. In this repo, pushing `vX.Y.Z` triggers `.github/workflows/release.yml`, which checks out the tag, verifies it is on `main`, and completes the release-profile, editor-compatibility, Rust, build, and package-witness admission gates before any provenance-producing native job starts. It then builds and attests the native matrix, clean-installs one VSIX, copies those exact VSIX bytes into the attested release assets, publishes crates, creates the GitHub Release, and verifies the public VSIX digest. The workflow also packages and attests the exact Zed source tree; submission to `zed-industries/extensions` remains a maintainer pull request because that registry owns optional discovery-channel publication. The workflow derives and attests `colorful.rb` from the verified native archives; public tap publication remains a separate maintainer-owned channel.

### verified

A release is verified only after public availability is confirmed: crates.io versions are available through the registry index, the GitHub Release exists, release assets are attached, and install / CLI / import or equivalent smoke checks pass.

### retrospectived

A planned release is retrospectived when released work, unreleased work, plan-versus-actual scope, repeatable wins, improvement mitigations, fallout issues, and the next release recommendation are recorded.

### closed

A release is closed when its versioned tracking issue is closed, all scoped work is closed, moved, or explicitly cut, fallout issues are triaged, and the next release thesis or patch posture is clear.

## Witness phase transitions

The active `docs/goalposts/vX.Y.Z/verification.md` witness declares exactly one phase under `## Status`:

```text
Release phase: pre-publication | tagged | published | verified | retrospected | abandoned
```

The phases run in order: `pre-publication`, `tagged`, then either `published`, `verified`, and `retrospected`, or the terminal `abandoned`. `abandoned` is for a public tag whose publication was abandoned: only a `tagged` witness may move to it, and an `abandoned` witness may not move to any other phase.

The annotated target tag is unavailable or pending only during `pre-publication`; every later phase requires it to be available. `pre-publication` is admitted while the target tag does not resolve, and on the exact commit the annotated target tag resolves to, which is the commit the tag workflow validates. On any later commit, a resolving target tag rejects `pre-publication`, so the witness must declare `tagged`. `tagged` means the annotated tag exists and publication has not completed: the check admits it only while the annotated target tag resolves from the checked history, and rejects it when that tag is absent, lightweight, or not reachable from `HEAD`. `abandoned` carries the same tag requirement. The three staged evidence sections each declare exactly one structured state:

| Phase | `Publication evidence` | `Public verification` | `Retrospective` |
| --- | --- | --- | --- |
| `pre-publication` | unavailable | unavailable | unavailable |
| `tagged` | unavailable | unavailable | unavailable |
| `published` | completed | unavailable | unavailable |
| `verified` | completed | completed | unavailable |
| `retrospected` | completed | completed | completed |
| `abandoned` | not applicable | not applicable | completed |

Write unavailable gates as `Evidence state: unavailable.` or, before publication, the equivalent `pending` or `not available` state. Do not add completed claims, commit identifiers, or public links to an unavailable section. Write a not-applicable gate as `Evidence state: not applicable.`; only `abandoned` admits that state, and the same rule applies: no completed claims, commit identifiers, or public links.

When publication completes, change its state to `Evidence state: completed.` and record the commit resolved from the annotated target tag:

```text
Tag target commit: <full 40-character commit SHA>.
Publish workflow: https://github.com/flyingrobots/colorful-language/actions/runs/<run-id>.
GitHub Release: https://github.com/flyingrobots/colorful-language/releases/tag/vX.Y.Z.
```

When public verification completes, retain the publication evidence, change the public-verification state to completed, and record exactly one dated passed verification result plus exactly one dated passed rollback or patch-forward result:

```text
Verification result: passed on YYYY-MM-DD.
Rollback result: passed on YYYY-MM-DD.
```

When the retrospective completes, retain both earlier gates, change the retrospective state to completed, declare `Retrospective status: completed.`, and add non-empty list entries labeled `Planned versus actual`, `Fallout`, `Repeatable wins`, and `Next recommendation`.

When publication of a tag is abandoned, move the `tagged` witness to `abandoned`: change both publication and public-verification states to `Evidence state: not applicable.`, complete the retrospective as above, and add exactly one line to the Retrospective section naming the version that carries the work forward, which must be newer than the witness's own:

```text
Forward version: vX.Y.Z.
```

That line is the only `Forward version:` line the witness may carry, in any section. No other phase accepts a `Forward version:` line anywhere in the witness.

Run the packet self-test and live check after every transition. Invalid ordering, skipped evidence, later-phase claims, stale unavailable placeholders, incomplete identities, a phase below the available `origin/main` merge-base witness, `abandoned` after any merge-base phase other than `tagged`, or any other phase after a merge-base `abandoned` witness fail with `E_RELEASE_PACKET_EVIDENCE`. This active state machine does not rewrite historical packets: v0.1.0 through v0.3.0 remain readable in their original shapes, and when one of them is the immediate predecessor only its completed retrospective is required when admitting a new train. A later immediate predecessor's witness must pass this state machine for its own version, previous public tag, and annotated tag commit, and must be at `retrospected` or `abandoned`; a predecessor witness at any other phase, or one whose evidence contradicts its phase, fails with `E_RELEASE_PACKET_EVIDENCE`. A clone without an `origin/main` remote-tracking ref, or a new packet absent from that ref, has no comparison baseline. If the ref and packet exist, failure to resolve their merge base or read the witness is `E_RELEASE_PACKET_IO`; regression protection never silently turns off.

## Version selection

Colorful uses SemVer. Because the project is still pre-1.0, breaking public API changes bump the minor version.

- Use PATCH for compatible bug fixes, packaging fixes, dependency updates without public behavior change, docs corrections, and narrow operator workflow fixes.
- Use MINOR for new compatible capabilities, additive APIs, new public commands, new supported workflows, new configuration with safe defaults, or pre-1.0 breaking public API changes.
- Use MAJOR only once the project reaches a stable 1.x line and makes a breaking change across that line.
- Use prerelease versions only when maintainers intentionally want artifacts without stable guarantees. Prerelease artifacts must not be treated as the stable release.

The [installer](topics/distribution/README.md) discovers the latest stable release at run time. Keep its offline fixture versions fixed when bumping the workspace. When rehearsing local assets, set `COLORFUL_BASE_URL` and pass `--version X.Y.Z` with a fresh `--bin-dir` for each build. Reusing a directory can reuse the earlier binaries when the version is unchanged.

## Editor adapter versioning

The Cargo workspace, VS Code extension manifest and lockfile, Zed extension manifest, standalone Zed crate and lockfile, and the workspace crate entries in `fuzz/Cargo.lock` share the release version. A release-preparation version update changes them as one reviewed set; the drift check names `fuzz/Cargo.lock`, the crate, and both versions when one is stale. Dependabot cannot resync `fuzz/Cargo.lock` (`.github/dependabot.yml` limits `/fuzz` to `libfuzzer-sys`), so regenerate it by hand during the version bump.

For an adapter version `0.Y.Z`, compatible `colorful-lsp` versions are stable releases in:

```text
>=0.Y.0 <0.(Y+1).0
```

This admits server patch releases from the same minor line. A server minor bump is potentially breaking under the pre-1.0 policy and requires a synchronized adapter release. Prerelease adapters and servers are unsupported; adding them requires a deliberate profile, channel, ordering, and rollback policy change.

The release profile lists every synchronized source. Check them with:

```bash
npm ci
node scripts/check-editor-version-policy.mjs
```

The checker also requires its command in pull-request CI, release preparation, and tag publication, with root dependencies installed first. It parses the profile through the repository-pinned YAML implementation, so semantically equivalent mapping indentation and field order do not change the result. Do not align version numbers by hand without changing the workspace release version through the release process.

## Goalposts, release tracking, and labels

GitHub milestones are goalposts. Release trains use one versioned tracking issue; slice issues keep their goalpost milestone. The release issue title follows `[release] vX.Y.Z`, links the packet and scoped slices, and carries one roadmap disposition. Do not create version milestones or version labels.

For v0.4.0, create the tracking issue on the cross-cutting Product Maturity goalpost after its packet exists. Before running the command, complete and review the packet's release thesis, all three scope buckets, goalposts, acceptance evidence, and scoped-slice links. The issue begins as an exact snapshot of that reviewed packet:

```bash
gh issue create \
  --repo flyingrobots/colorful-language \
  --title "[release] v0.4.0" \
  --milestone "Product Maturity — Evidence before expansion" \
  --label documentation \
  --label slice \
  --label area:core \
  --body-file docs/goalposts/v0.4.0/release.md
```

The cross-cutting release tracker uses the existing `area:core` label because the release process is repository-wide coordination rather than a second product area. The maintenance gate requires exactly the three labels shown above; a missing, duplicate, or substituted label makes the worked command invalid.

Then add the issue to `ROADMAP.md` with one active primary marker. Individual v0.4.0 slices stay on their existing goalpost milestones and are linked from the packet and tracking issue instead of being moved. If scope changes after creation, update both the issue and packet before release preparation.

After the tracking issue and packet are reviewed, prepare v0.4.0 from aligned `main`:

```bash
git switch main
git pull --ff-only origin main
git switch -c release/v0.4.0
bash scripts/release-prep.sh
```

Labels are query axes. Live issue axes should include exactly one label from each required family when that family exists in the repo:

- `type:*`
- `priority:*`
- `status:*`
- `area:*`

At present only the `area:*` family exists, so the release tracker carries exactly one `area:*` label. If the live taxonomy changes, update the command, policy evidence, and tracker together before creating the issue.

A release should not tag while unrelated open `priority:asap` issues exist unless the release owner records why they do not block the release.

## Release thesis and scope

Every planned release needs a short thesis in its versioned tracking issue and packet before release preparation starts.

```markdown
## Release thesis

This release advances <capability boundary> for <primary user/operator> by
<main outcome>. It focuses on <included scope> and deliberately excludes
<not included scope>, which remains in <future milestone/backlog/research>.
```

Record three scope buckets:

- **Must-ship**: work that defines the release.
- **May-slip**: valuable work that may move without invalidating the thesis.
- **Explicitly not included**: plausible assumptions the release does not claim.

Each planned release should have two to five goalposts. Each goalpost must have observable acceptance evidence: command output, test result, workflow run, screenshot, registry lookup, release URL, smoke test, closed issue, or merged PR. In the packet, give every goalpost a unique leading bold label and repeat that label on its acceptance-evidence item. Include an inline command or a non-issue URL so the policy can distinguish an observable oracle from unsupported prose.

## Scope reconciliation

Before opening a release-prep branch, fetch tags and inspect the diff from the previous public release:

```bash
git fetch origin --tags
git diff --stat vPREVIOUS..HEAD
git diff --name-status vPREVIOUS..HEAD
git log --oneline vPREVIOUS..HEAD
```

Use the diff to answer:

- What behavior changed?
- What public API changed?
- What CLI behavior changed?
- What docs truth changed?
- What operator workflow changed?
- What architecture boundary changed?
- What dependency or package posture changed?
- What release tooling changed?
- What intended work slipped?
- What accidentally expanded?

Then update every signpost whose truth changed.

## Signposts

The profile lists this repo's release signposts. In practice, audit at least:

- `CHANGELOG.md`
- `README.md`
- `ROADMAP.md`
- `docs/topics/`
- `docs/workflows/`
- `docs/design/` and `docs/topics/ir/architecture.md` when architecture truth changes
- `CONTRIBUTING.md`
- `AGENTS.md`
- `docs/DOCUMENTATION_STANDARDS.md`
- crate READMEs and editor READMEs, when their surface changes

Update current references only for behavior that exists on `main`. Planned release work belongs in test plans, issues, roadmap entries, release packets, or design notes until it lands.

## Release-prep branch

Create release-prep branches from current `main`:

```bash
git switch main
git pull --ff-only
git switch -c release/vX.Y.Z
```

Allowed release-prep changes:

- version metadata;
- lockfiles;
- changelog;
- release packet and witness skeleton;
- docs signposts;
- release guard updates;
- narrow fixes required to pass release validation.

Risky late feature work goes through normal implementation flow.

## Release-prep validation

Run the full local release-prep gate before opening or merging the release-prep PR:

```bash
bash scripts/release-prep.sh
```

That script runs:

- release profile check, including `Cargo.lock` workspace crate versions;
- deterministic release-packet policy self-tests and live packet admission;
- synchronized editor/server compatibility and gate wiring;
- signed native/editor distribution policy and mutation self-tests;
- Homebrew formula generation, archive-integrity, and release-order self-tests;
- policy enforcement that the tag workflow performs formula-syntax evidence with Ruby 3.4.10 through the full-SHA-pinned `ruby/setup-ruby` action;
- Rust format, clippy, and tests;
- package witness;
- release build;
- IR witness, including generated TypeScript contract type-checking;
- Wesley-generated IR contract drift check (clones and compiles pinned Wesley);
- Graft reference consumer test;
- VS Code extension compile;
- Zed extension compile with locked Cargo metadata;
- Markdown lint;
- workflow lint with `actionlint`;
- pinned, offline workflow-security analysis with `zizmor`;
- whitespace / conflict marker check.

Packet admission derives the previous release from reachable public tags and rejects a workspace target older than any such tag. Its pre-publication witness must name the exact target, predecessor, and unavailable target tag; public evidence stays explicitly unavailable or pending and cannot be hidden in a Markdown link destination, fenced code, or raw HTML. The policy counts its self-test and live check only when they are ordered, unconditional, fail-closed workflow steps or reachable top-level release-prep commands. After publication, the same admission policy requires the ordered completed evidence described in [Witness phase transitions](#witness-phase-transitions).

The tag-triggered `Release` workflow repeats the release profile check, verifies release metadata matches the tag, verifies the tag is on `main`, and reruns the editor-compatibility, Rust, build, and package final guards in the read-only `validate-release` job. Native build, attestation, and artifact upload depend on that admission job. The workflow does not repeat every PR-only integration witness; those must already be green on the merged release-prep PR.

## Release-prep PR

Open a normal, non-draft PR to `main`.

Default title:

```text
release: vX.Y.Z
```

The body should include:

```markdown
## Release

Version: X.Y.Z
Previous tag: vPREVIOUS
Target tag: vX.Y.Z
Release type: planned | patch | emergency | security | prerelease | docs-only
Publish channel: crates.io default stable channel

## Thesis

...

## Scope reconciliation

### Shipped

- ...

### Slipped

- ...

### Explicitly not included

- ...

## Signposts updated

- [ ] CHANGELOG.md
- [ ] README.md
- [ ] ROADMAP.md
- [ ] User docs
- [ ] Operator docs
- [ ] Contributor / maintainer docs
- [ ] Not applicable items explained

## Validation

- [ ] release prep passes
- [ ] CI green
- [ ] package dry-run passes

## Publish notes

Manual actor required: yes, for the public tag push
Targets:
- crates.io
- GitHub Releases
Optional follow-up:
- zed-industries/extensions
```

## Final preflight and tag

After the release-prep PR is merged, use the final preflight from clean, fetched, aligned `main`:

```bash
git switch main
git pull --ff-only
bash scripts/release-preflight.sh vX.Y.Z
```

If preflight passes, run the [release workflow dry run](#release-workflow-dry-run) on `main` at that same commit and wait for it to finish green. Do not tag until it does. If the dry run fails, fix the defect on a branch, merge it, and start again from final preflight; the tag must point at the commit whose preflight and dry run both passed.

When both have passed, create and push the annotated tag:

```bash
git tag -a vX.Y.Z -m "release: vX.Y.Z"
git push origin vX.Y.Z
```

The pushed tag triggers publication. The tag must point at the exact `main` commit that passed preflight.

The tag workflow checks out that commit, whose witness still declares `Release phase: pre-publication`, and runs the packet check with the tag present. The check admits `pre-publication` there because the annotated tag resolves to exactly the commit being checked. Every later commit on `main` must carry a witness in the `tagged` phase or beyond: change the phase to `tagged` and the status line to `Annotated vX.Y.Z tag: available.`, and keep the three staged evidence sections unavailable until publication completes. See [Witness phase transitions](#witness-phase-transitions).

## Release workflow dry run

A tag run uses the workflow and scripts from the tagged commit, and a public tag cannot be moved, so a defect found only by a tag run costs a version number. The dry run exercises the same workflow on `main` without publishing. Run it after final preflight passes and before every release tag, and after any change to `.github/workflows/release.yml` or the scripts it runs.

A dry run is a manual (`workflow_dispatch`) run of `.github/workflows/release.yml`. The mode is selected by the event, not by an input: the workflow has no dispatch inputs, and a pushed tag always runs the full release. Start it on `main` and watch it:

```bash
gh workflow run release.yml --repo flyingrobots/colorful-language --ref main
gh run list --repo flyingrobots/colorful-language --workflow release.yml \
  --event workflow_dispatch --limit 1
gh run watch RUN_ID --repo flyingrobots/colorful-language --exit-status
```

Replace `RUN_ID` with the run ID that `gh run list` prints, and check that the run's commit is the commit that passed final preflight. Admission refuses a dry run started on any ref other than `main`, and refuses a dispatched commit that is not on `origin/main`.

A dry run runs:

- admission validation: release metadata, the commit's ancestry on `origin/main`, the release profile, the release packet, editor version compatibility, the distribution policy, formatting, lints, tests, the release build, and the package witness;
- the three native builds, their archives and checksums, and their upload as artifacts of the run itself;
- SBOM generation, Homebrew formula generation and its Ruby syntax check, and the packaged VS Code smoke and Zed source archive.

A dry run has no tag, so admission derives the release tag as `v` plus the `Cargo.toml` workspace version, and every artifact it builds is named from that tag. A tag run takes the release tag from the pushed tag and still requires the workspace version, changelog section, and release packet to match it.

A dry run skips every step guarded by `github.event_name == 'push'`, so it does not cover:

- native and editor attestation: GitHub/Sigstore attestations are public, permanent records, so a dry run never writes one, and the Sigstore signing identity is not exercised;
- crates.io publication, the `CARGO_REGISTRY_TOKEN` secret, and the registry-index polling;
- GitHub Release creation and the upload of the release assets;
- the download of the public VSIX and its byte comparison with the smoke witness;
- the request to deploy the playground to GitHub Pages;
- tag-specific admission: reading the version from the pushed tag name, and resolving that tag to its commit;
- the release packet check in the state a tag run sees it, with the annotated target tag resolving to the commit being checked;
- the tag run's own checkout of the tag ref and its concurrency group.

No repository secret reaches a step a dry run can run, and no dry-run step is passed the job token explicitly. The distribution policy enforces both in every expression form, including bracket access and the whole `secrets` or `github` context, and in the workflow-level and job-level `env` and `defaults` that every step inherits.

The job token still reaches three actions a dry run runs, through inputs whose default is `github.token`. Read from each action's `action.yml` at the pinned commit:

| Action a dry run reaches | Default job-token use |
| --- | --- |
| `actions/checkout` | `token` defaults to `github.token` and fetches the repository. Every checkout sets `persist-credentials: false`, so the token is not left in the git configuration; the policy requires that setting. |
| `actions/setup-node` | `token` defaults to `github.token` on github.com and is used to download Node.js distributions. |
| `ruby/setup-ruby` | `token` defaults to `github.token` on github.com and is used to download Ruby release assets. |
| `dtolnay/rust-toolchain` | No token input and no `github.token` reference. |
| `taiki-e/install-action` | Passes `github.token` only when `fallback` is `cargo-binstall`; the workflow pins `fallback: none`, which the policy requires. |
| `actions/upload-artifact` | No token input. |
| `actions/download-artifact` | `github-token` has no default and is needed only for another repository or run; this workflow does not set it. |

Neither artifact action takes the job token by default. The policy rejects any token, SSH-key, or password input set explicitly on a dry-run step.

GitHub Actions cannot vary a job's permissions by event, so a dry run's native and release jobs still hold their reviewed `contents`, `id-token`, and `attestations` write grants, as the permissions comments in the workflow say. The steps that need those grants are tag-only, but every step in those jobs runs with the grant in place: the job token the three actions above receive carries it, and with `id-token: write` any step in the job can request a GitHub OIDC token. The policy cannot narrow that inside one job.

## Publication

Publishing must happen from the tag. The release workflow must not publish from moving `main`, move a tag, skip failed gates, silently change package channels, or rebuild a different artifact for an already-published version.

The current workflow publishes these crates in dependency order:

1. `colorful-core`
2. `colorful-lexicon`
3. `colorful-parse`
4. `colorful-ir`
5. `colorful-lint`
6. `colorful-projection`
7. `colorful-lsp`
8. `colorful-cli`

Cargo requires every versioned dependency, including a dev-dependency, to resolve from the registry at publication time. Two test-evidence edges therefore constrain the order:

- `colorful-lexicon` publishes before `colorful-parse`, whose numeric parity integration test carries a versioned lexicon dev-dependency.
- `colorful-lsp` publishes before `colorful-cli`, whose lint parity integration test carries a versioned LSP dev-dependency.

Neither dependency is reversed, so these edges introduce no cycle. PR CI and release preparation run `scripts/check-release-publish-order.mjs`, which derives every internal normal, build, and dev edge from `cargo metadata`, requires the release profile and tag workflow to declare the same order, and rejects missing, duplicate, non-publishable, or misordered packages.

Three native jobs build `colorful` and `colorful-lsp` on the reviewed host and target pairs:

| Hosted runner | Rust target | Release use |
| --- | --- | --- |
| `ubuntu-24.04` | `x86_64-unknown-linux-gnu` | Linux x86-64 |
| `macos-15` | `aarch64-apple-darwin` | Apple Silicon |
| `windows-2025` | `x86_64-pc-windows-msvc` | Windows x86-64 |

Each job packages both binaries with `README.md`, `LICENSE`, `NOTICE`, and `CHANGELOG.md`, writes a SHA-256 sidecar, and publishes GitHub/Sigstore provenance for the archive. The release job downloads those exact archives instead of rebuilding them for the GitHub Release.

After download, the release job runs `scripts/generate-homebrew-formula.mjs` against the Linux x86-64 and Apple Silicon archives. The generator requires canonical archive and sidecar names, streams both archives to verify their SHA-256 values, and emits deterministic `colorful.rb` bytes. The workflow checks syntax with Ruby 3.4.10. The formula installs `colorful` and `colorful-lsp` together, tests `colorful --version`, and checks that the server is executable without inventing a `colorful-lsp --version` interface. The workflow attests the formula and attaches it to the GitHub Release.

The release gate compares the generated license with the workspace and both packaged crates. See [Homebrew install verification](#homebrew-install-verification) for the separate public channel checks.

The release job runs the packaged editor smoke once. That smoke builds, clean-installs, and exercises one exact VSIX, then stages and compiles the Zed source. The workflow attaches the smoke witness's exact VSIX and the Zed source archive plus checksums to the GitHub Release, publishes provenance for both, and downloads the public VSIX to prove byte equality. It does not require a marketplace account or build a second editor artifact.

The crates.io publish step is rerun-safe for already-published crate versions: it checks the crates.io registry index before each crate and continues when that exact version is already available. It must not move tags or publish from a different commit.

## Playground deployment

After the public VSIX check, the tag job sends the publishing run ID to [Pages](../.github/workflows/pages.yml) with a [repository dispatch](https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/trigger-a-workflow). The Pages workflow runs on `main` for the protected environment. It waits for that release run to succeed and builds the latest published stable tag at its verified commit. Pushes to `main` leave the site alone.

Record both workflow links. Compare the live `ref`, `version` and `commit` with the tag and its peeled commit. The Pages smoke test also checks the deployed WASM version and analyzes a sentence.

```bash
gh run list --workflow pages.yml --limit 3
gh release view --json tagName,url
git rev-parse --verify "refs/tags/$(gh release view --json tagName --jq .tagName)^{commit}"
curl -fsSL https://flyingrobots.github.io/colorful-language/build.json
```

If the final notification fails, the release remains successful with a warning. Check for an existing Pages run first. If none started or deployment failed, confirm the latest stable release has a successful tag run and correct any reported deployment failure. The following command redeploys that release publicly. It cannot select another version or deploy unreleased code.

```bash
gh workflow run pages.yml --ref main
```

## crates.io prerequisites

The eight crates publish under flat crates.io names. crates.io has no scoped package names; organization identity comes from ownership and repository links.

One-time prerequisites:

- A `CARGO_REGISTRY_TOKEN` repository secret for crates.io.
- `flyingrobots` ownership on each crate after first publish.

Validate local publishability before tagging:

```bash
cargo publish --dry-run -p colorful-core --locked
```

Dependent crates can only dry-run once their dependencies are already available on crates.io. The real release workflow handles ordered publication. crates.io versions are immutable; a bad published version is fixed by patching forward.

## Editor publication prerequisites

Publication and rollback owner: `@flyingrobots`.

The required VS Code channel is the versioned `.vsix` attached to the GitHub Release. The package smoke clean-installs that exact file before the workflow copies it into `dist/`, writes its SHA-256 sidecar, and attests the release asset. After creating the release, the workflow downloads the public asset and requires its digest to equal the smoke witness.

No `VSCE_PAT`, `OVSX_PAT`, Microsoft publisher identity, or Open VSX namespace is a release prerequisite. VS Code Marketplace and Open VSX may be added later as separately reviewed discovery channels, but their accounts, credentials, availability, and package URLs must not gate this release path. The pinned `@vscode/vsce` dependency remains a package builder only.

The required Zed artifact is `colorful-language-vX.Y.Z-zed-source.tar.gz` on the GitHub Release. An optional registry listing remains owner-submitted: a pull request to `zed-industries/extensions` adds this repository as a submodule and selects `path = "editors/zed"`. The selected directory carries its own byte-identical `LICENSE`, manifest, lockfile, source, and README. External registry acceptance does not block the tagged release.

## Post-publication verification

After the workflow succeeds, verify public availability:

```bash
gh release view vX.Y.Z --json url,tagName,name,publishedAt,assets
gh release download vX.Y.Z
shasum -a 256 -c ./*.sha256
for artifact in colorful-language-vX.Y.Z-*.tar.gz colorful-language-X.Y.Z.vsix; do
  gh attestation verify "$artifact" --repo flyingrobots/colorful-language
done
ruby -c colorful.rb
gh attestation verify colorful.rb --repo flyingrobots/colorful-language
# The SBOM is attested with the same provenance as the bytes it describes, so
# a missing or invalid attestation here fails the release gate rather than
# passing silently.
for sbom in colorful-language-vX.Y.Z-colorful-sbom.cdx.json \
            colorful-language-vX.Y.Z-colorful-lsp-sbom.cdx.json; do
  python3 -c "import json,sys; json.load(open(sys.argv[1]))" "$sbom"
  gh attestation verify "$sbom" --repo flyingrobots/colorful-language
done
node scripts/verify-editor-publication.mjs \
  --vsix colorful-language-X.Y.Z.vsix \
  --version X.Y.Z
```

Record, in the release witness, both SBOM filenames, the JSON validation result for each, and the attestation verification result for each. Running the commands is not the evidence; the recorded outcome is. An SBOM that was generated and attested but never recorded leaves the witness incomplete under DIST-9a.

```bash
cargo info colorful-core@X.Y.Z
cargo info colorful-cli@X.Y.Z
cargo install colorful-cli --version X.Y.Z --locked
colorful --version
colorful diagnose --json crates/colorful-cli/fixtures/editor-smoke-prose.txt
code --install-extension colorful-language-X.Y.Z.vsix --force
code --list-extensions --show-versions
code --uninstall-extension flyingrobots.colorful-language
tar -tzf colorful-language-vX.Y.Z-zed-source.tar.gz
```

Download every release archive and its sidecar, recompute SHA-256, and run `colorful --version` on the matching clean Linux, macOS, or Windows host. Verify the LSP version through `initialize` response `serverInfo.version`; the server does not expose a CLI version flag. Syntax-check and attest `colorful.rb`, but do not record a Homebrew install result until a public channel exists. Download the release VSIX, verify its attestation, install it into an isolated VS Code profile, and rerun the packaged Plain Text, Markdown, diagnostics, semantic-token, incremental-edit, shutdown, and missing-server oracles. Record manual removal and, when a previous compatible VSIX exists, reinstallation of that previous release asset. Verify the Zed source archive's inventory and isolated Wasm build from the release bytes; a clean Zed profile and external registry URL are optional follow-up evidence only after that listing resolves.

The packaged editor witness records an `installation-to-first-highlight` measurement from immediately before isolated VSIX installation through the first Plain Text diagnostic and semantic-token response. It records OS, architecture, CPU, logical CPU count, memory, Node, Rust, VS Code, extension, and server versions. This field is observational: network, host load, and editor startup make it unsuitable as a deterministic gate. A release witness records the measured value and environment, but the value is not a correctness threshold.

For docs-only changes, verify the deployed or published documentation surface.

Record evidence in `docs/goalposts/vX.Y.Z/verification.md`:

- release version;
- tag;
- commit;
- previous tag;
- release-prep PR;
- publish workflow run;
- GitHub Release URL;
- crates.io evidence;
- install / CLI / import smoke evidence;
- native archive checksums and `gh attestation verify` results;
- the exact GitHub Release VSIX URL, digest, manual install, and removal result;
- the Zed source-archive URL, digest, and optional external-registry state;
- clean-machine editor activation and observational timing;
- rollback rehearsal against the previous compatible set;
- known omissions or follow-up issues.

### Homebrew install verification

[Issue #37](https://github.com/flyingrobots/colorful-language/issues/37) tracks the public channel. These are operator checks for a reviewed tap once one exists. The release profile currently names only a GitHub Release asset. Record formula checks separately from installation results.

1. Verify the formula and both native archives against the release tag using the [post-publication checks](#post-publication-verification). Compare each formula URL and SHA-256 with the corresponding archive. Check that the formula license agrees with `Cargo.toml` and the packaged `LICENSE`. The published v0.4.3 formula fails this check. Leave that asset intact and use a corrected release for the installation trial.
2. Use a disposable, clean Homebrew machine on each supported platform. Start with neither executable on `PATH`. Set `FORMULA` to the [fully qualified formula name](https://docs.brew.sh/How-to-Create-and-Maintain-a-Tap#direct-installation-recommended) from the reviewed tap. Run `brew install "${FORMULA:?}"` and [`brew test "${FORMULA:?}"`](https://docs.brew.sh/Formula-Cookbook#add-a-test-to-the-formula). The test checks the CLI version and server executable bit. Check that `command -v colorful` and `command -v colorful-lsp` select the Homebrew installation. Compare `colorful --version` and the server’s `initialize` result at `serverInfo.version` with the release. Check that editor settings and extensions stayed unchanged.
3. For an upgrade trial, snapshot a disposable machine running the previous verified pair. Run `brew update`, inspect `brew upgrade --dry-run "${FORMULA:?}"`, then run `brew upgrade "${FORMULA:?}"`. Repeat the formula test, paths and version checks against the new release.
4. For rollback, retain the results outside the disposable machine first. Restoring its snapshot discards all changes since the snapshot. Restore it, then verify both paths and both previous versions again.

Record the tap revision, release URLs, checksums, platform, commands, resolved paths and results for each trial. A successful syntax check alone leaves clean installation, upgrade and rollback unverified.

## Failure handling

- **Tag exists, no GitHub Release published:** Do not move the tag. Fix the workflow and rerun publication for the same tag. Until publication completes, the witness on `main` stays in the `tagged` phase with its publication evidence unavailable; the packet check rejects `pre-publication` on any commit after the tagged one. This applies only when the defect is outside the tagged tree; if the tagged tree itself cannot pass admission, follow the next entry instead.
- **Tag exists, and its own tree cannot pass admission:** a tag run checks out the tagged commit and runs the workflow and scripts from that commit (`.github/workflows/release.yml`), so a fix on `main` is never seen by a rerun of the same tag. Recognise the case when the failure is in the `Validate release admission` job and the same check fails when you run it from a clone checked out at the tag (for example `node scripts/check-release-packet.mjs` and `node --test scripts/check-release-packet.test.mjs`), while the same check passes on `main`. `v0.4.0` is this case: its packet self-test and packet check reject the tagged tree. In this case:
  - Do not rerun the tag workflow; the rerun cannot pass.
  - Do not move, delete, or recreate the tag, and publish nothing from it.
  - Patch forward: fix the defect on `main`, and release under a new version through the normal flow. The abandoned tag stays the baseline for scope reconciliation, because its tree holds the reviewed scope; the last published version stays the baseline for user-facing notes and the changelog preface, because users never received the abandoned version.
  - Move the witness for the abandoned tag from `tagged` to the terminal `abandoned` phase on `main`, as [Witness phase transitions](#witness-phase-transitions) describes: record publication and public verification as not applicable, complete the retrospective, and name the forward version. `v0.4.0` is at `abandoned` today, with `v0.4.1` as its forward version ([#387](https://github.com/flyingrobots/colorful-language/issues/387)).
- **Some crates published, another failed:** Do not move the tag. Fix the failing path and rerun. Already-published crates should be verified, not republished with different contents.
- **Editor release verification failed:** Do not move the tag, rebuild the VSIX, or replace the public asset with different bytes. If the GitHub Release VSIX differs from the smoke-tested digest, mark the release affected and cut a patch release plus incident documentation. If the bytes match, record the verification and continue the clean-install and removal witness.
- **Zed submission failed review:** keep the GitHub Release records intact, correct the source extension on `main`, and patch forward. Do not retarget the external submodule to unreviewed or moving source.
- **GitHub Release failed:** Do not move the tag. Rerun release creation or fix the workflow for the same tag.
- **Homebrew formula generation failed:** Do not publish an unverified formula or regenerate it from different bytes. Repair the generator or native artifact set on `main` and patch forward; no tap currently needs rollback.
- **Published artifact is bad:** Do not move the tag. Cut a patch release from `main`; yank only when safe and appropriate.
- **Wrong commit tagged locally:** if the tag has not left the machine, fix it locally.
- **Wrong commit pushed:** treat it as public and patch forward unless maintainers can prove nobody could observe it.
- **Credentials or provenance failed:** stop publication, fix identity or permissions, and rerun from the same tag.
- **Security issue discovered:** stop normal flow and switch to security release handling.

Rollback means reinstalling the previous compatible, publicly verified server archive and editor package while a patch-forward release is prepared. Record the previous tag, archive and VSIX digests, registry versions, clean-profile activation result, and restored first-highlight behavior. Do not move the tag, replace registry bytes, overwrite an attestation, or point users at an unreleased branch.

## Release types

- **Planned release:** versioned tracking issue, thesis, scoped issues, goalposts, full release-prep PR, full validation, publication evidence, retrospective.
- **Patch release:** short thesis, changelog entry, version metadata, validation, publication evidence, lightweight retrospective or release tracking update.
- **Emergency release:** abbreviated planning is allowed, but immutable tag, proportional validation, verification, retrospective, and fallout issues still apply.
- **Security release:** restricted tracking when needed, clear patched versions, verification evidence, and post-disclosure docs where appropriate.
- **Prerelease:** alpha, beta, or rc artifacts. They must not be treated as the stable release.
- **Docs-only release:** only when docs are part of the public artifact. It still needs validation and deployed/public docs verification.

## Retrospective

Run the retrospective immediately after tag, publication, and verification are complete. Do not start the next planned release train until this exists.

Template:

```markdown
# Release retrospective: vX.Y.Z

Date:
Release type:
Release thesis:
Tag:
Commit:
Release PR:
Publish run:
GitHub Release:

## Released

User-facing behavior:
Runtime/API changes:
Docs changes:
Release tooling changes:
Dependency changes:
Registry evidence:

## Not released

Planned items moved forward:
Blocked items:
Intentional cuts:
Accidental omissions:

## Plan versus actual

Shipped as planned:
Slipped:
Expanded:
Changed direction:
Why:

## What went well

1. ...
2. ...
3. ...

Why these are repeatable:

## What should improve

1. Problem:
   Mitigation:
2. Problem:
   Mitigation:
3. Problem:
   Mitigation:

## Fallout issues

- ...

## Next release recommendation

Suggested next version:
Suggested thesis:
Suggested first active slice:
```

Every fallout issue should explain why it matters, cite the evidence, name the target milestone when known, define done, and carry the repo's live issue axes.

## Adoption gaps

The Continuum target shape includes an autotag workflow and richer issue / goalpost gates. This repository does not have those yet. Until they land:

- manual annotated tags remain the release trigger;
- `scripts/release-preflight.sh` is the final manual guard;
- release owners must verify the release-tracking issue, goalpost, and slice hygiene manually;
- release asset reruns remain conservative; if a GitHub Release exists but is missing assets, inspect the release before uploading replacements;
- retrospectives and fallout issues are maintainer responsibilities.
