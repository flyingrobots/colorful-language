//! RFC 0008 acceptance examples, through the production parser and annotator.
use colorful_core::{
    Annotator, Node, Parser, Span,
    SyntacticRole::{self, *},
    SyntacticSpan, Tree,
};
use colorful_lexicon::ContextualOpenClassAnnotator;
use colorful_parse::ProseParser;

fn roles(source: &str) -> Vec<SyntacticSpan> {
    ContextualOpenClassAnnotator::default()
        .annotate_syntactic_roles(source, &ProseParser.parse(source))
}

fn expected(start: usize, end: usize, labels: &[SyntacticRole]) -> SyntacticSpan {
    SyntacticSpan {
        span: Span::new(start, end),
        roles: labels.to_vec(),
    }
}

#[test]
fn nested_counts_require_a_naming_head_or_unit() {
    // RFC 0008 Table 5 varies the two cues independently.
    for (text, inner) in [
        ("She said, “The ‘runs’ has four.”", None),
        ("She said, “The word ‘runs’ has four.”", Some(22)),
        ("She said, “The ‘runs’ has four letters.”", Some(17)),
        ("She said, “The word ‘runs’ has four letters.”", Some(22)),
    ] {
        let mut spans = vec![expected(10, text.len(), &[Utterance])];
        if let Some(start) = inner {
            spans.push(expected(start, start + "‘runs’".len(), &[Mention]));
        }
        assert_eq!(roles(text), spans, "{text}");
    }
}

fn single(text: &str, quote: &str, labels: &[SyntacticRole]) {
    let start = text.find(quote).unwrap();
    assert_eq!(
        roles(text),
        [expected(start, start + quote.len(), labels)],
        "{text}"
    );
}

#[test]
fn subject_and_reading_use_independent_evidence() {
    for (quote, cases, labels) in [
        (
            "“Go!”",
            &["“Go!” is a complete sentence."][..],
            &[Subject, Mention][..],
        ),
        (
            "“Go!”",
            &[
                "“Go!” she shouted.",
                "“Go!” shouted the guard.",
                "“Go!”\nshe said.",
            ],
            &[Utterance],
        ),
        ("“Go!”", &["She erased “Go!” from the board."], &[Mention]),
        (
            "“Go!”",
            &[
                "“Go!” is what she shouted.",
                "“Go!” is what the guard shouted.",
            ],
            &[Subject, Utterance],
        ),
        (
            "“Go!”",
            &[
                "“Go!” is what the young guard shouted.",
                "“Go!” is what the young guard erased from the board.",
                "“Go!” is what the guard erased.",
            ],
            &[Subject],
        ),
        (
            "“Hello,”",
            &[
                "“Hello,” she said.",
                "“Hello,” the guard said.",
                "“Hello,” said the guard.",
            ],
            &[Utterance],
        ),
        ("“Stop,”", &["“Stop,” she said."], &[Utterance]),
        ("“Signalled”", &["“Signalled” is blue."], &[Subject]),
        ("“Sunset”", &["“Sunset” is orange."], &[Subject, Mention]),
        (
            "“Signalled”",
            &[
                "Hello... “Signalled” is orange.",
                "What?! “Signalled” is orange.",
            ],
            &[Subject, Mention],
        ),
        ("'Go!'", &["'Go!' can be a verb."], &[Subject, Mention]),
        ("“42”", &["“42” is a numeral."], &[Subject, Mention]),
        ("“runs”", &["The word “runs” has four letters."], &[Mention]),
        ("“The Raven”", &["“The Raven” is a poem."], &[Subject]),
        (
            "“The Raven”",
            &["“The Raven” contains eight letters."],
            &[Subject, Mention],
        ),
        (
            "“The dogs’ toys broke.”",
            &["She said, “The dogs’ toys broke.”"],
            &[Utterance],
        ),
    ] {
        for text in cases {
            single(text, quote, labels);
        }
    }
}

#[test]
fn silence_covers_missing_and_competing_evidence() {
    for text in [
        "She said, “Go!” is a complete sentence.",
        "“Hello,” she smiled.",
        "“Hello,” the young guard said.",
        "“Stop.” She said nothing.",
        "Their “brilliant” solution deleted every backup.",
        "They “record” the record.",
        "“record”",
        "She wrote “” and waited.",
        "She wrote “the record.",
        "” They record the record.",
        "“They record the record» is on the board.",
        "The dogs' toys are new. The cats' toys are old.",
        "“a ‘b” is red. c’ is blue.",
        "“?” is a word.",
        "“Go!”\n\nshe said.",
        "She said, “unclosed ‘word’ is a noun.",
        "A quick “a “b” c” is rare.",
    ] {
        assert!(roles(text).is_empty(), "{text}: {:?}", roles(text));
    }
}

