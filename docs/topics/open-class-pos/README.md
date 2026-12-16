# Open-class POS

Open-class POS is the Goalpost 2 path for distinguishing ordinary content words as nouns, verbs, adjectives, and adverbs. The current implementation establishes the domain contract, deterministic seed and contextual adapters, default surface wiring, and IR/vocabulary support for carrying those distinctions.

## Core contract

`colorful-core` represents open-class decisions as:

```rust
PosClass::Open(OpenClassKind::Noun)
PosClass::Open(OpenClassKind::Verb)
PosClass::Open(OpenClassKind::Adjective)
PosClass::Open(OpenClassKind::Adverb)
```

`PosClass::Content` remains meaningful: it is an open-class word whose specific noun/verb/adjective/adverb role is unknown. `FunctionKind` remains separate for closed-class words such as articles, prepositions, conjunctions, pronouns, auxiliaries, determiners, and negators.

The `Parser` still produces only structure. The `Lexicon` may identify unambiguous entries in isolation, but context-dependent choices belong behind the `Annotator` port. `ContextualOpenClassAnnotator` uses that port to disambiguate a small ambiguous set without changing the parser, CLI, LSP transport, or editor adapters.

## Seed lexicon

`colorful_lexicon::SeedOpenClassLexicon` is the deterministic base lexicon for the shipped CLI, IR, and LSP surfaces. It wraps the closed-class behavior and then checks a small representative seed table for noun, verb, adjective, and adverb entries.

`ClosedClassLexicon` is still available and still leaves unknown content words as `Content`. `SeedOpenClassLexicon` preserves that closed-class and number precedence, resolves regular English verb conjugations (`-s`, `-es`, `-ies`, `-ed`, `-d`, `-ied`, doubled-consonant `-ed`/`-ing`, and silent-`e` drop `-ed`/`-ing`) from known verb stems unless an explicit entry, ambiguous-word rule, or `-ed` adjective exception applies, and leaves all other unlisted content words as `Content`.

## Contextual annotator

`colorful_lexicon::ContextualOpenClassAnnotator` is the shipped default annotator for the CLI, `colorful ir`, linting, and LSP paths. It first delegates to `LexicalAnnotator<SeedOpenClassLexicon>` so closed-class, number, proper-noun, punctuation, and seed-open-class behavior remain shared. It then refines only `Content` tokens from a small ambiguous table when local context is strong enough:

| Word | Supported contextual roles |
| --- | --- |
| `book` | noun, verb |
| `record` | noun, verb |
| `lead` | noun, verb, adjective |
| `fast` | adjective, adverb |
| `run` | verb, noun |

_Table 1. The surrounding words can select a sense for these ambiguous entries._

The following examples show how a local cue resolves the ambiguity.

- `the book` classifies `book` as `Open(Noun)`.
- `I book rooms` classifies the second `book` as `Open(Verb)`.
- `the fast river` classifies `fast` as `Open(Adjective)`.
- `connects fast` classifies `fast` as `Open(Adverb)`.

If the context is not one of the supported deterministic patterns, the word stays `Content`.

For a still-unresolved `run` with a verb candidate, a matched quotation containing exactly `run!` selects `Verb`. This rule ignores ASCII case. Bare `Run!`, `“Run !”` and `“Run!!”` receive no such correction. It applies independently of the quotation’s role.

## Quoted spans

Hover over a word or number in the playground to see **Syntactic Span** when the surrounding text supports a role. The token keeps its part of speech. The accessible button name and **Text Equivalent** table show the same roles. A quotation can serve as a subject, refer to the wording itself (a mention) or report speech (an utterance).

| Input | Hover target | Syntactic Span |
| --- | --- | --- |
| `“Signalled” is orange.` | `Signalled` | Subject · Mention |
| `“Run!” shouted the guard.` | `Run` | Utterance |
| `“Go!” is what she shouted.` | `Go` | Subject · Utterance |
| `“Go!” is what the young guard shouted.` | `Go` | Subject |
| `She said, “The ‘runs’ has four.”` | `runs` | Utterance |
| `She said, “The word ‘runs’ has four letters.”` | `runs` | Utterance · Mention |
| `“42” is a numeral.` | `42` | Subject · Mention |

_Table 2. The same quoted subject can have different readings. Enclosing labels appear first and repeated labels appear once._

The adapter pairs straight and curly quotes up to eight levels deep. A blank line ends a paragraph. A crossing closer or ninth opener discards the unfinished outer group and stops pairing until the next paragraph. Siblings joined by a single `and` or `or` share up to five leaves of context at each outside edge. Each word, number or punctuation node occupies a slot.

The [English rules](../../design/rfc-0008-bounded-quote-annotation.md#english-cues) decide subject and reading separately. Missing or conflicting evidence leaves the affected label unset. The highlighting cue `is orange` can misread an object’s color. A period immediately inside a closer can suppress a genuine following attribution.

### Adapter contract

Custom parsers must supply a document of sentences with only word and punctuation leaves. An unexpected node kind suppresses quotation roles for the entire document. For the quoted `Run!` correction, the word token must cover all three letters and touch both the opener and the exclamation mark. The exclamation mark must touch the closer.

Call `Annotator::annotate_syntactic_roles(source, tree)` on the same input and parse tree as lexical annotation. The default implementation returns an empty vector. The contextual adapter emits one `SyntacticSpan` per supported pair in opener order. Each half-open UTF-8 range includes the delimiters. Roles contain `Subject` when supported, followed by at most one of `Mention` and `Utterance`.

The optional WebAssembly export `colorful_syntactic_roles` returns a JSON array with `byteRange.startUtf8`, `byteRange.endUtf8` and uppercase `roles`. The loader’s `syntacticRoles(document, unitId)` returns an empty array for valid input when the export is absent. Invalid UTF-8 raises `E_INVALID_UTF8`. After a trap every call raises `E_TRAPPED`, including calls on older modules. Use the same document, unit and worker request for both results. The browser discards stale results together and ignores malformed span lists while retaining valid lexical output.

The [decision record](../../design/0008-bounded-quote-annotation.md) explains the limits. Requesting roles leaves canonical IR bytes and lint eligibility unchanged.

## IR boundary

`colorful.syntax/v1` carries open-class decisions with an optional `openClassKind` axis:

```text
tokenKind: WORD
lexicalClass: CONTENT
openClassKind: NOUN | VERB | ADJECTIVE | ADVERB
```

`PosClass::Content` still projects as `WORD` / `CONTENT` with `openClassKind: null`. Closed-class words, proper-noun candidates, and non-word tokens must not carry `openClassKind`; `colorful_ir::validate_document` rejects those malformed combinations.

The vocabulary manifest maps the explicit open-class axis to distinct abstract roles (`NOUN`, `VERB`, `ADJECTIVE`, `ADVERB`) and then to ANSI, LSP token types, and graft classes. The default CLI, `colorful ir`, and LSP paths emit those roles for seeded and context-disambiguated words. The port boundary permits a later adapter to replace or extend the contextual implementation without changing the parser, IR shape, LSP transport, or editor adapters.

See the [test plan](test-plan.md) for the cases that pin this behavior.
