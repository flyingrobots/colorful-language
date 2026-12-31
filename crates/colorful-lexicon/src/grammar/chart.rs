//! Earley recognition for non-nullable productions. Each complete symbol and
//! token interval is interned once. Adding another family to an existing node
//! requires no new completions because its parents already share the node.
mod recovery;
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
    checkpoint: (usize, usize, usize),
    items: Vec<Item>,
    seen: BTreeSet<Item>,
}
pub(super) struct Chart<'a> {
    rules: &'a Rules,
    spans: Vec<Span>,
    cols: Vec<Column>,
    nodes: Vec<Reading>,
    ids: BTreeMap<Key, usize>,
    budget: usize,
    steps: usize,
}
impl<'a> Chart<'a> {
    pub(super) fn new(rules: &'a Rules) -> Self {
        Self {
            rules,
            spans: vec![],
            cols: vec![],
            nodes: vec![],
            ids: BTreeMap::new(),
            budget: MAX_ITEMS,
            steps: MAX_STEPS,
        }
    }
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
                lexical: None,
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
    // Complete a column before scanning the next word. No node in
    // a checkpoint can then refer to a later (possibly edited) column.
    fn close(&mut self, end: usize) -> Option<()> {
        self.close_from(end, 0)
    }
    fn close_from(&mut self, end: usize, mut k: usize) -> Option<()> {
        while let Some(item) = self.cols[end].items.get(k).cloned() {
            k += 1;
            match item.next(self.rules) {
                None => self.complete(end, item)?,
                Some(s) if self.rules.heads.contains(s) => self.predict(end, s)?,
                _ => {}
            }
        }
        self.cols[end].checkpoint = (self.nodes.len(), self.budget, self.steps);
        Some(())
    }

    pub(super) fn run(
        &mut self,
        spans: &[Span],
        keep: usize,
        open: bool,
        matches: impl Fn(usize, &str) -> bool,
    ) -> Option<Forest> {
        self.spans.clear();
        self.spans.extend_from_slice(spans);
        if self.cols.is_empty() {
            self.cols.push(Column::default());
            self.predict(0, self.rules.productions[0].head)?;
            self.close(0)?;
        }
        let (len, budget, steps) = self.cols[keep].checkpoint;
        self.cols.truncate(keep + 1);
        if len < self.nodes.len() {
            self.nodes.truncate(len);
            self.ids.retain(|_, id| *id < len);
        }
        self.budget = budget;
        self.steps = steps;
        for end in keep..spans.len() {
            self.scan(end, &matches)?;
        }
        self.snapshot(open)
    }
    fn scan(&mut self, end: usize, matches: impl Fn(usize, &str) -> bool) -> Option<()> {
        self.cols.push(Column::default());
        for k in 0..self.cols[end].items.len() {
            let item = &self.cols[end].items[k];
            let Some(s) = item.next(self.rules) else {
                continue;
            };
            if !self.rules.heads.contains(s) && matches(end, s) {
                let item = item.clone();
                let id = self.intern((s, end, end + 1));
                self.add(end + 1, item.advance(id))?;
            }
        }
        self.close(end + 1)?;
        Some(())
    }
    fn snapshot(&self, open: bool) -> Option<Forest> {
        let mut steps = self.steps;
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
                        steps = steps.checked_sub(1)?;
                        if parent.next(self.rules) == Some(rule.head) {
                            work.push((item.start, parent));
                        }
                    }
                }
            }
        }
        Some(prune(
            &self.nodes,
            root,
            pending,
            expected.into_iter().collect(),
        ))
    }
}
fn prune(
    nodes: &[Reading],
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
    let nodes = live
        .into_iter()
        .map(|i| {
            let mut n = nodes[i].clone();
            for id in n.alternatives.iter_mut().flatten() {
                *id = map[*id];
            }
            n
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
    pub(super) terminals: BTreeSet<Symbol>,
    islands: BTreeMap<Symbol, u16>,
}
impl Rules {
    /// Compile whitespace-separated productions, one per line. Refuse empty
    /// right-hand sides, duplicate productions and unary cycles.
    #[must_use]
    pub fn new(source: &'static str) -> Option<Self> {
        let mut islands = BTreeMap::new();
        let mut productions = Vec::new();
        let mut heads = BTreeSet::new();
        let mut seen = BTreeSet::new();
        for line in source.lines().filter(|l| !l.trim().is_empty()) {
            let mut fields = line.split_whitespace();
            let head = fields.next()?;
            if head == "%island" {
                let name = fields.next()?;
                let weight = fields.next()?.parse::<u16>().ok()?;
                if weight == 0 || fields.next().is_some() || islands.insert(name, weight).is_some()
                {
                    return None;
                }
                continue;
            }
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
        if islands.keys().any(|s| !productive.contains(s)) {
            return None;
        }
        let terminals = productions
            .iter()
            .flat_map(|r| r.tail.iter().copied())
            .filter(|s| !heads.contains(s))
            .collect();
        Some(Self {
            productions,
            heads,
            terminals,
            islands,
        })
    }
    /// Parse ordered source spans with caller-supplied lexical candidates.
    /// No English tokenization or vocabulary is required.
    pub fn recognize(&self, spans: &[Span], matches: impl Fn(usize, &str) -> bool) -> Forest {
        if spans.len() > 96 {
            return Forest::empty(Status::Limit);
        }
        if spans.iter().any(|s| s.start >= s.end) || spans.windows(2).any(|s| s[0].end > s[1].start)
        {
            return Forest::empty(Status::Unsupported);
        }
        Chart::new(self)
            .run(spans, 0, true, matches)
            .unwrap_or_else(|| Forest::empty(Status::Limit))
    }
}
