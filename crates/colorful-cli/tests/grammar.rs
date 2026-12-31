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
    let f = parse(s, &tokens);
    mechanics::check_forest(&f, s);
    f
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

#[test]
fn technical_clauses() {
    assert_eq!(read("One test.").status, Status::Unsupported);
    for (s,object) in [
 ("taskalisk/taskalisk#664 provides directional matching.","directional matching"),
 ("taskalisk/taskalisk#665 supplies the pre-start regression corpus and negative controls.","the pre-start regression corpus and negative controls"),
 ("An expired failure log requires a fresh observation.","a fresh observation"),
 ]{assert_eq!(labels(s,"Object"),[object]);}
    let s = "A weak resemblance or low edge density alone never blocks a task.";
    assert_eq!(labels(s, "Negation"), ["never blocks a task"]);
}
#[test]
fn bounded_rules() {
    use colorful_core::Span;
    use colorful_lexicon::grammar::Rules;
    for rules in ["", "S", "A B\nB A", "A b\nA b"] {
        assert!(Rules::new(rules).is_none());
    }
    let rules = Rules::new("S S S\nS x").unwrap();
    assert_eq!(
        rules
            .recognize(&[Span::new(1, 2), Span::new(0, 1)], |_, _| true)
            .status,
        Status::Unsupported
    );
    let spans: Vec<_> = (0..96).map(|i| Span::new(i, i + 1)).collect();
    let limited = rules.recognize(&spans, |_, _| true);
    assert_eq!(limited.status, Status::Limit);
    assert!(limited.nodes.is_empty());
}

#[test]
fn technical_boundaries() {
    let s="## Prerequisites\n\n- taskalisk/taskalisk#710 supplies taskalisk.observatory-impact/1.\n- repo#4 supplies the manifest.";
    let tree = ProseParser::new().parse(s);
    let tokens = ContextualOpenClassAnnotator::default().annotate(s, &tree);
    let objects: Vec<_> = colorful_lexicon::grammar::sentences(s, &tokens)
        .flat_map(|(_, f)| f.nodes)
        .filter(|n| n.label == "Object")
        .map(|n| n.span.slice(s))
        .collect();
    assert_eq!(objects, ["taskalisk.observatory-impact/1", "the manifest"]);
    let tagged = Grammar.annotate(s, &tree);
    assert!(tagged
        .iter()
        .filter(|t| t.span.slice(s) == "supplies")
        .all(|t| t.class == PosClass::Open(K::Verb)));
}

#[test]
fn period_boundaries() {
    for gap in [" ", "\t", "\n", "\r\n", "\u{a0}", "\u{2003}"] {
        let first = "A supplies\nthe manifest.";
        let last = "B supplies taskalisk.observatory-impact/1.";
        let s = format!("{first}{gap}{last}");
        let tree = ProseParser::new().parse(&s);
        let tokens = ContextualOpenClassAnnotator::default().annotate(&s, &tree);
        let units: Vec<_> = colorful_lexicon::grammar::sentences(&s, &tokens)
            .map(|(span, f)| (span.slice(&s), f.status))
            .collect();
        assert_eq!(units, [(first, Status::Parsed), (last, Status::Parsed)]);
    }
}

#[test]
fn terminal_runs() {
    for mark in ["...", "!", "?", "?!", "…", "!!", "。", "！", "？"] {
        let part = format!("A supplies the manifest{mark}");
        let s = format!("{part} {part}");
        let tree = ProseParser::new().parse(&s);
        let tokens = ContextualOpenClassAnnotator::default().annotate(&s, &tree);
        let units: Vec<_> = colorful_lexicon::grammar::sentences(&s, &tokens)
            .map(|(span, f)| (span.slice(&s), f.status))
            .collect();
        assert_eq!(units, [(part.as_str(), Status::Parsed); 2], "{mark}");
    }
}

