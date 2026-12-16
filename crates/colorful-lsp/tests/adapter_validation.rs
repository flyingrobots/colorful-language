//! Public-contract evidence for malformed parser and annotator output.

use colorful_core::{Annotator, ClassificationError, PosClass, Span, Token, Tree};
use colorful_lexicon::ContextualOpenClassAnnotator;
use colorful_lint::ProseLinter;
use colorful_lsp::{compute_diagnostics, compute_semantic_tokens, DocumentAnalysis};
use colorful_parse::ProseParser;
use tower_lsp::lsp_types::NumberOrString;

struct SwitchableAnnotator {
    emits_overlap: bool,
}

impl Annotator for SwitchableAnnotator {
    fn annotate(&self, source: &str, tree: &Tree) -> Vec<Token> {
        if !self.emits_overlap {
            return ContextualOpenClassAnnotator::default().annotate(source, tree);
        }
        vec![
            Token {
                span: Span::new(0, 3),
                class: PosClass::Content,
            },
            Token {
                span: Span::new(2, 7),
                class: PosClass::Content,
            },
        ]
    }
}

#[test]
fn standalone_surfaces_propagate_custom_adapter_validation_errors() {
    let valid = SwitchableAnnotator {
        emits_overlap: false,
    };
    compute_semantic_tokens("cat runs", &ProseParser::new(), &valid)
        .expect("valid custom semantic-token input must succeed");
    compute_diagnostics("cat runs", &ProseParser::new(), &valid, &ProseLinter::new())
        .expect("valid custom diagnostic input must succeed");

    let invalid = SwitchableAnnotator {
        emits_overlap: true,
    };
    let semantic_error = compute_semantic_tokens("cat runs", &ProseParser::new(), &invalid)
        .expect_err("overlapping semantic-token input must fail");
    let diagnostic_error = compute_diagnostics(
        "cat runs",
        &ProseParser::new(),
        &invalid,
        &ProseLinter::new(),
    )
    .expect_err("overlapping diagnostic input must fail");

    for error in [semantic_error, diagnostic_error] {
        assert!(matches!(
            error,
            ClassificationError::OverlappingSpan {
                previous_index: 0,
                ..
            }
        ));
    }
}

#[test]
fn invalid_source_view_is_a_stable_fail_closed_public_result() {
    let analysis = DocumentAnalysis::invalid_source_view();

    assert!(analysis.semantic_tokens().is_empty());
    assert_eq!(analysis.diagnostics().len(), 1);
    assert_eq!(
        analysis.diagnostics()[0].code,
        Some(NumberOrString::String(
            "colorful/invalid-source-view".to_string()
        ))
    );
}

#[test]
fn mismatched_quote_endpoints_discard_all_labels_but_keep_classes() {
    use colorful_core::{SyntacticRole, SyntacticSpan};
    use tower_lsp::lsp_types::{HoverContents, MarkupContent, MarkupKind, Position};

    struct MismatchedQuotes;
    impl Annotator for MismatchedQuotes {
        fn annotate(&self, source: &str, tree: &Tree) -> Vec<Token> {
            ContextualOpenClassAnnotator::default().annotate(source, tree)
        }

        fn annotate_syntactic_roles(&self, _: &str, _: &Tree) -> Vec<SyntacticSpan> {
            // Both byte ranges start and end on quote tokens, but the
            // second pair ends in a single quote after opening with a double.
            [Span::new(0, 8), Span::new(9, 16)]
                .map(|span| SyntacticSpan {
                    span,
                    roles: vec![SyntacticRole::Mention],
                })
                .into()
        }
    }

    let analysis = colorful_lsp::analyze_document(
        "“42” “7’",
        &ProseParser::new(),
        &MismatchedQuotes,
        &ProseLinter::new(),
    )
    .expect("lexical classification is valid");
    let number = HoverContents::Markup(MarkupContent {
        kind: MarkupKind::PlainText,
        value: "Number".into(),
    });
    assert_eq!(
        analysis.hover(Position::new(0, 1)).unwrap().contents,
        number
    );
    assert_eq!(
        analysis.hover(Position::new(0, 6)).unwrap().contents,
        number
    );
}
