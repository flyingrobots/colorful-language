# Measured results for Colorful 0.4.3

The Linux CLI and the playground’s JavaScript projection passed the fixed checks on all **138 documents**. The run covered 373 selected token assertions, structural controls, repeated CLI output and three large documents. The exploratory set had **32 differences across 33 probes**. These are deliberately selected hard cases, including the capitalized examples added after the initial run. The ratio cannot estimate general accuracy.

## What to investigate first

1. **Quote ownership.** In *“One.”“Two.”*, the first sentence ends at byte 13, after the next opening quote. The second sentence starts at *Two*. A single separating space restores both pairs. In *“Go!” is a complete sentence.*, the first sentence ends after the closing quote at byte 9 and the second starts at *is* at byte 10. A rule that only reads the current structural sentence would miss the outer predicate.
2. **One intervening word.** *They record the record* yields VERB and NOUN. Inserting *quietly* changes just the first *record* to unclassified CONTENT. This is a direct test of how much context the annotator can use.
3. **The capitalization heuristic.** *I underlined “jumps” twice* yields VERB. Capitalizing just the J produces PROPER_NOUN_CANDIDATE. The same capitalized form at the beginning of *“Jumps” has five letters* yields VERB. This could be a title in another context. The fixture asks for the word-as-example reading.
4. **Build identity.** The release tags *signalled* as a verb after *They*. It leaves the quoted word and the Dumas occurrence unclassified. The supplied local playground screenshots show VERB at the corresponding spans. The version label alone cannot settle the discrepancy.

## Exploratory results

Each row refers to one exact occurrence. CONTENT means that the analyzer left the open class unspecified. The casebook supplies the intended reading and any relevant ambiguity.

| Case | Surface | Bytes | Observed | Proposed |
| --- | --- | --- | --- | --- |
| [signal-lookout](casebook.md#signal-lookout) | signalled | `[13,22)` | `CONTENT` | `VERB` |
| [signal-dumas](casebook.md#signal-dumas) | signalled | `[70,79)` | `CONTENT` | `VERB` |
| [signal-mention](casebook.md#signal-mention) | Signalled | `[3,12)` | `CONTENT` | `VERB` |
| [signal-object](casebook.md#signal-object) | signalled | `[17,26)` | `CONTENT` | `VERB` |
| [signal-both](casebook.md#signal-both) | Signalled | `[25,34)` | `CONTENT` | `VERB` |
| [seed-object-capital](casebook.md#seed-object-capital) | Jumps | `[16,21)` | `PROPER_NOUN_CANDIDATE` | `VERB` |
| [scare](casebook.md#scare) | brilliant | `[9,18)` | `CONTENT` | `ADJECTIVE` |
| [quote-adjacent](casebook.md#quote-adjacent) | sentence boundaries | `[0,20)` | `[[0,13],[13,20]]` | `[[0,10],[10,20]]` |
| [record-interrupt](casebook.md#record-interrupt) | record | `[13,19)` | `CONTENT` | `VERB` |
| [record-parenthetical](casebook.md#record-parenthetical) | record | `[25,31)` | `CONTENT` | `VERB` |
| [flies-eat](casebook.md#flies-eat) | flies | `[10,15)` | `VERB` | `NOUN` |
| [flies-eat](casebook.md#flies-eat) | like | `[16,20)` | `CONTENT` | `VERB` |
| [seed-saw](casebook.md#seed-saw) | saw | `[10,13)` | `VERB` | `NOUN` |
| [seed-learned](casebook.md#seed-learned) | learned | `[4,11)` | `VERB` | `ADJECTIVE` |
| [seed-rose](casebook.md#seed-rose) | rose | `[4,8)` | `VERB` | `NOUN` |
| [seed-rose](casebook.md#seed-rose) | rose | `[9,13)` | `VERB` | `VERB` |
| [modal-can](casebook.md#modal-can) | can | `[9,12)` | `AUXILIARY` | `VERB` |
| [modal-can](casebook.md#modal-can) | can | `[30,33)` | `AUXILIARY` | `NOUN` |
| [modal-may](casebook.md#modal-may) | May | `[15,18)` | `AUXILIARY` | `PROPER_NOUN_CANDIDATE` |
| [modal-may](casebook.md#modal-may) | May | `[31,34)` | `AUXILIARY` | `PROPER_NOUN_CANDIDATE` |
| [nominal-ing](casebook.md#nominal-ing) | reading | `[22,29)` | `CONTENT` | `NOUN` |
| [object-pair](casebook.md#object-pair) | object | `[2,8)` | `CONTENT` | `VERB` |
| [object-pair](casebook.md#object-pair) | object | `[16,22)` | `CONTENT` | `NOUN` |
| [noun-ending](casebook.md#noun-ending) | need | `[5,9)` | `AUXILIARY` | `VERB` |
| [noun-ending](casebook.md#noun-ending) | need | `[22,26)` | `AUXILIARY` | `VERB` |
| [adjective-ly](casebook.md#adjective-ly) | daily | `[10,15)` | `ADJECTIVE` | `ADVERB` |
| [duck-bird](casebook.md#duck-bird) | duck | `[10,14)` | `CONTENT` | `NOUN` |
| [duck-action](casebook.md#duck-action) | duck | `[10,14)` | `CONTENT` | `VERB` |
| [garden-path](casebook.md#garden-path) | raced | `[10,15)` | `CONTENT` | `VERB` |
| [garden-control](casebook.md#garden-control) | raced | `[10,15)` | `CONTENT` | `VERB` |
| [daily-control](casebook.md#daily-control) | daily | `[21,26)` | `ADJECTIVE` | `ADVERB` |
| [unicode-rtl](casebook.md#unicode-rtl) | Jumps | `[20,25)` | `PROPER_NOUN_CANDIDATE` | `VERB` |
| [html-as-text](casebook.md#html-as-text) | Jumps | `[38,43)` | `PROPER_NOUN_CANDIDATE` | `VERB` |

## Reproduction

The command below uses the executable and the checkout under test. The recorded run used Node 24.24.0 and the release CLI on Linux x86-64. The JavaScript checks used the repository projection module directly. Browser interaction, the local development build, the WASM executable and direct Rust port calls were outside this run.

```sh
node run.mjs --cli /path/to/colorful --repo /path/to/colorful-language --stress --json
```

- The [source revision](https://github.com/flyingrobots/colorful-language/commit/e19c09f995640ade930c1277911d96efcc0aad78) identifies the inspected code and [playground projection](https://github.com/flyingrobots/colorful-language/blob/e19c09f995640ade930c1277911d96efcc0aad78/playground/src/lib/ir-projection.mjs).
- The [release run](https://github.com/flyingrobots/colorful-language/actions/runs/49389420744) supplied artifact 16809665291. The archive SHA-256 matched the accompanying digest.
- The CLI binary SHA-256 was `fc0335d8bc2695d97798544f57601f6a2c1c80a59238ae6c5ac9c410107065f5`.
- The runner returned status 1 for a deliberately incorrect role in a temporary copy and status 2 for a missed probe with `--require-probes`.