#[test]
fn delimiter_substitutions_preserve_readings_and_byte_offsets() {
    for (left, right) in [('“', '”'), ('‘', '’'), ('"', '"'), ('\'', '\'')] {
        let quote = format!("{left}Go!{right}");
        single(
            &format!("{quote} can be a verb."),
            &quote,
            &[Subject, Mention],
        );
        single(&format!("She said, {quote}"), &quote, &[Utterance]);
        single(&format!("{quote} she shouted."), &quote, &[Utterance]);
        assert!(roles(&format!("{left}Go! she shouted.")).is_empty());
    }
}

#[test]
fn same_style_pairs_keep_independent_cues() {
    let text = "The word “the word “b” in context” is rare.";
    let outer = "“the word “b” in context”";
    let inner = text.find("“b”").unwrap();
    assert_eq!(
        roles(text),
        [
            expected(9, 9 + outer.len(), &[Mention]),
            expected(inner, inner + "“b”".len(), &[Mention])
        ]
    );
}

#[test]
fn linked_members_keep_their_own_spans() {
    assert_eq!(
        roles("“And” and “or” are conjunctions."),
        [
            expected(0, 9, &[Subject, Mention]),
            expected(14, 22, &[Subject, Mention])
        ]
    );
    for (predicate, labels) in [("words", &[Subject, Mention][..]), ("missing", &[Subject])] {
        let text = format!("“A” and “B” or “C” are {predicate}.");
        let spans: Vec<_> = text
            .match_indices('“')
            .map(|(i, _)| expected(i, i + 7, labels))
            .collect();
        assert_eq!(roles(&text), spans);
    }
    single(
        "“A” and “B” or\n\n“C” are words.",
        "“C”",
        &[Subject, Mention],
    );
    assert_eq!(
        roles("\"Signalled\" is orange. \"Run!\" shouted the guard."),
        [
            expected(0, 11, &[Subject, Mention]),
            expected(23, 29, &[Utterance])
        ]
    );
    assert_eq!(
        roles("He said, “She asked, ‘Can you record the record?’”"),
        [
            expected(9, 58, &[Utterance]),
            expected(23, 55, &[Utterance])
        ]
    );
}

#[test]
fn malformed_siblings_invalidate_otherwise_supported_roles() {
    let text = "“a” is a word.";
    let annotator = ContextualOpenClassAnnotator::default();
    let mut tree = ProseParser.parse(text);
    let classify = |tree: &Tree| annotator.annotate_syntactic_roles(text, tree);
    assert_eq!(classify(&tree), [expected(0, 7, &[Subject, Mention])]);

    let mut bad_document = tree.clone();
    let Node::Document(sentences) = &mut bad_document.root else {
        panic!("expected document");
    };
    sentences.push(Node::Word {
        span: Span::new(3, 4),
    });

    let Node::Document(sentences) = &mut tree.root else {
        panic!("expected document");
    };
    let Node::Sentence { parts, .. } = &mut sentences[0] else {
        panic!("expected sentence");
    };
    parts.push(Node::Document(vec![]));
    assert_eq!([classify(&bad_document), classify(&tree)], [vec![], vec![]]);
}

#[test]
fn a_bare_run_cannot_promote_a_quoted_fragment() {
    use colorful_core::{validate_classification, OpenClassKind::Verb, PosClass};

    let text = "“run!” run";
    for (word_end, class) in [(6, PosClass::Open(Verb)), (4, PosClass::Content)] {
        // Custom parsers may omit bytes between the word and the bang.
        let tree = Tree::document(vec![Node::Sentence {
            span: Span::new(0, text.len()),
            parts: vec![
                Node::Punct {
                    span: Span::new(0, 3),
                },
                Node::Word {
                    span: Span::new(3, word_end),
                },
                Node::Punct {
                    span: Span::new(6, 7),
                },
                Node::Punct {
                    span: Span::new(7, 10),
                },
                Node::Word {
                    span: Span::new(11, 14),
                },
            ],
        }]);
        let tokens = ContextualOpenClassAnnotator::default().annotate(text, &tree);
        validate_classification(text, &tree, &tokens).unwrap();
        assert_eq!(tokens[4].class, PosClass::Content);
        assert_eq!(tokens[1].class, class, "word ends at {word_end}");
    }
}

