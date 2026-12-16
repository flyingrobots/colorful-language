//! White-box checks for evidence and operation counts that public labels discard.
use super::*;
use colorful_core::{Node, Span, SyntacticRole::*};
use decision::{Kind, Need, Outcome, Value};

// The white-box fixtures use ASCII words and individual punctuation marks.
// Parser integration lives in colorful-parse/tests/quoted_spans.rs.
fn fixture_tree(source: &str) -> Tree {
    let mut parts = Vec::new();
    let mut chars = source.char_indices().peekable();
    while let Some((start, c)) = chars.next() {
        if c.is_whitespace() {
            continue;
        }
        let word = c.is_ascii_alphabetic();
        if word {
            while chars.next_if(|(_, ch)| ch.is_ascii_alphabetic()).is_some() {}
        }
        let span = Span::new(start, chars.peek().map_or(source.len(), |&(i, _)| i));
        parts.push(if word {
            Node::Word { span }
        } else {
            Node::Punct { span }
        });
    }
    Tree::document(vec![Node::Sentence {
        span: Span::new(0, source.len()),
        parts,
    }])
}

fn analyze(source: &str, width: usize) -> Analysis {
    Analysis::new(source, &fixture_tree(source), width)
}

fn first(analysis: &Analysis) -> &(View, Decision) {
    analysis.groups[0].as_ref().unwrap()
}

#[test]
fn full_window_is_not_a_viable_prefix() {
    // RFC 0008 Table 2: altering an inaccessible verb cannot affect local evidence.
    let shouted = analyze("“Go!” is what the young guard shouted.", WIDTH);
    let erased = analyze(
        "“Go!” is what the young guard erased from the board.",
        WIDTH,
    );
    let shifted = analyze("   “Go!” is what the young guard shouted.", WIDTH);
    assert_eq!(first(&shouted), first(&erased));
    assert_eq!(first(&shifted), first(&erased));
    assert_eq!(shouted.spans(), erased.spans());
    assert_eq!(shifted.spans()[0].span.start, 3);
    let (view, result) = first(&shouted);
    assert_eq!(view.right.stop, Stop::Full);
    assert_eq!(result.roles(), [Subject]);
    let report = Need::Exact(Kind::Report);
    assert!(result
        .evidence
        .iter()
        .any(|w| w.rule == "report.what" && w.slots == 5 && w.outcome == Outcome::NoMatch(report)));
    assert!(!result
        .evidence
        .iter()
        .any(|w| matches!(w.outcome, Outcome::PrefixCut(_))));
    assert_eq!(shouted.index.work.checks, 6); // document edge plus five slots
    let last = shouted.index.pairs[0].close + view.right.slots.len();
    assert_eq!(shouted.index.leaves[last].span.end, 33);
}

#[test]
fn restoring_one_slot_changes_only_the_short_report() {
    let said = "“Go!” is what the guard shouted.";
    let erased = "“Go!” is what the guard erased.";
    let masked = analyze(said, 4);
    assert_eq!(first(&masked), first(&analyze(erased, 4)));
    let verb = Need::Exact(Kind::Report);
    let has_gap = |analysis: &Analysis, what| {
        first(analysis)
            .1
            .evidence
            .iter()
            .any(|w| w.rule == "report.what" && w.outcome == what)
    };
    assert!(has_gap(&masked, Outcome::PrefixCut(verb)));
    assert_eq!(first(&masked).1.roles(), [Subject]);
    assert!(has_gap(
        &analyze("“Go!” is what the guard.", WIDTH),
        Outcome::Boundary(verb, Stop::Terminator)
    ));
    assert!(has_gap(&analyze(erased, WIDTH), Outcome::NoMatch(verb)));
    let cut = first(&masked).1.canonical_bytes();
    let boundary = analyze("“Go!” is what the guard.", WIDTH);
    assert_ne!(cut, first(&boundary).1.canonical_bytes());
    assert_ne!(cut, first(&analyze(erased, WIDTH)).1.canonical_bytes());
    let restored = analyze(said, WIDTH);
    assert_eq!(first(&restored).1.roles(), [Subject, Utterance]);
    let verb_span = restored.index.leaves[restored.index.pairs[0].close + 5].span;
    assert_eq!(verb_span, colorful_core::Span::new(28, 35));
}

