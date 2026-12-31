//! End-to-end oracles for Colorful's optional grammar pass.
use colorful_core::{Annotator, OpenClassKind as K, Parser, PosClass};
use colorful_lexicon::{
    grammar::{parse, Forest, Grammar, Status},
    ContextualOpenClassAnnotator,
};
use colorful_parse::ProseParser;

fn read(s: &str) -> Forest {
    let tree = ProseParser::new().parse(s);
    let tokens = ContextualOpenClassAnnotator::default().annotate(s, &tree);
    parse(s, &tokens)
}
fn labels<'a>(s: &'a str, label: &str) -> Vec<&'a str> {
    let f = read(s);
    assert_eq!(f.status, Status::Parsed, "{s}");
    f.nodes
        .iter()
        .filter(|n| n.label == label)
        .map(|n| n.span.slice(s))
        .collect()
}
fn tags(s: &str) -> Vec<PosClass> {
    Grammar
        .annotate(s, &ProseParser::new().parse(s))
        .iter()
        .map(|t| t.class)
        .collect()
}
#[test]
fn guard() {
    let s = "Given A supplies a runtime, B embeds it.";
    assert_eq!(labels(s, "Guard"), [s.trim_end_matches('.')]);
    assert_eq!(labels(s, "Subject"), ["A", "B"]);
    assert_eq!(labels(s, "verb"), ["supplies", "embeds"]);
    assert_eq!(tags(s)[1], PosClass::ProperNoun);
    assert_eq!(tags(s)[2], PosClass::Open(K::Verb));
    assert_eq!(tags(s)[4], PosClass::Open(K::Noun));
}
#[test]
fn attachment() {
    let s = "I saw the man with the telescope.";
    let f = read(s);
    assert!(f
        .nodes
        .iter()
        .any(|n| n.label == "VP" && n.alternatives.len() == 2));
    assert_eq!(labels(s, "noun"), ["man", "telescope"]);
    assert_eq!(f, read(s));
}
#[test]
fn references() {
    let s = "Zoë supplies org/repo#42.";
    assert_eq!(labels(s, "Object"), ["org/repo#42"]);
    assert_eq!(
        labels("repo#133 blocks org/tool#42.", "Subject"),
        ["repo#133"]
    );
    assert_eq!(tags("The supplies arrived.")[1], PosClass::Open(K::Noun));
    assert_eq!(
        tags("The exporter supplies the manifest.")[2],
        PosClass::Open(K::Verb)
    );
}
#[test]
fn fallback() {
    for s in [
        "Given supplies ???",
        "A supplies a runtime unless",
        &"A and ".repeat(200),
    ] {
        let tree = ProseParser::new().parse(s);
        assert_eq!(
            Grammar.annotate(s, &tree),
            ContextualOpenClassAnnotator::default().annotate(s, &tree)
        );
        assert_ne!(read(s).status, Status::Parsed);
    }
    assert_eq!(read(&"A and ".repeat(200)).status, Status::Limit);
}
#[test]
fn operators() {
    for (s, op) in [
        ("A does not require X.", "Negation"),
        ("A supplies X or B supplies Y.", "Alternative"),
        ("A believes that B supplies X.", "Belief"),
        ("Although A supplies X, B requires Y.", "Concession"),
        ("A supplies X and B supplies Y.", "Group"),
        ("A said that B supplies Y.", "Speech"),
    ] {
        assert_eq!(labels(s, op).len(), 1, "{s}");
    }
}

#[test]
fn disagreement_preserves_original_color() {
    let s = "A tests blocks.";
    let f = read(s);
    assert_eq!(f.status, Status::Parsed);
    for role in ["noun", "verb"] {
        assert!(labels(s, role).contains(&"tests"));
    }
    let baseline =
        ContextualOpenClassAnnotator::default().annotate(s, &ProseParser::new().parse(s));
    assert_eq!(tags(s)[1], baseline[1].class);
}

#[test]
fn spanish_order() {
    use colorful_lexicon::grammar::Rules;
    let rules =
        Rules::new("Oración Sujeto Predicado\nSujeto el nombre adjetivo\nPredicado verbo").unwrap();
    for (source, status) in [
        ("El pájaro azul canta", Status::Parsed),
        ("El azul pájaro canta", Status::Unsupported),
    ] {
        let tokens = ContextualOpenClassAnnotator::default()
            .annotate(source, &ProseParser::new().parse(source));
        let spans: Vec<_> = tokens.iter().map(|t| t.span).collect();
        let f = rules.recognize(&spans, |i, category| {
            matches!(
                (spans[i].slice(source), category),
                ("El", "el") | ("pájaro", "nombre") | ("azul", "adjetivo") | ("canta", "verbo")
            )
        });
        assert_eq!(f.status, status);
        if status == Status::Parsed {
            assert_eq!(
                f.nodes
                    .iter()
                    .find(|n| n.label == "Sujeto")
                    .unwrap()
                    .span
                    .slice(source),
                "El pájaro azul"
            );
        }
    }
}