#[test]
fn dialogue_turns() {
    for (s, expected) in [
        ("“Not again!” She ran.", vec!["“Not again!”", "She ran."]),
        ("“Not again!” James said.", vec!["“Not again!” James said."]),
        (
            "“Not again!” James ran.",
            vec!["“Not again!”", "James ran."],
        ),
        (
            "\"Look out-\"\n\n\"Not again!\"",
            vec!["\"Look out-\"", "\"Not again!\""],
        ),
        (
            "“Look out—”\n“Not again!” Next.",
            vec!["“Look out—”", "“Not again!”", "Next."],
        ),
        (
            "\"Not again!\" she said. Next.",
            vec!["\"Not again!\" she said.", "Next."],
        ),
        (
            "A well-known name. Next.",
            vec!["A well-known name.", "Next."],
        ),
    ] {
        let tree = ProseParser::new().parse(s);
        let tokens = ContextualOpenClassAnnotator::default().annotate(s, &tree);
        let actual: Vec<_> = colorful_lexicon::grammar::sentences(s, &tokens)
            .map(|(span, _)| span.slice(s))
            .collect();
        assert_eq!(actual, expected);
    }
}

#[test]
fn complete_and_extendable() {
    let f = read("James was");
    assert_eq!(f.status, Status::Parsed);
    for label in ["Ellipsis", "Existential"] {
        assert!(f.nodes.iter().any(|n| n.label == label));
    }
    for next in ["adjective", "progressive", "participle", "prep", "about"] {
        assert!(f.expected.contains(&next), "{next}");
    }
    assert!(read("james was.").expected.is_empty());
    let unfinished = read("james was about to");
    assert_eq!(unfinished.status, Status::Prefix);
    assert_eq!(unfinished.expected, ["infinitive"]);
    assert_eq!(tags("james was about to")[0], PosClass::ProperNoun);
    for end in ["happy", "running", "seen", "in the house", "about to run"] {
        assert_eq!(
            read(&format!("James was {end}")).status,
            Status::Parsed,
            "{end}"
        );
    }
    assert_eq!(read("James was about to.").status, Status::Unsupported);
}

#[test]
fn fragment_paths() {
    use colorful_lexicon::grammar::Rules;
    let r = Rules::new("S a\nS A x\nS B y\nS bad Dead\nDead z Dead\nA a\nB b").unwrap();
    let f = r.recognize(&[colorful_core::Span::new(0, 1)], |_, _| true);
    assert!(f.root.is_some());
    assert_eq!(f.expected, ["x", "y"]);
    for role in ["a", "b"] {
        assert!(f.nodes.iter().any(|n| n.label == role));
    }
    assert!(!f.nodes.iter().any(|n| n.label == "bad"));
    assert!(f
        .pending
        .iter()
        .all(|p| p.children.iter().all(|&i| i < f.nodes.len())));
    assert!(r.recognize(&[], |_, _| false).expected.contains(&"b"));
}

#[test]
fn lowercase_action() {
    for (last, count) in [("james ran", 2), ("james said", 1)] {
        let s = format!("\"Not again!\" {last}");
        let tokens =
            ContextualOpenClassAnnotator::default().annotate(&s, &ProseParser::new().parse(&s));
        let units: Vec<_> = colorful_lexicon::grammar::sentences(&s, &tokens).collect();
        assert_eq!(units.len(), count);
        if count == 2 {
            assert_eq!(units[1].0.slice(&s), last);
            assert_eq!(units[1].1.status, Status::Parsed);
        }
    }
}

#[test]
fn prefix_consensus() {
    let s = "A tests";
    let f = read(s);
    assert!(f.root.is_some());
    assert!(f
        .pending
        .iter()
        .any(|p| p.head == "Clause" && p.cursor == 2 && p.remaining == ["VP"]));
    for role in ["verb", "noun"] {
        assert!(f
            .nodes
            .iter()
            .any(|n| n.label == role && n.span.slice(s) == "tests"));
    }
    let baseline =
        ContextualOpenClassAnnotator::default().annotate(s, &ProseParser::new().parse(s));
    assert_eq!(tags(s)[1], baseline[1].class);
    assert_eq!(tags("A tests.")[1], PosClass::Open(K::Verb));
}

