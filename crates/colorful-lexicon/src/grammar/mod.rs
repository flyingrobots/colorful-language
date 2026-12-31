//! Optional English clause grammar over Colorful's source-aligned tokens.
//! Uppercase symbols in the grammar name productions. Lowercase symbols
//! are lexical categories or literals. Each rule consumes at least one word.
mod chart;
pub mod morphology;
use morphology::Form;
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
#[derive(Clone, Debug, PartialEq, Eq)]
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
#[derive(PartialEq)]
struct Word {
    span: Span,
    text: String,
    class: PosClass,
    reference: bool,
    forms: Vec<morphology::Analysis>,
}
mod lexical;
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
    FragmentParser::default().update(source, tokens)
}
mod fragment;
pub use fragment::FragmentParser;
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
        let role = |label: &str| match label {
            "name" => PosClass::ProperNoun,
            "noun" | "plural" => PosClass::Open(Kind::Noun),
            "verb" | "transitive" | "was" | "infinitive" | "participle" | "progressive" => {
                PosClass::Open(Kind::Verb)
            }
            "adjective" | "modifier" => PosClass::Open(Kind::Adjective),
            _ => token.class,
        };
        let proposed = role(node.label);
        if labels.all(|n| role(n.label) == proposed) {
            token.class = proposed;
        }
    }
}
