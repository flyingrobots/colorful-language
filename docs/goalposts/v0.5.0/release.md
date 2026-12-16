# colorful-language v0.5.0 — Release Packet

## Release thesis

Colorful can explain a quoted word in the editor and in the browser without changing the word's lexical class. The installer pairs the tools with the selected editor, and a successful release requests an update of the public playground from the same commit.

## Version decision

Release `0.5.0` after `v0.4.3`. The optional `Annotator::annotate_syntactic_roles` method, public role and span types, and LSP hover are new capabilities. The pre-1.0 policy calls for a minor version. Ship both editor adapters with `colorful-lsp >=0.5.0 <0.6.0`. Upgrade or roll back the server and adapter together.

## Scope

### Must ship

- Publish the synchronized crates and editor packages with the release checks below. The previous release record includes a tested rollback ([#500](https://github.com/flyingrobots/colorful-language/issues/500)).
- Preserve quotation boundaries and lexical classes. Show supported roles on words and numbers in the playground and LSP. Include the new parser fixtures and regular verb forms ([#474](https://github.com/flyingrobots/colorful-language/issues/474), [#475](https://github.com/flyingrobots/colorful-language/issues/475), [#476](https://github.com/flyingrobots/colorful-language/issues/476), [#480](https://github.com/flyingrobots/colorful-language/issues/480), [#492](https://github.com/flyingrobots/colorful-language/issues/492)).
- Select one stable release per installer run unless a version is pinned. Verify native downloads and report whether the editor package was installed, saved or staged. Include matching setup instructions and correct the generated formula license ([#418](https://github.com/flyingrobots/colorful-language/issues/418), [#472](https://github.com/flyingrobots/colorful-language/issues/472), [#493](https://github.com/flyingrobots/colorful-language/issues/493), [#495](https://github.com/flyingrobots/colorful-language/issues/495), [#505](https://github.com/flyingrobots/colorful-language/issues/505)).
- Serve the playground from the latest successful stable release. Include the browser entry point, toolbar fix and documentation cleanup ([#463](https://github.com/flyingrobots/colorful-language/issues/463), [#483](https://github.com/flyingrobots/colorful-language/issues/483), [#485](https://github.com/flyingrobots/colorful-language/issues/485), [#488](https://github.com/flyingrobots/colorful-language/issues/488), [#494](https://github.com/flyingrobots/colorful-language/issues/494)).

### May slip

The first-use study ([#464](https://github.com/flyingrobots/colorful-language/issues/464)) and a separate Wasm lint export ([#465](https://github.com/flyingrobots/colorful-language/issues/465)) do not block this release.

### Not included

A public Homebrew tap ([#37](https://github.com/flyingrobots/colorful-language/issues/37)), editor registry submissions, automatic tag creation and any replacement of v0.4.3 assets are outside this release.

## Goalposts

- **Quotation evidence** covers segmentation, verb lookup, the bounded annotator, the regression corpus and hover.
- **Installation** covers the predecessor rehearsal, the server, VSIX, Zed source, formula and installer outcomes.
- **Playground** covers the release selector, browser behavior, documentation and build identity.

## Scoped slices

| Work | Issues |
| --- | --- |
| Quotation evidence | [#474](https://github.com/flyingrobots/colorful-language/issues/474), [#475](https://github.com/flyingrobots/colorful-language/issues/475), [#476](https://github.com/flyingrobots/colorful-language/issues/476), [#480](https://github.com/flyingrobots/colorful-language/issues/480), [#492](https://github.com/flyingrobots/colorful-language/issues/492) |
| Installation | [#418](https://github.com/flyingrobots/colorful-language/issues/418), [#472](https://github.com/flyingrobots/colorful-language/issues/472), [#493](https://github.com/flyingrobots/colorful-language/issues/493), [#495](https://github.com/flyingrobots/colorful-language/issues/495), [#500](https://github.com/flyingrobots/colorful-language/issues/500), [#505](https://github.com/flyingrobots/colorful-language/issues/505) |
| Playground | [#463](https://github.com/flyingrobots/colorful-language/issues/463), [#483](https://github.com/flyingrobots/colorful-language/issues/483), [#485](https://github.com/flyingrobots/colorful-language/issues/485), [#488](https://github.com/flyingrobots/colorful-language/issues/488), [#494](https://github.com/flyingrobots/colorful-language/issues/494) |
| May slip | [#464](https://github.com/flyingrobots/colorful-language/issues/464), [#465](https://github.com/flyingrobots/colorful-language/issues/465) |
| Excluded | [#37](https://github.com/flyingrobots/colorful-language/issues/37) |

_Table 1. Issue scope relative to v0.4.3._

## Explicit non-claims

The candidate is untagged. Release preflight, the hosted release dry run, provenance, public downloads and live deployment remain separate checks. The current public playground remains online until publication succeeds.

## Risks and rollback

If a candidate check fails, stop before tagging. Keep the previous site live if deployment fails. Retry Pages only for the verified latest stable release. If a published package fails, restore the v0.4.3 server and editor pair and prepare a new patch version. Leave published assets intact. The release maintainer (@flyingrobots) handles publication and rollback.

## Acceptance evidence

- **Quotation evidence** requires `cargo test --all --locked`, compiled Wasm parity and a packaged editor probe. In `She said, “The ‘runs’ has four.”`, hover must preserve the verb and the outer utterance without inferring an inner mention. In `“42” is a numeral.`, the numeric class remains visible.
- **Installation** requires `bash scripts/release-prep.sh`, `bash scripts/test-install.sh` and `node --test scripts/install.test.mjs`. Compare `bash scripts/install.sh --print-version` with the latest published tag. Pin `--version 0.5.0` when testing local assets. Verify eight versioned crates, CLI and server archives for Apple Silicon, Linux x86-64 and Windows x86-64, VSIX, Zed source, five checksum files, the formula and both CycloneDX SBOMs. Check public provenance after publication.
- **Playground** requires `node --test scripts/pages-release.test.mjs`, the browser conformance suite and the release-only workflow. After deployment, compare `build.json` with the annotated tag commit and check the Wasm version and install links.

See the [verification witness](verification.md) for observed results.
