//! Earley recognition for non-nullable productions. Each complete symbol and
//! token interval is interned once. Adding another family to an existing node
//! requires no new completions because its parents already share the node.
use super::{Forest, Pending, Reading, Status};
use colorful_core::Span;
use std::collections::{BTreeMap, BTreeSet};
type Symbol = &'static str;
type Key = (Symbol, usize, usize);
const MAX_ITEMS: usize = 8192;
const MAX_STEPS: usize = 100_000;
struct Rule {
    head: Symbol,
    tail: Vec<Symbol>,
}

#[derive(Clone, Eq, PartialEq, Ord, PartialOrd)]
struct Item {
    rule: usize,
    start: usize,
    path: Vec<usize>,
}
impl Item {
    fn next(&self, rules: &Rules) -> Option<Symbol> {
        rules.productions[self.rule]
            .tail
            .get(self.path.len())
            .copied()
    }
    fn advance(&self, id: usize) -> Self {
        let mut result = self.clone();
        result.path.push(id);
        result
    }
}
#[derive(Default)]
struct Column {
    items: Vec<Item>,
    seen: BTreeSet<Item>,
}
struct Chart<'a> {
    rules: &'a Rules,
    spans: &'a [Span],
    matches: &'a dyn Fn(usize, &str) -> bool,
    cols: Vec<Column>,
    nodes: Vec<Reading>,
    ids: BTreeMap<Key, usize>,
    budget: usize,
    steps: usize,
}
impl Chart<'_> {
    fn add(&mut self, end: usize, item: Item) -> Option<()> {
        let col = &mut self.cols[end];
        if col.seen.insert(item.clone()) {
            self.budget = self.budget.checked_sub(1)?;
            col.items.push(item);
        }
        Some(())
    }
    fn predict(&mut self, end: usize, symbol: Symbol) -> Option<()> {
        for (rule, _) in self
            .rules
            .productions
            .iter()
            .enumerate()
            .filter(|(_, r)| r.head == symbol)
        {
            self.add(
                end,
                Item {
                    rule,
                    start: end,
                    path: vec![],
                },
            )?;
        }
        Some(())
    }
    fn intern(&mut self, key: Key) -> usize {
        let (label, start, end) = key;
        *self.ids.entry(key).or_insert_with(|| {
            let id = self.nodes.len();
            self.nodes.push(Reading {
                label,
                span: Span::new(self.spans[start].start, self.spans[end - 1].end),
                alternatives: vec![],
            });
            id
        })
    }
    fn complete(&mut self, end: usize, item: Item) -> Option<()> {
        let head = self.rules.productions[item.rule].head;
        let id = self.intern((head, item.start, end));
        let alts = &mut self.nodes[id].alternatives;
        alts.push(item.path);
        if alts.len() > 1 {
            return Some(());
        }
        // Non-empty productions ensure the origin column is already closed.
        for k in 0..self.cols[item.start].items.len() {
            self.steps = self.steps.checked_sub(1)?;
            let parent = &self.cols[item.start].items[k];
            if parent.next(self.rules) == Some(head) {
                self.add(end, parent.advance(id))?;
            }
        }
        Some(())
    }
    fn run(mut self, open: bool) -> Option<Forest> {
        self.predict(0, self.rules.productions[0].head)?;
        for end in 0..self.cols.len() {
            let mut k = 0;
            while let Some(item) = self.cols[end].items.get(k).cloned() {
                k += 1;
                match item.next(self.rules) {
                    None => self.complete(end, item)?,
                    Some(s) if self.rules.heads.contains(s) => self.predict(end, s)?,
                    Some(s) if end < self.spans.len() && (self.matches)(end, s) => {
                        let id = self.intern((s, end, end + 1));
                        self.add(end + 1, item.advance(id))?;
                    }
                    _ => {}
                }
            }
        }
        let end = self.spans.len();
        let root = self
            .ids
            .get(&(self.rules.productions[0].head, 0, end))
            .copied();
        let mut pending = vec![];
        let mut expected = BTreeSet::new();
        if open {
            // Walk up from terminal predictions. Each origin/head pair
            // shares its callers, including left-recursive predictions.
            let mut work: Vec<_> = self.cols[end]
                .items
                .iter()
                .filter_map(|item| {
                    let next = item.next(self.rules)?;
                    if self.rules.heads.contains(next) {
                        return None;
                    }
                    expected.insert(next);
                    Some((end, item))
                })
                .collect();
            let mut visited = BTreeSet::new();
            while let Some((cursor, item)) = work.pop() {
                let rule = &self.rules.productions[item.rule];
                pending.push(Pending {
                    cursor,
                    head: rule.head,
                    start: item.start,
                    children: item.path.clone(),
                    remaining: rule.tail[item.path.len()..].to_vec(),
                });
                if visited.insert((item.start, rule.head)) {
                    for parent in &self.cols[item.start].items {
                        self.steps = self.steps.checked_sub(1)?;
                        if parent.next(self.rules) == Some(rule.head) {
                            work.push((item.start, parent));
                        }
                    }
                }
            }
        }
        Some(prune(
            self.nodes,
            root,
            pending,
            expected.into_iter().collect(),
        ))
    }
}
fn prune(
    nodes: Vec<Reading>,
    root: Option<usize>,
    mut pending: Vec<Pending>,
    expected: Vec<Symbol>,
) -> Forest {
    let mut live = BTreeSet::new();
    let mut stack: Vec<_> = root
        .into_iter()
        .chain(pending.iter().flat_map(|p| p.children.iter().copied()))
        .collect();
    while let Some(i) = stack.pop() {
        if live.insert(i) {
            stack.extend(nodes[i].alternatives.iter().flatten().copied());
        }
    }
    let mut map = vec![0; nodes.len()];
    for (new, &old) in live.iter().enumerate() {
        map[old] = new;
    }
    for id in pending.iter_mut().flat_map(|p| &mut p.children) {
        *id = map[*id];
    }
    let nodes = nodes
        .into_iter()
        .enumerate()
        .filter_map(|(i, mut n)| {
            if !live.contains(&i) {
                return None;
            }
            for id in n.alternatives.iter_mut().flatten() {
                *id = map[*id];
            }
            Some(n)
        })
        .collect();
    Forest {
        status: if root.is_some() {
            Status::Parsed
        } else if expected.is_empty() {
            Status::Unsupported
        } else {
            Status::Prefix
        },
        root: root.map(|i| map[i]),
        pending,
        expected,
        nodes,
    }
}
/// Grammar whose first production specifies the start symbol. A symbol
/// without a production is a terminal, regardless of script or case.
pub struct Rules {
    productions: Vec<Rule>,
    heads: BTreeSet<Symbol>,
}
impl Rules {
    /// Compile whitespace-separated productions, one per line. Refuse empty
    /// right-hand sides, duplicate productions and unary cycles.
    #[must_use]
    pub fn new(source: &'static str) -> Option<Self> {
        let mut productions = Vec::new();
        let mut heads = BTreeSet::new();
        let mut seen = BTreeSet::new();
        for line in source.lines().filter(|l| !l.trim().is_empty()) {
            let mut fields = line.split_whitespace();
            let head = fields.next()?;
            let tail: Vec<_> = fields.collect();
            if tail.is_empty()
                || tail.len() > 16
                || productions.len() >= 256
                || !seen.insert((head, tail.clone()))
            {
                return None;
            }
            heads.insert(head);
            productions.push(Rule { head, tail });
        }
        if productions.is_empty() {
            return None;
        }
        // Reject cycles that would produce infinitely many readings of one span.
        let mut remaining = heads.clone();
        while !remaining.is_empty() {
            let before = remaining.len();
            for head in &heads {
                if !productions
                    .iter()
                    .any(|r| r.head == *head && r.tail.len() == 1 && remaining.contains(r.tail[0]))
                {
                    remaining.remove(head);
                }
            }
            if remaining.len() == before {
                return None;
            }
        }
        // A prediction is viable only if its entire suffix can finish.
        let mut productive = BTreeSet::new();
        loop {
            let before = productive.len();
            for r in &productions {
                if r.tail
                    .iter()
                    .all(|s| !heads.contains(s) || productive.contains(s))
                {
                    productive.insert(r.head);
                }
            }
            if productive.len() == before {
                break;
            }
        }
        let start = productions[0].head;
        if !productive.contains(start) {
            return None;
        }
        productions.retain(|r| {
            r.tail
                .iter()
                .all(|s| !heads.contains(s) || productive.contains(s))
        });
        let first = productions.iter().position(|r| r.head == start)?;
        productions.swap(0, first);
        Some(Self { productions, heads })
    }
    /// Parse ordered source spans with caller-supplied lexical candidates.
    /// No English tokenization or vocabulary is required.
    pub fn recognize(&self, spans: &[Span], matches: impl Fn(usize, &str) -> bool) -> Forest {
        self.analyze(spans, true, matches)
    }
    pub(super) fn analyze(
        &self,
        spans: &[Span],
        open: bool,
        matches: impl Fn(usize, &str) -> bool,
    ) -> Forest {
        if spans.len() > 96 {
            return Forest::empty(Status::Limit);
        }
        if spans.iter().any(|s| s.start >= s.end) || spans.windows(2).any(|s| s[0].end > s[1].start)
        {
            return Forest::empty(Status::Unsupported);
        }
        Chart {
            rules: self,
            spans,
            matches: &matches,
            cols: (0..=spans.len()).map(|_| Column::default()).collect(),
            nodes: vec![],
            ids: BTreeMap::new(),
            budget: MAX_ITEMS,
            steps: MAX_STEPS,
        }
        .run(open)
        .unwrap_or_else(|| Forest::empty(Status::Limit))
    }
}
