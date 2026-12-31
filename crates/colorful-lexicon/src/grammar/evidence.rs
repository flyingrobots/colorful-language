//! Candidate sources are kept separate from the resolved highlighting token.
use super::{Forest, Form, Kind, PosClass, Word};
use crate::{AMBIGUOUS_WORDS, FUNCTION_WORDS, OPEN_CLASS_WORDS};
use colorful_core::FunctionKind;

/// Evidence attached to a scanned grammar terminal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LexicalHypothesis {
    /// Projected part of speech.
    pub class: PosClass,
    /// Machine-readable origin of this reading.
    pub source: &'static str,
    /// Rule or lexical evidence.
    pub rule: &'static str,
    /// Compatible verb stems, when available.
    pub lemmas: Vec<String>,
}

impl Forest {
    /// Conservative union over all surviving readings, excluding gaps.
    pub fn lexical_evidence(&self) -> &'static str {
        let mut flags = 0;
        for h in self.nodes.iter().filter_map(|n| n.lexical.as_ref()) {
            flags |= if h.source == "oov_heuristic" { 1 } else { 2 };
        }
        match flags {
            1 => "Inferred",
            2 => "Dictionary",
            3 => "Mixed",
            _ => "None",
        }
    }
}

pub(super) fn role(s: &str, original: PosClass) -> PosClass {
    match s {
        "name" => PosClass::ProperNoun,
        "prep" | "stranded" => PosClass::Function(FunctionKind::Preposition),
        "modal" | "aux" => PosClass::Function(FunctionKind::Auxiliary),
        "pronoun" => PosClass::Function(FunctionKind::Pronoun),
        "det" if !matches!(original, PosClass::Function(FunctionKind::Article)) => {
            PosClass::Function(FunctionKind::Determiner)
        }
        "plural" | "noun" => PosClass::Open(Kind::Noun),
        "verb" | "transitive" | "infinitive" | "progressive" | "participle" | "perception"
        | "reporting" => PosClass::Open(Kind::Verb),
        "modifier" | "adjective" | "nominalized" => PosClass::Open(Kind::Adjective),
        "adverb" => PosClass::Open(Kind::Adverb),
        _ => original,
    }
}

