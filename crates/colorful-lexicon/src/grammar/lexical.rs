//! Terminal candidates for the English pilot.
use super::{morphology, Form, Kind, PosClass, Word};
impl Word {
    fn has(&self, form: Form) -> bool {
        self.forms.iter().any(|a| a.form == form)
    }
    pub(super) fn matches(&self, s: &str) -> bool {
        if self.reference {
            return if self.text.contains('#') {
                s == "reference"
            } else {
                s == "artifact"
            };
        }
        let lower = self.text.to_ascii_lowercase();
        let w = lower.as_str();
        match s {
            "semicolon" => w == ";",
            "clitic" => matches!(w, "’s" | "'s"),
            "dash" => w == "—",
            "adverb" => matches!(w, "once" | "yesterday" | "today"),
            "reporting" => matches!(w, "said" | "claimed" | "thought" | "believed"),
            "perception" => matches!(w, "saw" | "heard" | "watched"),
            "nominalized" => matches!(w, "old" | "young" | "rich" | "poor"),
            "stranded" => matches!(w, "of" | "from" | "with"),
            "prep" if matches!(w, "past" | "like" | "of") => true,
            "det" if matches!(w, "his" | "her") => true,
            "noun"
                if matches!(
                    w,
                    "schema"
                        | "fixture"
                        | "horse"
                        | "barn"
                        | "boat"
                        | "complex"
                        | "cotton"
                        | "clothing"
                        | "fat"
                        | "drug"
                        | "street"
                        | "rat"
                        | "cat"
                        | "dog"
                        | "malt"
                        | "time"
                        | "arrow"
                        | "fruit"
                        | "banana"
                        | "police"
                        | "can-can"
                        | "chicken"
                        | "duck"
                        | "mother"
                        | "park"
                        | "hill"
                        | "will"
                        | "shipping"
                        | "woman"
                        | "café"
                        | "façade"
                ) =>
            {
                true
            }
            "plural"
                if matches!(
                    w,
                    "people" | "men" | "women" | "children" | "police" | "can-can"
                ) =>
            {
                true
            }
            "adjective"
                if matches!(
                    w,
                    "old"
                        | "young"
                        | "complex"
                        | "married"
                        | "single"
                        | "ready"
                        | "dangerous"
                        | "boring"
                        | "naïve"
                        | "fat"
                ) =>
            {
                true
            }
            "verb"
                if matches!(
                    w,
                    "can-can" | "will" | "man" | "like" | "arrest" | "control" | "police" | "hit"
                ) =>
            {
                true
            }
            "reference" | "artifact" => false,
            "comma" => w == ",",
            "plural" => morphology::plural(w),
            "noun"
                if morphology::invariant_noun(w)
                    || matches!(w, "book" | "bus" | "driver" | "pizza") =>
            {
                true
            }
            "transitive" => {
                self.matches("verb")
                    && self.forms.iter().any(|a| {
                        matches!(
                            a.lemma.as_str(),
                            "read"
                                | "eat"
                                | "chase"
                                | "kill"
                                | "hit"
                                | "police"
                                | "buffalo"
                                | "drive"
                                | "carry"
                                | "see"
                                | "take"
                                | "write"
                                | "build"
                                | "supply"
                                | "make"
                        )
                    })
            }
            "verb" if self.has(Form::Base) => true,
            "progressive" => self.has(Form::Progressive),
            "participle" => self.has(Form::Participle),
            "modifier" => self.has(Form::Participle) && w.ends_with("ed"),
            "infinitive" => self.has(Form::Base),
            "name"
                if self
                    .forms
                    .iter()
                    .any(|a| a.form == Form::Progressive && !a.guessed)
                    && self.class != PosClass::ProperNoun =>
            {
                false
            }
            "name" if w == "james" => true,
            "name" => {
                self.text.chars().next().is_some_and(char::is_uppercase)
                    && !matches!(
                        w,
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
                            | "i"
                            | "it"
                            | "she"
                            | "he"
                            | "they"
                            | "the"
                            | "given"
                            | "if"
                            | "although"
                            | "that"
                            | "and"
                            | "or"
                    )
                    && (self.text.len() == 1
                        || self.class == PosClass::ProperNoun
                        || self.text.chars().skip(1).any(char::is_lowercase))
            }
            "pronoun" => matches!(
                w,
                "i" | "it"
                    | "they"
                    | "he"
                    | "she"
                    | "we"
                    | "you"
                    | "them"
                    | "him"
                    | "her"
                    | "itself"
            ),
            "det" => matches!(w, "a" | "an" | "the" | "its" | "this" | "that" | "their"),
            "modal" => matches!(w, "can" | "must" | "may" | "should" | "will" | "could"),
            "aux" => matches!(w, "do" | "does" | "did" | "is" | "can" | "must"),
            "prep" => matches!(
                w,
                "with" | "from" | "through" | "in" | "on" | "before" | "after"
            ),
            "verb" if matches!(w, "was" | "about" | "to") => false,
            "verb" if self.has(Form::Past) || self.has(Form::Third) => true,
            "verb"
                if !self.has(Form::Base)
                    && (self.has(Form::Participle) || self.has(Form::Progressive)) =>
            {
                false
            }
            "verb" => {
                self.class == PosClass::Open(Kind::Verb)
                    || matches!(
                        w,
                        "saw"
                            | "arrived"
                            | "requires"
                            | "require"
                            | "provides"
                            | "provide"
                            | "supplies"
                            | "supply"
                            | "embeds"
                            | "embed"
                            | "tests"
                            | "test"
                            | "blocks"
                            | "block"
                            | "needs"
                            | "need"
                            | "builds"
                            | "build"
                            | "ships"
                            | "ship"
                            | "installs"
                            | "install"
                            | "depends"
                            | "introduces"
                            | "preserves"
                            | "runs"
                            | "uses"
                            | "use"
                    )
            }
            "noun"
                if matches!(w, "house" | "repository")
                    || self.has(Form::Third) && w.ends_with("es") =>
            {
                true
            }
            "noun" => {
                self.class == PosClass::Open(Kind::Noun)
                    || matches!(
                        w,
                        "man"
                            | "telescope"
                            | "runtime"
                            | "exporter"
                            | "supplies"
                            | "supply"
                            | "tests"
                            | "test"
                            | "blocks"
                            | "block"
                            | "needs"
                            | "need"
                            | "manifest"
                            | "inventory"
                            | "generator"
                            | "embedding"
                            | "evidence"
                            | "artifact"
                            | "task"
                            | "file"
                            | "renderer"
                            | "hook"
                            | "plugin"
                            | "code"
                            | "bundle"
                            | "traffic"
                            | "ship"
                            | "check"
                            | "coordinates"
                            | "source"
                            | "line"
                            | "numbers"
                            | "matching"
                            | "regression"
                            | "corpus"
                            | "controls"
                            | "failure"
                            | "log"
                            | "observation"
                            | "resemblance"
                            | "edge"
                            | "density"
                            | "view"
                            | "detail"
                            | "train"
                            | "comparison"
                            | "reference"
                            | "review"
                            | "checks"
                            | "change"
                            | "fields"
                            | "work"
                            | "command"
                            | "output"
                            | "input"
                    )
            }

            "adjective" if matches!(w, "happy" | "entire" | "ancient") => true,
            "adjective" => {
                self.class == PosClass::Open(Kind::Adjective)
                    || matches!(
                        w,
                        "existing"
                            | "stable"
                            | "complete"
                            | "weak"
                            | "low"
                            | "directional"
                            | "negative"
                            | "pre-start"
                            | "expired"
                            | "fresh"
                            | "required"
                            | "independent"
                    )
            }
            _ => w == s,
        }
    }
}
