//! Snapshot-local quotation analysis. Only supported spans cross the port.
mod decision;
mod index;
#[cfg(test)]
mod tests;

use colorful_core::{OpenClassKind, PosClass, SyntacticSpan, Token, Tree};
use decision::{decide, Decision, Side, Stop, View, Window, RULES};
use index::{Index, Pair};

const WIDTH: usize = 5;

#[derive(Default, Debug)]
struct Work {
    classified: usize,
    indexed_bytes: usize,
    visits: usize,
    discarded: usize,
    transfers: usize,
    depth: usize,
    captured: usize,
    checks: usize,
    groups: usize,
}

impl Index {
    fn window(&mut self, edge: usize, side: Side, parent: Option<usize>, width: usize) -> Window {
        let mut slots = Vec::with_capacity(width);
        let mut at = edge;
        let stop = loop {
            if slots.len() == width {
                break Stop::Full;
            }
            self.work.checks += 1;
            let next = match side {
                Side::Left => {
                    if self.leaves[at].paragraph {
                        break Stop::Paragraph;
                    }
                    let Some(prev) = at.checked_sub(1) else {
                        break Stop::Document;
                    };
                    prev
                }
                Side::Right => at + 1,
            };
            let Some(leaf) = self.leaves.get(next) else {
                break Stop::Document;
            };
            if side == Side::Right && leaf.paragraph {
                break Stop::Paragraph;
            }
            if leaf.terminator() {
                break Stop::Terminator;
            }
            if leaf.fence() {
                break if parent.is_some() && leaf.pair == parent {
                    Stop::Parent
                } else {
                    Stop::Quote
                };
            }
            slots.push(leaf.cue);
            self.work.captured += 1;
            at = next;
        };
        Window { slots, stop }
    }

    fn observe(&mut self, first: usize, width: usize) -> View {
        let pair = &self.pairs[first];
        let (open, parent) = (pair.open, pair.parent);
        let close = self.pairs[pair.last].close;
        let left = self.window(open, Side::Left, parent, width);
        let right = self.window(close, Side::Right, parent, width);
        let clause_start = match left.slots.first() {
            Some(cue) => cue.clause_break,
            None => matches!(
                left.stop,
                Stop::Parent | Stop::Terminator | Stop::Paragraph | Stop::Document
            ),
        };
        let period = self.leaves[close - 1].period
            && self.leaves[close - 1].span.end == self.leaves[close].span.start;
        View {
            left,
            right,
            clause_start,
            period,
        }
    }
}

// Each occurrence keeps its own endpoints and parent. Each first member
// owns one shared view and decision. Slot i maps to open-1-i or close+1+i.
struct Analysis {
    index: Index,
    groups: Vec<Option<(View, Decision)>>,
}

impl Analysis {
    fn new(source: &str, tree: &Tree, width: usize) -> Self {
        let mut index = Index::build(source, tree);
        index.group();
        let groups = (0..index.pairs.len())
            .map(|id| {
                let pair = &index.pairs[id];
                if !pair.eligible || pair.first != id {
                    return None;
                }
                let view = index.observe(id, width);
                index.work.groups += 1;
                let decision = decide(&view, RULES);
                Some((view, decision))
            })
            .collect();
        Self { index, groups }
    }

    fn project(&self, pair: &Pair) -> Option<SyntacticSpan> {
        let span = self.index.verified_span(pair.open, pair.close)?;
        let (_, decision) = self.groups[pair.first].as_ref()?;
        let roles = decision.roles();
        (!roles.is_empty()).then_some(SyntacticSpan { span, roles })
    }

    fn spans(&self) -> Vec<SyntacticSpan> {
        self.index
            .pairs
            .iter()
            .filter_map(|pair| self.project(pair))
            .collect()
    }
}

pub(super) fn annotate(source: &str, tree: &Tree) -> Vec<SyntacticSpan> {
    Analysis::new(source, tree, WIDTH).spans()
}

// Use structural pairing only. Lexical classification never consults decisions.
pub(super) fn refine_run(source: &str, tree: &Tree, tokens: &mut [Token]) {
    if !tokens
        .iter()
        .any(|t| t.class == PosClass::Content && t.span.slice(source).eq_ignore_ascii_case("run"))
    {
        return;
    }
    if !super::AMBIGUOUS_WORDS
        .get("run")
        .is_some_and(|senses| senses.iter().any(|s| s.kind == OpenClassKind::Verb))
    {
        return;
    }
    let index = Index::build(source, tree);
    for pair in &index.pairs {
        let Some([open, word, punctuation, close]) = index.leaves.get(pair.open..=pair.close)
        else {
            continue;
        };
        let Some(token) = pair.open.checked_add(1).and_then(|i| tokens.get_mut(i)) else {
            continue;
        };
        // Custom parsers can leave gaps. Verify the selected word and both edges.
        if token.class == PosClass::Content
            && word.cue.word
            && token.span == word.span
            && word.span.start == open.span.end
            && word.span.end == punctuation.span.start
            && punctuation.bang
            && punctuation.span.end == close.span.start
            && word.span.slice(source).eq_ignore_ascii_case("run")
        {
            token.class = PosClass::Open(OpenClassKind::Verb);
        }
    }
}
