//! Decide from bounded grammatical features only. No source, locations, or pair IDs.
use colorful_core::SyntacticRole;
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Cue {
    pub word: bool,
    pub connector: bool,
    pub clause_break: bool,
    alphabetic: bool,
    speaker: bool,
    kind: Kind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Kind {
    Other,
    Comma,
    Count,
    Unit,
    Words,
    Head,
    Label,
    Edit,
    Report,
    Is,
    Was,
    Plural,
    The,
    What,
    Counting,
    Can,
    Be,
    Not,
    Article,
    Complete,
    Orange,
}

impl Cue {
    pub fn new(text: &str, word: bool) -> Self {
        use Kind::*;
        let alphabetic = word && text.chars().all(char::is_alphabetic);
        // Longer words can still be names, numbers or speaker nouns. No
        // literal in this grammar needs more than 12 bytes.
        let literal = if word && text.len() <= 12 {
            text.to_ascii_lowercase()
        } else {
            String::new()
        };
        let kind = match literal.as_str() {
            "two" | "three" | "four" | "five" | "six" | "seven" | "eight" | "nine" | "ten" => Count,
            "words" => Words,
            "letters" | "digits" => Unit,
            "word" | "noun" | "verb" => Head,
            "nouns" | "verbs" | "sentence" | "sentences" | "article" | "articles" | "numeral"
            | "numerals" | "conjunction" | "conjunctions" => Label,
            "said" | "asked" | "shouted" | "replied" | "whispered" => Report,
            "erased" | "underlined" | "highlighted" | "replace" => Edit,
            "has" | "have" | "contains" => Counting,
            "is" => Is,
            "was" => Was,
            "are" | "were" => Plural,
            "the" => The,
            "what" => What,
            "can" => Can,
            "be" => Be,
            "not" => Not,
            "a" | "an" => Article,
            "complete" => Complete,
            "orange" => Orange,
            _ if word && text.bytes().all(|b| b.is_ascii_digit()) => Count,
            _ if text == "," => Comma,
            _ => Other,
        };
        let speaker = matches!(
            literal.as_str(),
            "i" | "you" | "he" | "she" | "it" | "we" | "they"
        ) || (alphabetic && text.starts_with(char::is_uppercase));
        Self {
            word,
            kind,
            speaker,
            alphabetic,
            connector: matches!(literal.as_str(), "and" | "or"),
            clause_break: matches!(text, ":" | ";"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Stop {
    Full,
    Document,
    Paragraph,
    Parent,
    Quote,
    Terminator,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Window {
    // Closest slot first on both sides.
    pub slots: Vec<Cue>,
    pub stop: Stop,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct View {
    pub left: Window,
    pub right: Window,
    pub clause_start: bool,
    pub period: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Side {
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Value {
    Subject,
    Mention,
    Utterance,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Need {
    Exact(Kind),
    Word,
    Label,
    Copula,
    Singular,
    Speaker,
    Alphabetic,
}

impl Need {
    fn accepts(self, cue: Cue) -> bool {
        match self {
            Self::Exact(Kind::Unit) => matches!(cue.kind, Kind::Words | Kind::Unit),
            Self::Exact(kind) => cue.kind == kind,
            Self::Word => cue.word,
            Self::Label => matches!(cue.kind, Kind::Head | Kind::Label | Kind::Words),
            Self::Copula => matches!(cue.kind, Kind::Is | Kind::Was | Kind::Plural),
            Self::Singular => matches!(cue.kind, Kind::Is | Kind::Was),
            Self::Speaker => cue.speaker,
            Self::Alphabetic => cue.alphabetic,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Outcome {
    Complete,
    NoMatch(Need),
    Boundary(Need, Stop),
    PrefixCut(Need),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Witness {
    pub value: Value,
    pub rule: &'static str,
    pub side: Side,
    // All rules consume a contiguous prefix on one side, starting at slot 0.
    pub slots: usize,
    pub clause_start: bool,
    pub period: bool,
    pub outcome: Outcome,
}

#[derive(Default, Debug, PartialEq, Eq)]
pub(super) struct Decision {
    pub evidence: BTreeSet<Witness>,
}

impl Decision {
    // Only evidence tests need the bytes. Normal projection traverses the same
    // canonical set without allocating a second copy or exposing a wire format.
    #[cfg(test)]
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        for w in &self.evidence {
            // Value orders the subject question before the two reading candidates.
            bytes.extend([u8::from(w.value != Value::Subject), w.value as u8]);
            bytes.extend(w.rule.bytes());
            bytes.push(0);
            bytes.extend([w.side as u8, u8::try_from(w.slots).unwrap()]);
            bytes.extend([u8::from(w.clause_start), u8::from(w.period)]);
            let (outcome, need, stop) = match w.outcome {
                Outcome::Complete => {
                    bytes.push(0);
                    continue;
                }
                Outcome::NoMatch(need) => (1, need, None),
                Outcome::Boundary(need, stop) => (2, need, Some(stop)),
                Outcome::PrefixCut(need) => (3, need, None),
            };
            bytes.push(outcome);
            match need {
                Need::Exact(kind) => bytes.extend([0, kind as u8]),
                Need::Word => bytes.push(1),
                Need::Label => bytes.push(2),
                Need::Copula => bytes.push(3),
                Need::Singular => bytes.push(4),
                Need::Speaker => bytes.push(5),
                Need::Alphabetic => bytes.push(6),
            }
            if let Some(stop) = stop {
                bytes.push(stop as u8);
            }
        }
        bytes
    }

    pub fn supports(&self, value: Value) -> bool {
        self.evidence
            .iter()
            .any(|w| w.value == value && w.outcome == Outcome::Complete)
    }

    pub fn roles(&self) -> Vec<SyntacticRole> {
        let mut roles = Vec::new();
        if self.supports(Value::Subject) {
            roles.push(SyntacticRole::Subject);
        }
        match (
            self.supports(Value::Mention),
            self.supports(Value::Utterance),
        ) {
            (true, false) => roles.push(SyntacticRole::Mention),
            (false, true) => roles.push(SyntacticRole::Utterance),
            _ => {}
        }
        roles
    }
}

pub(super) struct Rule {
    id: &'static str,
    side: Side,
    value: Value,
    pattern: &'static [Need],
}

use Kind::*;
use Need::{Alphabetic, Exact as K, Speaker};
use Side::*;
use Value::*;

pub(super) const RULES: &[Rule] = &[
    Rule {
        id: "subject.copula",
        side: Right,
        value: Subject,
        pattern: &[Need::Copula, Need::Word],
    },
    Rule {
        id: "form.count",
        side: Right,
        value: Mention,
        pattern: &[K(Counting), K(Count), K(Unit)],
    },
    Rule {
        id: "form.label",
        side: Right,
        value: Mention,
        pattern: &[Need::Copula, Need::Label],
    },
    Rule {
        id: "form.label",
        side: Right,
        value: Mention,
        pattern: &[K(Can), K(Be), Need::Label],
    },
    Rule {
        id: "form.highlight",
        side: Right,
        value: Mention,
        pattern: &[K(Is), K(Orange)],
    },
    Rule {
        id: "name.head",
        side: Left,
        value: Mention,
        pattern: &[K(Head)],
    },
    Rule {
        id: "edit.left",
        side: Left,
        value: Mention,
        pattern: &[K(Edit)],
    },
    Rule {
        id: "report.left",
        side: Left,
        value: Utterance,
        pattern: &[K(Comma), K(Report), Speaker],
    },
    Rule {
        id: "report.left",
        side: Left,
        value: Utterance,
        pattern: &[K(Comma), K(Report), Alphabetic, K(The)],
    },
    Rule {
        id: "report.after",
        side: Right,
        value: Utterance,
        pattern: &[Speaker, K(Report)],
    },
    Rule {
        id: "report.after",
        side: Right,
        value: Utterance,
        pattern: &[K(The), Alphabetic, K(Report)],
    },
    Rule {
        id: "report.after",
        side: Right,
        value: Utterance,
        pattern: &[K(Report), Speaker],
    },
    Rule {
        id: "report.after",
        side: Right,
        value: Utterance,
        pattern: &[K(Report), K(The), Alphabetic],
    },
    Rule {
        id: "report.what",
        side: Right,
        value: Utterance,
        pattern: &[Need::Singular, K(What), Speaker, K(Report)],
    },
    Rule {
        id: "report.what",
        side: Right,
        value: Utterance,
        pattern: &[Need::Singular, K(What), K(The), Alphabetic, K(Report)],
    },
];

fn probe(pattern: &[Need], window: &Window) -> (usize, Outcome) {
    let mut slot = 0;
    for &need in pattern {
        if need == Need::Label {
            for modifier in [Not, Article, Complete] {
                if window
                    .slots
                    .get(slot)
                    .is_some_and(|cue| cue.kind == modifier)
                {
                    slot += 1;
                }
            }
        }
        let Some(&cue) = window.slots.get(slot) else {
            return (
                slot,
                match window.stop {
                    Stop::Full => Outcome::PrefixCut(need),
                    boundary => Outcome::Boundary(need, boundary),
                },
            );
        };
        if !need.accepts(cue) {
            return (slot + 1, Outcome::NoMatch(need));
        }
        slot += 1;
    }
    (slot, Outcome::Complete)
}

pub(super) fn decide<'a>(view: &View, rules: impl IntoIterator<Item = &'a Rule>) -> Decision {
    let mut decision = Decision::default();
    for rule in rules {
        if (!view.clause_start && matches!(rule.id, "subject.copula" | "report.what"))
            || (rule.id == "report.after" && view.period)
        {
            continue;
        }
        let window = match rule.side {
            Left => &view.left,
            Right => &view.right,
        };
        let (slots, outcome) = probe(rule.pattern, window);
        // An absent first slot is not a prefix. First-slot mismatches need no gap.
        if slots == 0 || (slots == 1 && matches!(outcome, Outcome::NoMatch(_))) {
            continue;
        }
        let evidence = Witness {
            value: rule.value,
            rule: rule.id,
            side: rule.side,
            slots,
            clause_start: view.clause_start,
            period: view.period,
            outcome,
        };
        decision.evidence.insert(evidence);
        if view.clause_start && matches!(rule.id, "form.count" | "form.label" | "report.what") {
            decision.evidence.insert(Witness {
                value: Subject,
                ..evidence
            });
        }
    }
    decision
}
