use super::{read, Forest, Status};
use colorful_core::{Annotator, Parser};
use colorful_lexicon::{
    grammar::{sentences, FragmentParser, Rules},
    ContextualOpenClassAnnotator,
};
use colorful_parse::ProseParser;

fn has(f: &Forest, s: &str, label: &str, text: &str) -> bool {
    f.nodes
        .iter()
        .any(|n| n.label == label && n.span.slice(s) == text)
}

#[test]
fn evidence() {
    let s = "The flibbertigibbet blorked the quuxly snarp.";
    let f = read(s);
    assert_eq!(f.status, Status::Parsed);
    assert_eq!(f.lexical_evidence(), "Mixed");
    for (label, text) in [
        ("noun", "flibbertigibbet"),
        ("verb", "blorked"),
        ("adjective", "quuxly"),
        ("noun", "snarp"),
    ] {
        let n = f
            .nodes
            .iter()
            .find(|n| n.label == label && n.span.slice(s) == text)
            .unwrap();
        assert_eq!(n.lexical.as_ref().unwrap().source, "oov_heuristic");
    }
    for (s, tag) in [
        ("The fast car crashed.", "adjective"),
        ("She ran fast.", "adverb"),
    ] {
        let f = read(s);
        assert_eq!(f.status, Status::Parsed);
        assert!(has(&f, s, tag, "fast"));
    }
    assert_eq!(read("James was about to").status, Status::Prefix);
}

#[test]
fn islands() {
    for bad in [
        "%island noun 10\nS noun",
        "%island Missing 1\nS noun",
        "%island S xyz\nS noun",
    ] {
        assert!(Rules::new(bad).is_none());
    }
    let s = "The dog chased ??? ??? in the park.";
    let f = read(s);
    assert_eq!(f.status, Status::Partial);
    assert_eq!(f.nodes[f.root.unwrap()].label, "Fragment");
    for (label, text) in [
        ("NP", "The dog"),
        ("verb", "chased"),
        ("UnparsedSpan", "??? ???"),
        ("PP", "in the park"),
    ] {
        assert!(has(&f, s, label, text), "{label}");
    }
    let tokens = ContextualOpenClassAnnotator::default().annotate(s, &ProseParser::new().parse(s));
    assert_eq!(sentences(s, &tokens).next().unwrap().1, f);
    let s = "Quick brown foxes in the morning.";
    let f = read(s);
    assert_eq!(f.status, Status::Partial);
    assert!(has(&f, s, "NP", s.trim_end_matches('.')));
    let s = "The dog chased ??? blork.";
    assert!(has(&read(s), s, "UnparsedSpan", "??? blork"));
    let s = "The dog chased ??? blorked snarps.";
    assert!(has(&read(s), s, "VP", "blorked snarps"));
    assert_eq!(read("The dog chased blork.").status, Status::Parsed);
}

#[test]
fn reversible() {
    let mut parser = FragmentParser::default();
    for (s, status, keep) in [
        ("The dog chased ??? in the park.", Status::Partial, 0),
        ("The dog chased the cat in the park.", Status::Parsed, 3),
        ("The dog chased ??? in the park.", Status::Partial, 3),
        ("Time ??? flies like an arrow.", Status::Partial, 0),
        ("Time ??? fruit flies like an arrow.", Status::Partial, 2),
    ] {
        let tokens =
            ContextualOpenClassAnnotator::default().annotate(s, &ProseParser::new().parse(s));
        let f = parser.update(s, &tokens);
        assert_eq!(f, read(s));
        assert_eq!(f.status, status);
        assert!(parser.reused_words() >= keep);
        if s.contains("fruit") {
            assert!(has(&f, s, "Clause", "fruit flies like an arrow"));
        } else if s.starts_with("Time") {
            assert!(has(&f, s, "VP", "flies like an arrow"));
        }
    }
}
