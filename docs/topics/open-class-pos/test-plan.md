# Open-class POS — Test Plan

Requirements:

- **POS-1** The core domain model represents open-class noun, verb, adjective, and adverb tags explicitly, without replacing closed-class `FunctionKind`s.
- **POS-2** The `Annotator` port can emit open-class tags using context from a parsed `Tree`, without requiring parser changes or editor-specific types.
- **POS-3** The closed-class adapter remains stable: unknown content words still classify as `Content`, and structural/closed-class behavior does not change.
- **POS-4** A deterministic seed lexicon can tag representative unambiguous open-class words as noun, verb, adjective, and adverb while preserving function-word and number precedence.
- **POS-5** The `colorful.syntax/v1` IR boundary carries open-class noun, verb, adjective, and adverb decisions as an explicit optional axis on `WORD` / `CONTENT` tokens.
- **POS-6** The vocabulary manifest maps explicit open-class axes to distinct presentation roles without changing closed-class adapter behavior.
- **POS-7** The shipped default CLI, IR, and LSP surfaces use the deterministic seed open-class lexicon while preserving closed-class and number precedence.
- **POS-8** The shipped default annotator uses local sentence context to disambiguate a small ambiguous open-class set without changing parser, IR, or editor contracts.
- **POS-9** Packaged editors must prove clean-install live POS visualization for Plain Text and Markdown with explicit theme and fallback evidence.
- **POS-10** Independent behavioral research must test live POS visualization as a separate user proposition before the roadmap treats it as validated.
- **POS-11** Use bounded context to identify quoted subjects, mentions and utterances independently of lexical classification. Preserve source ranges and leave unsupported readings unset.

## Cases

