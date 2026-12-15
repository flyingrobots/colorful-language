# Colorful Language fixtures

Start with [playground.txt](playground.txt). Paste the whole passage into the playground. Then try the individual examples in the [casebook](casebook.md). The [measured results](results.md) identify which readings differed on the published Linux build.

## Three things to look for

1. **Change the reporting clause.** In *“Go!” is a complete sentence*, the quote is an example serving as the subject. In *“Go!” shouted the guard*, the guard is the subject. In *She erased “Go!” from the board*, the inscription is the object. All three contain the same punctuation. For a harder control, *“Go!” is what she shouted* starts with the same quote and copula as the first sentence.
2. **Change the unit under examination.** In *“They record the record” contains four words*, the whole quoted span is the subject. Inside the span, the first *record* is a verb and the second a noun. A pass that labels every quoted word a noun loses the distinction.
3. **Change only the available evidence.** *I saw her duck* has two ordinary readings. Adding *lay an egg* favors the bird. Adding *under the beam and stand up again* favors the action. A future disambiguator should be allowed to leave the short sentence unresolved.

## Run locally

Use Node 22 or later and a built Colorful CLI. Run these from the extracted folder. Each document goes to `colorful ir -` as raw UTF-8 twice. The runner requires no npm packages.

```sh
node run.mjs
node run.mjs --only mention-expression
node run.mjs --only quote-adjacent
node run.mjs --stress --json > local-results.json
```

To test a working tree, point the CLI and the playground projection at the same checkout. Add `--wasm` to compare the parsed CLI and WASM documents when the repository's release WASM build is available.

```sh
node run.mjs --cli /path/to/colorful-language/target/release/colorful --repo /path/to/colorful-language --wasm --stress
```

The optional WASM path uses the project's loader in `crates/colorful-wasm/js/colorful-wasm.mjs` and its build at `target/wasm32-unknown-unknown/release/colorful_wasm.wasm`. The default run uses the CLI. With `--repo`, the runner also checks each projected token, displayed category, UTF-16 slice and reconstructed text through the repository's playground JavaScript.

## Read the results

| Evidence | Meaning | Effect |
| --- | --- | --- |
| Invariants | Two identical CLI responses, SHA-256 and length of the original bytes, ordered token ranges, legal axes, full non-whitespace coverage and outline containment. | A violation fails the run. |
| Checks | Selected token or structural expectations for this pack. For example, a quoted numeral remains numeric. | A mismatch fails the run. |
| Probes | Specific readings or boundaries worth pursuing, including examples beyond the present heuristics. | Report every difference. Add `--require-probes` to make these affect the exit status. |
| Readings | Human judgments about quoted spans, clause roles, attachments and ambiguity. | Review these separately when a suitable analysis layer exists. |

Exit status 0 means the selected checks passed. Status 1 indicates a check or execution failure. Status 2 means strict probe review found differences with all other checks passing. The human readings have no automatic score.

The four JSON arrays in `cases/` contain 122 short documents. Every item has an ID, exact text and a reason. Each marked occurrence has a surface and a half-open UTF-8 byte range. For example, in *“Signalled” is orange.* the word occupies `[3,12)` and the quoted subject occupies `[0,15)`. This distinguishes two occurrences even when their spelling and role are identical.

- `checks` and `probes` use `WORD` for token shape alone. Other expectations name a specific open class, function subtype, proper-noun candidate, unclassified `CONTENT`, or non-word token kind. A missing exact span is reported separately.
- `sentences` and `paragraphCount` pin selected structural controls. `sentenceTargets` gives a proposed boundary for editorial review.
- `readings` names the relevant span and the intended interpretation or alternatives. The current wire format has no fields for these observations.
- The runner adds 12 combinations of quote style and surrounding context for *They record the record*, plus the complete playground passage. It checks all four inner tokens and both delimiters in every combination.
- `--stress` adds 199,999, 200,000 and 200,001 byte documents with repeated prose, curly quotes, CRLF paragraph breaks and space padding. Each has 42,096 tokens. These test the engine and projection around the displayed playground limit. Browser input enforcement requires a separate UI check.

## Using the fixtures at the port boundaries

The automated checks observe the final IR. A mismatch can have several causes. To localize one in Rust, start with the structural spans, then compare direct lexical lookup and contextual annotation on the same source.

| Boundary | Question to answer | Example |
| --- | --- | --- |
| Parser | Are all leaves present at their original bytes? Which sentence owns each closer and opener? | Compare `quote-spaced` with `quote-adjacent`. |
| Lexicon | Does isolated lookup return the same result for the identical surface across contexts? | Look up lowercase *record* independently of the surrounding words. |
| Annotator | Does context distinguish the occurrences while preserving their ranges? | In `record-reverse`, the first *record* is a noun and the second is a verb. |
| Future span analysis | Which span is a mention, a quotation of speech, or the subject of which clause? What can remain unknown? | Compare `imperative-mention`, `imperative-inverted`, `reported-is` and `nested-mention`. |
| Playground | Does the inspector select that exact occurrence through UTF-8 to UTF-16 conversion? | Compare `unicode-nfc`, `unicode-nfd` and `unicode-zwj`. |

In the published build, *“Go!” is a complete sentence.* already yields two structural sentences. A later pass confined to one existing sentence cannot see both the example and its copula. Preserve the original ranges when considering that relation.

The expectations here are authored test proposals. The repository's existing conformance tests remain the reference for its shipping contract.