impl Word {
    pub(super) fn hypotheses(&mut self, initial: bool) {
        let w = self.text.to_ascii_lowercase();
        let alpha = w.chars().all(char::is_alphabetic);
        let entry = FUNCTION_WORDS.get(w.as_str()).copied();
        let function =
            FUNCTION_WORDS.contains_key(w.as_str()) || matches!(self.class, PosClass::Function(_));
        let dictionary =
            OPEN_CLASS_WORDS.contains_key(w.as_str()) || AMBIGUOUS_WORDS.contains_key(w.as_str());
        let pilot = [
            "noun",
            "plural",
            "verb",
            "adjective",
            "adverb",
            "nominalized",
            "prep",
            "det",
            "pronoun",
            "modal",
            "aux",
        ]
        .iter()
        .any(|t| self.matches(t) && !(*t == "verb" && self.forms.iter().any(|a| a.guessed)));
        let unknown = alpha
            && !function
            && !dictionary
            && !pilot
            && self.forms.iter().all(|a| a.guessed)
            && !matches!(
                w.as_str(),
                "one"
                    | "two"
                    | "three"
                    | "four"
                    | "five"
                    | "six"
                    | "seven"
                    | "eight"
                    | "nine"
                    | "ten"
                    | "unless"
                    | "james"
                    | "red"
                    | "bed"
                    | "seed"
                    | "about"
                    | "to"
            );
        let capital = self.text.starts_with(char::is_uppercase);
        let (rule, extra): (&str, &[&str]) = if !unknown {
            ("", &[])
        } else if w.ends_with("ly") && w.len() > 3 {
            ("suffix_ly", &["adverb", "adjective"])
        } else if w.ends_with("ing") && w.len() > 4 {
            ("suffix_ing", &["progressive", "adjective", "noun"])
        } else if w.ends_with("ed") && w.len() > 3 {
            ("suffix_ed", &["verb", "participle", "adjective"])
        } else if ["ness", "tion", "ment", "ity"]
            .iter()
            .any(|s| w.ends_with(s))
        {
            ("suffix_nominal", &["noun"])
        } else if ["ous", "ful", "less", "able", "ive"]
            .iter()
            .any(|s| w.ends_with(s))
        {
            ("suffix_adjectival", &["adjective"])
        } else if capital && !initial {
            ("mid_sentence_cap", &["name", "noun"])
        } else if w.ends_with('s') && w.len() > 3 {
            ("suffix_s", &["plural", "verb"])
        } else if !capital {
            (
                "open_class_fallback",
                &["noun", "verb", "infinitive", "adjective"],
            )
        } else {
            ("initial_cap", &["name"])
        };
        for &symbol in super::fragment::rules().terminals.iter() {
            // A sentence-initial capital alone cannot turn a determiner
            // into a name. Prefer attested prepositions to suffix guesses.
            if entry == Some(FunctionKind::Determiner) && symbol == "name" && initial {
                continue;
            }
            if entry == Some(FunctionKind::Preposition)
                && matches!(symbol, "progressive" | "participle" | "modifier" | "verb")
                && self.forms.iter().any(|f| f.guessed)
                && !dictionary
            {
                continue;
            }
            let licensed = matches!(
                (entry, symbol),
                (Some(FunctionKind::Determiner), "det") | (Some(FunctionKind::Preposition), "prep")
            );
            let class = role(symbol, self.class);
            let ambiguous = AMBIGUOUS_WORDS
                .get(w.as_str())
                .filter(|_| matches!(symbol, "noun" | "verb" | "adjective" | "adverb"))
                .and_then(|senses| senses.iter().find(|s| class == PosClass::Open(s.kind)));
            let base = licensed
                || self.matches(symbol)
                || (matches!(symbol, "noun" | "adjective" | "adverb")
                    && OPEN_CLASS_WORDS
                        .get(w.as_str())
                        .is_some_and(|&k| class == PosClass::Open(k)));
            if !base && !extra.contains(&symbol) && ambiguous.is_none() {
                continue;
            }
            let verb = class == PosClass::Open(Kind::Verb);
            let forms: Vec<_> = self
                .forms
                .iter()
                .filter(|a| match symbol {
                    "participle" | "modifier" => a.form == Form::Participle,
                    "progressive" => a.form == Form::Progressive,
                    "infinitive" => a.form == Form::Base,
                    _ => verb && matches!(a.form, Form::Base | Form::Past | Form::Third),
                })
                .collect();
            let (source, why) = if self.reference {
                ("technical_reference", "identifier")
            } else if !alpha
                && matches!(
                    self.class,
                    PosClass::Punctuation | PosClass::Number | PosClass::Quote
                )
            {
                ("punctuation_or_number", symbol)
            } else if let Some(sense) = ambiguous {
                ("ambiguous_lexicon", sense.evidence)
            } else if function && matches!(class, PosClass::Function(_)) {
                ("function_lexicon", symbol)
            } else if !forms.is_empty() && forms.iter().all(|f| f.guessed) && !dictionary {
                (
                    "oov_heuristic",
                    if rule.is_empty() {
                        "productive_suffix"
                    } else {
                        rule
                    },
                )
            } else if !forms.is_empty() {
                ("morphology", symbol)
            } else if unknown || (symbol == "name" && !dictionary) {
                (
                    "oov_heuristic",
                    if rule.is_empty() {
                        "capitalization"
                    } else {
                        rule
                    },
                )
            } else if dictionary {
                ("open_lexicon", symbol)
            } else {
                ("grammar_lexicon", symbol)
            };
            let mut lemmas = Vec::new();
            for a in forms {
                if !lemmas.contains(&a.lemma) {
                    lemmas.push(a.lemma.clone());
                }
            }
            self.candidates.insert(
                symbol,
                LexicalHypothesis {
                    class,
                    source,
                    rule: why,
                    lemmas,
                },
            );
        }
    }
}

// Apply only to an initial two-word subject. The grammar has no general
// agreement features yet. Retain alternative past readings such as "read".
pub(super) fn constrain_present(prefix: &[Word], word: &mut Word) {
    let [det, head] = prefix else { return };
    let has = |w: &Word, s: &str| w.candidates.contains_key(s);
    if !has(det, "det")
        || has(head, "plural")
        || has(head, "nominalized")
        || !head
            .candidates
            .get("noun")
            .is_some_and(|h| h.source != "oov_heuristic")
        || head.text.ends_with('s')
        || !word
            .forms
            .iter()
            .any(|f| f.form == Form::Base && !f.guessed)
        || word
            .forms
            .iter()
            .any(|f| matches!(f.form, Form::Past | Form::Third))
    {
        return;
    }
    word.candidates.remove("verb");
}
