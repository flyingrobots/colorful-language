# Casebook

Each input is a separate UTF-8 document. All spans use half-open byte offsets. The quoted text and the words inside it can legitimately carry different descriptions. Use the JSON files for exact whitespace, combining marks and invisible characters.

[Mention and use](#mention-and-use) · [Quotation and reporting](#quotation-and-reporting) · [Context and ambiguity](#context-and-ambiguity) · [Source text and coordinates](#source-text-and-coordinates)

## Mention and use

### signal-use

> They signalled the ship.

A pronoun supplies a strong verb cue.

- **Check** · They [0,4) → PRONOUN, signalled [5,14) → VERB, ship [19,23) → NOUN
- **They** `[0,4)` · Subject of the main clause.
- **signalled** `[5,14)` · Finite verb in use.

### signal-lookout

> The look-out signalled the ship.

Change only the subject. The predicate keeps its reading.

- **Check** · look-out [4,12) → WORD, ship [27,31) → NOUN
- **Probe** · signalled [13,22) → VERB
- **The look-out** `[0,12)` · Subject of the main clause.
- **signalled** `[13,22)` · Finite verb in use.

### signal-dumas

> On the 24th of February, 1815, the look-out at Notre-Dame de la Garde signalled the three-master, the Pharaon from Smyrna, Trieste, and Naples.

An intervening place name separates the head of the subject from the verb.

- **Check** · Notre-Dame [47,57) → WORD, three-master [84,96) → WORD, 1815 [25,29) → NUMBER
- **Probe** · signalled [70,79) → VERB
- **the look-out at Notre-Dame de la Garde** `[31,69)` · Full subject including the location.
- **signalled** `[70,79)` · Finite verb in use.

### signal-mention

> “Signalled” is orange.

Same form as the passage. The color describes the highlighted word in this context.

- **Check** · “ [0,3) → QUOTE, Signalled [3,12) → WORD, ” [12,15) → QUOTE, is [16,18) → AUXILIARY, orange [19,25) → ADJECTIVE
- **Probe** · Signalled [3,12) → VERB
- **“Signalled”** `[0,15)` · Mention serving as subject in the playground context.
- **is** `[16,18)` · Copula of the outer clause.

### signal-object

> I highlighted “signalled” in orange.

Keep the mentioned form while moving the quote into object position.

- **Check** · I [0,1) → PRONOUN, signalled [17,26) → WORD, highlighted [2,13) → VERB
- **Probe** · signalled [17,26) → VERB
- **“signalled”** `[14,29)` · Direct object of highlighted. The writer mentions a word.

### signal-both

> They signalled twice. “Signalled” has nine letters.

Use and mention occur in the same document. Each occurrence has its own range.

- **Check** · signalled [5,14) → VERB, Signalled [25,34) → WORD
- **Probe** · Signalled [25,34) → VERB
- **signalled** `[5,14)` · Predicate in the first sentence.
- **“Signalled”** `[22,37)` · Subject of the second sentence and a mention.

### seed-use

> The fox jumps.

Control with a seeded verb.

- **Check** · fox [4,7) → NOUN, jumps [8,13) → VERB

### seed-subject

> “Jumps” has five letters.

A quoted form can head the subject and still show the seeded verb tag.

- **Check** · Jumps [3,8) → VERB, has [12,15) → AUXILIARY
- **“Jumps”** `[0,11)` · Subject. Its spelling is under discussion.

### seed-object

> I underlined “jumps” twice.

Use the same seeded verb as a quoted object.

- **Check** · jumps [16,21) → VERB
- **“jumps”** `[13,24)` · Direct object of underlined and a mention.

### article-mention

> “The” is an article.

A quoted article must survive an outer subject position.

- **Check** · The [3,6) → ARTICLE, is [10,12) → AUXILIARY, an [13,15) → ARTICLE
- **“The”** `[0,9)` · Subject and mention.

### aux-mention

> “Is” is a verb.

Two forms of the same word. Only the second functions as the predicate.

- **Check** · Is [3,5) → AUXILIARY, is [9,11) → AUXILIARY
- **“Is”** `[0,8)` · Subject and mention.
- **is** `[9,11)` · Copula in use.

### negative-mention

> “Not” is not a noun.

Only the second occurrence negates the clause.

- **Check** · Not [3,6) → NEGATOR, not [13,16) → NEGATOR
- **“Not”** `[0,9)` · Subject and mention.
- **not** `[13,16)` · Negation in use.

### conjunction-mention

> If “if” is a conjunction, what is “and”?

Two quoted conjunctions inside an unquoted conditional.

- **Check** · If [0,2) → CONJUNCTION, if [6,8) → CONJUNCTION, and [41,44) → CONJUNCTION
- **If** `[0,2)` · Introduces the condition.
- **“if”** `[3,11)` · Subject in the conditional clause and a mention.
- **“and”** `[38,47)` · Mention in the question.

### mention-replace

> Replace “and” with “or”.

A mention can be the complement of a preposition.

- **Check** · and [11,14) → CONJUNCTION, or [26,28) → CONJUNCTION, with [18,22) → PREPOSITION
- **“and”** `[8,17)` · Direct object of Replace.
- **“or”** `[23,31)` · Complement of with.

### mention-number

> “42” is a numeral.

A nominal use of a span must preserve its numeric token.

- **Check** · 42 [3,5) → NUMBER, is [9,11) → AUXILIARY
- **“42”** `[0,8)` · Subject referring to the written form.

### mention-punctuation

> “?” marks a question.

There is no word inside this subject. A quote scanner must survive an internal terminator.

- **Check** · ? [3,4) → PUNCTUATION, “ [0,3) → QUOTE, ” [4,7) → QUOTE
- **“?”** `[0,7)` · Subject referring to a punctuation mark.

### mention-expression

> “They record the record” contains four words.

Preserve the inner predicate and noun inside the mentioned clause.

- **Check** · They [3,7) → PRONOUN, record [8,14) → VERB, record [19,25) → NOUN
- **“They record the record”** `[0,28)` · Whole mentioned clause is the outer subject.
- **They** `[3,7)` · Inner subject.
- **the record** `[15,25)` · Inner direct object.

### mention-coord

> “And” and “or” are conjunctions.

Only the unquoted conjunction coordinates the two mentions.

- **Check** · And [3,6) → CONJUNCTION, and [10,13) → CONJUNCTION, or [17,19) → CONJUNCTION, are [23,26) → AUXILIARY
- **“And” and “or”** `[0,22)` · Coordinated subject.
- **“And”** `[0,9)` · First mention.
- **“or”** `[14,22)` · Second mention.

### mention-in-np

> The word “runs” has four letters.

The complete subject includes an unquoted head.

- **Check** · word [4,8) → NOUN, runs [12,16) → VERB, has [20,23) → AUXILIARY
- **The word “runs”** `[0,19)` · Full subject.
- **“runs”** `[9,19)` · Mention identifying the word inside the subject.

### mention-that

> I think that that “that” is unnecessary.

The same lowercase surface introduces a clause, determines a phrase and names a word.

- **Check** · that [8,12) → WORD, that [13,17) → WORD, that [21,25) → WORD
- **that** `[8,12)` · Introduces the complement clause.
- **that** `[13,17)` · Demonstrative determiner.
- **“that”** `[18,28)` · Mention inside the embedded subject.
- **that “that”** `[13,28)` · Full embedded subject.

### mention-no-quotes

> In this glossary, the word runs has four letters.

An explicit naming construction can license mention without quotation marks.

- **Check** · runs [27,31) → VERB
- **the word runs** `[18,31)` · Full subject in the intended glossary reading.
- **runs** `[27,31)` · Unquoted mention.

### mention-name

> “The Raven” is a poem.

A title can identify a work. Quotation alone does not establish attention to spelling.

- **Check** · The [3,6) → ARTICLE, Raven [7,12) → WORD
- **“The Raven”** `[0,15)` · Subject referring to the literary work.

### mention-spelling

> “The Raven” contains eight letters.

Same title and position, with a predicate about the written form.

- **Check** · The [3,6) → ARTICLE, Raven [7,12) → WORD
- **“The Raven”** `[0,15)` · Subject mentioning the title as a string.

### seed-object-capital

> I underlined “Jumps” twice.

Change only case relative to seed-object. Check whether the capital alone changes the classification.

- **Check** · Jumps [16,21) → WORD
- **Probe** · Jumps [16,21) → VERB
- **“Jumps”** `[13,24)` · Mention of the capitalized form. The verb reading is the intended example, though a title is possible.

### seed-use-object

> The fox jumps. I underlined “jumps” twice.

The seeded verb can recur across use and mention without changing the tag.

- **Check** · jumps [8,13) → VERB, jumps [31,36) → VERB
- **jumps** `[8,13)` · Predicate in use.
- **“jumps”** `[28,39)` · Mentioned object.

## Quotation and reporting

### imperative-mention

> “Go!” is a complete sentence.

The exclamation belongs to the example. Analyze the outer relation across a possible sentence boundary.

- **Check** · Go [3,5) → WORD, ! [5,6) → PUNCTUATION, is [10,12) → AUXILIARY
- **“Go!”** `[0,9)` · Mention serving as subject.
- **is** `[10,12)` · Outer copula.

### imperative-speech

> “Go!” she shouted.

Identical quote, followed by a reporting clause.

- **Check** · Go [3,5) → WORD, ! [5,6) → PUNCTUATION, she [10,13) → PRONOUN, shouted [14,21) → VERB
- **“Go!”** `[0,9)` · Direct speech containing a command.
- **she** `[10,13)` · Subject of shouted.

### imperative-inverted

> “Go!” shouted the guard.

A following verb can precede its own subject.

- **Check** · Go [3,5) → WORD, shouted [10,17) → WORD, the [18,21) → ARTICLE
- **“Go!”** `[0,9)` · Direct speech containing a command.
- **the guard** `[18,27)` · Postposed subject of shouted.

### imperative-object

> She erased “Go!” from the board.

Same interior, now an inscription being erased.

- **Check** · Go [14,16) → WORD, erased [4,10) → VERB
- **“Go!”** `[11,20)` · Direct object referring to the inscription.

### reported-is

> “Go!” is what she shouted.

A following copula is compatible with a report of what was said.

- **Check** · Go [3,5) → WORD, is [10,12) → AUXILIARY, shouted [22,29) → VERB
- **“Go!”** `[0,9)` · Subject identifying the utterance. A spelling claim would exceed the evidence.

### question-mention

> “Where are we?” contains three words.

A question can be mentioned whole.

- **Check** · Where [3,8) → CONJUNCTION, are [9,12) → AUXILIARY, we [13,15) → PRONOUN, ? [15,16) → PUNCTUATION
- **“Where are we?”** `[0,19)` · Subject mentioning the question.
- **we** `[13,15)` · Subject within the question.

### question-speech

> “Where are we?” asked the child.

Match the same question against an inverted reporting clause.

- **Check** · Where [3,8) → CONJUNCTION, are [9,12) → AUXILIARY, we [13,15) → PRONOUN
- **“Where are we?”** `[0,19)` · Direct speech.
- **the child** `[26,35)` · Subject of asked.

### speech-record

> “They record the record,” she said.

The two inner roles must survive direct speech.

- **Check** · record [8,14) → VERB, record [19,25) → NOUN, she [30,33) → PRONOUN
- **“They record the record,”** `[0,29)` · Quoted statement.
- **she** `[30,33)` · Reporting subject.

### nested-mention

> She said, “The word ‘runs’ has four letters.”

Track a mention inside an utterance.

- **Check** · She [0,3) → PRONOUN, runs [25,29) → VERB, ‘ [22,25) → QUOTE, ’ [29,32) → QUOTE
- **“The word ‘runs’ has four letters.”** `[10,53)` · Direct speech.
- **The word ‘runs’** `[13,32)` · Subject inside the speech.
- **‘runs’** `[22,32)` · Mention inside that subject.

### nested-question

> He said, “She asked, ‘Can you record the record?’”

Two adjacent closing quotes follow a terminator.

- **Check** · Can [26,29) → AUXILIARY, you [30,33) → PRONOUN, record [34,40) → VERB, record [45,51) → NOUN
- **Sentence spans** · [0,58)
- **‘Can you record the record?’** `[23,55)` · Inner question.
- **She** `[12,15)` · Subject of asked.
- **He** `[0,2)` · Subject of said.

### nested-apostrophe

> Mira said, “Don’t replace ‘don’t’ with ‘do not’.”

Distinguish internal apostrophes from the same curly code point closing a quote.

- **Check** · Don’t [14,21) → AUXILIARY, don’t [33,40) → AUXILIARY, do [52,54) → AUXILIARY, not [55,58) → NEGATOR, ’ [40,43) → QUOTE, ’ [58,61) → QUOTE
- **Don’t** `[14,21)` · Negative command within speech.
- **‘don’t’** `[30,43)` · Mention of a contraction.
- **‘do not’** `[49,61)` · Mention of its expanded form.

### interruption

> “I record,” she said, “the record.”

The two parts of one utterance keep distinct internal readings.

- **Check** · record [5,11) → VERB, record [33,39) → NOUN, she [16,19) → PRONOUN
- **she** `[16,19)` · Reporting subject.
- **the record** `[29,39)` · Object of record across the interruption.

### scare

> Their “brilliant” solution deleted every backup.

The quotation can signal skepticism while the adjective still modifies solution.

- **Check** · brilliant [9,18) → WORD, solution [22,30) → NOUN
- **Probe** · brilliant [9,18) → ADJECTIVE
- **“brilliant”** `[6,21)` · Evaluative modifier. Scare quotes are plausible, speaker intent is uncertain.
- **Their “brilliant” solution** `[0,30)` · Full subject.

### focus

> I said “now”, not “tomorrow”.

Quoting emphasis and contrasting the exact words are both plausible.

- **Check** · now [10,13) → WORD, tomorrow [25,33) → WORD, not [18,21) → NEGATOR
- **“now”** `[7,16)` · Allow both quoted wording and emphatic use without further context.

### ambiguous-answer

> “No” was her answer.

The text identifies a reply. It permits multiple readings of the speaker’s intentions.

- **Check** · No [3,5) → DETERMINER, was [9,12) → AUXILIARY
- **“No”** `[0,8)` · Subject giving the reply. Leave exact wording versus answer content open.

### isolated-record

> “record”

The isolated form admits noun and verb readings.

- **Check** · record [3,9) → WORD
- **“record”** `[0,12)` · No outer clause. Preserve ambiguity about both lexical sense and discourse use.

### quote-fence

> They “record” the record.

A pronoun just outside quotation marks is a tempting lexical trigger. A reader can still see an ironic use.

- **Check** · record [8,14) → WORD, record [22,28) → NOUN
- **“record”** `[5,17)` · Possible distancing around the predicate. A quoted subject would be wrong.

### quote-empty

> She wrote “” and waited.

An empty span has delimiters and no invented interior token.

- **Check** · “ [10,13) → QUOTE, ” [13,16) → QUOTE, and [17,20) → CONJUNCTION

### quote-unclosed

> She wrote “the record.
>
> They record the record.

Exact JSON input is `"She wrote \u201cthe record.\n\nThey record the record."`.

An unfinished first paragraph must leave subsequent lexical evidence usable.

- **Check** · record [17,23) → NOUN, record [31,37) → VERB, record [42,48) → NOUN
- **Paragraphs** · 2

### quote-stray

> ” They record the record.

A stray closer must leave both inner roles recoverable.

- **Check** · ” [0,3) → QUOTE, record [9,15) → VERB, record [20,26) → NOUN

### quote-mismatch

> “They record the record» is on the board.

Mismatched delimiters still have exact ranges.

- **Check** · “ [0,3) → QUOTE, » [25,27) → QUOTE, record [8,14) → VERB, record [19,25) → NOUN
- **“They record the record»** `[0,27)` · Abstain from claiming a well-matched quote pair.

### quote-adjacent

> “One.”“Two.”

No space between quotations. Check where each opener attaches before adopting a discourse rule.

- **Check** · One [3,6) → WORD, Two [13,16) → WORD, “ [0,3) → QUOTE, ” [7,10) → QUOTE, “ [10,13) → QUOTE, ” [17,20) → QUOTE
- **Probe sentence spans** · [0,10), [10,20)
- **“Two.”** `[10,20)` · The second opening mark belongs with Two. Inspect how the structural segmenter treats it.

### quote-spaced

> “One.” “Two.”

One space distinguishes the simple two-sentence control.

- **Check** · One [3,6) → WORD, Two [14,17) → WORD
- **Sentence spans** · [0,10), [11,21)

### scare-adjective

> Their “friendly” neighbor left.

A seeded adjective survives quotes and remains attributive.

- **Check** · friendly [9,17) → ADJECTIVE
- **“friendly”** `[6,20)` · Modifier. Leave irony open.

### nested-number

> She asked, “Does ‘42’ have two digits?”

Internal numeral inside a mention inside a question.

- **Check** · 42 [22,24) → NUMBER, Does [14,18) → AUXILIARY, ? [43,44) → PUNCTUATION
- **‘42’** `[19,27)` · Subject of the quoted question and a mention.
- **“Does ‘42’ have two digits?”** `[11,47)` · Direct speech.

## Context and ambiguity

### record-pair

> They record the record.

Identical surfaces carry different senses at different offsets.

- **Check** · record [5,11) → VERB, record [16,22) → NOUN

### record-reverse

> The record they record is short.

Reverse the order of the two labels.

- **Check** · record [4,10) → NOUN, record [16,22) → VERB

### record-chain

> They record the record they record.

Three occurrences must remain independent.

- **Check** · record [5,11) → VERB, record [16,22) → NOUN, record [28,34) → VERB

### record-separated

> They record. The record.

Punctuation resets local context.

- **Check** · record [5,11) → VERB, record [17,23) → NOUN
- **Sentence spans** · [0,12), [13,24)

### record-to-verb

> We went to record the record.

Infinitival to permits a verb.

- **Check** · to [8,10) → PREPOSITION, record [11,17) → VERB, record [22,28) → NOUN

### record-to-noun

> We listened to the record.

An intervening article supplies a noun cue.

- **Check** · to [12,14) → PREPOSITION, record [19,25) → NOUN

### record-interrupt

> They quietly record the record.

Insert one adverb between the subject and the verb.

- **Check** · quietly [5,12) → ADVERB, record [24,30) → NOUN
- **Probe** · record [13,19) → VERB

### record-parenthetical

> They, despite the delay, record the record.

A parenthetical defeats immediate-left rules.

- **Check** · record [36,42) → NOUN
- **Probe** · record [25,31) → VERB

### book-pair

> We book the room with the book.

Identical spellings share neither referent nor role.

- **Check** · book [3,7) → VERB, book [26,30) → NOUN

### lead-three

> They lead the lead team. The lead is heavy.

Three contextual readings in one document.

- **Check** · lead [5,9) → VERB, lead [14,18) → ADJECTIVE, lead [29,33) → NOUN

### light-three

> We light a light. A light pack helps.

Change right context while keeping an article before light.

- **Check** · light [3,8) → VERB, light [11,16) → NOUN, light [20,25) → ADJECTIVE, pack [26,30) → NOUN

### fast-pair

> The fast runner runs fast.

One adjective and one adverb in a single clause.

- **Check** · fast [4,8) → ADJECTIVE, runs [16,20) → VERB, fast [21,25) → ADVERB

### fast-boundary

> The runner runs fast. The fast runner fell.

Preserve the two roles in reverse order.

- **Check** · fast [16,20) → ADVERB, fast [26,30) → ADJECTIVE

### flies-verb

> Time flies like an arrow.

The familiar intended reading has a finite verb.

- **Check** · Time [0,4) → NOUN, flies [5,10) → VERB

### flies-aux

> The fruit flies are small.

The auxiliary favors the insect reading.

- **Check** · fruit [4,9) → NOUN, flies [10,15) → NOUN, are [16,19) → AUXILIARY

### flies-eat

> The fruit flies like ripe bananas.

Use the insect reading of the garden path. Test the compound head and predicate separately.

- **Check** · fruit [4,9) → NOUN
- **Probe** · flies [10,15) → NOUN, like [16,20) → VERB
- **The fruit flies** `[0,15)` · Subject in the insects-enjoy-bananas reading. Other parses are conceivable.

### flies-hard

> These fruit flies have six legs.

An unambiguous insect control.

- **Check** · flies [12,17) → NOUN, have [18,22) → AUXILIARY

### seed-saw

> I saw the saw.

Can a seed be a verb and the name of a tool?

- **Check** · saw [2,5) → VERB
- **Probe** · saw [10,13) → NOUN

### seed-learned

> The learned scholar learned quickly.

Distinguish an attributive adjective from a past-tense predicate.

- **Check** · learned [20,27) → VERB, quickly [28,35) → ADVERB
- **Probe** · learned [4,11) → ADJECTIVE

### seed-rose

> The rose rose above the fence.

One flower and one finite verb.

- **Check** · rose [4,8) → WORD, rose [9,13) → WORD
- **Probe** · rose [4,8) → NOUN, rose [9,13) → VERB

### modal-can

> They can can the peaches in a can.

One modal, one act of preserving, one container.

- **Check** · can [5,8) → AUXILIARY
- **Probe** · can [9,12) → VERB, can [30,33) → NOUN

### modal-may

> A child called May may come in May.

The name, modal and month share a spelling.

- **Check** · may [19,22) → AUXILIARY
- **Probe** · May [15,18) → PROPER_NOUN_CANDIDATE, May [31,34) → PROPER_NOUN_CANDIDATE

### nominal-ing

> They are reading. The reading was short.

Compare a progressive with an event noun.

- **Check** · reading [9,16) → VERB
- **Probe** · reading [22,29) → NOUN

### object-pair

> I object to the object.

A noun and a verb stress different syllables despite identical text.

- **Check** · object [2,8) → WORD, object [16,22) → WORD
- **Probe** · object [2,8) → VERB, object [16,22) → NOUN

### ly-exceptions

> The friendly family quietly agreed to apply.

Suffix exceptions include an adjective, noun and verb.

- **Check** · friendly [4,12) → ADJECTIVE, family [13,19) → NOUN, quietly [20,27) → ADVERB, apply [38,43) → VERB

### morph-edit

> The sacred text was refactored carefully.

Context-gated past participle and a lexical exception.

- **Check** · sacred [4,10) → ADJECTIVE, refactored [20,30) → VERB, carefully [31,40) → ADVERB

### derivation

> The deterministic implementation improves reliability.

Exercise productive noun and adjective endings.

- **Check** · deterministic [4,17) → ADJECTIVE, implementation [18,32) → NOUN, reliability [42,53) → NOUN

### noun-ending

> They need clarity. We need a permit.

Content uses of a semi-modal expose the cost of closed-class precedence.

- **Check** · clarity [10,17) → NOUN
- **Probe** · need [5,9) → VERB, need [22,26) → VERB

### adjective-ly

> They work daily. The daily paper arrived.

A listed adjective can also modify a predicate.

- **Check** · work [5,9) → VERB, daily [21,26) → ADJECTIVE
- **Probe** · daily [10,15) → ADVERB

### unknown-word

> The zqxwvut is here.

An unknown nonce form can stay unclassified.

- **Check** · zqxwvut [4,11) → CONTENT, is [12,14) → AUXILIARY

### duck-open

> I saw her duck.

A single preferred parse would erase a plausible reading.

- **Check** · saw [2,5) → VERB, duck [10,14) → WORD
- **her duck** `[6,14)` · Allow a possessive phrase naming a bird or an embedded subject plus verb describing movement.

### duck-bird

> I saw her duck lay an egg.

Later words support the bird reading.

- **Check** · duck [10,14) → WORD
- **Probe** · duck [10,14) → NOUN

### duck-action

> I saw her duck under the beam and stand up again.

Coordinated actions support a movement reading.

- **Check** · duck [10,14) → WORD
- **Probe** · duck [10,14) → VERB

### garden-path

> The horse raced past the barn fell.

The final verb changes the interpretation of raced.

- **Check** · raced [10,15) → WORD, fell [30,34) → VERB
- **Probe** · raced [10,15) → VERB
- **The horse raced past the barn** `[0,29)` · Subject including a reduced relative clause.
- **fell** `[30,34)` · Main finite predicate.
- **raced past the barn** `[10,29)` · Reduced passive relative modifying horse.

### garden-control

> The horse raced past the barn.

Remove one word to recover the simple main clause.

- **Check** · raced [10,15) → WORD
- **Probe** · raced [10,15) → VERB
- **raced** `[10,15)` · Main finite predicate.

### same-tags-new-scope

> The editor said the writer lied yesterday.

Both attachments of yesterday are possible even with correct word classes.

- **Check** · yesterday [32,41) → WORD
- **yesterday** `[32,41)` · Can modify said or lied. Leave attachment unresolved.

### signal-simple

> She signalled.

A second subject-pronoun control for the original literary example.

- **Check** · She [0,3) → PRONOUN, signalled [4,13) → VERB

### daily-control

> The daily train runs daily.

Place both readings of daily around a known verb.

- **Check** · daily [4,9) → ADJECTIVE, runs [16,20) → VERB
- **Probe** · daily [21,26) → ADVERB

## Source text and coordinates

### contractions-ascii

> They can't record the record.

Keep an internal straight apostrophe in one word.

- **Check** · can't [5,10) → AUXILIARY, record [11,17) → VERB, record [22,28) → NOUN

### contractions-curly

> They can’t record the record.

One typographic substitution adds two bytes.

- **Check** · can’t [5,12) → AUXILIARY, record [13,19) → VERB, record [24,30) → NOUN

### guillemets

> «They record the record»

Guillemets are quote tokens.

- **Check** · « [0,2) → QUOTE, » [24,26) → QUOTE, record [7,13) → VERB, record [18,24) → NOUN

### unicode-spaces

> They record the　record.

Exact JSON input is `"They\u00a0record\u2009the\u3000record."`.

Nonbreaking, thin and ideographic spaces preserve lexical roles and gaps.

- **Check** · record [6,12) → VERB, record [21,27) → NOUN

### unicode-nfc

> Café. “Jumps” has five letters.

Use the precomposed accent as a byte-offset control.

- **Check** · Café [0,5) → WORD, Jumps [10,15) → VERB

### unicode-nfd

> Café. “Jumps” has five letters.

Exact JSON input is `"Cafe\u0301. \u201cJumps\u201d has five letters."`.

The decomposed accent shifts the later byte start by one. Keep the original bytes.

- **Check** · Jumps [11,16) → VERB

### unicode-astral

> 🚀 “Jumps” has five letters.

One code point occupies four bytes and two JavaScript units.

- **Check** · 🚀 [0,4) → PUNCTUATION, Jumps [8,13) → VERB

### unicode-zwj

> 👩🏽‍💻 “Jumps” has five letters.

Multiple code points render as one emoji. Check the next word without requiring one emoji token.

- **Check** · Jumps [19,24) → VERB

### unicode-mixed

> 東京 — مرحبا — שלום. “Jumps” has five letters.

Check source order across scripts and a direction change.

- **Check** · 東京 [0,6) → WORD, مرحبا [11,21) → WORD, שלום [26,34) → WORD, Jumps [39,44) → VERB

### unicode-rtl

> ⁧مرحبا⁩ “Jumps” has five letters.

Exact JSON input is `"\u2067\u0645\u0631\u062d\u0628\u0627\u2069 \u201cJumps\u201d has five letters."`.

Unicode direction isolates must survive the projection.

- **Check** · مرحبا [3,13) → WORD, Jumps [20,25) → WORD
- **Probe** · Jumps [20,25) → VERB

### unicode-mid

> They record 👩🏽‍💻 the record.

Index an exact repeated occurrence across an emoji sequence.

- **Check** · record [5,11) → VERB, record [32,38) → NOUN

### unicode-quote

> “é” and “é” look alike.

Exact JSON input is `"\u201c\u00e9\u201d and \u201ce\u0301\u201d look alike."`.

Different source slices must remain distinct even if visually identical.

- **Check** · “ [0,3) → QUOTE, “ [13,16) → QUOTE, ” [5,8) → QUOTE, ” [19,22) → QUOTE
- **“é”** `[0,8)` · First spelling with a precomposed accent.
- **“é”** `[13,22)` · Second spelling with a combining mark.

### identifiers

> H2O and covid19 meet 42nd and v2.

Letters can start alphanumeric words. Leading digits start a number.

- **Check** · H2O [0,3) → WORD, covid19 [8,15) → WORD, 42 [21,23) → NUMBER, nd [23,25) → WORD, v2 [30,32) → WORD

### hyphens

> The well-known look-out saw a three-master.

Internal ASCII hyphens remain inside each word.

- **Check** · well-known [4,14) → WORD, look-out [15,23) → WORD, three-master [30,42) → WORD

### numeric-locales

> 1,234.56 1.234,56 ٣.١٤ １２.３４ 1.2.3

Check the numeric grammar independently of locale.

- **Check** · 1,234.56 [0,8) → NUMBER, 1.234,56 [9,17) → NUMBER, ٣.١٤ [18,25) → NUMBER, １２.３４ [26,39) → NUMBER, 1.2.3 [40,45) → NUMBER

### numeric-invalid

> 1..2 .5 3,

Repeated or trailing separators become punctuation.

- **Check** · 1 [0,1) → NUMBER, .. [1,3) → PUNCTUATION, 2 [3,4) → NUMBER, . [5,6) → PUNCTUATION, 5 [6,7) → NUMBER, 3 [8,9) → NUMBER, , [9,10) → PUNCTUATION

### numeric-quoted

> The value “٣.١٤” is a number.

Identify the same numeric span between multibyte delimiters.

- **Check** · ٣.١٤ [13,20) → NUMBER, “ [10,13) → QUOTE, ” [20,23) → QUOTE

### multiple-closers

> He asked (“Why?!”) She left.

Closing quote and bracket both attach to the terminator.

- **Check** · ?! [16,18) → PUNCTUATION, ” [18,21) → QUOTE, ) [21,22) → PUNCTUATION
- **Sentence spans** · [0,22), [23,32)

