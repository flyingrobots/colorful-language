//! Optional English clause grammar over Colorful's source-aligned tokens.
//! Uppercase symbols in the grammar name productions. Lowercase symbols
//! are lexical categories or literals. Each rule consumes at least one word.
mod chart;
mod segments;
use super::ContextualOpenClassAnnotator;
pub use chart::Rules;
use colorful_core::{
    Annotator, OpenClassKind as Kind, PassIdentity, PosClass, Span, SyntacticSpan, Token, Tree,
};
pub use segments::sentences;

/// Stable identity for the experimental grammar.
pub const VERSION: &str = "colorful-english-v1";
/// Outcome for one sentence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// At least one full reading.
    Parsed,
    /// No complete reading yet, but a continuation exists.
    Prefix,
    /// No supported reading.
    Unsupported,
    /// A resource bound stopped analysis.
    Limit,
}
/// Shared packed node. Terminals have no alternatives.
#[derive(Debug, PartialEq, Eq)]
pub struct Reading {
    /// Grammar symbol.
    pub label: &'static str,
    /// Absolute UTF-8 offsets, excluding final punctuation.
    pub span: Span,
    /// Alternative productions as ordered child indices in the same forest.
    pub alternatives: Vec<Vec<usize>>,
}
/// A dotted production on a viable path. A pending nonterminal joins
/// to frames with that head starting at the end of the matched children.
#[derive(Debug, PartialEq, Eq)]
pub struct Pending {
    /// Production being matched.
    pub head: &'static str,
    /// First word index, relative to this fragment.
    pub start: usize,
    /// Word index where the first remaining symbol begins.
    pub cursor: usize,
    /// Already matched node IDs.
    pub children: Vec<usize>,
    /// Symbols still needed, in order.
    pub remaining: Vec<&'static str>,
}
/// Complete and extendable readings with shared subtrees.
#[derive(Debug, PartialEq, Eq)]
pub struct Forest {
    /// Whether a complete parse was found.
    pub status: Status,
    /// Index of the Sentence node, when parsed.
    pub root: Option<usize>,
    /// Reachable nodes only.
    pub nodes: Vec<Reading>,
    /// Viable partial productions, including their enclosing contexts.
    pub pending: Vec<Pending>,
    /// Sorted possible next terminals.
    pub expected: Vec<&'static str>,
}
impl Forest {
    fn empty(status: Status) -> Self {
        Self {
            status,
            root: None,
            nodes: vec![],
            pending: vec![],
            expected: vec![],
        }
    }
}
struct Word {
    span: Span,
    text: String,
    class: PosClass,
    reference: bool,
}
impl Word {
    fn matches(&self, s: &str) -> bool {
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
            "reference" | "artifact" => false,
            "comma" => w == ",",
            "progressive" => matches!(w, "running" | "walking"),
            "participle" => matches!(w, "seen" | "built"),
            "infinitive" => matches!(w, "run" | "walk" | "leave"),
            "name" if w == "james" => true,
            "name" => {
                self.text.chars().next().is_some_and(char::is_uppercase)
                    && !matches!(
                        w,
                        "one"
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
            "verb" if w == "ran" => true,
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
            "noun" if w == "house" => true,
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

            "adjective" if w == "happy" => true,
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
// Treat a qualified issue reference as a single noun phrase without
// changing the original terminal stream or joining across whitespace.
fn reference(text: &str) -> bool {
    let Some((repo, id)) = text.split_once('#') else {
        return false;
    };
    let mut parts = repo.split('/');
    let valid = |p: &str| {
        !p.is_empty()
            && p.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_-.".contains(&b))
    };
    parts.next().is_some_and(valid)
        && parts.next().is_none_or(valid)
        && parts.next().is_none()
        && !id.is_empty()
        && !id.starts_with('0')
        && id.bytes().all(|b| b.is_ascii_digit())
}
/// Analyze a sentence or open fragment. Final punctuation closes predictions.
/// Input spans must refer to this source.
/// A limit or unsupported construction returns an empty forest.
#[must_use]
pub fn parse(source: &str, tokens: &[Token]) -> Forest {
    if tokens.len() > 96 {
        return Forest::empty(Status::Limit);
    }
    let mut end = 0;
    for t in tokens {
        if t.span.start < end
            || t.span.end <= t.span.start
            || source.get(t.span.start..t.span.end).is_none()
        {
            return Forest::empty(Status::Unsupported);
        }
        end = t.span.end;
    }
    let closed = tokens
        .last()
        .is_some_and(|t| segments::terminal(t.span.slice(source)));
    let mut tokens = tokens;
    while let Some((last, rest)) = tokens.split_last() {
        if !segments::terminal(last.span.slice(source)) {
            break;
        }
        tokens = rest;
    }
    let mut words = vec![];
    let mut i = 0;
    while i < tokens.len() {
        let t = tokens[i];
        let mut j = i + 1;
        while j < tokens.len()
            && tokens[j - 1].span.end == tokens[j].span.start
            && tokens[j].span.slice(source) != ","
        {
            j += 1;
        }
        let last = j;
        let span = Span::new(t.span.start, tokens[last - 1].span.end);
        let is_ref = reference(span.slice(source)) || segments::artifact(span.slice(source));
        let span = if is_ref { span } else { t.span };

        words.push(Word {
            span,
            text: span.slice(source).to_owned(),
            class: t.class,
            reference: is_ref,
        });
        i = if is_ref { last } else { i + 1 };
    }
    static RULES: std::sync::LazyLock<Rules> = std::sync::LazyLock::new(|| {
        Rules::new(include_str!("english-v1.grammar")).expect("valid English grammar")
    });
    let spans: Vec<_> = words.iter().map(|w| w.span).collect();
    RULES.analyze(&spans, !closed, |i, s| words[i].matches(s))
}
/// Optional annotation pass. Only unanimous terminal categories can change
/// lexical colors. Preserve the original token spans, including in references.
pub struct Grammar;
impl Annotator for Grammar {
    fn pass_identity(&self) -> PassIdentity {
        PassIdentity {
            pass_id: "classify",
            rule_id: VERSION,
        }
    }
    fn annotate_syntactic_roles(&self, source: &str, tree: &Tree) -> Vec<SyntacticSpan> {
        ContextualOpenClassAnnotator::default().annotate_syntactic_roles(source, tree)
    }
    fn annotate(&self, source: &str, tree: &Tree) -> Vec<Token> {
        let mut tokens = ContextualOpenClassAnnotator::default().annotate(source, tree);
        segments::highlight(source, &mut tokens);
        tokens
    }
}
fn refine(source: &str, tokens: &mut [Token]) {
    let forest = parse(source, tokens);
    if !matches!(forest.status, Status::Parsed | Status::Prefix) {
        return;
    }
    for token in tokens {
        let mut labels = forest
            .nodes
            .iter()
            .filter(|n| n.span == token.span && n.alternatives.is_empty());
        let Some(node) = labels.next() else { continue };
        if labels.next().is_some() {
            continue;
        }
        token.class = match node.label {
            "name" => PosClass::ProperNoun,
            "noun" => PosClass::Open(Kind::Noun),
            "verb" | "was" | "infinitive" | "participle" | "progressive" => {
                PosClass::Open(Kind::Verb)
            }
            "adjective" => PosClass::Open(Kind::Adjective),
            _ => token.class,
        }
    }
}
