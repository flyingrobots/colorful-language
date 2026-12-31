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
        if keep == 0 {
            assert!(before
                .nodes
                .iter()
                .any(|n| n.label == "VP" && n.span.slice(s) == "flies like an arrow"));
            assert!(after
                .nodes
                .iter()
                .any(|n| n.label == "VP" && n.span.slice(&edited) == "like an arrow"));
        }
        if keep == 3 {
            for role in ["PP", "AdvP"] {
                let i = before.nodes.iter().position(|n| n.label == role).unwrap();
                let j = after.nodes.iter().position(|n| n.label == role).unwrap();
                shifted((&before, i), (&after, j), 2);
                assert_eq!(
                    before.nodes[i].span.slice(s),
                    after.nodes[j].span.slice(&edited)
                );
            }
        }
    }
}

// Check the graph before counting. A shared descendant can be visited
// repeatedly, but an edge back into the active path is a cycle.
fn visit(f: &Forest, id: usize, state: &mut [u8]) {
    assert_ne!(state[id], 1, "cycle through node {id}");
    if state[id] == 2 {
        return;
    }
    state[id] = 1;
    let mut seen = BTreeSet::new();
    for path in &f.nodes[id].alternatives {
        assert!(seen.insert(path), "duplicate family at {id}");
        assert!(!path.is_empty());
        for &child in path {
            let span = f.nodes[child].span;
            assert!(f.nodes[id].span.start <= span.start && span.end <= f.nodes[id].span.end);
            visit(f, child, state);
        }
    }
    state[id] = 2;
}

#[test]
fn recursive_forest() {
    assert!(Rules::new("S NP\nNP N\nN NP\nN noun").is_none());
    let s = "The rat the cat the dog chased killed ate the malt.";
    let f = read(s);
    let root = f.root.unwrap();
    visit(&f, root, &mut vec![0; f.nodes.len()]);
    for (parent, subject, predicate) in [
        ("ObjectRelative", "the dog", "chased"),
        ("ObjectRelative", "the cat the dog chased", "killed"),
        (
            "Clause",
            "The rat the cat the dog chased killed",
            "ate the malt",
        ),
    ] {
        assert!(f.nodes.iter().any(|n|n.label==parent && n.alternatives.iter().any(|path|{
            matches!(path.as_slice(),[a,b] if f.nodes[*a].label=="Subject" && f.nodes[*a].span.slice(s)==subject && f.nodes[*b].span.slice(s)==predicate)
        })), "{subject} {predicate}");
    }
}

// Compare every descendant, independently of snapshot-local node IDs.
fn shifted(left: (&Forest, usize), right: (&Forest, usize), delta: usize) {
    let (a, b) = (&left.0.nodes[left.1], &right.0.nodes[right.1]);
    assert_eq!(a.label, b.label);
    assert_eq!(a.span.start + delta, b.span.start);
    assert_eq!(a.span.end + delta, b.span.end);
    assert_eq!(a.alternatives.len(), b.alternatives.len());
    for (p, q) in a.alternatives.iter().zip(&b.alternatives) {
        assert_eq!(p.len(), q.len());
        for (&i, &j) in p.iter().zip(q) {
            shifted((left.0, i), (right.0, j), delta);
        }
    }
}

pub(super) fn check_forest(f: &Forest, s: &str) {
    let mut state = vec![0; f.nodes.len()];
    for id in f
        .root
        .into_iter()
        .chain(f.pending.iter().flat_map(|p| p.children.iter().copied()))
    {
        visit(f, id, &mut state);
    }
    assert!(state.iter().all(|&x| x == 2));
    let mut keys = BTreeSet::new();
    for n in &f.nodes {
        assert!(keys.insert((n.label, n.span.start, n.span.end)));
        assert!(s.get(n.span.start..n.span.end).is_some());
    }
}