#[test]
fn incremental_edits() {
    use colorful_lexicon::grammar::FragmentParser;
    let mut parser = FragmentParser::default();
    let mut update = |s: &str| {
        let tokens =
            ContextualOpenClassAnnotator::default().annotate(s, &ProseParser::new().parse(s));
        assert_eq!(parser.update(s, &tokens), read(s), "{s}");
        parser.reused_words()
    };
    assert_eq!(update("James was"), 0);
    assert_eq!(update("James was."), 2);
    assert_eq!(update("James was"), 2);
    assert_eq!(update("James was about to"), 2);
    assert_eq!(update("James was about to run"), 4);
    assert_eq!(update("James was about to leave"), 4);
    assert_eq!(update("James was"), 2);
    assert_eq!(update("James ran"), 1);
    for s in [
        "A tests blocks.",
        "A tests",
        "A tests blocks",
        "Zoë supplies org/repo#42.",
        "Zoë supplies org/repo#43.",
        " Zoë supplies org/repo#43.",
        "",
        "I saw the man with the telescope.",
    ] {
        for (i, _) in s.char_indices() {
            update(&s[..i]);
        }
        update(s);
    }
    update(&"A and ".repeat(200));
    assert_eq!(update("James was"), 0);
}

#[test]
fn verb_forms() {
    use colorful_lexicon::grammar::morphology::{analyze, inflect, Form::*};
    for (lemma, form, surface) in [
        ("codex", Past, "codexed"),
        ("codex", Participle, "codexed"),
        ("codex", Third, "codexes"),
        ("codex", Progressive, "codexing"),
        ("study", Past, "studied"),
        ("love", Progressive, "loving"),
        ("stop", Past, "stopped"),
        ("lie", Progressive, "lying"),
        ("run", Past, "ran"),
        ("see", Participle, "seen"),
        ("take", Participle, "taken"),
        ("go", Past, "went"),
    ] {
        assert_eq!(inflect(lemma, form).as_deref(), Some(surface));
        assert!(
            analyze(surface)
                .iter()
                .any(|a| a.lemma == lemma && a.form == form),
            "{surface}"
        );
    }
    for word in ["red", "bed", "seed", "repo#133", "123ed", "thing"] {
        assert!(!analyze(word).iter().any(|a| a.guessed), "{word}");
    }
    assert!(analyze("Codexed")
        .iter()
        .any(|a| a.guessed && a.lemma == "codex"));
}

#[test]
fn invented_verbs() {
    for (s, role, word) in [
        ("James Codexed the entire repository.", "verb", "Codexed"),
        ("James florped the file.", "verb", "florped"),
        ("James was Codexed.", "participle", "Codexed"),
        ("James was florping.", "progressive", "florping"),
        ("James had walked.", "participle", "walked"),
        ("James had taken the file.", "participle", "taken"),
        ("The codexed repository arrived.", "modifier", "codexed"),
        ("The Codexed repository arrived.", "modifier", "Codexed"),
        ("The Codexes are ancient.", "noun", "Codexes"),
    ] {
        assert!(labels(s, role).contains(&word), "{s}");
        if role == "modifier" && word == "Codexed" {
            assert!(labels(s, "name").contains(&word));
            let baseline =
                ContextualOpenClassAnnotator::default().annotate(s, &ProseParser::new().parse(s));
            assert_eq!(tags(s)[1], baseline[1].class);
        } else if role != "noun" {
            let at = s
                .split_whitespace()
                .position(|w| w.trim_end_matches('.') == word)
                .unwrap();
            let kind = if role == "modifier" {
                K::Adjective
            } else {
                K::Verb
            };
            assert_eq!(tags(s)[at], PosClass::Open(kind), "{s}");
        }
    }
    for s in [
        "Two passages.",
        "James red.",
        "James bed.",
        "James had went.",
        "James taken.",
        "James was ran.",
    ] {
        assert_ne!(read(s).status, Status::Parsed, "{s}");
    }
}

#[test]
fn inflected_seed_entries() {
    use colorful_lexicon::grammar::morphology::{analyze, Form};
    for word in ["walks", "runs", "lived", "changed", "taken"] {
        assert!(
            !analyze(word).iter().any(|a| a.form == Form::Base),
            "{word}"
        );
        assert_ne!(
            read(&format!("James was about to {word}.")).status,
            Status::Parsed
        );
    }
    for word in ["walk", "run", "read", "change"] {
        assert_eq!(
            read(&format!("James was about to {word}.")).status,
            Status::Parsed
        );
    }
}

#[path = "grammar/relatives.rs"]
mod relatives;

#[path = "grammar/stress.rs"]
mod stress;

#[path = "grammar/mechanics.rs"]
mod mechanics;

#[path = "grammar/recovery.rs"]
mod recovery;
