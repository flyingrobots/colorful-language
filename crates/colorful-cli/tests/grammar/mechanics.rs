use super::{read, Forest, Status};
use colorful_core::{Annotator, Parser};
use colorful_lexicon::{
    grammar::{FragmentParser, Rules},
    ContextualOpenClassAnnotator,
};
use colorful_parse::ProseParser;
use std::collections::BTreeSet;

fn count(f: &Forest, id: usize, memo: &mut [Option<u64>]) -> u64 {
    if let Some(v) = memo[id] {
        return v;
    }
    let alts = &f.nodes[id].alternatives;
    let v = if alts.is_empty() {
        1
    } else {
        alts.iter()
            .map(|path| path.iter().map(|&i| count(f, i, memo)).product::<u64>())
            .sum()
    };
    memo[id] = Some(v);
    v
}

#[test]
fn packed() {
    for line in include_str!("mechanics.jsonl").lines() {
        let case: serde_json::Value = serde_json::from_str(line).unwrap();
        let s = case["input"].as_str().unwrap();
        let f = read(s);
        let root = f.root.expect(s);
        assert_eq!(f.nodes[root].label, "Sentence");
        assert_eq!(f.nodes[root].span.slice(s), &s[..s.len() - 1]);
        let mut keys = BTreeSet::new();
        for n in &f.nodes {
            assert!(keys.insert((n.label, n.span.start, n.span.end)));
            assert!(s.get(n.span.start..n.span.end).is_some());
        }
        if let Some(expected) = case["trees"].as_u64() {
            assert_eq!(
                count(&f, root, &mut vec![None; f.nodes.len()]),
                expected,
                "{s}"
            );
        }
        for pair in case["nodes"].as_array().unwrap() {
            assert!(
                f.nodes
                    .iter()
                    .any(|n| pair[0] == n.label && pair[1] == n.span.slice(s)),
                "{s} {pair}"
            );
        }
    }
}

#[test]
fn waiting() {
    assert!(Rules::new("S NP verb\nNP").is_none());
    for (s, end) in [("The horse raced past the barn", 6), ("The old man", 3)] {
        let f = read(s);
        assert!(f.root.is_some(), "{s}");
        assert!(f.expected.contains(&"verb"));
        assert!(f
            .pending
            .iter()
            .any(|p| p.head == "Clause" && p.cursor == end && p.remaining == ["VP"]));
    }
    let f = read("The horse raced past the barn fell.");
    assert!(!f
        .nodes
        .iter()
        .any(|n| n.label == "verb" && n.span.start == 10));
}

#[test]
fn edits() {
    for (s, from, to, keep, label, phrase) in [
        (
            "The dog chased the cat.",
            ".",
            " that ate the rat.",
            5,
            "NP",
            "the cat",
        ),
        (
            "Time flies like an arrow.",
            "Time",
            "Fruit",
            0,
            "Subject",
            "Fruit flies",
        ),
        (
            "I saw the man with the telescope yesterday.",
            "man",
            "woman",
            3,
            "PP",
            "with the telescope",
        ),
    ] {
        let mut p = FragmentParser::default();
        let mut update = |text: &str| {
            let tokens = ContextualOpenClassAnnotator::default()
                .annotate(text, &ProseParser::new().parse(text));
            let f = p.update(text, &tokens);
            assert_eq!(f, read(text));
            assert_eq!(f.status, Status::Parsed, "{text}");
            f
        };
        let before = update(s);
        let edited = s.replacen(from, to, 1);
        let after = update(&edited);
        assert_eq!(p.reused_words(), keep);
        assert!(after
            .nodes
            .iter()
            .any(|n| n.label == label && n.span.slice(&edited) == phrase));
        if keep == 3 {
            for role in ["PP", "AdvP"] {
                let a = before.nodes.iter().find(|n| n.label == role).unwrap();
                let b = after.nodes.iter().find(|n| n.label == role).unwrap();
                assert_eq!(a.span.start + 2, b.span.start);
                assert_eq!(a.span.slice(s), b.span.slice(&edited));
            }
        }
    }
}
