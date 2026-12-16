# Documentation Spine

This is the index for `colorful-language`'s documentation. It exists so a reader can find the *current* truth about any concept in one hop.

The discipline behind these docs is described in [`../CONTRIBUTING.md`](../CONTRIBUTING.md): current references describe only what is true on `main`, plans live in test plans and the roadmap, and behavior is proven by deterministic executable evidence.

## Layout

| Path | Contains |
| --- | --- |
| [`DOCUMENTATION_STANDARDS.md`](DOCUMENTATION_STANDARDS.md) | The project-local documentation corpus standard: page types, examples, visuals, style, and enforcement. |
| `topics/<topic>/` | The living reference for a durable product concept (behavior, test plan, optional architecture and rationale). |
| `workflows/<workflow>/` | Contributor-facing operational contracts for repository workflows. |
| `design/` | Historical, proposal-era design documents. |
| `audits/` | Point-in-time engineering assessments (historical snapshots, not living references). |
| `goalposts/vX.Y.Z/` | Release packets and verification witnesses (delivery evidence). |
| [`../fixtures/torture/`](../fixtures/torture/README.md) | The 138-document torture fixture suite ([casebook](../fixtures/torture/casebook.md) and [measured results](../fixtures/torture/results.md)). |
| [`RELEASING.md`](RELEASING.md) | The release lifecycle, profile adapter, gates, publication, verification, and retrospective runbook. |
| [`../ROADMAP.md`](../ROADMAP.md) | Preserved moonshot phases, current product-maturity tracks, issue ownership, execution order, and evidence gates. |

## Planning and maturity

The [roadmap](../ROADMAP.md) is the planning index. Its depth and reach phases preserve the long-term destination; its M0–M4 maturity tracks and parked experiment section give each open non-epic issue one primary execution home. Linked GitHub issues remain authoritative for live state.

Topic `README.md` files below remain current truth only. Planned behavior belongs in the topic's `test-plan.md`, the owning issue, and the roadmap until executable evidence lands. A topic test plan should link the canonical issue for each open gap, then define stable requirement and case IDs before implementation begins. Every case must name its requirement, exact behavior, and explicit oracle, plus its evidence type and status. Do not copy the complete backlog into every topic.

## Self-consistency checks

Executable tests that keep a current-truth doc synchronized with the code it describes, rather than relying on a reviewer to notice drift by eye.

- **README architecture ports.** The top-level [`../README.md`](../README.md) "Architecture" section names `colorful-core`'s public port traits (`Parser`, `Lexicon`, `Annotator`, `Analyzer`). *Requirement:* the documented port bullets and the crate's actual `pub trait` set must match exactly, bidirectionally — a renamed, added, or removed port fails this test instead of the README silently drifting. *Oracle:* set equality between the parsed README bullet names and the `pub trait` names scanned from `colorful-core/src/lib.rs`. *Evidence:* `crates/colorful-core/tests/port_inventory.rs` `readme_architecture_names_every_public_port_trait`. *Status:* implemented.

## Design records

Proposal-era decisions, written before implementation. They explain *why* and do not pose as the current reference.

- [ADR-0001](design/0001-scope-and-delivery.md) — scope and delivery model (no-ML v0, LSP-first).
- [ADR-0002](design/0002-hexagonal-ports.md) — hexagonal architecture and the `Parser`/`Lexicon`/`Annotator` seam.
- [ADR-0003](design/0003-pure-rust-parser.md) — a pure-Rust parser; tree-sitter declined for the core.
- [ADR-0004](design/0004-portable-ir-admission.md) — GraphQL/compatibility authority generates portable structural admission while semantic invariants remain named in each consumer.
- [ADR-0005](design/0005-optional-vale-analyzer.md) — a Vale v3 process boundary prepares an I/O-free analyzer snapshot without making an external engine part of Colorful's default path.
- [ADR-0006](design/0006-editor-adapter-versioning.md) — editor adapters share the workspace release version and accept only the same pre-1.0 `colorful-lsp` minor line.
- [ADR-0007](design/0007-wasm-c-abi-exports.md) — an experimental `colorful-wasm` module reproduces `colorful ir` bytes through a plain C ABI, under a `#[no_mangle]` source-policy exception that is registered and pending architecture review (Proposed).
- [ADR-0008](design/0008-bounded-quote-annotation.md) records the decision to separate quoted subjects from readings. [RFC 0008](design/rfc-0008-bounded-quote-annotation.md) specifies how to pair quotations, assess evidence and display supported roles.

## Audits

Point-in-time engineering assessments, generated at a specific commit. Like design records, they are historical snapshots, not living references — check each page's own status note before trusting a specific finding.

- [documentation & README audit](audits/documentation-readme-audit-2026-06-28.md) — 2026-06-28 completeness check of the README against the codebase.
- [ready-to-ship assessment](audits/ready-to-ship-assessment-2026-06-28.md) — 2026-06-28 exhaustive quality, risk, and production-readiness review.
- [two-phase assessment](audits/two-phase-assessment-2026-06-28.md) — 2026-06-28 DX/IQ/strategic review.

## Topics