#[test]
fn candidate_sets_preserve_conflicts_and_ignore_rule_order() {
    let text = "She said, “Go!” is a complete sentence.";
    let analysis = analyze(text, WIDTH);
    let (view, result) = first(&analysis);
    assert!(result.supports(Value::Mention) && result.supports(Value::Utterance));
    assert!(analysis.spans().is_empty());
    let pair = &analysis.index.pairs[0];
    let leaves = &analysis.index.leaves;
    let mut ranges = Vec::new();
    for w in result
        .evidence
        .iter()
        .filter(|w| w.outcome == Outcome::Complete)
    {
        let start = match w.side {
            Side::Left => pair.open - w.slots,
            Side::Right => pair.close + 1,
        };
        ranges.push((
            w.rule,
            leaves[start].span.start,
            leaves[start + w.slots - 1].span.end,
        ));
    }
    assert_eq!(ranges, [("form.label", 20, 42), ("report.left", 0, 9)]);
    let reversed = decide(view, RULES.iter().rev());
    let repeated = decide(view, RULES.iter().rev().chain(RULES));
    assert_eq!(*result, repeated);
    let bytes = result.canonical_bytes();
    assert!(bytes.windows(10).any(|word| word == b"form.label"));
    assert_eq!(bytes, reversed.canonical_bytes());
    assert_eq!(bytes, repeated.canonical_bytes());
}

#[test]
fn witnesses_retain_boundary_flags_even_when_readings_agree() {
    let bang = analyze("She said, “Go!”", WIDTH);
    let period = analyze("She said, “Go.”", WIDTH);
    let (_, original) = first(&bang);
    let (_, changed) = first(&period);
    assert_eq!(original.roles(), [Utterance]);
    assert_eq!(original.roles(), changed.roles());
    assert_ne!(original.evidence, changed.evidence);
    assert_ne!(original.canonical_bytes(), changed.canonical_bytes());
    let mut head = analyze("The word ‘Go’", WIDTH);
    let (view, naming) = head.groups[0].as_mut().unwrap();
    view.clause_start = !view.clause_start;
    let alternative = decide(view, RULES);
    assert_eq!(alternative.roles(), naming.roles());
    assert_ne!(alternative.canonical_bytes(), naming.canonical_bytes());
}

#[test]
fn canonical_gaps_distinguish_each_requirement_and_stop() {
    use std::collections::BTreeSet;

    let masked = analyze("“Go!” is what the guard shouted.", 4);
    let witness = *first(&masked)
        .1
        .evidence
        .iter()
        .find(|w| matches!(w.outcome, Outcome::PrefixCut(_)))
        .unwrap();
    let mut encodings = BTreeSet::new();
    // Vary only the gap, including requirements currently used at slot zero.
    for need in [
        Need::Exact(Kind::Report),
        Need::Exact(Kind::Unit),
        Need::Word,
        Need::Label,
        Need::Copula,
        Need::Singular,
        Need::Speaker,
        Need::Alphabetic,
    ] {
        for outcome in [
            Outcome::NoMatch(need),
            Outcome::PrefixCut(need),
            Outcome::Boundary(need, Stop::Document),
            Outcome::Boundary(need, Stop::Paragraph),
            Outcome::Boundary(need, Stop::Parent),
            Outcome::Boundary(need, Stop::Quote),
            Outcome::Boundary(need, Stop::Terminator),
        ] {
            let decision = Decision {
                evidence: BTreeSet::from([decision::Witness { outcome, ..witness }]),
            };
            assert!(encodings.insert(decision.canonical_bytes()), "{outcome:?}");
        }
    }
}

#[test]
fn lexical_correction_requires_an_aligned_token() {
    let source = "“Run!”";
    let tree = fixture_tree(source);
    let word = Token {
        span: Span::new(3, 6),
        class: PosClass::Content,
    };
    // A shortened stream contains the word, but lacks its indexed slot.
    let mut shortened = [word];
    refine_run(source, &tree, &mut shortened);
    assert_eq!(shortened[0].class, PosClass::Content);
}

