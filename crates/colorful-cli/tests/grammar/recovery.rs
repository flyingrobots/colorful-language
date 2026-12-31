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
        "%island S 0\nS noun",
        "%island S -1\nS noun",
        "%island S 1\n%island S 2\nS noun",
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
    let tied = read(s);
    assert!(has(&tied, s, "VP", "blorked snarps"));
    assert!(has(&tied, s, "NP", "blorked snarps"));
    assert_eq!(tied.nodes[tied.root.unwrap()].alternatives.len(), 2);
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

// Fixed seed keeps CI failures reproducible. Byte positions can hit a
// continuation byte. Only apply valid UTF-8 replacements to Rust strings.
#[test]
fn edit_lifecycle() {
    let mut seed = 0x5eed_19ab_u32;
    let mut pick = |n: usize| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed as usize) % n
    };
    let mut inputs: Vec<String> = include_str!("stress.tsv")
        .lines()
        .map(|line| line.split('\t').next_back().unwrap().to_owned())
        .collect();
    inputs.extend(include_str!("mechanics.jsonl").lines().map(|line| {
        serde_json::from_str::<serde_json::Value>(line).unwrap()["input"]
            .as_str()
            .unwrap()
            .to_owned()
    }));
    inputs.push("James was about to".into());
    let mut split_bytes = 0;
    for mut s in inputs {
        let mut parser = FragmentParser::default();
        for step in 0..13 {
            if step > 0 {
                let byte = pick(s.len() + 1);
                let mut start = byte;
                while !s.is_char_boundary(start) {
                    start -= 1;
                }
                split_bytes += usize::from(start != byte);
                let mut end = if step % 3 == 1 {
                    start
                } else {
                    (byte + 1 + pick(8)).min(s.len())
                };
                while !s.is_char_boundary(end) {
                    end += 1;
                }
                let parts = [" ??? ", "ø", " the ", "咖啡", "’s", ".", " blorked ", "—"];
                let replacement = if step % 3 == 2 {
                    ""
                } else {
                    parts[pick(parts.len())]
                };
                s.replace_range(start..end, replacement);
            }
            let tokens =
                ContextualOpenClassAnnotator::default().annotate(&s, &ProseParser::new().parse(&s));
            assert_eq!(parser.update(&s, &tokens), read(&s), "step {step} {s}");
        }
    }
    assert!(split_bytes > 0);
}

#[test]
fn question_runs() {
    let s = "What??? He ran.";
    let tokens = ContextualOpenClassAnnotator::default().annotate(s, &ProseParser::new().parse(s));
    assert_eq!(sentences(s, &tokens).count(), 2);
    let s = "The dog chased ???";
    assert!(has(&read(s), s, "UnparsedSpan", "???"));
}

#[test]
fn calibration_profiles() {
    use colorful_lexicon::grammar::profiles;
    for s in [
        "The dog chased the cat.",
        "The dog chased ??? in the park.",
        "James florped.",
        &"dog ".repeat(100),
    ] {
        let tokens =
            ContextualOpenClassAnnotator::default().annotate(s, &ProseParser::new().parse(s));
        let p = profiles(s, &tokens).next().unwrap();
        assert_eq!(p.forest, read(s));
        assert_eq!(p.raw_tokens, tokens.len());
        assert_eq!(p.limit.is_some(), p.forest.status == Status::Limit);
        if p.raw_tokens == 100 {
            assert_eq!(p.words, 100);
            assert_eq!(p.limit, Some("tokens"));
        }
        for n in p.forest.nodes.iter().filter(|n| n.lexical.is_some()) {
            assert!(p
                .candidates
                .iter()
                .any(|(span, label, _)| *span == n.span && *label == n.label));
        }
    }
}

#[test]
fn function_word_controls() {
    for s in ["No date.", "Any code.", "No schema change."] {
        let f = read(s);
        assert_eq!(f.status, Status::Partial, "{s}");
        assert!(has(&f, s, "NP", s.trim_end_matches('.')));
        assert!(has(&f, s, "det", s.split_whitespace().next().unwrap()));
    }
    let s = "The dog ran during the test.";
    let f = read(s);
    assert_eq!(f.status, Status::Parsed);
    assert!(has(&f, s, "prep", "during"));
    assert!(!has(&f, s, "progressive", "during"));
}

#[test]
fn agreement_controls() {
    for s in ["The dog run.", "The schema change."] {
        assert_ne!(read(s).status, Status::Parsed, "{s}");
    }
    let mut parser = FragmentParser::default();
    for s in [
        "The dog runs.",
        "The dogs run.",
        "The police run.",
        "The dog ran.",
        "The dog can run.",
        "The old man the boat.",
        "The schema changes.",
        "The dog read the book.",
        "The dog run.",
        "The men run.",
    ] {
        let tokens =
            ContextualOpenClassAnnotator::default().annotate(s, &ProseParser::new().parse(s));
        let f = parser.update(s, &tokens);
        assert_eq!(f, read(s), "{s}");
        if s != "The dog run." {
            assert_eq!(f.status, Status::Parsed, "{s}");
        }
    }
}
