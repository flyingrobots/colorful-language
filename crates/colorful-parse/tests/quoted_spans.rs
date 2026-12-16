//! RFC 0008 acceptance examples, through the production parser and annotator.
use colorful_core::{
    Annotator, Parser, Span,
    SyntacticRole::{self, *},
    SyntacticSpan,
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