#[test]
fn discarded_groups_cannot_publish_or_leak_across_paragraphs() {
    let valid = "“Go!” she shouted.";
    for newline in ["\n", "\r", "\r\n"] {
        single(&format!("“Go!”{newline}she said."), "“Go!”", &[Utterance]);
        assert!(roles(&format!("“Go!”{newline}{newline}she said.")).is_empty());
        for bad in ["“a ‘b” c’", "‘a “b’ c”", "“““““““““x”””””””””"]
        {
            let prefix = format!("{valid} {bad} {valid}{newline} {newline}");
            let text = format!("{prefix}{valid}");
            assert_eq!(
                roles(&text),
                [
                    expected(0, 9, &[Utterance]),
                    expected(prefix.len(), prefix.len() + 9, &[Utterance])
                ],
                "{text:?}"
            );
        }
    }
    for depth in [8, 9] {
        let text = format!(
            "{}“Signalled” is orange.{}",
            "“".repeat(depth - 1),
            "”".repeat(depth - 1)
        );
        if depth == 8 {
            single(&text, "“Signalled”", &[Subject, Mention]);
        } else {
            assert!(roles(&text).is_empty());
        }
        for newline in ["\n", "\r", "\r\n"] {
            let prefix = format!("{text}{newline}{newline}");
            let mut spans = Vec::new();
            if depth == 8 {
                let start = "“".len() * (depth - 1);
                spans.push(expected(start, start + 15, &[Subject, Mention]));
            }
            spans.push(expected(
                prefix.len(),
                prefix.len() + 15,
                &[Subject, Mention],
            ));
            let recovered = format!("{prefix}“Signalled” is orange.");
            assert_eq!(roles(&recovered), spans, "{recovered:?}");
        }
    }
}

#[test]
fn only_exact_quoted_run_gets_the_additional_verb_sense() {
    use colorful_core::{
        OpenClassKind::{Noun, Verb},
        PosClass::{Content, Open},
    };
    let classes = |text: &str| {
        ContextualOpenClassAnnotator::default()
            .annotate(text, &ProseParser.parse(text))
            .into_iter()
            .filter_map(|token| {
                matches!(
                    token.span.slice(text),
                    "Run" | "run" | "Book" | "Light" | "Record" | "record"
                )
                .then_some(token.class)
            })
            .collect::<Vec<_>>()
    };
    for input in [
        "“Run!” is a complete sentence.",
        "“Run!” shouted the guard.",
        "'run!'",
    ] {
        assert_eq!(classes(input), [Open(Verb)], "{input}");
    }
    for input in [
        "Run!",
        "“Run !”",
        "“Run!!”",
        "“ Run!”",
        "“Run! ”",
        "“Book!”",
        "“Run!",
        "“run! more”",
        "“unfinished ‘run!’",
    ] {
        assert_eq!(classes(input), [Content], "{input}");
    }
    assert_eq!(classes("Book! Light! Record! Run!"), [Content; 4]);
    for (text, end, labels) in [
        (
            "“They record the record” contains four words.",
            28,
            &[Subject, Mention][..],
        ),
        ("“They record the record,” she said.", 29, &[Utterance]),
    ] {
        assert_eq!(classes(text), [Open(Verb), Open(Noun)]);
        assert_eq!(roles(text), [expected(0, end, labels)]);
    }
}

#[test]
fn grammatical_cues_are_contiguous_and_bounded() {
    for text in [
        "“It” was not a complete sentence.",
        "“It” CAN be an article.",
        "“It” has 2 letters.",
        "“It” contains two words.",
        "“It” is a verb.",
        "Example: “It” is a noun.",
        "Example; “It” is a word.",
    ] {
        single(text, "“It”", &[Subject, Mention]);
    }
    single(
        "“It” was what Éva whispered.",
        "“It”",
        &[Subject, Utterance],
    );
    single("The guard asked, \"Why?\"", "\"Why?\"", &[Utterance]);
    single("“Wait?” replied the guard.", "“Wait?”", &[Utterance]);
    single("“Wait!” they replied.", "“Wait!”", &[Utterance]);
    single("“Hi” was what I said.", "“Hi”", &[Subject, Utterance]);
    single("I highlighted “It” in blue.", "“It”", &[Mention]);
    for text in [
        "“It” can be not a complete sentence.",
        "“It” has four",
        "“It” has 2.5 letters.",
        "«It» is a word.",
        "“It” has four, letters.",
        "‘’ is a noun.",
    ] {
        assert!(roles(text).is_empty(), "{text}");
    }
    let source = "They don't mind the dogs' toys. “Don't” is a word.";
    single(source, "“Don't”", &[Subject, Mention]);
    let tree = ProseParser.parse(source);
    let tokens = ContextualOpenClassAnnotator::default().annotate(source, &tree);
    assert_eq!(
        tokens
            .iter()
            .filter(|t| t.span.slice(source).eq_ignore_ascii_case("don't"))
            .count(),
        2
    );
}