### sentence-gap

> They record. “The record.”

A space before the next opener prevents absorption.

- **Check** · record [5,11) → VERB, record [20,26) → NOUN
- **Sentence spans** · [0,12), [13,30)
- **Paragraphs** · 1

### line-crlf

> They record.
> The record.

Exact JSON input is `"They record.\r\nThe record."`.

A CRLF counts as one logical line break.

- **Check** · record [5,11) → VERB, record [18,24) → NOUN
- **Sentence spans** · [0,12), [14,25)
- **Paragraphs** · 1

### para-lf

> They record.
>
> The record.

Exact JSON input is `"They record.\n\nThe record."`.

Two logical line breaks separate terminated sentences.

- **Check** · record [5,11) → VERB, record [18,24) → NOUN
- **Sentence spans** · [0,12), [14,25)
- **Paragraphs** · 2

### para-crlf

> They record.
>
> The record.

Exact JSON input is `"They record.\r\n\r\nThe record."`.

Two logical line breaks separate terminated sentences.

- **Check** · record [5,11) → VERB, record [20,26) → NOUN
- **Sentence spans** · [0,12), [16,27)
- **Paragraphs** · 2

### para-cr

> They record.
>
> The record.

Exact JSON input is `"They record.\r\rThe record."`.

Two logical line breaks separate terminated sentences.