- [CLI](topics/cli/README.md) — command dispatch, shared input behavior, and the public `colorful-cli` library boundary.
- [parsing](topics/parsing/README.md) — how prose is lexed and shaped into structure (the `Parser` port).
- [lexicon](topics/lexicon/README.md) — the closed-class word set and classification (the `Lexicon` port).
- [open-class POS](topics/open-class-pos/README.md) — the Goalpost 2 domain contract for noun, verb, adjective, and adverb tagging.
- [coloring](topics/coloring/README.md) — how classification becomes ANSI output and LSP semantic tokens.
- [linting](topics/linting/README.md) — the `Analyzer` port and the prose rule pack (CLI warnings + LSP diagnostics).
- [ir](topics/ir/README.md) — the intermediate representation (`colorful.syntax/v1`, a Wesley-generated contract) and the [compiler ladder](topics/ir/architecture.md).
- [downstream consumers](topics/downstream-consumers/README.md) — how Graft, jedit, and other tools consume `colorful.syntax/v1`.
- [editor integrations](topics/editor-integrations/README.md) — how `colorful-lsp` reaches VS Code, Zed, and generic LSP clients.
- [distribution](topics/distribution/README.md) — install paths, package boundaries, and release artifacts.

## Contributor workflows

- [evidence toolchains](workflows/evidence-toolchains/README.md) — current Rust, Node, TypeScript, mutation, property-test, and fuzz evidence pins plus their separation from MSRV and time-based compatibility signals.
- [release process](workflows/release-process/README.md) — the release runbook, profile adapter, automation boundary, publication, and witness discipline.
  - [skipped v0.4.0 publication map](workflows/release-process/skipped-v0.4.0-publication-map.md): which release rules apply to v0.4.1 when the previous public tag, `v0.4.0`, was never published, with file and line references at one commit.
- [PR size reporting](workflows/pr-size-reporting/README.md) — informational line-count diff advisory signal and exclusions in CI.
- [merge gate](workflows/merge-gate/README.md) — protected-branch requirements, live ruleset drift evidence, and required-context recovery.
- [repository maintenance](workflows/repository-maintenance/README.md) — locked Rust dependency policy, actionable intake, ownership, dependency review, and CodeQL.
- [Rust source policy](workflows/rust-source-policy/README.md) — first-party unsafe-code declarations, Cargo-target inventory, and registered exceptions.

## Releases

- **Candidate v0.5.0** covers quotation evidence in editors and the playground, installation and release delivery. Read the [scope](goalposts/v0.5.0/release.md) and [check results](goalposts/v0.5.0/verification.md).
- **Published v0.4.3** ships `colorful-wasm`, the static playground, the installer and expanded vocabulary. The [release packet](goalposts/v0.4.3/release.md) defines the scope. The [verification witness](goalposts/v0.4.3/verification.md) records publication, installation and rollback.
- **Published v0.4.2:** [release packet](goalposts/v0.4.2/release.md): the first installable release of the 0.4 line, carrying the `0.4` source plus the SBOM working-tree cleanup, security/dependency refreshes, and CI policy fixes after `v0.4.1` failed during `cargo publish`. Tagged at `4036247` and published; the [verification witness](goalposts/v0.4.2/verification.md) records its publication evidence.
- **Abandoned v0.4.1:** [release packet](goalposts/v0.4.1/release.md): the annotated `v0.4.1` tag exists at `3cd2772`, but the release was tagged and never published, because its publish workflow failed during `cargo
  publish` on an untracked `crates/colorful-core/sbom.json`; its [verification witness](goalposts/v0.4.1/verification.md) is at the terminal `abandoned` phase, and `v0.4.2` carries its work forward.
- **Abandoned v0.4.0:** [release packet](goalposts/v0.4.0/release.md): hardened public boundaries, responsive editor analysis, reproducible evidence, and signed distribution preparation. The annotated `v0.4.0` tag exists at `bc17f09`, but the release was tagged and never published, because its publish workflow failed at admission validation; its [verification witness](goalposts/v0.4.0/verification.md) is at the terminal `abandoned` phase, and `v0.4.1` carries its work forward.
- [v0.3.0](goalposts/v0.3.0/release.md) — deterministic open-class POS roles (noun/verb/adjective/adverb), contextual disambiguation, diagnostic JSON, and Plain Text editor activation fixes ([verification](goalposts/v0.3.0/verification.md)).
- [v0.2.1](goalposts/v0.2.1/release.md) — Goalpost 1, "prose linter", plus the surface IR, vocabulary manifest, source editor integrations, and release package recovery ([verification](goalposts/v0.2.1/verification.md)).
- [v0.2.0](goalposts/v0.2.0/release.md) — Goalpost 1, "prose linter", plus the surface IR, vocabulary manifest, and source editor integrations ([failed publish attempt](goalposts/v0.2.0/verification.md)).
- [v0.1.0](goalposts/v0.1.0/release.md) — Goalpost 0, "English lights up" ([verification](goalposts/v0.1.0/verification.md)).

See [`../ROADMAP.md`](../ROADMAP.md) for the release train and [`../CHANGELOG.md`](../CHANGELOG.md) for the ledger.
