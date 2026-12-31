//! English spelling hypotheses for the optional clause grammar.
//! Inverse candidates must reproduce the surface by forward inflection.
use crate::is_base_verb_stem;

/// English verb forms covered by the pilot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// Dictionary form.
    Base,
    /// Third person singular present.
    Third,
    /// Simple past.
    Past,
    /// Past participle.
    Participle,
    /// Present participle.
    Progressive,
}
use Form::{Base, Participle, Past, Progressive, Third};

/// A possible analysis, independent of its syntactic role.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Analysis {
    /// Lowercase spelling.
    pub lemma: String,
    /// Morphological reading.
    pub form: Form,
    /// True when no dictionary or paradigm supports the stem.
    pub guessed: bool,
}

const IRREGULAR: &[(&str, &str, &str)] = &[
    ("run", "ran", "run"),
    ("fall", "fell", "fallen"),
    ("fly", "flew", "flown"),
    ("hit", "hit", "hit"),
    ("drive", "drove", "driven"),
    ("take", "took", "taken"),
    ("see", "saw", "seen"),
    ("go", "went", "gone"),
    ("build", "built", "built"),
    ("leave", "left", "left"),
    ("have", "had", "had"),
    ("do", "did", "done"),
    ("say", "said", "said"),
    ("write", "wrote", "written"),
    ("eat", "ate", "eaten"),
    ("give", "gave", "given"),
    ("make", "made", "made"),
    ("read", "read", "read"),
    ("get", "got", "gotten"),
    ("come", "came", "come"),
    ("begin", "began", "begun"),
    ("speak", "spoke", "spoken"),
];

fn vowel(c: u8) -> bool {
    b"aeiou".contains(&c)
}
fn doubles(s: &str) -> bool {
    let b = s.as_bytes();
    let n = b.len();
    n >= 3
        && !vowel(b[n - 3])
        && vowel(b[n - 2])
        && !vowel(b[n - 1])
        && !b"wxy".contains(&b[n - 1])
        && (b.iter().filter(|&&c| vowel(c)).count() == 1
            || matches!(s, "submit" | "prefer" | "begin" | "admit"))
}

fn valid(s: &str) -> bool {
    (2..=64).contains(&s.len()) && s.bytes().all(|c| c.is_ascii_alphabetic())
}

/// Generate a canonical spelling for an ASCII lemma. Stress and dialect
/// variants outside the small exception set are not modeled.
#[must_use]
pub fn inflect(lemma: &str, form: Form) -> Option<String> {
    if !valid(lemma) {
        return None;
    }
    let s = lemma.to_ascii_lowercase();
    let w = s.as_str();
    if w == "be" {
        return Some(
            match form {
                Base => "be",
                Third => "is",
                Past => "was",
                Participle => "been",
                Progressive => "being",
            }
            .into(),
        );
    }
    if matches!(form, Past | Participle) {
        if let Some(&(_, past, part)) = IRREGULAR.iter().find(|r| r.0 == w) {
            return Some(if form == Past { past } else { part }.into());
        }
    }
    let y = w.ends_with('y') && !vowel(w.as_bytes()[w.len() - 2]);
    let stem = &w[..w.len() - 1];
    Some(match form {
        Base => s,
        Third if w == "have" => "has".into(),
        Third if y => format!("{stem}ies"),
        Third
            if w.ends_with(['s', 'x', 'z'])
                || w.ends_with("ch")
                || w.ends_with("sh")
                || matches!(w, "do" | "go") =>
        {
            format!("{w}es")
        }
        Third => format!("{w}s"),
        Past | Participle if y => format!("{stem}ied"),
        Past | Participle if w.ends_with('e') => format!("{w}d"),
        Progressive if w.ends_with("ie") => format!("{}ying", &w[..w.len() - 2]),
        Progressive
            if w.ends_with('e')
                && !w.ends_with("ee")
                && !w.ends_with("ye")
                && !w.ends_with("oe") =>
        {
            format!("{stem}ing")
        }
        _ => {
            let extra = if doubles(w) { &w[w.len() - 1..] } else { "" };
            let suffix = if form == Progressive { "ing" } else { "ed" };
            format!("{w}{extra}{suffix}")
        }
    })
}