- **POS-1a** — *Requirement:* POS-1. *Behavior:* the core exposes noun, verb, adjective, and adverb as first-class open-class POS values. *Oracle:* equality of `OpenClassKind` values carried by `PosClass::Open`. *Evidence:* `colorful-core` `tests::open_class_pos_contract_is_representable_by_annotator_port`. *Status:* implemented.
- **POS-2a** — *Requirement:* POS-2. *Behavior:* a custom annotator emits open-class tags from a parsed `Tree` without using a `Lexicon`. *Oracle:* class vector equality. *Evidence:* `colorful-core` `tests::open_class_pos_contract_is_representable_by_annotator_port`. *Status:* implemented.
- **POS-3a** — *Requirement:* POS-3. *Behavior:* `ClosedClassLexicon` keeps unknown content words undifferentiated. *Oracle:* equality of `PosClass`. *Evidence:* `colorful-lexicon` `tests::content_words_are_undifferentiated`. *Status:* implemented.
- **POS-4a** — *Requirement:* POS-4. *Behavior:* the seed lexicon tags representative noun, verb, adjective, and adverb words. *Oracle:* equality of `PosClass::Open` values. *Evidence:* `colorful-lexicon` `tests::seed_open_class_lexicon_tags_representative_content_words`. *Status:* implemented.
- **POS-4b** — *Requirement:* POS-4. *Behavior:* the seed lexicon preserves closed-class and number precedence. *Oracle:* equality of `PosClass`. *Evidence:* `colorful-lexicon` `tests::seed_open_class_lexicon_preserves_closed_class_and_number_precedence`. *Status:* implemented.
- **POS-5a** — *Requirement:* POS-5. *Behavior:* `colorful.syntax/v1` projects `PosClass::Open(Noun|Verb|Adjective|Adverb)` as `WORD` / `CONTENT` plus the matching `openClassKind`. *Oracle:* token-axis equality. *Evidence:* `colorful-ir` `integration::open_class_pos_projects_with_explicit_open_class_kind`. *Status:* implemented.
- **POS-5b** — *Requirement:* POS-5. *Behavior:* IR validation rejects `openClassKind` on function words, proper-noun candidates, and non-word tokens. *Oracle:* `ValidationError::IllegalTokenAxes`. *Evidence:* `colorful-ir` `integration::rejects_illegal_token_axes`. *Status:* implemented.
- **POS-6a** — *Requirement:* POS-6. *Behavior:* open-class noun, verb, adjective, and adverb classes map to distinct `VisualRole` values and per-surface projections. *Oracle:* manifest table equality. *Evidence:* `colorful-ir` `vocabulary::tests::pos_classes_map_to_the_expected_roles`. *Status:* implemented.
- **POS-7a** — *Requirement:* POS-7. *Behavior:* the default CLI colorizer emits the manifest ANSI projections for seeded noun, verb, adjective, and adverb words. *Oracle:* exact ANSI string equality. *Evidence:* `colorful-cli` `tests::default_colorizer_emits_seed_open_class_roles`. *Status:* implemented.
- **POS-7b** — *Requirement:* POS-7. *Behavior:* `colorful ir` emits `openClassKind` for seeded noun, verb, adjective, and adverb words on the default path. *Oracle:* JSON token-axis equality. *Evidence:* `colorful-cli` `tests::ir_uses_default_seed_open_class_roles`. *Status:* implemented.
- **POS-7c** — *Requirement:* POS-7. *Behavior:* the default LSP semantic-token path emits noun, verb, adjective, and adverb token types for seeded words. *Oracle:* `SemanticToken` vector equality. *Evidence:* `colorful-lsp` `tests::default_semantic_tokens_emit_seed_open_class_roles`. *Status:* implemented.
- **POS-8a** — *Requirement:* POS-8. *Behavior:* context disambiguates the supported ambiguous set: `book` and `record` as noun/verb, `lead` as noun/verb/adjective, and `fast` as adjective/adverb. *Oracle:* class vector equality. *Evidence:* `colorful-lexicon` `tests::contextual_annotator_disambiguates_ambiguous_open_class_words`, `tests::contextual_annotator_covers_record_and_lead_roles`. *Status:* implemented.
- **POS-8b** — *Requirement:* POS-8. *Behavior:* contextual disambiguation keeps function-word, number, seed-open-class, punctuation, and unlisted-content behavior stable. *Oracle:* class vector equality. *Evidence:* `colorful-lexicon` `tests::contextual_annotator_preserves_existing_precedence`. *Status:* implemented.
- **POS-9a** — *Requirement:* POS-9. *Behavior:* clean installed VS Code/Open VSX and Zed artifacts expose noun, verb, adjective, and adverb roles in Plain Text and Markdown under a reviewed theme and documented fallback. *Oracle:* exact semantic-token roles plus reviewed screenshot/text-equivalent equality after clean activation. *Evidence type:* packaged editor smoke tests and accessible visual evidence. *Tracking:* [#136](https://github.com/flyingrobots/colorful-language/issues/136) and [#154](https://github.com/flyingrobots/colorful-language/issues/154). *Status:* planned.
- **POS-10a** — *Requirement:* POS-10. *Behavior:* the discovery study measures task completion, repeat use, false-positive tolerance, install willingness, and willingness to pay for live POS visualization independently from CI linting and portable IR. *Oracle:* preregistered protocol, participant-group quotas, captured observations, and an explicit continue/narrow/pause decision. *Evidence type:* blinded research packet and study report. *Tracking:* [#158](https://github.com/flyingrobots/colorful-language/issues/158). *Status:* planned.
- **POS-11a** — *Requirement:* POS-11 syntactic-role layer. *Behavior:* preserve lexical `Verb` on quoted words while distinguishing a metalinguistic quoted `Subject`/`Mention` (`“Signalled” is orange.`) from a quoted utterance with an external subject (`“Run!” shouted the guard.`). *Oracle:* lexical `Verb` on the inner word plus distinct span-level syntactic roles (`Subject`/`Mention` vs. utterance). *Evidence type:* fixture [`crates/colorful-lexicon/fixtures/quoted-mention-vs-utterance.txt`](../../../crates/colorful-lexicon/fixtures/quoted-mention-vs-utterance.txt) and compiled adapter checks. *Evidence:* `nested_counts_require_a_naming_head_or_unit`, `quoted_mention_vs_utterance_preserves_verb_and_distinguishes_syntactic_roles`, `syntactic_roles_output_distinguishes_quoted_mention_from_utterance`, the compiled POS-11b test and the POS-11a browser test below. *Tracking:* [#474](https://github.com/flyingrobots/colorful-language/issues/474). *Status:* implemented.
- **POS-12a** — *Requirement:* regular verb conjugation lookup. *Behavior:* `SeedOpenClassLexicon` resolves regular English verb inflections (`-s`, `-es`, `-ies`, `-ed`, `-d`, `-ied`, doubled-consonant `-ed`/`-ing`, and silent-`e` drop `-ed`/`-ing`) for any base verb in `OPEN_CLASS_WORDS` unless an explicit non-verb entry or `-ed` adjective exception applies. *Oracle:* exact `PosClass::Open(OpenClassKind::Verb)` equality on conjugated forms. *Evidence type:* unit test. *Evidence:* `tests::regular_verb_conjugations_resolve_from_known_stems`. *Tracking:* [#480](https://github.com/flyingrobots/colorful-language/issues/480). *Status:* implemented.

## Quoted spans

These cases extend POS-11a for [#474](https://github.com/flyingrobots/colorful-language/issues/474). They cover POS-11 under [ADR-0008](../../design/0008-bounded-quote-annotation.md) and the [accepted grammar in RFC 0008](../../design/rfc-0008-bounded-quote-annotation.md#english-cues). Native integration tests use `ProseParser` and the default annotator. Private evidence checks construct fixture trees from ASCII words and individual punctuation marks. Test names below refer to the [parser integration suite](../../../crates/colorful-parse/tests/quoted_spans.rs), [internal evidence checks](../../../crates/colorful-lexicon/src/quotes/tests.rs), [compiled projection tests](../../../playground/tests/quoted-spans.test.mjs), [loader tests](../../../crates/colorful-wasm/js/loader.test.mjs) and [browser conformance tests](../../../playground/tests/browser-conformance.mjs). Each named [casebook input](../../../fixtures/torture/casebook.md) is a separate document. Compare the entire ordered list of half-open UTF-8 ranges and roles. The fixture runner's lexical checks alone do not exercise these readings.

| Case | Oracle | Evidence type | Status |
| --- | --- | --- | --- |
| POS-11b | On the complete two-line POS-11a fixture, only `[0,15)` has `Subject, Mention` and `[27,37)` has `Utterance`. The words at `[3,12)` and `[30,33)` both carry `VERB`. Compare canonical CLI and WASM IR bytes with and without requesting spans. Hover shows each verb with its own roles and none on `guard`. | Rust integration, WASM parity and browser hover (`POS-11b and POS-11a (browser)`) | implemented |
| POS-11c | `“Run!” is a complete sentence.` and `“Run!” shouted the guard.` both have inner `Verb`. In `Book! Light! Record! Run!` all four remain `Content`. In `mention-expression` and `speech-record` the two `record` tokens remain verb then noun. The respective outer spans are `[0,28)` with `Subject, Mention` and `[0,29)` with `Utterance`. | Native class and span vectors (`only_exact_quoted_run_gets_the_additional_verb_sense`). For both `record` inputs, [POS-11c in the WASM parity suite](../../../crates/colorful-wasm/js/parity.test.mjs) compares canonical bytes before and after requesting roles and checks them against the native CLI. | implemented |
| POS-11d | All four `imperative-*` cases and `reported-is` have exactly one span. In order of mention, speech, inverted, object and reported identification, expect `Subject, Mention`, `Utterance`, `Utterance`, `Mention` and `Subject, Utterance`. Only the object range is `[11,20)`. The others are `[0,9)`. | Table-driven Rust integration (`subject_and_reading_use_independent_evidence`) | implemented |
| POS-11e | For `“Hello,”` followed by `she said.`, `the guard said.` or `said the guard.`, expect only `[0,12)` with `Utterance`. With `she smiled.` or `the young guard said.`, expect no span. Prefix `signal-mention` with `Hello...` or `What?!` and one space. Expect `Subject, Mention` at `[9,24)` or `[7,22)`. | Parser-to-annotator integration (`subject_and_reading_use_independent_evidence`, `silence_covers_missing_and_competing_evidence`) | implemented |
| POS-11f | `mention-in-np` has `Mention` at `[9,19)`. `mention-name` and `mention-spelling` give `Subject` and `Subject, Mention` respectively at `[0,15)`. Expect no spans for `scare`, `quote-fence`, `isolated-record`, `quote-empty`, `quote-unclosed`, `quote-stray` and `quote-mismatch`. | Positive and negative fixture vectors (`subject_and_reading_use_independent_evidence`, `silence_covers_missing_and_competing_evidence`) | implemented |
| POS-11g | Both `The dogs' toys are new. The cats' toys are old.` and `“a ‘b” is red. c’ is blue.` yield no spans. In `"Signalled" is orange. "Run!" shouted the guard.` expect only `[0,11)` with `Subject, Mention` and `[23,29)` with `Utterance`. In `'Go!' can be a verb.` expect `[0,5)` with `Subject, Mention`. Keep contractions as single words. | Delimiter regression cases and generated straight/curly substitutions (`delimiter_substitutions_preserve_readings_and_byte_offsets`, `silence_covers_missing_and_competing_evidence`, `linked_members_keep_their_own_spans`, `grammatical_cues_are_contiguous_and_bounded`, `subject_and_reading_use_independent_evidence`) | implemented |
| POS-11h | `mention-coord` has only `[0,9)` and `[14,22)`, both `Subject, Mention`. For `nested-mention` expect `[10,53)` with `Utterance`, then `[22,32)` with `Mention`. Only `runs` displays both in that order. Nested identical roles in `nested-question` display once. | Native span vectors, worker result and playground projection (`linked_members_keep_their_own_spans`, `nested_counts_require_a_naming_head_or_unit`, `POS-11a (browser)`) | implemented |
| POS-11i | Wrap `“Signalled” is orange.` in seven or eight additional curly pairs. At depth eight retain the inner subject mention. At nine emit no spans in that group. After a blank line, a fresh copy always yields its two roles at the new byte offset. A single line break between `“Go!”` and `she said.` permits `Utterance`. A blank line forbids it. | Boundary sweep over LF, CR and CRLF, with Unicode prefixes (`discarded_groups_cannot_publish_or_leak_across_paragraphs`, `subject_and_reading_use_independent_evidence`, `silence_covers_missing_and_competing_evidence`) | implemented |
| POS-11j | Compare each projected word and number with a simple exhaustive containment oracle on small generated nested and disjoint spans, including NFC, NFD and astral text. Require ordered distinct labels, unchanged UTF-16 slices and no labels on other tokens. Reject crossing, duplicate, unaligned or out-of-bounds ranges as a unit. Missing optional export yields no roles. Stale results cannot replace current labels. | Projection differential and worker/controller tests (`POS-11j (projection`, `stale replies`, `loader)`, `POS-11q`) | implemented |

*Table 1. The same input can test lexical class, span interpretation and displayed labels independently.*

Compare lexical output with roles enabled and omitted under the same lexical rules. Measure the separate lexical correction against the earlier baseline in POS-11r.

### Work limits

POS-11k (implemented) covers the POS-11 observation budget. The Rust tests `full_window_is_not_a_viable_prefix` and `restoring_one_slot_changes_only_the_short_report` implement this case using [the two pairs in RFC Table 2](../../design/rfc-0008-bounded-quote-annotation.md#what-five-leaves-can-tell-us). For both long inputs require identical observations and local witnesses, `Subject` alone at `[0,9)` and an underdetermined reading. Expect `Full` on the right and `NoMatch` for `report.what` at `guard`. The five leaves end at byte 33. Forbid reads of the sixth leaf by the observer. Vary the hidden verb and suffix length, then add leading spaces. Only the spaces may shift the located ranges. Neither change may affect local evidence.

For the two short inputs, mask slot five and use a test budget of four. Both must retain the subject with `PrefixCut` at `is what the guard`. Restore slot five without changing the grammar. Only `shouted` at `[28,35)` supplies `Utterance`. Require `NoMatch` for `erased`. With the same prefix followed by a period and budget five, expect `Boundary` for the missing verb.

POS-11l (implemented) covers POS-11 scaling. The Rust test `scaling_obeys_group_and_index_budgets` and JavaScript test `POS-11l` verify scan and frame counts with 16, 32, 64, 128 and 8,192 repetitions per input. Count work per invocation.

| Repeated input | Suffix added once | Expected subject mentions |
| --- | --- | --- |
| Unmatched `“` | None | Zero |
| Empty `““””` | None | Zero |
| `"a" and` plus a space | `"b" are words.` | One per repetition plus one for `"b"` |
| `“Run” is a word.` plus a space | None | One per repetition |
| The letter `a` repeated within one quoted word | One space followed by `is a word.` | One for the whole input |

*Table 2. Each family isolates a source of repeated work. No other spans should appear.*

Count every visit, including retries. For `B` bytes, `N` leaves, `P` surviving pairs, `G` eligible maximal groups and `S` output spans, require linear indexing in `B + N`. Classify each leaf once and clear each discarded entry at most once. Capture at most `10G` exterior slots and transfer at most two boundaries per coordination link. Count stop checks separately and forbid repeated interior walks. Each projection sweep advances each token once and enters and exits each span once, with at most eight active frames and three distinct labels per word or number. Verify counts alongside complete output. Elapsed time is diagnostic only.

### Evidence behind the labels

These POS-11 cases check distinctions that a label alone cannot establish. Compare internal decisions at the bounded observation boundary and public spans through the annotator port.

| Case | Oracle | Evidence type | Status |
| --- | --- | --- | --- |
| POS-11m | In `She said, “Go!” is a complete sentence.`, retain support for speech at `[0,9)` and wording at `[20,42)` for the same `[10,19)` pair. The reading is underdetermined and the public span list is empty. Reverse rule order and repeat each match. Require the same candidate set and byte-identical canonical witnesses, including rule identifiers, relative slots, flags and gaps. | Rust decision and permutation tests (`candidate_sets_preserve_conflicts_and_ignore_rule_order`, `witnesses_retain_boundary_flags_even_when_readings_agree`, `canonical_gaps_distinguish_each_requirement_and_stop`) | implemented |
| POS-11n | `quote-empty` is inapplicable. `isolated-record` is underdetermined with no supporting cue. Both project to an empty list. For `mention-in-np`, the naming head and count independently support one `Mention` on `[9,19)`. | Rust decision and span vectors (`eligibility_and_mate_identity_precede_display`, `independent_support_survives_an_incomplete_count`) | implemented |
| POS-11o | In `nested-question`, the first `record` at `[34,40)` belongs to `[9,58)` then `[23,55)`, each an utterance. Hover displays `Utterance` once. In `mention-coord`, each member has its own range and the connector at `[10,13)` has no label. No sibling inherits the other's path. | Ordered scope paths and playground projection (`linked_members_keep_their_own_spans`, `eligibility_and_mate_identity_precede_display`, `POS-11j`) | implemented |
| POS-11p | For the four [inner contexts in RFC Table 5](../../design/rfc-0008-bounded-quote-annotation.md#the-disputed-inner-quote), always retain the outer utterance. Keep both scopes. In the original `The ‘runs’ has four.`, require a count stopped by `Boundary` and no inner span. Adding only `word` supplies `name.head` despite that gap. Adding only `letters` supplies `form.count`. Adding both yields both witnesses and one inner `Mention`. | Real parser, Rust decisions and hover vectors (`nested_counts_require_a_naming_head_or_unit`, `independent_support_survives_an_incomplete_count`, `POS-11a` in the browser suite) | implemented |
| POS-11q | In `“42” is a numeral.`, `[3,5)` stays `NUMBER` with `Subject, Mention` from `[0,8)`. Give neither role to delimiters or punctuation. The producer must reject `[0,15)` across `“a” “b”`. In the browser reject a bad final record, unsafe offsets, incompatible endpoints, oversized lists or illegal role arrays before any labels appear. Preserve lexical output. Invalid UTF-8 remains an error. | Producer checks, compiled WASM and browser projection (`POS-11q`, `POS-11a (browser)`, `eligibility_and_mate_identity_precede_display`, `syntactic_roles_output_distinguishes_quoted_mention_from_utterance`) | implemented |
| POS-11r | Compare the [exact quoted imperative](../../design/rfc-0008-bounded-quote-annotation.md#lexical-independence) with the pre-correction lexical baseline. Only an unresolved verb candidate inside a valid pair containing exactly `run!` ignoring ASCII case may change. Keep resolved tokens, bare `Run!`, `“Run !”`, `“Run!!”`, `“ Run!”`, `“Run! ”`, `“Book!”` and unclosed `“Run!` unchanged. | Native lexical differential with roles disabled (`only_exact_quoted_run_gets_the_additional_verb_sense`, `lexical_correction_requires_an_aligned_token`, `CLI comparison against c4f548f`) | implemented |
| POS-11s | `“Stop.” She said nothing.` gives no span. `“Stop,” she said.` gives `Utterance`. `“Sunset” is orange.` gives `Subject, Mention` even for the known object-color false positive. `“Signalled” is blue.` gives only `Subject`. | Rust contrast pairs (`subject_and_reading_use_independent_evidence`, `silence_covers_missing_and_competing_evidence`) | implemented |
| POS-11t | Preserve the outer utterance in `She said, “The dogs’ toys broke.”`. Test both crossing directions with `“a ‘b” c’` and `‘a “b’ c”`. Prefix each malformed group with `“Go!” she shouted.` and append a valid report both before and after a blank line. Retain only the completed prefix and the report after recovery. | Parser-to-annotator recovery vectors for LF, CR and CRLF (`discarded_groups_cannot_publish_or_leak_across_paragraphs`, `subject_and_reading_use_independent_evidence`) | implemented |
| POS-11u | In `“A” and “B” or “C” are words.`, expect one group and three separate `Subject, Mention` spans. Replace `words` with `missing` and expect only `Subject` on each member. Keep connectors unlabeled by that group. Splitting the chain with a blank line before `“C”` leaves only the last member eligible for the shared predicate. | Rust group boundaries, per-member spans and projection (`linked_members_keep_their_own_spans`, `eligibility_and_mate_identity_precede_display`) | implemented |
| POS-11v | Without the optional role export, valid input yields no roles and invalid UTF-8 yields `E_INVALID_UTF8`. After an IR trap, every role call yields `E_TRAPPED` regardless of input. | Loader tests on the ABI v1 fixture (`POS-11v`, `a trap poisons the instance`) | implemented |
| POS-11w | For the fixture verbs and quoted `42`, the accessible token name and Text Equivalent row include the same ordered roles as hover. Keep the lexical classification visible. | Browser conformance on the worker result (`POS-11a` in the browser suite) | implemented |
| POS-11x | With `“a” is a word.` the valid tree yields `Subject, Mention` on `[0,7)`. Append a non-sentence child to the document or a document node to the sentence. Either change must suppress all spans, including the otherwise valid pair. | Direct role calls on valid and malformed trees (`malformed_siblings_invalidate_otherwise_supported_roles`) | implemented |
| POS-11y | In `“run!” run`, a quoted word covering `[3,6)` may become `Verb`. A partial word covering `[3,4)` stays `Content` even when the final `run` passes the lexical precheck. Keep the bare word unchanged. | Lexical classification and core validation of custom parser ranges (`a_bare_run_cannot_promote_a_quoted_fragment`) | implemented |

*Table 3. The same displayed labels can result from different evidence and different enclosing quotes.*

The [ratified inner reading](../../design/0008-bounded-quote-annotation.md#nested-quotation) settles the expectation for POS-11p. Commit `c9ff107` changed the earlier assertion and preserved its original input alongside all three controls.

## Known gaps

- Context disambiguation is deliberately local and deterministic. It is not a production grammar, and it does not attempt probabilistic whole-sentence tagging.
- Unlisted ordinary content words remain undifferentiated `Content` until a richer lexicon or broader contextual annotator covers them.
- Packaged editor/theme evidence remains open in POS-9a.
- Independent behavioral validation remains open in POS-10a; deterministic classification fixtures alone do not validate the user proposition.

## Experimental clause grammar

**POS-12** A versioned grammar consumes Colorful tokens, preserves competing
readings and only refines highlighting after a complete bounded parse.
The rules describe syntax. A downstream consumer decides whether the text
establishes a real obligation.

- **POS-12a** — *Requirement:* POS-12. *Oracle:* two clauses under a guard, with distinct subjects and predicate spans. *Evidence:* integration test `guard`. *Status:* implemented.
- **POS-12b** — *Requirement:* POS-12. *Oracle:* both telescope attachments survive, with shared leaves. *Evidence:* integration test `attachment`. *Status:* implemented.
- **POS-12c** — *Requirement:* POS-12. *Oracle:* preserve Unicode offsets, names and lexical ambiguity. *Evidence:* integration test `references`. *Status:* implemented.
- **POS-12d** — *Requirement:* POS-12. *Oracle:* unsupported and oversized input keeps existing colors. *Evidence:* integration test `fallback`. *Status:* implemented.
- **POS-12e** — *Requirement:* POS-12. *Oracle:* distinct scopes for negation, attribution, options and concessions. *Evidence:* integration test `operators`. *Status:* implemented.
- **POS-12f** — *Requirement:* POS-12. *Oracle:* one engine accepts the Spanish postnominal adjective fixture, rejects a reordered input under that grammar and returns original byte spans. *Evidence:* `spanish_order`. *Status:* implemented.
- **POS-12g** — *Requirement:* POS-12. *Oracle:* conflicting lexical readings retain the original color. *Evidence:* `disagreement_preserves_original_color`. *Status:* implemented.
- **POS-12h** — *Requirement:* POS-12. *Oracle:* reject the fragment “One test.”, locate both technical objects, and preserve intervening negation. *Evidence:* `technical_clauses`. *Status:* implemented.
- **POS-12i** — *Requirement:* POS-12. *Oracle:* refused empty, cyclic and malformed grammar inputs yield no partial parse. *Evidence:* `bounded_rules`. *Status:* implemented.
- **POS-12j** — *Requirement:* POS-12. *Oracle:* keep versioned names intact across internal periods and respect actual sentence boundaries. *Evidence:* `technical_boundaries`. *Status:* implemented.
- **POS-12k** — *Requirement:* POS-12. *Oracle:* periods end sentences at whitespace or EOF. Soft wraps and internal dots stay inside sentences. *Evidence:* `period_boundaries`. *Status:* implemented.
- **POS-12l** — *Requirement:* POS-12. *Oracle:* runs of sentence punctuation form one ending and stay outside the object. *Evidence:* `terminal_runs`. *Status:* implemented.
- **POS-12m** — *Requirement:* POS-12. *Oracle:* separate interrupted dialogue turns, retain closing quotes and keep lowercase speech tags attached. *Evidence:* `dialogue_turns`. *Status:* implemented.
- **POS-12n** — *Requirement:* POS-12. *Oracle:* distinguish capitalized actions from proper-name speech tags. *Evidence:* `dialogue_turns`. *Status:* implemented.

### Reproduce POS-12

Run `cargo test --locked -p colorful-cli --test grammar` for the cases in
`crates/colorful-cli/tests/grammar.rs`. To inspect a reading, run the example
with a sentence on standard input. Omit `--forest` for ANSI highlighting.

```sh
printf '%s' 'A supplies the manifest!' | cargo run --locked -p colorful-cli --example grammar -- --forest
```

The example reports UTF-8 byte offsets and shared alternatives. The optional
annotator keeps existing colors when readings disagree, the grammar lacks
a complete reading or the parser reaches a limit. The English rules cover
a small vocabulary. The Spanish test exercises a separate word order in the
same chart parser. Neither test establishes dependency accuracy.

The sentence tests check boundaries separately from clause recognition.
Whitespace or EOF can finish a punctuation run. Paragraph breaks can end
interrupted dialogue. A short list of English speech verbs after a single word identifies
possible attribution regardless of capitalization. A fragment
can have the right boundaries and still return `Unsupported`.

### Fragment readings

- **POS-13a** — *Oracle:* complete and extendable readings coexist, partial paths preserve competing lexical roles and exclude dead productions. *Evidence:* `fragment_paths`, `complete_and_extendable`. *Status:* implemented.
- **POS-13b** — *Oracle:* a lowercase action after quoted dialogue ends at EOF, while a speech attribution stays attached. *Evidence:* `lowercase_action`. *Status:* implemented.
- **POS-13c** — *Oracle:* pending callers join their child predictions by word index. An unfinished noun reading prevents a completed verb reading from forcing a color. *Evidence:* `prefix_consensus`. *Status:* implemented.

Use the POS-12 example with `James was` and then `James was about to`.
A complete reading has a root. An open fragment can also have pending
productions and a sorted list of next terminals in `expected`. Follow
a pending nonterminal by matching its symbol and cursor to a frame's
head and start word. Recursive predictions can share a frame, so track
visited frames during traversal. Child indices refer to the same node
array as complete readings. Only the root and its descendants establish
complete readings. Pending nodes participate in highlighting consensus.

`Prefix` means only continuations remain. `Unsupported` means this grammar
found neither kind of reading. `Limit` means analysis stopped at a resource
bound.

### Incremental chart

- **POS-14** — *Oracle:* retain unchanged word columns through suffix edits and punctuation changes. Match fresh forests through ambiguity, UTF-8 edits, deletions and limit recovery. *Evidence:* `incremental_edits`. *Status:* implemented.

Pass successive versions of one fragment to the example, one per line.

```sh
printf '%s\n' 'James was' 'James was about to' 'James was about to run' 'James was about to leave' |
  cargo run --locked -p colorful-cli --example grammar -- --edits
```

Expect `reused_words` values of 0, 2, 4 and 4. Each update tokenizes and
annotates the whole fragment again. The chart keeps the longest prefix
whose text, spans, lexical classes and reference flags agree. It restores
the resource budget at that boundary and rebuilds the suffix. Each result
owns its snapshot. This exercise measures chart reuse only.

### Productive English morphology

- **POS-15** — *Oracle:* recover regular and irregular forms, retain tense ambiguity, and constrain invented verbs by clause position. Check short words and nonverbal controls. *Evidence:* `verb_forms`, `invented_verbs`. *Status:* implemented.
- **POS-15b** — *Oracle:* preserve the name reading of capitalized modifiers and reject quantity fragments as clauses. *Evidence:* `invented_verbs`. *Status:* implemented.
- **POS-15c** — *Oracle:* dictionary entries for conjugated verbs do not license spurious infinitives. *Evidence:* `inflected_seed_entries`. *Status:* implemented.

Inspect spelling evidence independently of clause recognition.

```sh
printf '%s\n' 'Codexed running studied taken walked' |
  cargo run --locked -p colorful-cli --example grammar -- --forms
```

The optional English grammar tests candidate stems by inflecting them
back to the observed spelling. Unknown candidates carry `guessed: true`.
For example, both `codex` and `codexe` yield `codexed`. Both past tense
and participle readings survive until the grammar constrains their role.
The example does not learn or persist a dictionary. The rules cover
ASCII words, approximate consonant doubling and a small irregular table.
They can miss dialect variants and admit spurious guesses, especially
where plural nouns resemble third-person verbs.

### Attributive names and object relatives

- **POS-16** — *Oracle:* the packed forest contains a connected reading of all eight Buffalo tokens with an omitted object relativizer, three place modifiers and two predicates. Compare ordinary explicit and implicit relatives, unchanged plurals and incomplete clauses. *Evidence:* `buffalo_reading`, `ordinary_relatives`. *Status:* implemented.

### English ambiguity corpus

- **POS-17** — *Oracle:* stable forests across five stress categories, with structural evidence for garden paths, nested relatives, shifts in lexical role, alternative attachments and scope. Record unsupported cases explicitly. *Evidence:* `stress_corpus`. *Status:* implemented.

- **POS-18** — *Oracle:* count full derivations over unique nodes, verify pending and completed paths, compare edits with fresh forests and check byte spans. Empty productions stay unsupported. Semantic role assignment stays outside the grammar. *Evidence:* `mechanics` tests and `mechanics.jsonl`. *Status:* implemented.

Run `cargo test --locked -p colorful-cli --test grammar`. The cases in
`crates/colorful-cli/tests/grammar/stress.tsv` pair input with exact
symbol and source text checks. Three recorded gaps now return `Partial`:
the long comparative conditional, punctuation-free repeated “that” and
the quotation-dependent “had” sequence. Revisit their oracles when the
grammar can analyze them. A matched span alone does not prove a preferred
interpretation. The Buffalo test follows one connected derivation.

The adjacent `mechanics.jsonl` cases count entire derivations by summing
alternative families and multiplying child counts. One, two and three
trailing prepositional phrases yield 2, 5 and 14 trees. These are counts
under the pilot grammar, not general complexity bounds. The shared test
helper checks distinct node keys, distinct child lists, UTF-8 boundaries,
reachability and acyclicity, including nodes used by pending frames.

The edit cases compare complete snapshots with fresh parses and check
the internal structure of rebuilt suffixes after a byte shift. They do
not require object identity across snapshots. The chicken case checks
a single adjective phrase with an infinitive. No semantic role or
coreference decision is part of the oracle.

### Lexical evidence and bounded recovery

- **POS-19–21** — *Oracle:* ambiguous dictionary roles, unknown suffixes and default candidates survive on source-aligned leaves with provenance. Closed-class guesses are forbidden. *Evidence:* `evidence`.
- **POS-22–23** — *Oracle:* recover a bounded cover with explicit gaps and retain equal covers. Assert fresh forest equivalence across edits, protected fast paths and grammar validation. *Evidence:* `islands`, `reversible`.

*Status:* implemented.

Run `cargo test --locked -p colorful-cli --test grammar`. The recovery tests
include `question_runs` and `edit_lifecycle`. A fixed seed generates 12
insertions, replacements or deletions per input. The test samples byte
positions and expands edits to valid UTF-8 boundaries. Every snapshot,
including the original, must match a fresh parse and pass the forest
checks. This covers 32 inputs and 416 snapshots.

```sh
printf '%s\n' 'The dog chased ??? ??? in the park.' |
  cargo run --locked -p colorful-cli --example grammar -- --forest
```

A detached `???` represents a gap. Attached punctuation still terminates
a sentence. A failed normal parse starts a separate bounded chart at
scan stalls. Each `%island` declaration names a productive nonterminal
and a positive integer weight. Among discovered constituents the cover
maximizes token coverage, minimizes inferred tokens and island count,
then prefers the longest constituent and highest total weight. The cost
of a constituent uses its least speculative derivation. The forest retains
all readings within it. One guessed word cannot form its own island.

A `Partial` root is a synthetic `Fragment` whose families list ordered
islands and `UnparsedSpan` gaps. More than 256 tied families returns
`Limit`. No eligible island gives `Unsupported`. The optional highlighter
retains its baseline colors on partial input. Replacing a gap can restore
a complete sentence without retaining the previous recovery chart.

Check `complete_root` before treating a root as a sentence. Lexical
evidence summarizes all retained terminal candidates, excluding gaps.
`Dictionary` includes grammar vocabulary, recognized identifiers and
known morphology. `Mixed` includes guessed readings. `Inferred` means
all surviving terminal readings are guesses. None establish a factual
claim. The ellipsis fixture retains two lexical readings of “Bill” under
one elliptical construction, without interpreting the possessor.

### Precision calibration

- **POS-24** — *Oracle:* account for scanned candidates and terminal survival with exact source spans, expose the limit phase, and retain the ordinary parse result. *Evidence:* `calibration_profiles`. *Status:* planned.

- **POS-25** — *Oracle:* score unique byte spans, count full packed derivations and alternative covers separately, and keep recovery gaps out of lexical counts. *Evidence:* `scripts/grammar-calibration.test.mjs`. *Status:* planned.

Run `node --test scripts/grammar-calibration.test.mjs` to check the scorer.
For local replay, build the grammar example and run
`node scripts/grammar-calibration.mjs "$CORPUS"` from the repository root.
The optional second argument selects the built example. The scorer
requires the exact frozen source by SHA-256. The repository stores byte
offsets and aggregate results only. The original segment boundaries
must match. The example's `--profiles` mode emits pre-scan candidates
by span, terminal and source. Segments over 96 tokens are measured
separately up to 4096 tokens without running a larger chart.

The v1 development sample includes all six inferred-only occurrences,
40 distinct mixed texts spread across the inferred-token ratio,
nine distinct dictionary-backed texts and 45 short partials.
The latter were chosen by content hash from distinct single-line
segments of 8–84 characters. One annotator labeled a preferred reading
for clause, NP, VP and PP spans using absolute half-open UTF-8 offsets.
Count overt subjects and complements, coordinated phrases and their
members, and extended noun phrases with their modifiers. Treat compounds
as units. Include imperative clauses with implicit subjects. Exclude
outer punctuation and syntactic helper nodes.

Score each unique symbol and byte interval anywhere in the retained
forest once. Extra alternative spans count against precision. The
sample was inspected during development. It is neither a held-out set
nor an estimate of production accuracy. Full-corpus metrics report
trees per complete parse, covers per partial parse, dictionary-backed
complete parses per input segment and total limit events.

- **POS-26** — *Oracle:* determiners retain their lexical roles in headings, and a preposition ending in “ing” cannot become a guessed progressive. *Evidence:* `function_word_controls`. *Status:* implemented.

- **POS-26b** — *Oracle:* a simple singular determiner subject rules out bare present verbs while regular third-person, plural, modal, past and nominalized readings remain available. *Evidence:* `agreement_controls`. *Status:* implemented.