- **Check** · record [5,11) → VERB, record [18,24) → NOUN
- **Sentence spans** · [0,12), [14,25)
- **Paragraphs** · 2

### para-mixed

> They record.
>
> The record.

Exact JSON input is `"They record.\r\n \t\nThe record."`.

Two logical line breaks separate terminated sentences.

- **Check** · record [5,11) → VERB, record [21,27) → NOUN
- **Sentence spans** · [0,12), [17,28)
- **Paragraphs** · 2

### leading-trailing

> They record the record.

Exact JSON input is `" \t  They record the record.  \n"`.

Round-trip every leading and trailing gap.

- **Check** · record [9,15) → VERB, record [20,26) → NOUN
- **Sentence spans** · [4,27)

### empty

Exact JSON input is `""`.

Empty input must project to empty arrays.

- **Sentence spans** · none
- **Paragraphs** · 0

### whitespace

Exact JSON input is `" \t\r\n\u2009\u3000"`.

Whitespace has a source hash, zero tokens and zero sentences.

- **Sentence spans** · none
- **Paragraphs** · 0

### unfinished

> They record the record

Flush the final sentence without punctuation.

- **Check** · record [5,11) → VERB, record [16,22) → NOUN
- **Sentence spans** · [0,22)

### punct-only

> ...?!