fn known(w: &str) -> bool {
    IRREGULAR.iter().any(|r| r.0 == w)
        || matches!(
            w,
            "kill"
                | "police"
                | "duck"
                | "visit"
                | "buffalo"
                | "drive"
                | "carry"
                | "chase"
                | "be"
                | "walk"
                | "stop"
                | "study"
                | "lie"
                | "love"
                | "live"
                | "change"
                | "arrive"
                | "approach"
                | "supply"
        )
        || is_base_verb_stem(w, true)
}

/// Return competing forms. Unknown stems require a productive suffix
/// and a plausible alphabetic stem. No guessed base form is admitted.
#[must_use]
pub fn analyze(surface: &str) -> Vec<Analysis> {
    let mut out = vec![];
    if !valid(surface) {
        return out;
    }
    let lower = surface.to_ascii_lowercase();
    let w = lower.as_str();
    let mut add = |lemma: &str, form: Form, guessed: bool| {
        let a = Analysis {
            lemma: lemma.into(),
            form,
            guessed,
        };
        if !out.contains(&a) {
            out.push(a);
        }
    };
    for &(base, past, part) in IRREGULAR {
        if w == past {
            add(base, Past, false);
        }
        if w == part {
            add(base, Participle, false);
        }
    }
    match w {
        "was" | "were" => add("be", Past, false),
        "is" => add("be", Third, false),
        "been" => add("be", Participle, false),
        "has" => add("have", Third, false),
        _ => {}
    }
    if known(w)
        && !IRREGULAR.iter().any(|r| r.0 != w && (r.1 == w || r.2 == w))
        && !matches!(w, "was" | "were" | "is" | "been" | "has")
    {
        add(w, Base, false);
    }
    for (suffix, form) in [
        ("ed", Past),
        ("ing", Progressive),
        ("es", Third),
        ("s", Third),
    ] {
        let Some(stem) = w.strip_suffix(suffix) else {
            continue;
        };
        if stem.len() < 2 {
            continue;
        }
        let mut candidates = vec![stem.to_owned()];
        if matches!(form, Past | Progressive) {
            candidates.push(format!("{stem}e"));
        }
        if let Some(root) = stem.strip_suffix('i') {
            candidates.push(format!("{root}y"));
        }
        if let Some(root) = stem.strip_suffix('y') {
            candidates.push(format!("{root}ie"));
        }
        if stem.as_bytes()[stem.len() - 1] == stem.as_bytes()[stem.len() - 2] {
            candidates.push(stem[..stem.len() - 1].to_owned());
        }
        for base in candidates {
            let guessed = !known(&base);
            if guessed
                && (stem.len() < 3
                    || !stem.bytes().any(vowel)
                    || matches!(
                        w,
                        "thing"
                            | "king"
                            | "ring"
                            | "spring"
                            | "bring"
                            | "string"
                            | "sing"
                            | "wing"
                            | "seed"
                            | "need"
                            | "feed"
                            | "speed"
                            | "indeed"
                            | "this"
                            | "that"
                            | "was"
                            | "has"
                            | "does"
                            | "these"
                            | "those"
                            | "unless"
                            | "james"
                    )
                    || w.ends_with("ss")
                    || w.ends_with("ings")
                    || w.ends_with("eds"))
            {
                continue;
            }
            if inflect(&base, form).as_deref() != Some(w) {
                continue;
            }
            add(&base, form, guessed);
            if form == Past {
                add(&base, Participle, guessed);
            }
        }
    }
    // The seed lexicon also contains inflected surfaces. Preserve genuine
    // syncretism (run, read) but do not infer an infinitive from a seed
    // entry when a productive inflection already explains that spelling.
    if out.iter().any(|a| a.form != Base && a.lemma != w) {
        out.retain(|a| a.form != Base);
    }
    if out.iter().any(|a| !a.guessed && a.form != Base) {
        out.retain(|a| !a.guessed);
    }
    out
}

/// Nouns with an unchanged plural in the pilot vocabulary. Some also
/// permit a regular plural. Both number readings remain available.
pub(super) fn invariant_noun(word: &str) -> bool {
    matches!(
        word,
        "buffalo" | "sheep" | "deer" | "aircraft" | "bison" | "fish" | "moose"
    )
}

/// Check inflected spellings against noun stems rather than treating
/// every word ending in s as plural.
pub(super) fn plural(word: &str) -> bool {
    invariant_noun(word)
        || [
            "fox", "soldier", "family", "dealer", "fly", "plane", "relative", "ship", "bus",
            "driver", "book", "buffalo", "dog", "cat", "bird",
        ]
        .iter()
        .any(|stem| inflect(stem, Third).as_deref() == Some(word))
}
