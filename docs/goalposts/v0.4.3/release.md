# colorful-language v0.4.3 — Release Packet

## Release thesis

`v0.4.3` delivers the `colorful-wasm` experimental WebAssembly build of
`colorful ir`, the static Vite + Vue + TypeScript WASM playground with
headless browser conformance coverage, the interactive `scripts/install.sh`
installer, and expanded `colorful-lexicon` open-class coverage with
deterministic morphology fallback on top of the published `v0.4.2` release.

## Version decision

Release `0.4.3` after `v0.4.2`. Measured against `v0.4.2`, the change is a
backward-compatible feature and vocabulary release on the `0.4` line: no
breaking Rust public API changes under `colorful-core`, `colorful-ir`,
`colorful-lsp`, or `colorful-cli`, while expanding `colorful-lexicon`
open-class and morphology coverage and adding `crates/colorful-wasm`
(`publish = false`), `playground/`, and `scripts/install.sh`. The synchronized
editor adapters advance to `0.4.3` on `colorful-lsp >=0.4.0 <0.5.0`.

## Scope

### Must ship

- All eight published crates (`colorful-core`, `colorful-lexicon`,
  `colorful-parse`, `colorful-ir`, `colorful-lint`, `colorful-projection`,
  `colorful-lsp`, `colorful-cli`) and synchronized editor adapters at `0.4.3`
  ([#470](https://github.com/flyingrobots/colorful-language/issues/470)).
- Expanded `colorful-lexicon` open-class vocabulary, ambiguous-word rules, and
  deterministic morphology fallback
  ([#468](https://github.com/flyingrobots/colorful-language/issues/468)).
- Experimental `colorful-wasm` (`wasm32-unknown-unknown`) build and loader
  ([#326](https://github.com/flyingrobots/colorful-language/issues/326)),
  static `playground/` UI
  ([#461](https://github.com/flyingrobots/colorful-language/issues/461)), and
  Playwright headless browser conformance suite
  ([#462](https://github.com/flyingrobots/colorful-language/issues/462)).
- Interactive installer `scripts/install.sh` and offline test suite
  ([#458](https://github.com/flyingrobots/colorful-language/issues/458)).

### May slip

- Public Homebrew tap
  ([#37](https://github.com/flyingrobots/colorful-language/issues/37)) and
  Marketplace/Open VSX/Zed registry listings
  ([#154](https://github.com/flyingrobots/colorful-language/issues/154)), GitHub
  Pages playground deployment
  ([#463](https://github.com/flyingrobots/colorful-language/issues/463)),
  first-use study
  ([#464](https://github.com/flyingrobots/colorful-language/issues/464)), and
  `colorful-wasm` lint diagnostics export
  ([#465](https://github.com/flyingrobots/colorful-language/issues/465)).

### Not included

- Market validation and user discovery
  ([#155](https://github.com/flyingrobots/colorful-language/issues/155),
  [#158](https://github.com/flyingrobots/colorful-language/issues/158)),
  project-local lexicon overlays
  ([#172](https://github.com/flyingrobots/colorful-language/issues/172)), or
  future moonshot phases
  ([#13](https://github.com/flyingrobots/colorful-language/issues/13),
  [#14](https://github.com/flyingrobots/colorful-language/issues/14)).

## Goalposts

- **Synchronized 0.4.3 release line:** all eight version sources in
  `.continuum/release.yml` advance together to `0.4.3`
  ([#470](https://github.com/flyingrobots/colorful-language/issues/470)).
- **Expanded open-class lexicon coverage:** `SeedOpenClassLexicon` and
  `ContextualOpenClassAnnotator` classify common English prose across CLI,
  LSP, and WASM surfaces
  ([#468](https://github.com/flyingrobots/colorful-language/issues/468)).
- **WASM build, playground, and installer:** `colorful-wasm`, `playground/`, and
  `scripts/install.sh` land with parity and browser conformance evidence
  ([#326](https://github.com/flyingrobots/colorful-language/issues/326),
  [#458](https://github.com/flyingrobots/colorful-language/issues/458),
  [#461](https://github.com/flyingrobots/colorful-language/issues/461),
  [#462](https://github.com/flyingrobots/colorful-language/issues/462)).

## Scoped slices

| Disposition | Slices |
| --- | --- |
| Synchronized 0.4.3 release line | [#470](https://github.com/flyingrobots/colorful-language/issues/470) |
| Expanded open-class lexicon coverage | [#468](https://github.com/flyingrobots/colorful-language/issues/468) |
| WASM build, playground, and installer | [#326](https://github.com/flyingrobots/colorful-language/issues/326), [#458](https://github.com/flyingrobots/colorful-language/issues/458), [#461](https://github.com/flyingrobots/colorful-language/issues/461), [#462](https://github.com/flyingrobots/colorful-language/issues/462) |
| May slip | [#37](https://github.com/flyingrobots/colorful-language/issues/37), [#154](https://github.com/flyingrobots/colorful-language/issues/154), [#463](https://github.com/flyingrobots/colorful-language/issues/463), [#464](https://github.com/flyingrobots/colorful-language/issues/464), [#465](https://github.com/flyingrobots/colorful-language/issues/465) |
| Explicitly excluded | [#155](https://github.com/flyingrobots/colorful-language/issues/155), [#158](https://github.com/flyingrobots/colorful-language/issues/158), [#172](https://github.com/flyingrobots/colorful-language/issues/172), [#13](https://github.com/flyingrobots/colorful-language/issues/13), [#14](https://github.com/flyingrobots/colorful-language/issues/14) |

## Explicit non-claims

- This packet does not mean `v0.4.3` has been tagged, published, or publicly
  verified, and it does not mean final preflight or the release dry run has
  passed on the commit to be tagged.
- `v0.4.3` GitHub Release URLs and public verification results remain absent
  until public bytes resolve.

## Risks and rollback

- **Tag-time failure:** run final preflight and a green `release.yml` dry run
  on `main` at the exact commit to be tagged before pushing `v0.4.3`.
- **Rollback:** patch forward from `v0.4.3` on any post-tag defect; users
  needing the previous release reinstall `v0.4.2`.

Publication and rollback owner: `@flyingrobots`.

## Acceptance evidence

- **Synchronized 0.4.3 release line:** `bash scripts/release-profile-check.sh`,
  `node scripts/check-editor-version-policy.mjs`, and
  `bash scripts/release-prep.sh` pass at `0.4.3`.
- **Expanded open-class lexicon coverage:** `cargo test --all --locked` and
  `node --test crates/colorful-wasm/js/parity.test.mjs` pass at `0.4.3`.
- **WASM build, playground, and installer:** `bash scripts/test-install.sh` and
  `npm --prefix playground test` pass at `0.4.3`.

See [`verification.md`](verification.md) for the staged witness.