A terminator run is a single punctuation token.

- **Check** · ...?! [0,5) → PUNCTUATION
- **Sentence spans** · [0,5)

### unlisted-symbols

> 🧪 § ∑ → They record the record.

Keep symbols and later offsets intact.

- **Check** · record [21,27) → VERB, record [32,38) → NOUN

### html-as-text

```text
<em>They record the record.</em> & “Jumps”
```

The plain-text editor should display markup literally and preserve its spelling.

- **Check** · record [9,15) → VERB, record [20,26) → NOUN, Jumps [38,43) → WORD
- **Probe** · Jumps [38,43) → VERB

### quoted-code

```text
Use `record` to record the record.
```

This is whole-source plain text. The second and third occurrences have strong local context.

- **Check** · record [5,11) → WORD, record [16,22) → VERB, record [27,33) → NOUN

### unicode-rtl-lower

> ⁧مرحبا⁩ “jumps” has five letters.

Exact JSON input is `"\u2067\u0645\u0631\u062d\u0628\u0627\u2069 \u201cjumps\u201d has five letters."`.

Lowercase control for unicode-rtl. All byte positions are identical.

- **Check** · مرحبا [3,13) → WORD, jumps [20,25) → VERB

### html-as-text-lower

```text
<em>They record the record.</em> & “jumps”
```

Lowercase control for html-as-text. Inspect literal text in both panes.

- **Check** · record [9,15) → VERB, record [20,26) → NOUN, jumps [38,43) → VERB
