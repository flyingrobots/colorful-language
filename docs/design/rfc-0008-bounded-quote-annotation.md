---
title: RFC 0008 — Bounded quote annotation
summary: Decide subject participation and quotation reading independently, preserve the evidence for each, and show supported roles beside lexical classifications.
type: decision
audience: Colorful contributors implementing and reviewing quoted spans
status: accepted
authors: [Codex (GPT-6)]
created: 2026-12-15T20:30:19-08:00
updated: 2026-12-15T22:30:20-08:00
related: ["flyingrobots/colorful-language#474", "flyingrobots/colorful-language#487", 0008-bounded-quote-annotation.md, ../topics/open-class-pos/test-plan.md]
---

# RFC 0008 — Bounded quote annotation

Colorful should tell a reader when a quotation is the subject of a clause, even when the surrounding words leave its meaning open. [ADR-0008](0008-bounded-quote-annotation.md) ratifies this design for [issue #474][issue]. The examples give acceptance criteria for the implementation. The [evidence from the pull request](#measured-behavior) describes the code reviewed on 2026-12-15.

Contents · [Decision](#decision) · [Executive summary](#executive-summary) · [What five leaves can tell us](#what-five-leaves-can-tell-us) · [Observation](#observation) · [Determination](#determination) · [Projection](#projection) · [Work bounds](#work-bounds) · [Verification](#verification) · [Appendices](#appendices)

## Decision

In `“Go!” is what she shouted.`, the quotation is the subject and an utterance, a report of speech. In `“Go!” is a complete sentence.`, the same subject is a mention, a reference to the wording. The word inside keeps its own part of speech in both sentences.

```mermaid
mindmap
  root((Quoted span))
    Observe
      Pairs and parents
      Coordinated groups
      Five leaves per edge
    Determine
      Subject participation
      Mention or utterance
      Missing or conflicting cues
    Project
      Ordered spans
      Hover labels
```

_Figure 1. Structure identifies the occurrence, evidence supports individual answers, and the display retains a subset of the analysis._

The annotator first observes the quotation in context, then decides each question independently. The final step, projection, selects what to show. A reader hovering over a word can see its part of speech and the roles supported by its enclosing quotations.

## Executive summary

Make one decision per group of coordinated quotations in a single version of the text. In `“A” and “B” and “C” are words.`, the predicate `are words` applies to all three members. Pair the delimiters, join the members, then read at most five leaves beyond each outside edge. A leaf is one word, number or punctuation node from the parser. A single quotation forms a group of one.

| Approach | Benefit | Limitation |
| --- | --- | --- |
| First matching rule in [PR #487][pr] | Small implementation | An early punctuation or copula match can conceal better or conflicting evidence. |
| Five leaves around each individual pair | Strictly local predicate search | Early members of a long coordination lose their shared predicate. |
| Bounded evidence at the group edges | Shared predicates, partial answers and reproducible explanations | Pairing and grouping inspect structure across the paragraph. Some valid constructions remain unresolved. |
| Persistent interpretation history | Explains how a reading changed between revisions | Requires identities and storage across edits. The hover question needs only one snapshot. |

_Table 1. The group defines the unit of interpretation. Each quotation keeps its own range._

The group approach retains a shared predicate even when it lies far from the first member. Use five leaves per edge and eight levels of nesting as initial engineering limits. The grammar identifies explicit English constructions. It cannot establish a writer’s intent or the truth of a report.

## What five leaves can tell us

A short window can hide decisive information. A rule can also fail to use information already in view. Chapter 30 of James Ross’s _Contextual Claims 2: Causality Edition_ separates those failures. If two sources give a rule the same input but require different answers, that input alone cannot settle the question.[^1]

### Identical observations

Does the surrounding clause explicitly report speech? Only the sixth leaf distinguishes the two long sentences. The first describes speech and the second describes an inscription. All four subjects are identifiable from `is what`.

| Source after `“Go!”` | Five visible leaves | Next leaf, for the reader only | Required roles |
| --- | --- | --- | --- |
| `is what the young guard shouted.` | `is what the young guard` | `shouted` | Subject |
| `is what the young guard erased from the board.` | `is what the young guard` | `erased` | Subject |
| `is what the guard shouted.` | `is what the guard shouted` | `.` | Subject, Utterance |
| `is what the guard erased.` | `is what the guard erased` | `.` | Subject |

_Table 2. The long pair hides the decisive verb. Removing one adjective lets the same five slots distinguish speech from erasure._

The baseline command `colorful ir -` at [`c4f548f`][base] places the quotation at UTF-8 bytes `[0,9)` and `is what` at `[10,17)`. These ranges include the start and exclude the end. In both long inputs the five leaves end at byte 33. Neither explanation may cite the verb starting at byte 34.

The reporting rule also fails inside that window. It accepts `the` plus one alphabetic word as a speaker. It consumes `the young`, then sees `guard` where it expects a reporting verb. The window is full (`Full`) and the grammar has already failed (`NoMatch`). Increasing the budget alone cannot repair that mismatch.

### Controlled change to the budget

Hold the grammar fixed. In the rule test only, give both short sentences a limit of four leaves. The visible `is what the guard` is a valid prefix. Keep `Subject` and record that the budget cut off a possible match (`PrefixCut`). Restore the fifth slot. Only `shouted` at `[28,35)` supplies `Utterance`. The editing rule for `erased` requires the verb immediately before a quotation.

A full window describes how much the observer collected. A cut requires a viable prefix as well. Keep the production budget at five and test those facts separately.

## Observation

Build the observation from the [parser’s ordered leaves][parser]. Each `Word` or `Punct` belongs to a sentence and has a byte range. In `“Run!” shouted the guard.`, the parser can start another sentence before `shouted`. Look beyond the closer to find the outer clause.

### Pair once in source order

Each opener identifies a distinct occurrence in this analysis. The pair includes both delimiters. Link it to its parent to retain the ordered path through every enclosing quotation, including those that receive no role.[^2]

1. Classify each leaf and intervening gap once. Treat a contiguous run of ASCII periods, question marks and exclamation marks as one terminator. Cache its exact-single-bang flag separately. A whitespace gap with at least two logical line breaks is a paragraph fence. Count CRLF as one break and lone CR or LF as one each.
2. Accept `“…”`, `‘…’`, `"…"` and `'…'`. Keep up to eight frames with opener, style, parent and cumulative word count at entry. Directional openers can nest in the same style. Straight styles may nest only while that style is absent from the stack. Other quotation glyphs are opaque punctuation fences in this profile.
3. Leave apostrophes inside a parser word untouched. For a straight mark, try to close the matching top frame first. Require an adjacent leaf on the left and a gap, punctuation or end on the right. Otherwise allow an opening at a document or paragraph start, after a gap or after punctuation, with an adjacent right leaf and no active opener of that style. Ignore a trailing straight apostrophe after a word when it cannot close. Other unpaired straight marks fence context.
4. A directional closer consumes only its matching top frame. A closer aimed at an ancestor below another frame invalidates the open group, even for a single quote. With no active curly single opener, a trailing `’` touching a word on its left is a possessive apostrophe. Ignore other stray closers at depth zero for pairing and treat them as fences. Any remaining mismatched directional closer inside a group invalidates that group.
5. On a match, record both mates and the word-count difference. A numeric leaf counts as a word for eligibility. An empty or punctuation-only pair still fences context. Keep descendants tentative until the outermost pair closes. Finish indexing with a compact list of surviving pairs in opener order and links to adjacent siblings, so grouping never rescans the leaves.
6. On a ninth opener or invalid pairing, remove the unfinished root and its tentative descendants and quarantine the rest of that paragraph. A blank line resets the stack and quarantine. At a blank line or end, discard unfinished groups. Retain earlier completed roots. Block context across discarded regions.

An apostrophe in `She said, “The dogs’ toys broke.”` leaves the outer quote intact. An active single-quoted passage can still make a possessive resemble its closer. This profile accepts that ambiguity and never searches alternative pairings.

### Group boundaries

Join adjacent, word-bearing siblings with the same parent only when their sole intervening leaf is an unquoted `and` or `or` and there is no paragraph fence. Use maximal chains. Propagate the first opener forward and the last closer backward once per link. Compute one decision per group and associate it with each member. No role covers the joining word. An enclosing quotation can still label that word independently.

### Rule input

Collect up to five same-level leaves outward from the first opener and the last closer. Preserve order and intervening punctuation. Stop before a parent edge, another quote, discarded region, blank line, outer terminator or document edge. Record the stop reason if reached before the limit. After collecting five, mark `Full` without examining a sixth leaf, even to test whether one exists. A clause starts at the document, paragraph or parent-interior start, or immediately after a terminator, semicolon or colon. A comma alone never starts one.

The rule input contains eligibility, clause-start status, bounded cue features in each slot, stop reasons and whether the final member ends directly in a period-only terminator. Cache word category, capitalization and cue membership during indexing. Keep raw source, absolute offsets, occurrence IDs, group size, parser sentence lengths and later token classes outside the decision function. A separate map attaches ranges, membership and scope to the result. A witness records the evidence for one rule. Keep it within this analysis and return only spans with supported roles.

Equal rule inputs must produce equal candidates, decisions and local witnesses. With the same location map, their located witnesses must also match. Moving a paragraph changes offsets. Closing an unfinished parent or changing a coordination can change the observation itself. In `“A” and “B” and “C” are words.`, replacing `words` with `missing` legitimately removes `Mention` from the first quote. The predicate after its group’s right edge changed.

## Determination

Evaluate all rules on the same observation. Each can support a subject, a reading or both. Treat competing interpretations of one occurrence as alternatives.[^3] Omitting a label leaves that question open.

### English cues

Match contiguous leaves at the group edge. Read left patterns in normal text order ending immediately before the opener, and right patterns starting immediately after the closer. Cue literals use ASCII case-insensitive equality. Punctuation occupies a slot and cannot be skipped.

| Rule | Required observation | Support |
| --- | --- | --- |
| `subject.copula` | Clause start and right finite copula followed by a word leaf | Subject |
| `form.count` | Right `has`, `have` or `contains`, count, unit | Mention and, at clause start, Subject |
| `form.label` | Right finite copula or `can be`, then optional `not`, optional `a` or `an`, optional `complete`, then a grammatical label | Mention and, at clause start, Subject |
| `form.highlight` | Right `is orange` | Mention |
| `name.head` | Left `word`, `verb` or `noun` | Mention |
| `edit.left` | Left `erased`, `underlined`, `highlighted` or `replace` | Mention |
| `report.left` | Left speaker, reporting verb, literal comma | Utterance |
| `report.after` | Right speaker then reporting verb, or reporting verb then speaker. Exclude a final member ending in a period-only terminator. | Utterance |
| `report.what` | Clause start and right `is what` or `was what`, then speaker and reporting verb | Subject and Utterance |

_Table 3. Each row can contribute independently. The subject rule still succeeds when the report rule has insufficient evidence._

A finite copula is `is`, `was`, `are` or `were`. A count is a nonempty sequence of ASCII digits in one leaf or an English number word from `two` through `ten`. Units are `letters`, `words` and `digits`. Labels are `word`, `sentence`, `verb`, `noun`, `article`, `numeral`, `conjunction` and their regular plurals. Optional elements occur at most once in the stated order. No rule can consume more than five slots, even when the full expansion would be longer.

A speaker is one of `I`, `you`, `he`, `she`, `it`, `we`, `they`, a capitalized alphabetic word, or `the` plus one alphabetic word. Use the original case for the capital test. Use Rust’s Unicode `char::is_alphabetic` for each character of an alphabetic word and `char::is_uppercase` for the first character of a capitalized one. Reporting verbs are `said`, `asked`, `shouted`, `replied` and `whispered`. Try every applicable pattern. The period guard separates `“Stop.” She said nothing.` from `“Stop,” she said.` It sacrifices some genuine attributions. Punctuation alone supplies no reading.

Treat `is orange` as the narrow highlighting convention required by [#474][issue]. `“Signalled” is orange.` therefore gets both Subject and Mention. `“Sunset” is orange.` can describe the color of an object and still receives the same labels. Record that false positive explicitly. `“Signalled” is blue.` receives Subject alone. Extending the convention requires evidence for the additional predicate.

### Witnesses

Each complete rule contributes a witness for each value it supports.[^4] Record the rule identifier, question, candidate, ordered relative slots and boundary flags. For a partial match, keep the missing requirement and stop reason separately.

Remove identical records. Serialize them in a fixed order by question, candidate, rule identifier, slot sequence, flags and gap fields. Bind the result to the group, member, ranges and enclosing path during projection. A hidden token has no slot to cite.

### Decision states

Use the set of distinct values supported by complete matches for each question. An incomplete cue explains a gap without cancelling a complete match.

| Evidence for one question | Internal result | Label |
| --- | --- | --- |
| No eligible word-bearing pair | Inapplicable | None |
| Eligible, no complete support | Underdetermined, with any observed gaps | None |
| One distinct supported value | Determined, retaining every supporting rule and any gaps | That value once |
| Both Mention and Utterance supported | Underdetermined by conflict, retaining both sets of witnesses | Neither reading |

_Table 4. Incomplete cues contribute diagnostics. Only complete support decides a question._

Record `NoMatch` for an observed mismatch, `Boundary` for a viable prefix stopped by a fence or source edge and `PrefixCut` for a viable prefix stopped by the window budget. Test a prefix from the group outward, reversing the matching direction on the left. Require at least one matched slot for a prefix diagnostic. A full window alone never implies `PrefixCut`. A complete cue survives an unrelated gap. In `The word “runs” has four.`, the naming head establishes Mention while the count lacks a unit.

In `She said, “Go!” is a complete sentence.`, `report.left` cites `[0,9)` and `form.label` cites `[20,42)` for the same pair `[10,19)`. Keep both readings internally. Neither is displayed. The comma supplies no clause start, so this pair emits no span. If an independent subject determination survives a reading conflict, emit Subject alone.

### The disputed inner quote

Keep `She said, “The ‘runs’ has four.”` as an explicit regression case. The article names no grammatical category. The count omits its unit. A similar sentence, `The “genius” has four.`, can refer to a person. The outer report is supported and the inner reading remains open.

| Inner context inside the same report | Complete evidence for the inner quote | Hover on `runs` |
| --- | --- | --- |
| `The ‘runs’ has four.` | None | Utterance |
| `The word ‘runs’ has four.` | Naming head | Utterance, Mention |
| `The ‘runs’ has four letters.` | Count and unit | Utterance, Mention |
| `The word ‘runs’ has four letters.` | Both cues | Utterance, Mention |

_Table 5. Varying one cue at a time exposes both omissions and duplicate labels._

The [assertion at `ed1a198`][assertion] gives the first row an inner `Mention`. Replace that expectation in a dedicated test change. Preserve the original sentence and add the three controls, including the [nested example in the quotation casebook][casebook] in the last row. Both positive cues together still yield just one inner label.

## Projection

Keep three views distinct. The analysis records every surviving pair. The span list contains pairs with at least one supported role. Hover shows each inherited label once. These labels cannot reconstruct the full path of attribution.[^5]

### Port boundaries

Keep the [port responsibilities in ADR-0002][ports]. The parser owns shallow structure. The lexicon answers context-free word queries. The contextual annotator owns pairing, cues and determinations. The analyzer retains its lint behavior. Pure types and the optional `Annotator::annotate_syntactic_roles(source, tree)` belong in `colorful-core`. The default returns an empty vector. Contextual rules belong in `colorful-lexicon`. A pure pairing helper may be shared across invocations.

### Lexical independence

The [baseline annotator][lexical] needs a separate lexical correction. Running `colorful ir -` on the [two-line fixture][fixture] at `c4f548f` returned `VERB` for `Signalled` and `CONTENT` with a null `openClassKind` for `Run`.

Apply the existing lexical rules first. Only unresolved content with a verb candidate qualifies. Require the entire interior of a valid pair to be ASCII-case-insensitive `run` immediately followed by one literal `!`, with no other bytes. Apply this rule equally in speech and mention. Never use a quote role to select a word’s part of speech.

Compare two separate baselines. With lexical rules fixed, requesting roles must preserve every byte of the canonical intermediate representation (IR), `colorful.syntax/v1`. Across the lexical correction, pin the intended change for eligible `run!` and check unaffected controls. Preserve resolved classes, unrelated ambiguous words, bare `Run!`, `“Run !”`, `“Run!!”` and malformed quotes. The rule is an explicit narrow heuristic. A single bang cannot make every verb candidate imperative.

### Span output

Emit at most one `SyntacticSpan` per supported pair, sorted by opener. Use the original delimiter-inclusive range. The only nonempty role arrays are `[SUBJECT]`, `[MENTION]`, `[UTTERANCE]`, `[SUBJECT, MENTION]` and `[SUBJECT, UTTERANCE]`. The optional WebAssembly (WASM) export `colorful_syntactic_roles` returns a JSON array alongside the IR. Each record has `byteRange.startUtf8`, `byteRange.endUtf8` and `roles`. Keep this result local to the same source bytes, unit ID and worker request. It carries no standalone proof of identity.

### Validation

The Rust producer must check exact mate identity and eligibility against the pair index before emission. For example, `“a” “b”` has two pairs, `[0,7)` and `[8,15)`. A fabricated `[0,15)` has compatible glyphs at both ends. Checking glyphs and nesting alone cannot prove it is a pair. The browser can validate shape and geometry on the bound producer result. A consumer of independent span lists would need the actual pairing relation or a fresh pairing pass.

In the browser, require the declared fields, finite safe integer offsets in range, increasing starts, distinct compatible delimiter token endpoints, strictly nested or disjoint intervals, depth at most eight and exactly the supported role arrays. Check delimiter endpoints against the ordered token stream in the same forward sweep. Stage the result until validation has succeeded. Reject a malformed list as a unit before publishing any labels. Keep valid lexical analysis available. An absent optional export yields no roles. Invalid input UTF-8 is an error. Preserve [ADR-0007][wasm] buffer lifetime, status and trap handling. Copy the canonical result before the next call. Discard stale replies together.

### Hover

Sweep spans in opener order alongside the ordered tokens. Enter a frame at its opener and leave after its closer. Cache the parent’s ordered labels followed by the frame’s labels, deduplicating at first occurrence. Apply the result only to fully enclosed `WORD` and `NUMBER` tokens. Keep punctuation and delimiters unlabeled. Convert UTF-8 boundaries once to the UTF-16 coordinates used by the browser.

In `She said, “The word ‘runs’ has four letters.”`, the outer `[10,53)` contributes Utterance, the inner `[22,32)` contributes Mention, and `letters` receives only Utterance. With the unit and head removed, two scopes survive but only one span remains. In [nested-question][question], two utterance spans survive and hover shows Utterance once. In `“42” is a numeral.`, the [numeric token][number] remains `NUMBER` and displays Subject and Mention. These examples distinguish the three views.

## Work bounds

The additional quote work must grow linearly with the input. The projector reviewed in [PR #487][pr] scans every span for every word. The Rust code can also rescan the remaining text for each closer and revisit the same coordinated suffix.[^6]

### Measured behavior

At `ed1a198`, the [quote classifier][implementation] returned `Utterance` for `She erased “Go!” from the board.` and `Subject, Mention` for `“Go!” is what she shouted.` Native probes used `ProseParser` and `ContextualOpenClassAnnotator`. The accepted readings are `Mention` and `Subject, Utterance` respectively.

A Node.js probe called [`projectTokens`][projector] with four synthetic word tokens and one span per repetition of `“Run” is a word.` followed by a space. A JavaScript proxy counted indexed reads of the span array. For 16, 32, 64 and 128 repetitions it counted 1,024, 4,096, 16,384 and 65,536 reads. Doubling the input quadrupled the count.

The same projector returned no roles for the `NUMBER` token in `“42” is a numeral.` even with a valid `[SUBJECT, MENTION]` span. These probes measure the projector directly. They establish neither browser latency nor compiled WASM behavior.

### Required bounds

Count input bytes `B`, parser leaves `N`, surviving pairs `P`, eligible maximal groups `G` and emitted spans `S`. Then `G ≤ P`, `S ≤ P` and `P ≤ floor(N/2)`. The limits apply per invocation with a fixed rule set and nesting depth.

| Stage | Bound | Accounting |
| --- | --- | --- |
| Index and pair | O(B + N) time, O(N) auxiliary space | Classify each byte range and gap once. Each tentative entry is cleared at most once. |
| Group and observe | O(P) after indexing | At most two boundary transfers per coordination link and ten captured exterior slots per group. Count stop checks separately. |
| Determine and emit | O(G + P) | Fixed rule set and local slots per group. Members reference shared evidence. A source-order walk avoids sorting spans. |
| Validate and display | O(N + S) after indexing coordinates | Each valid span enters and leaves once per sweep. At most eight frames hold at most three unique labels each. |
| Convert coordinates | O(B) time and at most O(B) map space | Build a byte-to-UTF-16 map once or advance monotonically. |

_Table 6. Each group captures at most ten slots. Rules can compare the cached features without revisiting the source._

Check counts before allocation. Bound a candidate list by the leaf count before traversing it and reject oversized role arrays before consuming them. Account separately for transport bytes and JSON decoding. The [playground input limit][limit] of 200,000 bytes applies only to that adapter. The [two WASM entry points][exports] still parse separately. This design gives no end-to-end latency guarantee.

## Verification

Keep [POS-11a][plan] planned until executable evidence establishes both [fixture][fixture] lines through the real parser, lexical pass, compiled WASM export and hover. The [test plan][cases] owns the case identifiers and their status.

| Cases | Required evidence |
| --- | --- |
| POS-11a, POS-11b | Preserve both verbs. Compare canonical bytes with the optional pass on and off. Check both spans in the playground. |
| POS-11c, POS-11r | Pin the eligible lexical correction in mention and speech. Compare unrelated exclamations and malformed forms with the baseline. |
| POS-11d–POS-11f, POS-11s | Contrast speech, editing, naming, ordinary subjects and the known limitations of the period and highlighting rules. |
| POS-11g, POS-11i, POS-11t | Exercise delimiters, possessives, crossing pairs, depth, paragraph recovery and completed earlier roots. |
| POS-11h, POS-11o, POS-11u | Verify group boundaries, nested scope paths, shared predicates and distinct member ranges. |
| POS-11j, POS-11q | Compare the sweep with exhaustive containment. Exercise numbers, malformed results, invalid UTF-8, stale replies and false mates. |
| POS-11k | Compare equal long views and shift the source offsets. Withhold and restore the fifth slot in the short pair. |
| POS-11l | Count scans, transfers, slots and frame operations for each family in the scaling test. |
| POS-11m, POS-11n, POS-11p | Compare decisions and witnesses for competing readings, incomplete evidence, duplicate rules and all four inner contexts. |

_Table 7. Separate checks identify whether a failure arose in observation, grammar, lexical classification or display._

The controlled experiment in Table 2 changes the budget while holding the grammar fixed.[^7] A future grammar experiment could hold the budget fixed and vary which speakers the rule accepts. Count newly correct readings and new false positives separately.

Use the [casebook][casebook] as a source of contrasts. A punctuation-only quotation such as `“?”` is intentionally outside this word-bearing grammar. The casebook’s broader linguistic readings remain useful without becoming blanket acceptance criteria. Update the living topic reference when the tested behavior lands.

## Appendices

The glossary defines the terms used in the decision. The references distinguish the principles behind it from the evidence about Colorful.

### Glossary

Three different questions arise for each quotation. What can a rule observe? What does that observation establish? What reaches the reader? The following terms keep the answers distinct.

| Term | Meaning |
| --- | --- |
| Occurrence | One matched pair with a parent and two delimiter positions in this version of the text. |
| Group | A single eligible occurrence or a maximal chain of coordinated siblings. |
| Observation | The bounded input available to the rules after grouping. |
| Determination | A supported value or the reason a question remains unsettled. |
| Witness | A record of a rule and its local evidence, later bound to source ranges. |
| Projection | A view that deliberately drops information, such as duplicate hover labels. |

_Table 8. A reader can see a label without seeing the complete chain of quotations that support it._

Consult the pair index for the enclosing path and the witnesses for the reason behind a label. Neither can be recovered from hover alone.

### Prior work

Ross’s _Contextual Claims_ separates scope, evidence and the conclusions a limited observer can draw. Colorful borrows those distinctions within one snapshot. Edit history and persistent identities would serve a different question about how an interpretation changes over time.

Colorful’s port boundaries, portable representation and experimental WebAssembly interface constrain what can cross into the playground.[^8] The initial limits of five leaves and eight levels are design choices. The cited work supplies no empirical validation of those limits.

### References

Page numbers refer to physical pages in the September 2026 PDF. Links to the pull request identify the exact code measured on 2026-12-15.

  [^1]: [1] J. Ross, _Contextual Claims 2: Causality Edition_, design draft, Sep. 2026, §§30.1–30.3, PDF pp. 90–91. The kernel criterion and decoder requirement distinguish missing information from failure to use it.

  [^2]: [2] J. Ross, _Contextual Claims 2: Causality Edition_, design draft, Sep. 2026, §§1.1–1.3 and 3.3, PDF pp. 16–17 and 22. Ordered scope matters, annotations are separate and equal content can recur at distinct occurrences.

  [^3]: [3] J. Ross, _Contextual Claims 2: Causality Edition_, design draft, Sep. 2026, §7.1, PDF p. 31. Multiple readings of one source have a shared origin.

  [^4]: [4] J. Ross, _Contextual Claims 2: Causality Edition_, design draft, Sep. 2026, §§9.3–9.4, PDF pp. 38–39. Evidence and unresolved obligations explain judgments, while labels expose selected aspects.

  [^5]: [5] J. Ross, _Contextual Claims 2: Causality Edition_, design draft, Sep. 2026, §19.2, PDF p. 64. A quotation chain preserves attribution without establishing the truth of every embedded statement.

  [^6]: [6] J. Ross, “feat(lexicon,playground): add syntactic-role layer for quoted mentions vs utterances,” _colorful-language_, pull request 487, commit `ed1a198`, Dec. 2026. Available in the [Rust quote helpers](https://github.com/flyingrobots/colorful-language/blob/ed1a198b170cf2b7d32ff03fc64e19b961d81c58/crates/colorful-lexicon/src/lib.rs#L1525-L1853) and [playground projection](https://github.com/flyingrobots/colorful-language/blob/ed1a198b170cf2b7d32ff03fc64e19b961d81c58/playground/src/lib/ir-projection.mjs#L282-L320). These are the implementations exercised by the role and span-read probes.

  [^7]: [7] J. Ross, _Contextual Claims 2: Causality Edition_, design draft, Sep. 2026, §38.3, PDF p. 105. The proposed collision experiment motivates the paired examples and controls.

  [^8]: [8] _Colorful Language_, [hexagonal ports][ports], [portable IR admission](0004-portable-ir-admission.md) and [experimental WebAssembly interface][wasm], revision [`c4f548f`][base], 2026. These decisions place quote interpretation in the contextual adapter and preserve the existing transport contract.

The source probes establish behavior at those revisions only. The [verification cases](#verification) specify the evidence still needed for the accepted design.

### Colophon

Codex (GPT-6) revised the Editor’s Edition on 2026-12-15. James Ross ratified the architecture through ADR-0008. The editorial checks cover Markdown lint, `wide-md --check`, internal links, file citations and the diagram in light and dark themes. Human review of the revised prose remains pending.

[pr]: https://github.com/flyingrobots/colorful-language/pull/487
[issue]: https://github.com/flyingrobots/colorful-language/issues/474
[base]: https://github.com/flyingrobots/colorful-language/tree/c4f548f379fc5a109b919b51b5cd764704297a26
[exports]: https://github.com/flyingrobots/colorful-language/blob/ed1a198b170cf2b7d32ff03fc64e19b961d81c58/crates/colorful-wasm/src/lib.rs#L71-L103
[limit]: ../../playground/src/lib/analysis-controller.mjs#L1
[parser]: ../../crates/colorful-parse/src/lib.rs#L130-L218
[cases]: ../topics/open-class-pos/test-plan.md#quoted-spans
[ports]: 0002-hexagonal-ports.md
[wasm]: 0007-wasm-c-abi-exports.md
[lexical]: https://github.com/flyingrobots/colorful-language/blob/c4f548f379fc5a109b919b51b5cd764704297a26/crates/colorful-lexicon/src/lib.rs#L1507-L1538
[implementation]: https://github.com/flyingrobots/colorful-language/blob/ed1a198b170cf2b7d32ff03fc64e19b961d81c58/crates/colorful-lexicon/src/lib.rs#L1525-L1853
[assertion]: https://github.com/flyingrobots/colorful-language/blob/ed1a198b170cf2b7d32ff03fc64e19b961d81c58/crates/colorful-lexicon/src/lib.rs#L3119-L3159
[projector]: https://github.com/flyingrobots/colorful-language/blob/ed1a198b170cf2b7d32ff03fc64e19b961d81c58/playground/src/lib/ir-projection.mjs#L282-L320
[casebook]: ../../fixtures/torture/casebook.md#nested-mention
[question]: ../../fixtures/torture/casebook.md#nested-question
[number]: ../../crates/colorful-ir/src/projection.rs#L161
[plan]: ../topics/open-class-pos/test-plan.md#cases
[fixture]: ../../crates/colorful-lexicon/fixtures/quoted-mention-vs-utterance.txt
