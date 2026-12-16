---
title: ADR-0008 — Accept bounded quote annotation
summary: Record the accepted quote rules, the disputed inner reading and the evidence required before implementation can be considered complete.
type: decision
audience: Colorful maintainers and reviewers of issue 474
status: accepted
authors: [Codex (GPT-6)]
created: 2026-12-15T21:58:42-08:00
updated: 2026-12-15T22:32:11-08:00
related: ["flyingrobots/colorful-language#474", "flyingrobots/colorful-language#487", rfc-0008-bounded-quote-annotation.md, 0002-hexagonal-ports.md, 0004-portable-ir-admission.md, 0007-wasm-c-abi-exports.md]
---

# ADR-0008 — Accept bounded quote annotation

Accepted on 2026-12-15. I ratify [RFC 0008, Bounded quote annotation](rfc-0008-bounded-quote-annotation.md) for [issue #474](https://github.com/flyingrobots/colorful-language/issues/474). I’m requesting changes to [PR #487](https://github.com/flyingrobots/colorful-language/pull/487) at `ed1a198`. The implementation still needs to meet the [verification criteria](rfc-0008-bounded-quote-annotation.md#verification).

## Decision

Determine subject participation and reading independently. In `“Go!” is what she shouted.`, the quote is both the subject and an utterance. In `“Go!” is what the young guard shouted.`, the first five leaves establish only the subject. The word inside keeps its part of speech.

| Stage | Decision | Reason |
| --- | --- | --- |
| Observe | Pair delimiters to depth eight. Read up to five parser leaves beyond each outside edge of a coordinated group. | Each member can share a distant predicate without rescanning the group. |
| Determine | Combine complete matches per question. Retain the evidence and gaps for this analysis. | A conflict suppresses only the disputed reading. A full window can also contain a grammatical mismatch. |
| Project | Validate all spans before displaying distinct labels on words and numbers in nesting order. | A single ordered sweep avoids comparing every token with every span. |

_Table 1. The display can omit a reading while the analysis retains the evidence behind that omission._

Keep [the existing port boundaries](0002-hexagonal-ports.md). The contextual annotator interprets quotations. Lexical classification remains independent. A general rule that turns exclamations into verbs would misclassify unrelated words. The [narrow lexical correction](rfc-0008-bounded-quote-annotation.md#lexical-independence) requires a valid pair containing exactly `run!`, ignoring ASCII case, and an unresolved verb candidate.

## Nested quotation

In `She said, “The ‘runs’ has four.”`, retain the outer utterance and leave the inner reading underdetermined. The sentence never names the unit being counted. Either `word` before the quote or `letters` after the count establishes a mention.

Replace the [inner expectation](https://github.com/flyingrobots/colorful-language/blob/ed1a198b170cf2b7d32ff03fc64e19b961d81c58/crates/colorful-lexicon/src/lib.rs#L3119-L3159) in a dedicated test change. Preserve the original input alongside [all three controls](rfc-0008-bounded-quote-annotation.md#the-disputed-inner-quote).

## Consequences

The grammar trades coverage for bounded work. Treating `is orange` as a comment on highlighting can misread an object’s color. Suppressing attribution after a final period can miss real speech. Require a positive example, a near miss and new work counts before extending either rule.

Preserve the [admission rules for the portable intermediate representation](0004-portable-ir-admission.md). The [experimental WebAssembly exception](0007-wasm-c-abi-exports.md) remains a separate decision. Keep [POS-11a and its planned cases](../topics/open-class-pos/test-plan.md#quoted-spans) open until each has executable evidence. Ratification grants no merge or release authority.

## Appendices

The following digest identifies the decision’s exact scope. It covers the standards revision of the Editor’s Edition.

### Ratified edition

The accepted edition has SHA-256 `24f9f1bf0825d6dfcad0c75c746d5c9a4d640eb8d2af2e236fdd445ab1cae550` over the complete UTF-8 RFC file, including its final newline. A change to those bytes requires a fresh decision.

### Colophon

James Ross authorized ratification on 2026-12-15. Codex (GPT-6) prepared the revised text and checked the digest, Markdown lint, `wide-md --check`, links and file citations. Human editorial review of the revised text remains pending.
