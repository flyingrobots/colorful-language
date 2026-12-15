# Changelog

All notable changes to this project are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- **Regular verb conjugation lookup (`colorful-lexicon`).** `SeedOpenClassLexicon`
  now resolves regular English verb inflections (`-s`, `-es`, `-ies`, `-ed`,
  `-d`, `-ied`, doubled-consonant `-ed`/`-ing`, and silent-`e` drop
  `-ed`/`-ing`) from known base verb stems in `OPEN_CLASS_WORDS`, plus missing
  literary verbs (`admire`, `animate`, `caress`, `embrace`, `submit`,
  `twinkle`) and ambiguous `mark` (`marked`/`marking` resolve as `Verb` while
  `mark`/`marks` remain context-disambiguated) (#480).

### Fixed

- **Adjacent quoted sentence segmentation (`colorful-parse`).** `ProseParser`
  no longer absorbs an immediately adjacent opening quotation mark after a
  sentence-ending closing quote (`“One.”“Two.”`, `"One.""Two."`), while
  preserving nested straight closers (`"'Hi.'"`) and German-style low-opening
  quotations (`„Hi.“`) (#475).

### Changed

- **Coverage floor carried forward from 0.4.0.** The versioned coverage policy
  in `.github/coverage-policy.json` is unchanged across the release boundary:
  exact uncovered-line ceilings ratchet the 94.00% measured baseline recorded
  for 0.4.0, under the same conservative 92% workspace line floor and the same
  CLI, LSP, and optional Vale process-transport floors. This entry records the
  baseline in force for work in progress; it is not a new measurement, and the
  figure moves only when `.github/coverage-policy.json` is updated through
  review.

## [0.4.3] - 2026-12-14

### Added

- **Interactive installer (`scripts/install.sh`).** Single-entry installer for
  the `colorful` CLI, `colorful-lsp`, and editor integrations.

- **Experimental WebAssembly build of `colorful ir` (unpublished).** The new
  `colorful-wasm` crate compiles the production analysis stack to
  `wasm32-unknown-unknown` and returns the exact `colorful ir` stdout bytes
  through a plain C ABI and a dependency-free JavaScript loader, proven
  byte-identical to the native CLI by `crates/colorful-wasm/js/parity.test.mjs`.
  Its `#[no_mangle]` exports are the first registered source-policy exception
  (ADR-0007, Proposed), pending architecture review. The CLI is unchanged.

### Changed

- **Expanded `colorful-lexicon` open-class coverage and deterministic morphology fallback.**
  `SeedOpenClassLexicon` and `ContextualOpenClassAnnotator` now cover common
  English nouns, verbs, adjectives, adverbs, and ambiguous noun/verb/adjective
  forms, plus deterministic derivational and context-gated inflectional suffix
  rules with explicit exception lists, updating CLI/LSP/WASM open-class token
  counts while preserving closed-class and numeric precedence.

## [0.4.2] - 2026-12-13

`v0.4.2` is the first installable release of the 0.4 line and the
patch-forward release for the `v0.4.1` tag (`3cd2772`), whose publish workflow
run `45793654064` failed during `cargo publish -p colorful-core --locked`
because generated `sbom.json` files were left untracked in the crate
directories. `v0.4.2` carries the `0.4` Rust source unchanged plus the SBOM
working-tree cleanup, security/dependency refreshes, and CI policy fixes below.

### Changed

- **Version 0.4.2
  ([#455](https://github.com/flyingrobots/colorful-language/issues/455)).**
  All eight release version sources in `.continuum/release.yml` move to `0.4.2`;
  editor adapters keep `colorful-lsp` `>=0.4.0 <0.5.0`.
- **Clean release SBOM working tree
  ([#447](https://github.com/flyingrobots/colorful-language/issues/447)).**
  `.github/workflows/release.yml` removes generated `sbom.json` files after copying
  the `dist` CycloneDX artifacts so `cargo publish --locked` sees a clean working tree.
- **Abandoned `v0.4.1` witness and security/dependency refreshes
  ([#453](https://github.com/flyingrobots/colorful-language/issues/453),
  [#444](https://github.com/flyingrobots/colorful-language/issues/444),
  [#440](https://github.com/flyingrobots/colorful-language/issues/440),
  [#450](https://github.com/flyingrobots/colorful-language/issues/450),
  [#335](https://github.com/flyingrobots/colorful-language/issues/335)).**
  Transitioned `docs/goalposts/v0.4.1/verification.md` to `abandoned` with
  `v0.4.2` as its forward version; updated `serde_json` to `1.0.157`,
  `proptest` to `=1.12.0`, `toml` to `1.2.3`, `mdast-util-gfm-table` to
  `2.0.1`, GitHub Actions pins, and `editors/vscode` (`vscode-languageclient`
  `11.0.1`, `@vscode/vsce` `4.1.1`, `esbuild` `0.28.2`, `minimatch ^11.0.9`
  override).

## [0.4.1] - 2026-11-26

`v0.4.1` is the first installable release of the 0.4 line and the
patch-forward release for the `v0.4.0` tag. The annotated `v0.4.0` tag was
pushed on 2026-11-24, but its publish workflow failed at admission validation,
so `v0.4.0` was tagged and never published: no crate, archive, VSIX, Zed
source archive, Homebrew formula, or GitHub Release exists for it. `v0.4.1`
carries the `v0.4.0` source unchanged plus the release-process changes below.
For anyone upgrading from `v0.3.0`, the `0.4.0` section below lists the
product changes that first ship in `0.4.1`, including the breaking API changes
to `colorful_ir::vocabulary` lookups, `colorful_ir::from_classification`,
`colorful_ir::ValidationError`, and `Rule`.

### Changed

- **Version 0.4.1
  ([#388](https://github.com/flyingrobots/colorful-language/issues/388)).**
  The workspace, the VS Code and Zed adapters, and the workspace crate entries
  in `Cargo.lock`, `editors/zed/Cargo.lock`, `editors/vscode/package-lock.json`,
  and `fuzz/Cargo.lock` move to 0.4.1, with no dependency change. The v0.4.1
  packet and pre-publication witness name `v0.4.0` as the previous tag for
  scope and say that it was never published; the editor adapters still accept
  `colorful-lsp` `>=0.4.0 <0.5.0`.
- **Review bot label allowlist
  ([#371](https://github.com/flyingrobots/colorful-language/issues/371)).**
  A new `.coderabbit.yaml` turns on CodeRabbit issue auto-labelling with an
  explicit `labeling_instructions` list that omits `slice` and `epic`, because
  the roadmap check treats `slice` as authoritative. A repository test checks
  that the file parses and omits both labels. CodeRabbit's documentation says
  the bot then suggests only the listed labels, so labels outside the list are
  not expected to be suggested; whether the bot honours the file is a hosted
  check recorded on the issue.
- **Runbook path for a tag whose own tree cannot pass admission
  ([#384](https://github.com/flyingrobots/colorful-language/issues/384)).**
  `docs/RELEASING.md` now says that a same-tag rerun cannot pass when the
  defect is inside the tagged tree, because a tag run uses the workflow and
  scripts of the tagged commit; that the tag is not moved or republished; how
  to recognise the case; and that the release is patched forward under a new
  version. The witness for such a tag, `v0.4.0` today, stays at `tagged` until
  the terminal state tracked in
  [#387](https://github.com/flyingrobots/colorful-language/issues/387) lands.
- **`fuzz/Cargo.lock` is a release version source
  ([#385](https://github.com/flyingrobots/colorful-language/issues/385)).**
  `.continuum/release.yml` and the version-source check now cover the eight
  workspace crate versions in `fuzz/Cargo.lock`. A stale entry fails with
  `fuzz/Cargo.lock has <crate> <version>; expected <workspace version>` instead
  of a late `--locked` lockfile error. No version or lockfile changed.

### Added

- **Abandoned witness phase
  ([#387](https://github.com/flyingrobots/colorful-language/issues/387)).**
  The release packet check has a terminal witness phase, `abandoned`, for a
  public tag whose publication was abandoned. Only a `tagged` witness may move
  to it, and no phase may follow it. It requires the annotated target tag to
  resolve, records publication and public verification as
  `Evidence state: not applicable.` with no completed or public evidence,
  requires a completed retrospective, and names exactly one
  `Forward version:` newer than the witness's own. The predecessor rule now
  admits a new train after `retrospected` or `abandoned`. The v0.4.0 witness
  moved to `abandoned` with a completed retrospective of the failed
  publication and `v0.4.1` as its forward version, so a 0.4.1 target passes
  the predecessor rule.

- **Release workflow dry run.** A manual `workflow_dispatch` run of the release
  workflow on `main` now runs admission, the three native builds, SBOM
  generation, Homebrew formula generation, and editor packaging and smoke
  without publishing anything. The event selects the mode; there is no dispatch
  input. Attestation, crates.io publication, GitHub Release creation, and the
  public VSIX check run only on a pushed tag. A dry run derives its release tag
  from the workspace version and is refused outside `main`; a tag run still
  takes its version from the tag and must match the workspace, changelog, and
  packet. The distribution policy rejects a dry-run condition that could switch
  publication off on a tag run, any repository secret on a step a dry run
  reaches, and any job token passed to such a step explicitly. The job token
  still reaches `actions/checkout`, `actions/setup-node`, and
  `ruby/setup-ruby` through their default inputs on a dry run, checkout does
  not persist it, and a dry run's jobs still hold their reviewed write grants.
  Final preflight is now followed by a green dry run before a release tag
  ([#374](https://github.com/flyingrobots/colorful-language/issues/374)).

### Fixed

- **Current references say v0.4.0 is tagged and unpublished
  ([#386](https://github.com/flyingrobots/colorful-language/issues/386)).**
  `docs/README.md`, `README.md`, `ROADMAP.md`, and the v0.4.0 witness no
  longer say the tag is missing: the annotated `v0.4.0` tag exists at
  `bc17f09`, its publish workflow failed at admission validation, and no
  crate, archive, VSIX, or GitHub Release was published. The documentation
  spine test now expects that wording.
- **Release packet check admits a tagged, unpublished release.** The packet
  check rejected every tag workflow run, because the tagged commit's witness
  declares `pre-publication` while the workflow checks it with the tag
  present. The check now admits `pre-publication` on the exact commit the
  annotated target tag resolves to and still rejects it on any later commit.
  A new witness phase, `tagged`, between `pre-publication` and `published`,
  records that the annotated tag exists while publication evidence is
  unavailable; the check admits it only while that annotated tag resolves
  from the checked history, and the phase order still forbids regression.
  The v0.4.0 witness now declares `tagged` and records that the v0.4.0 tag
  workflow failed at packet admission and published nothing
  ([#370](https://github.com/flyingrobots/colorful-language/issues/370)).
- **Release packet check judges the predecessor witness by its phase.** The
  check admitted a new release train whenever the previous release's witness
  contained one `Retrospective status: completed` line, so a `tagged` witness
  with that line appended was accepted as a predecessor even though the same
  witness fails the phase rules when checked as the current release. A
  predecessor newer than v0.3.0 must now pass the full witness phase matrix
  for its own version, previous tag, and annotated tag commit, and must be at
  `retrospected`; v0.1.0 through v0.3.0 keep the completed-retrospective check
  ([#383](https://github.com/flyingrobots/colorful-language/issues/383)).

## [0.4.0] - 2026-11-24

### Added

- **Coverage ratchet delta summary.** The coverage policy checker now renders
  one deterministic table for the workspace and every monitored transport
  file: current covered/total lines, measured baseline, floor, uncovered-line
  ceiling, and signed deltas, with each regressed row marked by the same error
  category the gate exits on. It prints a plain table on standard output and,
  in the required `Rust coverage` job, appends the same rows as Markdown to the
  GitHub job summary. The summary is advisory presentation over the existing
  validator; error categories, exit status, and the JSON and HTML artifact are
  unchanged.
- **Canonical built-in language fixtures.** A five-line full-spectrum demo uses
  every seed open-class word while producing all eight LSP token types, no
  unstyled words, and no lint findings. Its exhaustive showcase companion
  exercises every current presentation role, the supported contextual
  decisions for `book`, `record`, `lead`, and `fast`, deliberate non-findings,
  and all four built-in lint rules. Real-CLI contracts pin their source identity,
  projection coverage, ambiguity decisions, and lint behavior while keeping
  specialized boundary, protocol, external-adapter, and performance evidence
  separate.
- **Attested software bill of materials.** The tag workflow now generates one
  CycloneDX SBOM per shipped binary (`colorful` and `colorful-lsp`) using an
  exact pinned `cargo-cyclonedx`, writes them into `dist/` so they publish as
  release assets,
  and attests it alongside the Homebrew formula, VSIX, and Zed source archive so
  it carries the same GitHub/Sigstore provenance as the bytes it describes.
  Generation is ordered after the native archives are downloaded and before
  attestation, so the documents ship beside the artifacts they cover and cannot
  be published unattested. One SBOM per binary rather than one per release
  because `cargo-cyclonedx` emits per-package documents with no
  aggregate-workspace mode, and the CLI's dependency graph does not contain the
  LSP's. Deterministic release-topology mutations reject a
  removed generation step, an unpinned tool, output written outside `dist/`, a
  step reordered before the native download, and an attestation that omits the
  SBOM. Build provenance attestation already shipped; this closes the
  bill-of-materials half.

- **Monotonic release-witness evidence gates.** The active release packet now
  advances through explicit pre-publication, published, verified, and
  retrospected states. Publication requires an available annotated target tag,
  the full commit behind that tag, an immutable publish-workflow run, and the
  exact GitHub Release URL; public verification requires dated passed
  verification and rollback or patch-forward results; retrospective closure
  requires completed plan-versus-actual, fallout, repeatable-wins, and
  next-recommendation entries. Deterministic mutations reject skipped phases,
  regression below the available branch-base witness, later-phase claims,
  literal-block evidence hidden behind an unavailable state, stale unavailable
  placeholders, malformed identities, and incomplete evidence with
  `E_RELEASE_PACKET_EVIDENCE`; an existing but unreadable branch-base authority
  fails with `E_RELEASE_PACKET_IO`. Historical v0.1.0 through v0.3.0 witnesses
  retain their original readable shapes.
- **Fail-closed v0.4.0 release packet admission.** A version-derived packet and
  staged verification witness now define the release thesis, SemVer decision,
  must-ship, may-slip, and excluded scope, bounded goalposts, slice inventory,
  non-claims, rollback posture, and acceptance evidence before a versioned
  release tracker can exist. Deterministic policy mutations reject missing
  files, untagged, unreachable, stale, or ambiguous identity drift, incomplete
  sections, undeclared scope buckets, asymmetric slice inventories, unbounded
  or duplicate goalposts, unmapped acceptance evidence, contradictory
  pre-publication status or linked evidence, and dormant, reversed,
  conditional, failure-tolerant, or unreachable CI, tag-admission, and
  local-preparation wiring with stable path-addressed categories. Exact target
  tokens, reference-style slice links, and structurally parsed GFM tables share
  the same admission boundary.
- **Automation-satisfiable GitHub Actions pin authority.** The checked-in
  workflow family now owns reviewed full-SHA action pins and release comments,
  rejects partial or inconsistent updates deterministically, and lets
  coordinated workflow-only refreshes satisfy coverage, security, and
  repository-maintenance semantics without duplicating mutable release SHAs in
  checker code. The reviewed workflow set advances checkout to 7.0.1,
  setup-node to 7.0.0, markdownlint-cli2-action to 24.1.0,
  install-action to 2.85.4, upload-artifact to 7.0.1, and attest to 4.2.1.
- **Root Cargo compatibility automation policy.** Weekly root Cargo patch
  updates remain grouped, while other minor and major updates stay
  independently reviewable. Dependabot ignores only DashMap SemVer-major
  updates while the workspace retains the reviewed `tower-lsp = "0.20"` and
  `dashmap = "5.5.3"` declarations. Deterministic policy mutations reject a
  missing or broadened update boundary, malformed manual exclusions, and stale
  manifest ownership before automation can silently reverse the compatibility
  decision.
- **VS Code extension-host declaration policy.** One reviewed runtime policy
  binds the minimum VS Code 1.91.0 package-smoke host, Electron 29.4.0, Node
  20.9.0, the exact TypeScript-compatible `@types/node` 20.19.43 manifest and
  lockfile release, an isolated minimum-host API compile, strict TypeScript
  declaration checking, current editor references, and Dependabot automation.
  Deterministic mutations reject declaration drift, unsupported host APIs, a
  missing all-update freeze, weakened compiler checking, or stale
  documentation before unsupported APIs can enter the extension build.
- **Independent goalpost and release-train ownership.** GitHub milestones remain
  the product and architecture goalpost axis, while each release train uses one
  versioned tracking issue and packet. Slice issues therefore keep their
  goalpost milestone instead of being moved into a competing version bucket.
  The repository and release profiles, contributor/agent guidance, roadmap,
  and release references document that split.
  `scripts/release-profile-check.sh` and
  `scripts/check-repository-maintenance.mjs`, backed by deterministic
  maintenance mutations, reject a reintroduced release-milestone format or
  stale ownership claim.
- **Verified Homebrew formula release asset.** Tagged releases now derive one
  deterministic `colorful.rb` from the already-built Linux x86-64 and Apple
  Silicon archives, require canonical SHA-256 sidecars, stream the archive bytes
  to reject missing or mismatched inputs, syntax-check the formula, and attest
  it with the editor artifacts. Formula syntax evidence runs on exact Ruby
  3.4.10 through a full-SHA-pinned setup action rather than the runner's ambient
  runtime. The formula installs the synchronized `colorful` and `colorful-lsp`
  binaries without inventing a server CLI version flag. CI, release
  preparation, and tag admission run the same generator and workflow-policy
  mutations. No public tap or `brew install` claim exists yet; #37 retains
  publication, clean-machine upgrade, and rollback proof.
- **Governed repository public posture.** A versioned repository profile now
  keeps Issues and milestones as the delivery authority, points the public
  homepage at the maintained README, and prevents unowned Discussion categories
  from being advertised as support or design intake. The same profile assigns
  release, credential, and rollback ownership to `@flyingrobots`, inventories
  the three publication secrets and release evidence, and forbids claiming a
  deployment environment before a real release can move all credentials
  atomically.
- **Signed native and editor distribution machinery.** Tagged releases now
  build `colorful` and `colorful-lsp` natively for Linux x86-64, Apple Silicon,
  and Windows x86-64, package matching release metadata and SHA-256 sidecars,
  and publish GitHub/Sigstore provenance for every archive. The release job
  clean-installs one exact VSIX, records an observational
  installation-to-first-highlight witness with host/toolchain identity, reuses
  those exact bytes as the attested GitHub Release VSIX, and packages the
  licensed Zed source tree without manufacturing a second editor artifact.
  Exact lockfile-backed package tooling, commit-time-normalized reproducible
  VSIX bytes, a public-release SHA-256 parity check, an accessible
  text-equivalent visual demo, and deterministic policy mutation tests protect
  the workflow. Marketplace publisher secrets and commands no longer gate the
  tag path, and the unused Open VSX publisher client and license exception are
  removed. Public GitHub Release editor, Zed-registry, and new platform-install
  claims remain withheld until a tagged release supplies real URLs,
  clean-machine evidence, and rollback results.
- **Coordinate-preserving Markdown prose analysis.** The CLI `.md`/`.markdown`
  lint and ANSI file paths and LSP `markdown` language ID now share one format
  adapter outside `colorful-core`. Fenced and indented code, inline code,
  opening YAML/TOML front matter, parser-admitted link destinations and
  reference identifiers (including quoted titles and duplicate reference
  definitions), and HTML blocks receive a byte-/UTF-16-equivalent mask before
  one parse, classification, and lint pass. Block masks retain an unstyled
  sentence boundary, and the LSP fails closed if the analysis view cannot
  project safely onto the source.
  Diagnostics and semantic roles therefore exclude reviewed non-prose regions
  without moving source positions or bridging excluded blocks; Plain Text,
  stdin, and public string colorization helpers keep the historical
  whole-document behavior. Canonical IR and `diagnose --json` also remain
  format-neutral whole-source projections. The `colorful-parse` Markdown module
  is opt-in; CLI/LSP enable it explicitly. Unit, cross-surface, real stdio, real
  CLI, and packaged-editor fixtures pin the policy across incremental
  generations.
- **Packaged editor and LSP lifecycle evidence.** One checked-in JSON-RPC
  transcript now drives the real `colorful-lsp` binary through the complete
  open/change/tokens/diagnostics/close/shutdown lifecycle for Plain Text and
  Markdown. CI builds one bundled VSIX for the GitHub Release, installs it in
  an isolated pinned VS Code 1.91.0 profile, exercises activation and
  incremental diagnostics, verifies theme-fallback scopes, and records a
  stable missing-server category from persisted logs. The same gate stages the
  exact Zed registry-source inventory with its lockfile and license, builds it
  to Wasm in isolation, and documents the remaining clean-profile Zed host
  oracle without claiming a nonexistent headless installation surface. The
  dependency-review gate admits the resulting packaging toolchain through a
  reviewed permissive-license set and exact-version exceptions that do not
  enter the dependency-free VSIX.
- **Synchronized editor/server release compatibility.** The Cargo workspace,
  VS Code manifest and lockfile, Zed extension manifest, and standalone Zed
  crate and lockfile now share one release version. The release profile
  declares every source plus a stable same-pre-1.0-minor `colorful-lsp`
  compatibility rule, and a deterministic policy suite rejects source
  drift, prereleases, potentially breaking next-minor servers, incomplete
  profile inventory, or missing CI/release wiring. Pull-request CI, release
  preparation, and tag publication run the same checker.
- **Optional Vale v3 analyzer comparison.** A non-publishable
  `colorful-vale` outer crate now discovers an explicitly configured Vale v3
  executable, isolates ambient global configuration, bounds and cancels the
  process, selects an explicit stdin document extension, validates its
  JSON/Unicode coordinates, and prepares deterministic namespaced Colorful
  findings for the existing pure `Analyzer` port. Missing
  configuration, unavailable engines, unrecognized version output, incompatible
  engines, timeout, cancellation, process failure, excessive output, invalid
  UTF-8, malformed alerts, and source mismatch remain distinct typed failures
  with no silent built-in fallback. Additive Vale v3 fields remain compatible,
  while duplicate or unexpected source keys fail with bounded redacted
  messages. Unix startup retries only transient executable-busy failures under
  a 50 ms cap. Unix invocations own dedicated process
  groups so timeout and cancellation terminate configured wrappers and their
  descendants before captured output is joined. Process fixtures prove CLI/LSP
  parity and semantic-token/canonical-IR non-interference; a retained
  checksum-verified Vale 3.14.2 smoke output anchors the mock contract. The
  default CLI/LSP dependency graphs remain offline and Vale-free.
- **Schema-generated portable IR admission.** Every registered
  `colorful.syntax/v1` generation now derives a dependency-free JavaScript
  structural validator from its compatibility-selected GraphQL SDL. Graft and
  the independent consumer carry byte-identical generated runtimes for exact
  fields and presence, primitive and list types, nullability, enum membership,
  and signed GraphQL `Int` bounds; CI and release regeneration reject drift or
  reintroduced handwritten shape tables. Generated failures retain the
  adapters' existing shape categories, while source identity, UTF-8 range,
  token-axis, graph, derivation, and refusal rules remain named semantic
  stages. The independent burden ledger now reports 249 authored IR adapter
  lines separately from 862 unique / 1,724 committed generated lines, so
  generated bytes do not masquerade as an authored maintenance reduction.
- **Explicit `colorful.syntax/v1` wire-generation authority.** One canonical
  manifest now records the exact `v0.2.1`, `v0.3.0`, and current workspace
  contract/schema/vocabulary tuples, schema-hash modes, predecessors,
  compatibility decisions, sorted optional-field wire shapes, and migration
  evidence. Tagged generations are pinned to their immutable tag commits and
  historical contract bytes; accepted migration evidence is restricted to
  reviewed oracles invoked by both CI and release preparation. A deterministic
  mutation gate rejects duplicate identities, missing predecessors, cycles,
  unsupported decisions, missing evidence, stale copies, and an unregistered
  current identity. A strict SDL-delta oracle admits only
  additive nullable fields and their newly reachable types inside v1; required
  additions, removals, reinterpretations, existing-enum changes, and unsupported
  GraphQL syntax require review and a new contract version. The standalone
  consumer no longer trusts a release label or profile-local
  `openClassKindField` switch; it derives wire behavior from the full tuple and
  rejects self-consistent unknown generations. Regeneration, CI, Cargo
  packaging, and release preparation enforce byte-identical Rust-package and
  independent-consumer copies.
- **Independent `colorful.syntax/v1` consumer evidence.** A zero-dependency Node
  package now validates contract, schema, vocabulary, source, shape, axes, and
  UTF-8 ranges before rendering deterministic Markdown role spans. Real
  `v0.2.1` and `v0.3.0` artifacts prove migration across two released v1
  generations; the v0.3.0 IR, ANSI, and LSP paths produce byte-identical
  reports; and an isolated-copy CI/release witness proves the package does not
  depend on Cargo artifacts or ambient modules. A reproducible integration-
  effort ledger applies the reviewed cost/correctness rule and retains stable
  v1 while keeping additional contract surface frozen.
- **Seeded property and fuzz boundary evidence.** One pinned 256-case corpus now
  exercises valid Unicode, parser/annotator range legality and source
  reconstruction, all nine typed malformed-classification failures, successful
  IR projection plus canonical JSON round-trip, exact received-IR mutation
  failures, and CLI/LSP coordinate parity. Four checked-in fuzz targets remain
  manual, time-based evidence; a deterministic policy suite locks both
  dependency graphs, the seed, runner, target inventory, commands, and blocking
  CI/release wiring.
- **Bounded IR validator mutation evidence.** A pinned `cargo-mutants` 27.0.0
  corpus now exercises 80 reviewed mutations across the public validator,
  seven validation stages, and their range, graph, and token-axis helpers.
  CI and local release preparation reject inventory drift, survivors, and
  timeouts; the first run exposed and seeded a regression for a cycle reached
  through an unvisited DFS child.
- **Enforced IR validator complexity.** Production `colorful-ir` code now opts
  into Clippy's cognitive-complexity lint at a workspace threshold of 10.
  Refactored structure-graph and token-axis validation helpers remain within the
  budget, and a deliberate over-budget fixture proves the named CI and local
  release-preparation check fails closed when the policy is effective.
- **Pinned workflow-security analysis.** Local release preparation and a
  read-only required security job now run `zizmor` 1.28.0 offline across every
  checked-in GitHub Actions workflow while retaining `actionlint` for syntax
  and schema validation. Deterministic fixtures reject persisted checkout
  credentials and workflow-level write permissions with stable categories.
  The versioned policy binds the analyzer identity, invocation, and sole
  crates.io release-token exception; all workflow checkouts now disable
  credential persistence, template expressions enter shell steps through the
  environment, hung analyzer subprocesses fail closed after 60 seconds,
  superseded CI runs cancel, and tag releases no longer restore a shared build
  cache.
- **Runnable public API evidence.** Concise doctests now exercise the public
  `Parser`, `Annotator`, `Analyzer`, IR producer, and fallible vocabulary
  boundaries. A deterministic policy test prevents any named example or the
  explicit, unconditional, blocking
  `cargo test --doc --workspace --locked` CI step from disappearing silently,
  and release preparation runs the same gate.
- **Ratcheted Rust coverage evidence.** A required, full-SHA-pinned CI job now
  measures the workspace with all features and targets, uploads machine-readable
  JSON plus browsable HTML, and enforces a conservative 92% workspace line
  floor. Exact uncovered-line ceilings ratchet the 94.00% measured baseline,
  while separate CLI, LSP, and optional Vale process-transport floors prevent a
  high workspace average from hiding boundary regressions. The versioned policy
  excludes no generated or authored Rust source and can change only through
  review.
- **Cross-stage performance and allocation evidence.** A release-mode harness
  now measures parsing, contextual annotation, mandatory classification
  validation, lint analysis, guarded IR projection, canonical serialization,
  and fail-closed IR validation independently over the same fixed 899-byte and
  45-KB corpora used by the existing Criterion benches. The versioned baseline
  records median latency, derived throughput, allocation count and bytes,
  corpus hashes, source commit, host, toolchain, and an advisory 25% latency /
  10% allocation review policy. Deterministic CI validates the report and its
  links to the existing semantic-token, incremental-edit, and Graft authorities
  without rerunning noisy timings.
- **Measured LSP service envelope.** A release-mode process harness drives the
  real server at 100 KiB, 1 MiB, 5 MiB, and 10 MiB through open, diagnostics,
  cached tokens, single-character changes, rapid versioned edits, and four
  concurrent full-token requests. A versioned `colorful/metrics` request exposes
  queue, cancellation, stale-result, limit, accepted-result, and failure
  counters. The reviewed baseline records exact corpus hashes, timings,
  throughput, peak server RSS, hardware, operating system, and Rust/Node
  toolchains; all supported 5 MiB legs meet the declared SLO, while 10 MiB
  fails fast with `colorful/document-too-large` and empty tokens. Deterministic
  CI validates the report contract without gating on noisy wall-clock reruns.
- **Executable roadmap-to-issue reconciliation.** Invisible primary-disposition
  markers give every open non-epic slice one active or parked execution home
  while preserving delivered history and non-owning cross-references. Fixture-
  backed mutation tests report stable path-addressed errors for missing,
  duplicate, stale, or unknown inventory entries. The required documentation
  job reconciles pull-request state, including issues the PR will close, and a
  separate weekly maintenance workflow checks live default-branch state without
  making GitHub access a prerequisite of the offline gate. Intentionally
  malformed snapshot evidence uses a non-JSON fixture extension so general
  repository tooling does not mistake the negative bytes for valid JSON.
- **Tested repository maintenance governance.** Structured bug and feature
  intake remains directly actionable while support and exploratory design route
  to Discussions. A full-SHA-pinned security workflow now runs locked advisory,
  license, and source policy across every Cargo workspace, reviews new pull-
  request dependencies, and analyzes Rust plus JavaScript/TypeScript with
  CodeQL. Mutation-tested policy evidence keeps the issue forms, Discussion
  routes, exact `cargo-deny` version, security events, dependency thresholds,
  license allowlists, release-preparation wiring, and solo-safe `CODEOWNERS`
  posture from drifting.
- **All-workspace Rust advisory evidence.** A single repository command scans
  the locked dependency graph for both the root Rust workspace and the
  standalone Zed adapter. The first run exposed and removed the Zed lockfile's
  `anyhow 1.0.102`, affected by `RUSTSEC-2026-0190`, without broadening the
  dependency update.
- **Grouped, mutation-tested dependency updates.** One weekly Dependabot policy
  now keeps GitHub Actions, the root and standalone Zed Cargo workspaces, root
  Node evidence tooling, and the VS Code adapter in separate review and
  rollback groups. A deterministic checker scans every workflow for full-SHA
  action references and same-line release comments by parsed YAML key rather
  than source formatting, rejects update-source, cadence, grouping, or manual
  shared-dependency drift, and runs in CI and release preparation. Both npm
  lanes exclude TypeScript so its exact cross-graph evidence pin advances only
  in one coordinated manual change. Remote Docker actions must use immutable
  SHA-256 image digests with same-line image-version comments rather than
  mutable tags.
- **Enforced protected-branch CI contract.** The live `mainline` ruleset now
  requires the documentation, Rust, Cargo package, IR round-trip, and editor
  compilation GitHub Actions contexts with strict default-branch freshness.
  Source-controlled drift evidence and a tested recovery workflow preserve the
  existing signed-commit, merge-only, branch-protection, thread-resolution, and
  bypass-actor policies.
- **Automatic first-party Cargo workspace source-policy discovery.** The
  unsafe-code policy gate now discovers every Cargo manifest outside exact
  repository-metadata, generated-output, installed-dependency, and vendored-
  dependency directories. Cargo metadata remains authoritative for workspace
  membership and production targets, so a new standalone workspace cannot
  silently escape `#![forbid(unsafe_code)]` enforcement. Lightweight workspace
  location is deduplicated before one full metadata request per workspace.
- **Reproducible evidence toolchains with separate compatibility signals.**
  Repository and release evidence now pin Rust 1.97.1, Node 22.23.1, and
  TypeScript 5.9.3 through reviewed toolchain files, exact manifests, and
  lockfiles. The IR witness invokes only the root-local TypeScript compiler.
  A deterministic, exhaustive policy-code mutation suite prevents moving
  primary selectors, dependency drift, ambient compiler use, or an unverified
  MSRV claim. A separate weekly advisory workflow floats current Rust stable
  and the supported Node 22 line so forward compatibility can fail visibly
  without replacing the reproducibility oracle.
- **Schema-generated vocabulary validators.**
  `contracts/colorful/vocabulary.v1.schema.json` is now the single authority
  for legal vocabulary role names and token-axis keys. A deterministic,
  dependency-free Node generator emits the Rust manifest boundary and the
  JavaScript Graft boundary; neither consumer carries a hand-maintained role or
  key matrix. CI and release preparation regenerate into a temporary directory
  and compare every output byte-for-byte. A schema-extension fixture proves a
  new role or key changes both consumers together, preventing one-sided drift.
- **Validated parser/annotator output boundary.** `colorful-core` now exposes a
  source-bound `ValidatedClassification` aggregate plus typed, path-addressed
  `ClassificationError`s. Construction rejects illegal tree shape; reversed,
  out-of-bounds, mid-code-point, unsorted, or overlapping spans; child
  containment failures; and tree/token correspondence drift in deterministic
  tree, token, then correspondence order. The CLI validates before ANSI
  rendering or lint analysis, with a new fallible `try_colorize()` API while
  the existing total `colorize()` fails closed to unchanged source. LSP
  analysis helpers now return the typed error; the server converts it into no
  semantic tokens and one stable `colorful/invalid-classification` diagnostic.
  IR projection consumes this boundary as described below.
- **Fail-closed classification projection.** `colorful-ir` adds an
  aggregate-native `from_validated_classification` entry point while preserving
  raw `from_classification` as a signature-compatible validating wrapper.
  `ProjectionError::InvalidClassification` reuses the core's typed structural
  error and exact path; reversed, out-of-bounds, mid-code-point, unsorted,
  overlapping, and tree/token-mismatched public input cannot reach projection.
  Both paths share deterministic classification-before-identity precedence and
  byte-identical valid output. Before returning success, projection now runs
  `validate_document` against the real source and returns
  `InvalidProjectedDocument` if its own output violates the wire contract.
  `colorful-projection::build_document` constructs and projects the validated
  aggregate directly, so CLI IR/diagnostic output crosses the boundary once.
  The two new public `ProjectionError` variants are an intentional exhaustive-
  match API addition in the 0.4.0 line.
- **Strict received-IR token and outline validation.** Rust
  `validate_document` and the JavaScript `validateWireContract` gate now reject
  empty, unsorted, or overlapping token ranges and outline graphs with invalid
  paragraph/sentence depths, cycles, multiple parents, or child ranges outside
  their parents. Rust reports path-addressed `ValidationError` variants in
  deterministic token/edge order; JavaScript reports stable matching
  `GraftProjectionError.code` values. Both iterative graph traversals keep
  malicious graph depth off the process stack.
- **Process-level IR refusal evidence.** `scripts/ir-witness.sh` now drives the
  real Node canonicalizer and Rust `recanon` executable through ten
  deterministic malformed-artifact cases: mismatched source, invalid JSON,
  wrong contract/schema/vocabulary identities, illegal axes, fractional and
  out-of-range offsets, a missing field, and a multi-identity precedence case.
  All 20 legs must exit exactly `1`, report the boundary's stable error code,
  and leave canonical stdout empty; the positive byte-identical round trip
  remains part of the same gate. `ValidationError::code` exposes the stable Rust
  validation category, while both processes now turn JSON/DTO decode failures
  into `E_JSON_DECODE` instead of allowing a panic or raw stack trace to define
  the contract.
- **Generation-safe cached LSP analysis.** Each open document now owns a rope,
  client version, monotonic server generation, cached analysis, cooperative
  cancellation handle, and per-document publication gate. Opens analyze
  immediately; edits cancel pending work and debounce replacement analysis for
  50 ms. Parsing and classification run from a rope snapshot on the blocking
  pool, once per accepted generation, and the cached result supplies both
  diagnostics and semantic tokens. A forced-completion regression makes an old
  computation finish last and proves it cannot publish or replace the current
  cache. Semantic-token responses identify their generation with `resultId`.
  Documents through 5 MiB enter normal analysis; larger inputs bypass analysis,
  return no semantic tokens, and publish the stable
  `colorful/document-too-large` warning.
- **A shared Rust/JavaScript validator-parity witness.** One declarative
  25-case mutation matrix now covers every public Rust `ValidationError`
  variant and its overlapping JavaScript wire-contract rejection. Both legs
  start from the same canonical Rust-produced Unicode document, apply the same
  mutation and optional source-byte override, then assert the named Rust
  variant / stable `GraftProjectionError.code`. The Rust test keeps an
  exhaustive variant inventory and requires exact case-count equality, so
  adding or dropping a validation reason cannot silently leave the
  cross-language gate stale. Token ordering and outline graph integrity are
  shared wire invariants in both validators.
- **The IR witness's TypeScript leg now actually validates.**
  `witness/ir-canonicalize.mjs` previously parsed and canonicalized a
  `DocumentAnalysis` with zero structural validation. It now runs a new
  `validateWireContract` gate (unknown/missing/wrongly-typed field checks at
  every nesting level, plus the existing range/hash checks) against the
  decoded document and the real source bytes before re-emitting, so a
  malformed artifact is rejected instead of canonicalized.
  `validateWireContract` and the product-facing `validateArtifact` now enforce
  the same shared wire invariants. Three checked-in
  negative fixtures under `witness/negative/` (an unknown top-level field, a
  missing field, a wrong-typed field) prove the rejection — for the specific
  expected reason, not just a nonzero exit — on every `scripts/ir-witness.sh`
  run. `consumers/graft-projection.mjs` also gains an unknown-field check at
  *every* nesting level (`source`, each token, structure node, diagnostic,
  derivation step, and byte range) it didn't have before (a field outside
  the contract was previously silently ignored at any level below the
  document root) — this affects the shipped graft reference consumer, not
  just the witness.
- **Measured release-mode benchmarks replace unsubstantiated performance
  claims.** README.md's "Blazing fast" and the coloring topic's "cheap for
  prose" named no hardware, corpus, or number. Added
  `crates/colorful-cli/benches/colorize_bench.rs` and
  `crates/colorful-lsp/benches/semantic_tokens_bench.rs` (`criterion`,
  `cargo bench -p colorful-cli` / `-p colorful-lsp`), timing the CLI's
  `colorize()` path and the LSP's standalone `compute_semantic_tokens()`
  projection helper over a 899-byte real fixture and a 45 KB corpus. This
  is *not* the full production `analyze_document` and versioned scheduling
  path, which also includes lint/diagnostic projection, debounce/queue delay,
  cache coordination, and transport. `docs/topics/coloring/README.md` gets a new
  *Performance* section with the actual measured figures (2026-07-23,
  `rustc 1.96.0`, Apple M1 Pro), a stated 16 ms budget for documents up to
  ~50 KB, and explicit notes that the budget is not yet CI-enforced (a
  single machine's first measurement isn't a stable baseline) and that the
  combined production path and memory are open benchmarking gaps, not implied
  by "cheap."
- **Golden fixtures for the prose-linting rule pack.** Eight reviewed
  input/output fixtures under `crates/colorful-cli/fixtures/lint/` pin the
  exact CLI report for each of the four lint rules, a false-positive
  near-miss per rule, multi-rule source ordering, and CRLF line endings. A
  new harness (`crates/colorful-cli/tests/lint_golden_fixtures.rs`) fails
  the build if the linter's actual output ever drifts from a fixture's
  checked-in expected report, and separately asserts that `colorful-lsp`'s
  diagnostics never disagree with the CLI's findings for the same input.
  `colorful_cli::line_col` is now public (previously private) so the
  harness can cross-check CLI and LSP positions directly.
- **Quoted weak words remain intentionally in scope.** Straight and curly quote
  marks do not suppress editorial findings for enclosed word tokens. Balanced,
  nested, punctuated, apostrophe-bearing, and unbalanced quote fixtures now pin
  that existing policy and exact CLI/LSP parity, replacing a misleading source
  comment that implied quoted words were excluded.
- **`colorful-lexicon`'s ambiguous-word rules are now named, data-driven
  senses.** `contextual_kind` previously hand-matched each ambiguous lexeme
  (`book`, `record`, `lead`, `fast`) against a separate senses-only table,
  with a catch-all branch that would silently do nothing for a word absent
  from the code even if present in the table (or vice versa). Each lexeme is
  now a `Sense` list — class, named evidence, and the context check that
  fires it, bundled together — checked in declaration order (the first
  match wins); there is no catch-all, so a sense can't exist in the data
  without the logic that makes it fire. A corpus test
  (`ambiguous_word_corpus_matches_expected_sense_with_rationale`) exercises
  every sense plus a no-match and an unrecognized-word case, citing each
  matched rule's own evidence on failure. Internal to `colorful-lexicon`,
  not a public API change.
- **`colorful-projection` crate.** A single `build_document` front door parses,
  annotates, and classifies source text into an `AnalyzedDocument` (tree +
  tokens + canonical `DocumentAnalysis`), so `colorful-cli`'s `diagnose_json`
  and `analyze_ir` no longer hand-roll the parse/annotate/project pipeline.
- **`PassIdentity` provenance.** `Parser` and `Annotator` (`colorful-core`) gain
  a `pass_identity()` method reporting which derivation stage and rule
  implementation they are; the default is invalid by construction (empty),
  so an implementation that never overrides it is honestly unidentified. IR
  derivation steps now carry these real identities instead of two hardcoded
  string literals — `ContextualOpenClassAnnotator` is now correctly reported
  as `contextual-open-class-annotator`, not the fallback `lexical-annotator`.
  `from_classification` rejects a missing or duplicate pass identity;
  `validate_document` rejects the same on a received artifact.
- **Shared CLI argument parser.** `colorful-cli`'s four subcommands (`color`,
  `ir`, `diagnose`, `lint`) now parse arguments through one `parse_input_args`
  function instead of four hand-rolled copies, keyed on a `Command` enum that
  centralizes each command's recognized flags and `--help` text in one place
  instead of scattering them across each `run_*` call site. `--` then a bare
  `-` now correctly means stdin instead of a literal file named `-`; a
  flag-shaped argument after `--` (e.g. `--weird-file`) is accepted as a
  literal path everywhere, not just in the default subcommand; and "at most
  one `FILE` operand" is now enforced uniformly instead of only in
  `diagnose`. A matrix test
  (`input_args_matrix_has_identical_operand_semantics_across_commands`)
  exercises every command against the option terminator, the stdin sentinel,
  an unknown flag, and zero/one/two file operands, asserting identical
  behavior across all four. All of this is internal to `colorful-cli`, not
  part of its public API.
- **Graft reference consumer artifact validation.** The JS reference consumer
  (`consumers/graft-projection.mjs`) gains `validateArtifact(buffer, ir)`, an
  ordered admission gate `project()` now runs unconditionally: top-level
  shape, `contractVersion`, declared byte length, source UTF-8 validity, per-
  token byte-range order/bounds/char-boundary/non-emptiness and wire-order
  non-overlap, `occurrenceId` uniqueness, token axis legality, structure-graph
  depth/id/reference/ownership/containment/acyclicity checks, then
  `schemaHash`/`vocabularyHash`/`contentHash`
  — cheapest first, hashes last, malformed input rejected under a stable
  `GraftProjectionError.code` rather than repaired, clamped, or sorted into
  validity. `schemaHash` is newly verified, independently recomputed from this
  consumer's own `contracts/colorful/syntax.v1.graphql` copy exactly as
  `vocabularyHash` already was from the vocabulary manifest. The gate now also:
  checks `tokenKind`/`lexicalClass`/`functionKind`/`openClassKind`/outline
  `kind` against the actual wire enum, not just "is a string" (an unknown
  value no longer reaches a later, uncoded `Error`); holds every integer
  field to the real `colorful.syntax/v1` wire range (signed `i32`), not
  merely "any JS safe integer"; and validates `diagnostics`/`derivation`
  shape and ranges, rejecting an empty `derivation` (`E_EMPTY_DERIVATION`) or
  a step with an empty/duplicate pass identity
  (`E_MISSING_DERIVATION_IDENTITY` / `E_DUPLICATE_DERIVATION_PASS_ID`) —
  mirroring `colorful_ir::validate_document`'s own derivation checks.
- **`makeByteToPoint` no longer rescans from row 0 on every call.** The graft
  reference consumer's byte-offset-to-row/column mapper now advances a
  monotonic cursor forward for the sequential queries `project()` actually
  makes (now that token wire-order is validated — see above), falling back to
  a binary search for an out-of-order query instead of assuming one won't
  happen. A deterministic test proves the bound (total cursor advances across
  N sequential calls is at most N, not N²/2) without timing anything.

### Changed

- **Bounded roadmap-policy ownership.** Architecture-accountability Markdown
  interpretation and diagnostics now live in one pure policy module, while the
  inventory owner retains primary-marker and issue-state reconciliation and the
  transport runner retains files, GitHub, arguments, JSON, and success output.
  Exact process contracts preserve success and failure bytes across the seam;
  per-owner line and helper ceilings plus a cross-owner mutation reject renewed
  monolith growth or duplicated policy.
- **Reviewed roadmap parser releases
  ([#336](https://github.com/flyingrobots/colorful-language/issues/336)).**
  The roadmap inventory gate takes `mdast-util-from-markdown` 2.1.0 and
  `micromark-extension-gfm-table` 2.1.2, the two root-node group updates that
  [#334](https://github.com/flyingrobots/colorful-language/issues/334) held
  at 2.0.3 and 2.1.1. Both releases only add listener hooks and performance
  refactors, keep the same runtime dependencies and MIT license, and parse
  `ROADMAP.md` and the roadmap fixtures to the identical inventory. The exact
  pins in `package.json`, `package-lock.json`, and the pinned-release
  self-test moved together.
- **Queued dependency updates carried in one reviewed change
  ([#334](https://github.com/flyingrobots/colorful-language/issues/334)).**
  The root Cargo workspace takes `serde` 1.0.229, `serde_json` 1.0.154, `sha2`
  0.11.1, and `toml` 1.1.8. The root Node evidence tooling takes `smol-toml`
  1.9.1 and `yaml` 2.9.1. The workflows take `actions/setup-node` 7.1.0,
  `actions/upload-artifact` 7.0.2, `actions/download-artifact` 8.0.2,
  `actions/attest` 4.2.2, `github/codeql-action` 4.39.1,
  `taiki-e/install-action` 2.88.0, `DavidAnson/markdownlint-cli2-action`
  25.0.0, and a newer `Swatinem/rust-cache` v2 commit, each still pinned to a
  full commit SHA. Three proposed updates are held at their reviewed pins
  because a first-party self-test names the exact release:
  `ruby/setup-ruby` stays at v1.321.0 here (raised separately below), and
  `mdast-util-from-markdown` and
  `micromark-extension-gfm-table` stay at 2.0.3 and 2.1.1.
- **Reviewed `ruby/setup-ruby` pin raised to v1.335.0
  ([#337](https://github.com/flyingrobots/colorful-language/issues/337)).**
  The release workflow, `EXPECTED_FORMULA_RUBY`, and the release-distribution
  self-test move together to commit `7f797815d8adceb1c412e7abefdd1ab4abc47a5f`;
  the Homebrew syntax runtime stays on Ruby 3.4.10, which that release still
  provides. The step runs only in the tag workflow, so pull-request CI cannot
  exercise it.
- **Dependabot no longer proposes `@types/vscode`
  ([#352](https://github.com/flyingrobots/colorful-language/issues/352)).**
  The `/editors/vscode` npm source ignores every `@types/vscode` update beside
  `typescript` and `@types/node`. The extension's `engines.vscode` floor is
  1.91 and `vsce` refuses to package an extension whose `@types/vscode` is
  newer than its engine, so the proposed 1.144.0 failed the whole `vscode`
  group. The dependency-update policy checker and its self-test expect the new
  exclusion and reject a repository without it. The engine floor, the
  declaration range, and every lockfile are unchanged.
- **Adopted the `phf` 0.14 perfect-hash major before the v0.4.0 snapshot.**
  `phf` moves from 0.11.3 to 0.14.0 so the release ships one reviewed
  dependency graph rather than deferring a major on a direct dependency.
  `phf` backs the three `phf_map!` static maps in `crates/colorful-lexicon` —
  `FUNCTION_WORDS`, `OPEN_CLASS_WORDS`, and `AMBIGUOUS_WORDS` — that classify
  every word the parser sees, and 0.14 replaces the generator's `rand`
  dependency with `fastrand`, changing how the perfect hash is chosen. The
  macro surface is unchanged, so no source edit was required, but a
  compile-clean upgrade is not evidence that classification held: canonical IR
  bytes were snapshotted before and after across the 73 corpora listed by
  `git ls-files '*.md'` at `5ebde5e`, and are identical per file. Running
  `colorful ir` from the repository root on each repo-relative path — the IR
  embeds that path, so it is part of the derivation, not incidental to it —
  then hashing each output and hashing the sorted `<path>` + two spaces +
  `<digest>` manifest, gives
  `e632761224da0cbb3204ef11ce48b843377ec15b8617148e7b61c2ba50e52cd0` on both
  sides. No corpus contributed a vacuous result: no output's digest equals the
  SHA-256 of zero bytes. The corpus is pinned at `5ebde5e` because
  `CHANGELOG.md` is itself one of the 73 inputs, so this entry cannot describe
  a corpus that includes its own later revisions; the measurement covers the
  `phf` change, which touches no Markdown, and documentation commits on this
  branch are deliberately outside it.
  Lookup integrity is now pinned directly by
  `every_phf_entry_resolves_to_its_own_value`, which walks each table's own
  entries and requires the public `get` path to return that same entry, with
  `phf_iteration_visits_every_entry` as an independent witness that the walk
  is complete; every previous lexicon test reached the tables only through the
  handful of keys it named. Map *iteration* order is unobservable — outside
  those two tests no code iterates these tables, only `get` and `len`.
  `fuzz/Cargo.lock` is resynchronized in the same change, which
  Dependabot cannot do itself because that workspace only allows
  `libfuzzer-sys`; leaving it stale is what made the Dependabot pull request
  fail `--locked` resolution rather than any API break. The upgrade also
  contracts the graph: `phf_generator` moving from `rand` to `fastrand` drops
  the last user of `rand` 0.8, so `rand` 0.8.6 and `rand_core` 0.6.4 leave the
  lockfile and both crates collapse from two coexisting majors to one. No test
  was relaxed.
- **Adopted the queued major dependency updates before the v0.4.0 snapshot.**
  `criterion` moves to 0.8.2, `sha2` to 0.11.0, and `logos` to 0.16.1, so the
  release ships one reviewed dependency graph instead of three deferred majors.
  `criterion` 0.8 drops its re-exported `black_box`, so both bench crates now
  use `std::hint::black_box`. `sha2` 0.11 moves onto `digest` 0.11 and
  `crypto-common` 0.2, replacing `generic-array` with `hybrid-array`; its digest
  output no longer implements `LowerHex`, so the one `{:x}` formatting site
  now uses the byte-iteration idiom already used elsewhere. The canonical
  hashing path was already immune, so `syntax_schema_hash`, `vocabulary_hash`,
  and `build_hash` are unchanged. `logos` 0.16 needs no source change. Because
  the lexer produces every downstream token span, canonical IR bytes were
  snapshotted across all 92 tracked prose corpora before and after and are
  identical per-file. `fuzz/Cargo.lock` is resynchronized in the same change,
  which Dependabot cannot do itself because that workspace only allows
  `libfuzzer-sys`. `criterion` 0.8 also adds a target-gated `winapi` edge
  through `page_size`, which exposed a latent gap: the cross-stage benchmark
  report asserts on `cargo metadata --locked --offline`, and a Linux CI build
  never downloads target-gated crates on its own. The Rust, coverage, and
  package-witness jobs now run `cargo fetch --locked` first, so the whole
  resolved graph is cached before any locked-offline resolution. No test was
  relaxed.
- **Maintained roadmap structure parsing.** The fail-closed roadmap inventory
  gate now delegates CommonMark and GFM table interpretation to exact-pinned
  `mdast` and `micromark` packages while retaining every stable fixture,
  diagnostic category, and source address. `ROADMAP.md` remains the sole
  disposition and architecture-accountability authority. The parser-owning
  checker falls from 1,429 lines and 38 top-level helpers to 899 lines and 23
  top-level helpers; a separate dependency-injected runner owns only bounded
  GitHub/CLI transport. Source and dependency ratchets prevent the bespoke
  Markdown state machine or a floating parser from returning. The runner
  rejects duplicate options, malformed repository coordinates, unreadable
  roadmaps, and unreadable issue snapshots with stable error categories before
  transport or parsing. Comment-range policy honors Markdown escape parity, so
  a literal `\<!--` cannot conceal a second architecture authority. Canonical
  leading-pipe GFM tables now accept the format's optional trailing pipes.
- **Derived portable-admission review burden.** The independent-consumer ledger
  now derives its reviewed generator-case count from the same fail-closed
  inventory that registers the generator suite, so missing, extra, or duplicate
  cases cannot leave the published review-burden evidence stale.
- **Resolved benchmark profiler identity.** The cross-stage release harness now
  derives its `stats_alloc` name and version from locked, offline Cargo metadata
  instead of a synchronized string. Pure mutation tests reject malformed,
  missing, duplicated, empty, and changed identities; the packaged
  report-contract test resolves the package witness's generated lockfile and
  rejects stale baseline metadata without rerunning wall-clock measurements.
- **Breaking diagnostic-rule API.** `Rule` can now carry a
  validated owned external diagnostic code via `Rule::external`, and
  `Rule::code` returns a borrow tied to `&self`. Consequently `Rule` is no
  longer `Copy`; callers must borrow or clone a rule when retaining it. Built-in
  codes and CLI/LSP rendering remain unchanged.
- **Product maturity is now an explicit third roadmap axis.** The preserved
  moonshot phases now sit alongside M0–M4 evidence tracks that organize the
  34-issue non-epic intake snapshot around reproducibility, boundary integrity,
  responsive analysis, distribution, and observed user value.
  The deep-end evidence gate freezes new provenance, Controlled Natural English,
  and Edict surface expansion until the current boundary, LSP, distribution,
  independent consumer, and product-value obligations have executable evidence.
  The documentation index and owning topic test plans now route that work
  through issue-linked planned cases instead of presenting it as current
  behavior.
- **Breaking vocabulary lookup API.**
  `colorful_ir::vocabulary::{visual_role, visual_role_for, projection}` now
  return `Option` instead of a bare `VisualRole` / `RoleProjection` reference.
  This is an intentional major-line change, not patch-compatible behavior:
  callers adopting `0.4.x` must handle the fallible result explicitly. No
  compatibility wrappers preserve the old panic/`.expect()` contract. The
  public axis lookup returns `None` for caller-supplied combinations without an
  authored mapping; manifest validation guarantees every current `PosClass`
  and generated `VisualRole` maps to `Some`. A compile-time signature test
  durably pins all three `Option` return types.
- **Breaking API.** `colorful_ir::from_classification` is a
  public function and now takes two additional mandatory parameters,
  `parser_identity: PassIdentity` and `annotator_identity: PassIdentity`.
  Downstream crates calling it directly must update call sites (pass each
  producer's `pass_identity()`) before adopting the `0.4.x` line; there is no
  compatible 4-argument entry point, since a default identity would be exactly
  the dishonest placeholder `PassIdentity` is designed to reject.
- **Breaking API.** `colorful_ir::ValidationError` now
  carries a structured `path: Path` on every variant (e.g.
  `tokens[3].byteRange.startUtf8`) instead of the old ad hoc `what: String` /
  `index: usize` fields, and a new `ValidationError::path()` plus a `Display`
  impl (`"at {path}: ..."`) replace the previous `{:?}`-based rendering in
  `ValidationErrors`. `validate_document`'s pass/fail verdict is unchanged —
  it is now composed from seven independently testable validators
  (`validate_contract_identity`, `validate_source_identity`,
  `validate_token_ranges`, `validate_token_axes`, `validate_structure_graph`,
  `validate_diagnostics`, `validate_derivation`) run in that fixed order, so
  error ordering is still deterministic — but it is not byte-for-byte the old
  order: token range/duplicate-id errors and token axis errors used to be
  interleaved per token in one loop and are now two separate stages, so all
  of a document's range/duplicate-id errors precede all of its axis errors
  rather than alternating token by token. A new test
  (`error_order_follows_the_seven_validator_stages`) pins the new stage
  order. Any downstream code matching on the old field names, or depending
  on the exact previous interleaving, must update.
- **`syntax_schema_hash()` now normalizes against description-only edits.**
  It previously hashed `colorful.syntax/v1`'s raw SDL bytes verbatim,
  so a cosmetic GraphQL description fix (with no field, type, or wire
  behavior change) would still change `schemaHash` and, transitively,
  `contractVersion` compatibility checks. It now strips description string
  literals before hashing; a real shape change (a new field, a renamed
  type, a new enum value) still changes the hash. `schemaHash`'s current
  value has therefore changed as of this release even though nothing in the
  wire contract's shape did — treat this the same as any other
  `contractVersion`-adjacent identity change.

### Fixed

- **The Vale timeout test survives a slow first launch
  ([#365](https://github.com/flyingrobots/colorful-language/issues/365),
  [#367](https://github.com/flyingrobots/colorful-language/issues/367)).**
  `timeout_and_process_failure_are_distinct` now warms up its newly written
  fake script in setup by running the `--version` probe through
  `ValeAnalyzer::discover` under the default timeout, so the slow first launch
  of a new executable on macOS (130 to 580 ms, against about 4.5 ms on a
  repeat) no longer turns its 50 ms discovery step into a false timeout, and
  the warm-up gets the adapter's startup retry of a briefly busy executable on
  Linux instead of failing with `ETXTBSY` as a bare spawn did. Production
  deadlines, the test's assertions, and `colorful-vale` itself are unchanged.
- **The package witness checks the reviewed dependency graph
  ([#334](https://github.com/flyingrobots/colorful-language/issues/334)).**
  `scripts/package-witness.sh` used to resolve a fresh lockfile for the
  extracted package workspace, so the packaged crates were checked against the
  newest compatible registry releases instead of the reviewed `Cargo.lock`.
  Once a target-gated crate published a newer release, the packaged
  `cross_stage_benchmark_report` test could no longer run
  `cargo metadata --locked --offline` against the cached graph. The witness now
  seeds the extracted workspace with the root `Cargo.lock` and fails if that
  lockfile is not byte-identical before and after the locked check and test.
- **Current Rust stable builds warning-free again.** The validator parity
  helper in `colorful-ir` decodes hex with `as_chunks`, which satisfies the
  `clippy::chunks_exact_to_as_chunks` lint introduced in Rust 1.100.0. The
  advisory compatibility lane also runs `cargo fetch --locked` before its
  tests, as the primary Rust jobs do, so the locked-offline metadata assertion
  can resolve target-gated crates there.
- **Release admission caches the whole locked graph.** The tag workflow's
  `validate-release` job ran the same locked-offline metadata assertion with no
  prior `cargo fetch --locked`, the step sequence that failed in the advisory
  stable lane. It now fetches the locked graph before formatting, lints, tests,
  the release build, and the package witness.
- **Independent fuzz dependency updates.** The `/fuzz` Dependabot source now
  allows only direct standalone fuzz-runtime dependencies and cannot propose
  root-owned product or adapter versions. The dependency-policy gate derives
  that boundary from every root and fuzz Cargo dependency table, including
  workspace-level declarations, rejects missing, broadened, or substituted
  allow rules, resolves renamed Cargo declarations to their package identities
  before detecting duplicated authority, and keeps the documented fuzz-only
  rollback boundary honest. Root Cargo updates may carry the dependent fuzz
  lockfile needed to keep path-crate evidence synchronized, while the closure
  contract rejects a pull request that mixes root and fuzz manifests.
- **Satisfiable Dependabot closure admission.** Human and ordinary automation
  pull requests still require exactly one body-level issue-closing reference,
  while GitHub-authenticated Dependabot updates may carry zero or one. Zero is
  admitted only when the complete changed-file inventory fits one reviewed
  dependency family.
  Incomplete inventories, mixed or unrelated paths, spoofed identities,
  multiple references, and commit-level closing keywords fail closed. A
  19-case fixture matrix runs in required pull-request CI and release
  preparation, and maintenance-policy mutations prevent either wiring from
  disappearing.
- **Policy-compliant release-tracker labels.** The reviewed v0.4.0 tracker
  command now selects the existing cross-cutting `area:core` query axis
  alongside its `documentation` and `slice` roles. Deterministic policy
  mutations reject missing, duplicate, or substituted labels at the release
  runbook before a noncompliant tracker can be created.
- **Unique roadmap architecture accountability.** The offline roadmap gate now
  fails closed without exactly one non-empty canonical accountability table,
  ignores fenced or commented table-shaped examples, compares canonical
  displayed mechanism identities across inline styling and Unicode
  normalization, rejects malformed cells, and reports duplicate sections,
  tables, or mechanisms with both source-line addresses. One architecture
  decision can no longer drift through two apparent authorities.
- **Warning-free public lexicon documentation.** Public adapter rustdoc now
  describes stable concepts rather than linking private tables, and
  warning-denying `colorful-lexicon` documentation is a blocking CI and
  release-preparation gate.
- **Bounded Vale invalid-alert details.** Malformed optional-engine fields no
  longer reproduce complete process-controlled check, match, severity, typed
  value, or source-slice text in adapter errors. Stable structural context and,
  when applicable, field, byte-length, and coordinate detail remain available
  under a UTF-8-safe 512-byte ceiling. Oversized check names are rejected
  before external-rule construction copies them.
- **Vale configuration paths preserve platform bytes.** The optional process
  adapter now builds `--config=` as an `OsString` instead of formatting
  `Path::display()`, so a valid non-UTF-8 path is not replaced with lossy
  Unicode before process launch.
- **Unstartable Vale executables report as unavailable.** Missing and
  permission-denied executables now share the explicit `Unavailable` adapter
  category instead of classifying a permission error as a generic process
  failure.
- **Stable public-API policy input failures.** Missing, moved, or unreadable
  source and workflow inputs now fail the doctest policy checker with
  `E_API_DOCTEST_INPUT`, the repository-relative path, empty standard output,
  and no raw Node stack trace. The entrypoint continues to rethrow unexpected
  programmer errors.
- **Parser/lexicon numeric recognition parity.** A single allocation-free
  scanner now implements `N+([.,]N+)*` for parser token formation and lexicon
  classification without a second Logos Unicode-number gate. A 31-row
  cross-crate matrix pins ASCII, Unicode 16, and Unicode 17
  numerics, decimals, grouping, mixed comma/period forms, and leading,
  trailing, or repeated separator failures. An exhaustive deterministic test
  checks every numeric scalar supported by the pinned compiler.
- **Passive-voice suffix false positives.** The lint rule no longer treats
  every `-ed` word after `be` as a participle. It now requires lexical-class
  eligibility plus a reviewed participle entry, and ambiguous result-state
  entries require a classified agentive `by` phrase, excluding temporal
  `by now` and `by then` constructions. A 15-row reviewed development corpus
  records 4 true positives, 0 false positives, 11 true
  negatives, and 0 false negatives without presenting that fixture result as
  held-out product precision. Shared golden fixtures keep CLI and LSP findings
  identical for `was red`, `is sacred`, and ambiguous adjective constructions.
  Passive analysis now joins ordered syntax and token streams with one forward
  cursor rather than allocating a whole-document lookup.
- **Documented downstream discovery floor corrected from `0.2.1` to `0.3.0`.**
  `README.md` and the downstream-consumers topic stated Graft/jedit discovery
  requires `colorful --version` to report `0.2.1` or newer. A new executable
  compatibility matrix (`scripts/version-compat-matrix.sh`), which builds the
  real, immutable `v0.2.1` and `v0.3.0` tags, proves this floor was never
  satisfiable: the `--version` flag itself did not exist until five commits
  after the `v0.2.1` tag (first shipping in `v0.3.0`), so a version-probing
  discovery mechanism cannot detect `v0.2.1` as compatible. The docs now state
  the provable floor, `0.3.0`.
- **`DerivationStep`'s schema description overstated `derivation` as full
  provenance.** `colorful.syntax/v1`'s SDL described `DerivationStep` as "for
  provenance and replay"; the actual guarantee (IR-8) is a trace seed — an
  honest `passId`/`ruleId` producer identity, not yet replayable provenance,
  as `docs/topics/ir/{README.md,test-plan.md}` already correctly stated.
  Corrected the description in both `contracts/colorful/syntax.v1.graphql`
  and its package-local copy, and softened matching "provenance" language in
  `colorful-ir`'s own doc comments. `syntax_schema_hash()` now strips GraphQL
  description strings before hashing (see below), so this description-only
  correction does not change `schemaHash`.
- **CLI line/column reporting missed non-LF line endings.**
  `colorful_cli::line_col` (used by `colorful lint`'s report and
  `diagnose --json`'s `line`/`column` fields) only split on `\n`, so a `\r\n`
  pair double-counted as two line breaks and a bare `\r` (classic Mac line
  endings) never advanced the line at all — disagreeing with
  `colorful_lsp`'s `LineIndex`, which already handled both correctly. Fixed
  to recognize `\n`, `\r\n` (as one break), and a bare `\r`, matching the
  LSP exactly.
- **Paragraph boundaries missed non-LF line endings.** `colorful_ir`'s outline
  builder counted raw `\n` bytes to detect a blank line, so a source using `\r`
  only (classic Mac line endings) never split into paragraphs. A named
  `logical_line_break_count` now counts `\n`, `\r`, and `\r\n` as one break
  each — never double-counting a `\r\n` pair — and a paragraph boundary
  requires at least two such breaks with only whitespace between them.
- **Empty derivation trace bypassed identity validation.**
  `colorful_ir::validate_document` iterated `derivation` to check each step's
  pass identity, but a document with `derivation: []` made that loop run zero
  times, vacuously passing validation despite claiming no producer identity at
  all. `validate_document` now rejects an empty `derivation` explicitly via
  `ValidationError::EmptyDerivation`.

### Security

- **Rust advisory remediation
  ([RUSTSEC-2026-0386](https://rustsec.org/advisories/RUSTSEC-2026-0386),
  [RUSTSEC-2026-0414](https://rustsec.org/advisories/RUSTSEC-2026-0414),
  [RUSTSEC-2026-0433](https://rustsec.org/advisories/RUSTSEC-2026-0433),
  [RUSTSEC-2026-0486](https://rustsec.org/advisories/RUSTSEC-2026-0486), and
  [RUSTSEC-2026-0592](https://rustsec.org/advisories/RUSTSEC-2026-0592)).**
  `tokio` moves from 1.53.1 to 1.54.1, the exact `pulldown-cmark` pin moves
  from 0.13.4 to 0.13.6, `rustix` moves from 1.1.4 to 1.1.6, and `url` moves
  from 2.5.8 to 2.5.9 in every Cargo workspace that locks them. The fuzz
  lockfile is resynchronized in the same change. No advisory is ignored. The
  parser does not enable `ENABLE_WIKILINKS`, the option both `pulldown-cmark`
  advisories require. `colorful ir` output is byte-identical before and after
  the parser upgrade for all 73 Markdown files tracked at `401f8c1`, read by
  repository-relative path from the repository root.
- **VS Code tooling advisory remediation
  ([GHSA-xcx6-jx8p-x3h5](https://github.com/advisories/GHSA-xcx6-jx8p-x3h5),
  [GHSA-q2hr-2g5m-vwhr](https://github.com/advisories/GHSA-q2hr-2g5m-vwhr),
  [GHSA-qhr7-859c-m2p7](https://github.com/advisories/GHSA-qhr7-859c-m2p7),
  and
  [GHSA-6j4f-fj2g-mc7p](https://github.com/advisories/GHSA-6j4f-fj2g-mc7p)).**
  The `editors/vscode` lockfile resolves `@azure/msal-node` 7.2.3 through
  `@azure/identity` 4.14.1, `brace-expansion` 5.1.0, and `qs` 6.17.1, so
  `npm audit --audit-level=high` passes again. The packaging graph also takes
  `fast-uri` 3.1.9, `js-yaml` 4.3.2, `markdown-it` 14.3.3, `follow-redirects`
  1.16.2, and `undici` 7.30.1. Moderate findings for
  `minimatch` and `glob` remain because no patched release exists inside the
  ranges that `vscode-languageclient` 10 and `@vscode/vsce` 3 accept.
- **VS Code tooling dependency advisory remediation
  ([GHSA-mh99-v99m-4gvg](https://github.com/advisories/GHSA-mh99-v99m-4gvg),
  [GHSA-rgw5-rvv9-x895](https://github.com/advisories/GHSA-rgw5-rvv9-x895),
  [GHSA-7p8r-x3mc-p8w7](https://github.com/advisories/GHSA-7p8r-x3mc-p8w7),
  and [GHSA-5p4m-2wfm-xmqj](https://github.com/advisories/GHSA-5p4m-2wfm-xmqj)).**
  The source extension now uses `vscode-languageclient` 10.1.0, which moves its
  runtime graph from vulnerable `minimatch` 5.1.9 and `brace-expansion` 2.1.2
  to `minimatch` 10.2.5 and patched `brace-expansion` 5.0.9. The packaging graph
  also resolves patched `fast-uri` 3.1.5 and `js-yaml` 4.3.1 without changing
  the declared `@vscode/vsce` release. The supported VS Code floor rises from
  1.84 to 1.91 to match the client package's declared engine. A deterministic
  lockfile policy rejects every reviewed vulnerable leaf range and an
  editor/client engine mismatch in CI and release preparation.
- **`ValidationError`'s `Display` output could carry forged log lines or
  terminal control sequences from an untrusted document.** `contractVersion`,
  the schema/vocabulary/content hash "found" values, and derivation `passId`
  are attacker-controlled strings once a document arrives over a boundary;
  rendering them verbatim let a hostile artifact inject a newline (forging
  extra lines) or a raw escape sequence into any consumer that prints the
  error text — `crates/colorful-ir/examples/recanon.rs` writes it straight to
  stderr. These fields now render through `escape_debug()` before
  interpolation, so control characters come out as visible, inert escapes
  (e.g. `\n`, `\u{1b}`) instead of being interpreted by the terminal.
- **`brace-expansion` DoS ([GHSA-3jxr-9vmj-r5cp](https://github.com/advisories/GHSA-3jxr-9vmj-r5cp)).**
  Bumped `editors/vscode`'s transitive `brace-expansion` (via
  `vscode-languageclient` → `minimatch`) from `2.1.1` to `2.1.2`, closing an
  exponential-time regex DoS on crafted `{}` groups. `minimatch`'s own
  declared range (`^2.0.1`) already permitted the patched version; no
  `package.json` change was needed.

## [0.3.0] - 2026-06-27

### Added

- **Open-class POS contract.** `colorful-core` now has explicit
  `OpenClassKind::{Noun, Verb, Adjective, Adverb}` carried by
  `PosClass::Open`, plus a deterministic `SeedOpenClassLexicon` adapter in
  `colorful-lexicon`.
- **Contextual open-class annotator.** `colorful-lexicon` now ships
  `ContextualOpenClassAnnotator`, a deterministic `Annotator` adapter that
  disambiguates a small ambiguous set (`book`, `record`, `lead`, `fast`) from
  local sentence context while preserving the seed lexicon and existing surface
  contracts.
- **Open-class IR/vocabulary axes.** `colorful.syntax/v1` now carries optional
  `openClassKind` on `WORD` / `CONTENT` tokens, and the
  `colorful.vocabulary/v1` manifest maps noun, verb, adjective, and adverb axes
  to distinct ANSI, LSP, and graft projections.
- **Local source install.** `scripts/install-local.sh` installs or upgrades the
  local `colorful` CLI into `$HOME/.colorful-language/bin` with
  `cargo install --path ... --root ... --force`, giving Graft and jedit a stable
  development-time binary path.
- **CLI diagnostic JSON.** `colorful diagnose --json [FILE]` now emits a
  machine-readable troubleshooting report showing each token's text, byte range,
  class axes, visual role, ANSI projection, graft class, LSP token type, and LSP
  legend index.
- **Release profile and executable gates.** `.continuum/release.yml` now declares
  Colorful's release mechanics, and `scripts/release-profile-check.sh`,
  `scripts/release-prep.sh`, and `scripts/release-preflight.sh` make the
  profile, prep, and tag guards executable.
- **Release workflow metadata and rerun guards.** The tag-triggered release
  workflow now validates release metadata against the tag and skips crates whose
  exact release version is already available in the crates.io index during
  reruns.

### Changed

- **Breaking API.** `PosClass` is a public enum and now includes
  `PosClass::Open(OpenClassKind)`. Downstream crates that exhaustively match on
  `PosClass` must handle the new variant before adopting the `0.3.x` line.
- **Documentation routing.** Repository policy and maintainer workflow
  references now live under `docs/workflows/` instead of the product-oriented
  `docs/topics/` corpus.
- **Release lifecycle.** The release runbook now adapts the Continuum lifecycle
  to this repo: thesis, milestone scope, signposts, release-prep PRs, immutable
  tags, tag-triggered publication, public verification, and retrospectives.
- **Default open-class path.** The CLI colorizer, `colorful ir`, CLI lint, and
  `colorful-lsp` now use `ContextualOpenClassAnnotator` by default, so seeded and
  supported context-disambiguated noun, verb, adjective, and adverb words carry
  distinct ANSI colors, `openClassKind` values, and LSP semantic token types.
  Unlisted content words remain `Content`.
- **IR generator pin.** The committed Wesley-generated Rust and TypeScript DTOs
  are now recorded as emitted with `wesley 0.1.1`.

### Fixed

- **VS Code Plain Text highlighting.** The VS Code source extension now declares
  Colorful's `noun`, `verb`, `adjective`, and `adverb` semantic token types,
  enables semantic highlighting for Plain Text and Markdown, maps custom tokens
  to fallback TextMate scopes, and exposes a **Colorful Language** output channel
  for startup diagnostics.
- **Zed Plain Text activation.** The Zed source extension now honors
  `lsp.colorful-lsp.binary.path` before falling back to `PATH`, and its docs
  explain that Zed semantic tokens and custom semantic token rules must be
  enabled for Plain Text highlighting.
- **CLI version probe.** `colorful --version` and `colorful -V` now print the CLI
  package version, so Graft can enforce its `colorful >= 0.2.1` prose projection
  contract before shelling through `colorful ir -`.

## [0.2.1] - 2026-06-24

`v0.2.1` is the public recovery release for the failed `v0.2.0` tag workflow.
The `v0.2.0` tag published only `colorful-core`, `colorful-lexicon`, and
`colorful-parse` before `colorful-ir` failed package verification; no GitHub
Release was created for `v0.2.0`.

### Fixed

- **colorful-ir package contents.** `colorful-ir` now carries package-local copies
  of the GraphQL and vocabulary contract inputs it embeds with `include_str!`.
  The crate tarball can compile on its own, instead of depending on root-level
  workspace files that are not present during crates.io verification.
- **Release package witness.** CI and the tag-triggered `Release` workflow now
  run `scripts/package-witness.sh`, which packages all publishable crates,
  extracts the tarballs, and checks the extracted package workspace before any
  release publish can proceed.

## [0.2.0] - 2026-06-24

### Added

- **Prose linter (Goalpost 1).** A new `Analyzer` port in `colorful-core`
  (`Tree` + classified tokens → `Vec<Finding>`) and a `colorful-lint` crate that
  implements it as `ProseLinter` — a configurable, deterministic rule pack:
  `weak-word` (filler words), `run-on` (overlong sentences), `length-outlier`
  (sentences far past the document mean), and `passive-voice` (be-auxiliary +
  past participle). Surfaced two ways: `colorful lint [FILE]` prints
  compiler-style warnings and exits non-zero when any are found, and
  `colorful-lsp` publishes them as live diagnostics on open/change. See
  `docs/topics/linting/`.
- **Editor Reach (Phase 3).** A VS Code extension (`editors/vscode/`) and a Zed
  extension (`editors/zed/`, Rust→WASM) that drive `colorful-lsp`, plus
  copy-paste config recipes (`editors/README.md`) for Neovim, Helix, Emacs,
  Sublime, and Kate. One LSP engine, thin per-editor adapters. CI compiles both
  extensions.
- **IR Spine (Phase 1).** `colorful.syntax/v1` — a Wesley-generated GraphQL
  contract emitted as canonical JSON by `colorful ir [FILE]`. New `colorful-ir`
  crate holds the generated Rust + TypeScript boundary DTOs (pinned wesley
  `0.0.5`) and the `from_classification` projection; `colorful-core` stays free of
  generated types. A cross-language round-trip witness (`scripts/ir-witness.sh`,
  CI-enforced) proves the IR survives `Rust → JSON → TypeScript → JSON → Rust`
  byte-for-byte. The contracts split `PosClass` into orthogonal
  `TokenKind`/`LexicalClass`/`FunctionKind` axes, use UTF-8 `ByteRange`, and carry
  source digests + a derivation trace seed (not yet replayable provenance).
- **Vocabulary manifest (`colorful.vocabulary/v1`).** Presentation now lives in
  one versioned manifest (`contracts/colorful/vocabulary.v1.json`): token axes →
  `VisualRole` → `{ANSI, LSP token type, graft class}`. Its hash **is** the IR's
  `vocabularyHash`, so the hash certifies presentation behavior, and the CLI
  (`sgr`), the language server (legend + token indices), and the graft reference
  consumer (`className`) all derive their colors from it instead of keeping
  private copies. The graft consumer rejects an artifact whose `vocabularyHash`
  does not match its manifest.

- **IR boundary validation.** `colorful_ir::validate_document(&DocumentAnalysis,
  Option<&[u8]>)` checks a received artifact against the `colorful.syntax/v1`
  contract — contract version, schema/vocabulary hashes, content hash and byte
  length against the supplied source, byte-range order/bounds/UTF-8 boundaries,
  token-axis legality, occurrence/node id uniqueness, and outline child
  references — collecting every failure rather than the first. The witness
  `recanon` leg now validates against the real source before re-emitting, so the
  round-trip rejects a malformed document instead of laundering it.

### Fixed

- **IR projection rejects oversized input instead of wrapping.**
  `colorful_ir::from_classification` now returns `Result<_, ProjectionError>`:
  every narrowing of a byte offset, source length, token index, or outline id to
  the contract's `i32` goes through `i32::try_from`, so a document past the
  ~2 GB wire range is refused rather than silently wrapped negative. `colorful
  ir` surfaces the error instead of emitting a corrupt artifact.
- **graft reference consumer coordinates.** `consumers/graft-projection.mjs`
  read the source as a JavaScript string and indexed it in UTF-16 code units
  while comparing against the IR's UTF-8 byte offsets, corrupting every token
  position after a non-ASCII character; it also recognized only `\n`. It now
  indexes the source as raw bytes, derives columns by decoding only the line
  prefix, recognizes the LSP line-ending set (`\n`, `\r\n`, `\r`), and verifies
  the source against the IR's `contentHash` before projecting. Pinned by
  `consumers/graft-projection.test.mjs` (CI-enforced).

## [0.1.0] - 2026-06-21

First public release — **Goalpost 0, "English lights up."**

### Added

- Project scaffold: Apache-2.0 license, community files, documentation spine,
  and the initial `ROADMAP.md` describing the release train toward Goalpost 0
  ("English lights up").
- Founding architecture decision records (ADR-0001..0003).
- **Goalpost 0 — "English lights up":** a cargo workspace delivering
  closed-class and structural part-of-speech coloring of English prose.
  - `colorful-core` — domain types (`Span`, `PosClass`, `Node`, `Tree`) and the
    `Parser`, `Lexicon`, and `Annotator` ports, plus `LexicalAnnotator` (the
    proper-noun heuristic with line-break and title-case guards, and structural
    quote/punctuation classification).
  - `colorful-lexicon` — a compile-time perfect-hash closed-class function-word
    set (including common contractions and negation) implementing `Lexicon`.
  - `colorful-parse` — a `logos` lexer and sentence segmenter implementing
    `Parser`; total (never panics) over arbitrary input, and it absorbs trailing
    closing quotes/brackets.
  - `colorful-cli` — the `colorful` binary: ANSI prose coloring with `--no-color`
    / `NO_COLOR` passthrough and `--` end-of-options.
  - `colorful-lsp` — the `colorful-lsp` binary: a `tower-lsp` server emitting
    skeleton semantic tokens with UTF-16 column handling (incl. CR/CRLF) and
    incremental `ropey`-backed edits clamped to line bounds.
  - Topic docs for parsing, lexicon, and coloring with executable test plans.
  - Hardened during a multi-reviewer pass before merge: the context-free `Tagger`
    port was split into `Lexicon` + `Annotator` so Goalpost 2's contextual
    disambiguation can slot in behind a port; an LSP cross-line edit-clamp bug was
    fixed; coloring moved to skeleton mode (content left unstyled); edits and
    semantic tokens were unified on the LSP line model; `is_number` accepts
    Unicode `\p{N}`; letter-initial alphanumeric words (`covid19`) stay whole.

[Unreleased]: https://github.com/flyingrobots/colorful-language/compare/v0.4.2...HEAD
[0.4.2]: https://github.com/flyingrobots/colorful-language/compare/v0.4.1...v0.4.2
[0.4.1]: https://github.com/flyingrobots/colorful-language/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/flyingrobots/colorful-language/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/flyingrobots/colorful-language/compare/v0.2.1...v0.3.0
[0.2.1]: https://github.com/flyingrobots/colorful-language/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/flyingrobots/colorful-language/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/flyingrobots/colorful-language/releases/tag/v0.1.0
