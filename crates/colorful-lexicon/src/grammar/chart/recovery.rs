//! A separate chart seeded only at the beginning of runs and scan stalls.
use super::{prune, Chart, Column, Forest, Status};
use crate::grammar::Word;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

// Coverage, inferred cost and island count are additive. Longest width
// is not: a later, wider island can make two prefixes tie again. Keep
// the best rank and all tied predecessors per width until the final cell.
type Score = (usize, Reverse<usize>, Reverse<usize>);
#[derive(Default)]
struct Branch {
    rank: usize,
    parents: Vec<(usize, usize, Option<usize>)>,
}
#[derive(Default)]
struct Cover {
    score: Score,
    widths: BTreeMap<usize, Branch>,
}
impl Cover {
    fn extend(
        &mut self,
        prev: &Cover,
        from: usize,
        island: Option<usize>,
        width: usize,
        inferred: usize,
        weight: usize,
    ) {
        let (covered, Reverse(oov), Reverse(count)) = prev.score;
        let score = (
            covered + width,
            Reverse(oov + inferred),
            Reverse(count + usize::from(island.is_some())),
        );
        if score < self.score {
            return;
        }
        if score > self.score {
            self.score = score;
            self.widths.clear();
        }
        for (&old, branch) in &prev.widths {
            let entry = self.widths.entry(old.max(width)).or_default();
            let rank = branch.rank + weight;
            if rank > entry.rank {
                entry.rank = rank;
                entry.parents.clear();
            }
            if rank == entry.rank {
                entry.parents.push((from, old, island));
            }
        }
    }
}

fn cost(i: usize, chart: &Chart<'_>, memo: &mut [Option<usize>]) -> usize {
    if let Some(n) = memo[i] {
        return n;
    }
    let node = &chart.nodes[i];
    let n = node
        .alternatives
        .iter()
        .map(|path| path.iter().map(|&id| cost(id, chart, memo)).sum::<usize>())
        .min()
        .unwrap_or_else(|| {
            usize::from(
                node.lexical
                    .as_ref()
                    .is_some_and(|h| h.source == "oov_heuristic"),
            )
        });
    memo[i] = Some(n);
    n
}

impl Chart<'_> {
    pub(in crate::grammar) fn recover(
        &self,
        words: &[Word],
        limit: &mut Option<&'static str>,
    ) -> Option<Forest> {
        *limit = Some("recovery_chart");
        let mut chart = Chart::new(self.rules);
        chart.spans.clone_from(&self.spans);
        chart.cols.push(Column::default());
        for (k, w) in words.iter().enumerate() {
            let can_scan = |symbol: &str| w.candidates.contains_key(symbol);
            if !w.candidates.is_empty()
                && !chart.cols[k]
                    .items
                    .iter()
                    .any(|i| i.next(chart.rules).is_some_and(can_scan))
            {
                let first = chart.cols[k].items.len();
                for &head in chart.rules.islands.keys() {
                    chart.predict(k, head)?;
                }
                chart.close_from(k, first)?;
            }
            chart.scan(k, |_, s| can_scan(s))?;
        }
        for (&(label, start, _), &id) in &chart.ids {
            if chart.nodes[id].alternatives.is_empty() {
                chart.nodes[id].lexical = words[start].candidates.get(label).cloned();
            }
        }
        *limit = Some("cover_steps");
        let result = chart.cover(limit);
        if result.is_some() {
            *limit = None;
        }
        result
    }

    fn cover(mut self, limit: &mut Option<&'static str>) -> Option<Forest> {
        let n = self.spans.len();
        let mut dp: Vec<Cover> = (0..=n).map(|_| Cover::default()).collect();
        let mut costs = vec![None; self.nodes.len()];
        let mut candidates = vec![vec![]; n + 1];
        for (&(label, start, end), &id) in &self.ids {
            if let Some(&rank) = self.rules.islands.get(label) {
                candidates[end].push((start, id, usize::from(rank)));
            }
        }
        dp[0].widths.insert(0, Branch::default());
        for end in 1..=n {
            let (prev, next) = dp.split_at_mut(end);
            next[0].extend(&prev[end - 1], end - 1, None, 0, 0, 0);
            for &(start, id, rank) in &candidates[end] {
                let width = end - start;
                let inferred = cost(id, &self, &mut costs);
                if width == 1 && inferred == 1 {
                    continue;
                }
                next[0].extend(&prev[start], start, Some(id), width, inferred, rank);
            }
        }
        if dp[n].score.0 == 0 {
            return Some(Forest::empty(Status::Unsupported));
        }
        let mut work = vec![(n, *dp[n].widths.keys().next_back()?, Vec::new(), n)];
        let mut families = BTreeSet::new();
        while let Some((end, longest, path, gap_end)) = work.pop() {
            self.steps = self.steps.checked_sub(1)?;
            if end == 0 {
                let mut path = path;
                if gap_end > 0 {
                    path.push(self.intern(("UnparsedSpan", 0, gap_end)));
                }
                path.reverse();
                families.insert(path);
                if families.len() > 256 {
                    *limit = Some("cover_families");
                    return None;
                }
                continue;
            }
            for &(start, old, island) in &dp[end].widths.get(&longest)?.parents {
                let mut next = path.clone();
                let mut gap = gap_end;
                if let Some(id) = island {
                    if gap_end > end {
                        next.push(self.intern(("UnparsedSpan", end, gap_end)));
                    }
                    next.push(id);
                    gap = start;
                }
                work.push((start, old, next, gap));
            }
        }
        let root = self.intern(("Fragment", 0, n));
        self.nodes[root].alternatives = families.into_iter().collect();
        let mut f = prune(&self.nodes, Some(root), vec![], vec![]);
        f.status = Status::Partial;
        Some(f)
    }
}