#[test]
fn independent_support_survives_an_incomplete_count() {
    for (head, unit, complete) in [
        ("", "", 0),
        ("word ", "", 1),
        ("", " letters", 1),
        ("word ", " letters", 2),
    ] {
        let text = format!("She said, “The {head}‘runs’ has four{unit}.”");
        let analysis = analyze(&text, WIDTH);
        let (view, inner) = analysis.groups[1].as_ref().unwrap();
        assert_eq!(analysis.index.pairs[1].parent, Some(0));
        assert_eq!(
            inner
                .evidence
                .iter()
                .filter(|w| w.value == Value::Mention && w.outcome == Outcome::Complete)
                .count(),
            complete
        );
        assert_eq!(
            inner.evidence.iter().any(|w| w.rule == "form.count"
                && matches!(w.outcome, Outcome::Boundary(_, Stop::Terminator))),
            unit.is_empty()
        );
        let repeated = decide(view, RULES.iter().rev().chain(RULES));
        assert_eq!(*inner, repeated);
        assert_eq!(inner.canonical_bytes(), repeated.canonical_bytes());
    }
}

#[test]
fn eligibility_and_mate_identity_precede_display() {
    let analysis = analyze("“” “record” “a” “b”", WIDTH);
    assert!(analysis.groups[0].is_none());
    assert!(analysis.groups[1].as_ref().unwrap().1.evidence.is_empty());
    assert!(analysis.spans().is_empty());
    let index = Index::build("“a” “b”", &fixture_tree("“a” “b”"));
    assert_eq!(
        index.verified_span(0, 2),
        Some(colorful_core::Span::new(0, 7))
    );
    assert_eq!(index.verified_span(0, 5), None);
    let nested = analyze("He said, “She asked, ‘Can you record the record?’”", WIDTH);
    assert_eq!(nested.index.pairs[1].parent, Some(0));
    assert_eq!(nested.index.pairs[0].parent, None);
    let group = analyze("“A” and “B” or “C” are words.", WIDTH);
    assert_eq!(group.index.work.groups, 1);
    assert!(group
        .index
        .pairs
        .iter()
        .all(|pair| pair.first == 0 && pair.last == 2 && pair.parent.is_none()));
}

#[test]
fn scaling_obeys_group_and_index_budgets() {
    // RFC 0008 Table 6 fixes the per-invocation work, irrespective of elapsed time.
    for n in [16, 32, 64, 128, 8192] {
        for (source, expected, links) in [
            ("“".repeat(n), 0, 0),
            ("““””".repeat(n), 0, 0),
            (
                format!("{}\"b\" are words.", "\"a\" and ".repeat(n)),
                n + 1,
                n,
            ),
            ("“Run” is a word. ".repeat(n), n, 0),
            (format!("“{}” is a word.", "a".repeat(n)), 1, 0),
        ] {
            let analysis = analyze(&source, WIDTH);
            let index = &analysis.index;
            let work = &index.work;
            assert_eq!(work.classified, index.leaves.len());
            assert_eq!(work.indexed_bytes, source.trim_end().len());
            assert_eq!(work.visits, index.leaves.len());
            assert!(work.discarded <= work.visits && work.depth <= 8);
            assert_eq!(work.transfers, 2 * links);
            assert!(
                work.captured <= 10 * work.groups && work.checks <= work.captured + 2 * work.groups
            );
            let spans = analysis.spans();
            assert_eq!(spans.len(), expected);
            for (span, pair) in spans.iter().zip(&index.pairs) {
                assert_eq!(span.roles, [Subject, Mention]);
                assert_eq!(span.span.start, index.leaves[pair.open].span.start);
                assert_eq!(span.span.end, index.leaves[pair.close].span.end);
            }
        }
    }
}

#[test]
fn malformed_or_non_document_trees_cannot_publish_spans() {
    let source = "“a”";
    for parts in [
        vec![Node::Word {
            span: Span::new(0, 0),
        }],
        vec![Node::Punct {
            span: Span::new(0, 1),
        }],
        vec![
            Node::Punct {
                span: Span::new(0, 3),
            },
            Node::Word {
                span: Span::new(1, 4),
            },
        ],
        vec![Node::Document(vec![])],
    ] {
        let tree = Tree::document(vec![Node::Sentence {
            span: Span::new(0, 7),
            parts,
        }]);
        assert!(annotate(source, &tree).is_empty());
    }
    let invalid = Node::Word {
        span: Span::new(3, 4),
    };
    assert!(annotate(
        source,
        &Tree {
            root: invalid.clone()
        }
    )
    .is_empty());
    assert!(annotate(source, &Tree::document(vec![invalid])).is_empty());
}
