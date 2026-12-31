//! Reusable English fragment chart.
use super::{chart::Chart, reference, segments, Forest, Rules, Status, Word};
use colorful_core::{Span, Token};
use std::sync::LazyLock;

static RULES: LazyLock<Rules> = LazyLock::new(|| {
    Rules::new(include_str!("english-v1.grammar")).expect("valid English grammar")
});

pub(super) fn rules() -> &'static Rules {
    &RULES
}

/// Retain one fragment between edits. Supply fresh contextual tokens
/// so a changed lexical decision also invalidates the corresponding suffix.
#[derive(Default)]
pub struct FragmentParser {
    chart: Option<Chart<'static>>,
    words: Vec<Word>,
    reused: usize,
    limit: Option<&'static str>,
}
impl FragmentParser {
    /// Number of unchanged word columns retained by the latest update.
    #[must_use]
    pub fn reused_words(&self) -> usize {
        self.reused
    }

    /// Analyze the edited fragment. The returned forest is an owned snapshot.
    pub fn update(&mut self, source: &str, tokens: &[Token]) -> Forest {
        self.limit = None;
        let (words, closed) = match prepare(source, tokens, &self.words, 96) {
            Ok(input) => input,
            Err(status) => {
                *self = Self::default();
                if status == Status::Limit {
                    self.limit = Some(if tokens.len() > 96 { "tokens" } else { "words" });
                }
                return Forest::empty(status);
            }
        };
        let keep = self
            .words
            .iter()
            .zip(&words)
            .take_while(|(a, b)| a == b)
            .count();
        let spans: Vec<_> = words.iter().map(|w| w.span).collect();
        let chart = self.chart.get_or_insert_with(|| Chart::new(&RULES));
        let Some(mut forest) = chart.run(&spans, keep, !closed, |i, s| {
            words[i].candidates.contains_key(s)
        }) else {
            *self = Self::default();
            self.limit = Some("primary_chart");
            return Forest::empty(Status::Limit);
        };
        if forest.status == Status::Unsupported {
            forest = chart
                .recover(&words, &mut self.limit)
                .unwrap_or_else(|| Forest::empty(Status::Limit));
        }
        for n in &mut forest.nodes {
            if n.alternatives.is_empty() {
                if let Some(w) = words.iter().find(|w| w.span == n.span) {
                    n.lexical = w.candidates.get(n.label).cloned();
                }
            }
        }
        self.words = words;
        self.reused = keep;
        forest
    }
}

fn prepare(
    source: &str,
    tokens: &[Token],
    previous: &[Word],
    max: usize,
) -> Result<(Vec<Word>, bool), Status> {
    if tokens.len() > max {
        return Err(Status::Limit);
    }
    let mut end = 0;
    for t in tokens {
        if t.span.start < end
            || t.span.end <= t.span.start
            || source.get(t.span.start..t.span.end).is_none()
        {
            return Err(Status::Unsupported);
        }
        end = t.span.end;
    }
    let closed = tokens
        .last()
        .is_some_and(|t| segments::terminal(t.span.slice(source)));
    let mut tokens = tokens;
    while let Some((last, rest)) = tokens.split_last() {
        if !segments::terminal(last.span.slice(source))
            || segments::placeholder(&source[..last.span.end])
        {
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

        // Split possessive clitics only in the grammar view. The caller's
        // token stream and all offsets remain in the original UTF-8 source.
        let text = span.slice(source);
        let split = ["’s", "'s"]
            .iter()
            .find_map(|suffix| text.strip_suffix(suffix))
            .filter(|stem| !stem.is_empty() && stem.chars().all(char::is_alphabetic));
        let mut push = |span: Span| {
            if let Some(old) = previous.get(words.len()).filter(|w| {
                if words.len() == 2 && previous[..2] != words[..] {
                    return false;
                }
                w.span == span
                    && w.class == t.class
                    && w.reference == is_ref
                    && w.text == span.slice(source)
            }) {
                words.push(old.clone());
                return;
            }
            let mut word = Word {
                candidates: Default::default(),
                span,
                text: span.slice(source).to_owned(),
                class: t.class,
                reference: is_ref,
                forms: super::morphology::analyze(span.slice(source)),
            };
            word.hypotheses(words.is_empty());
            super::evidence::constrain_present(&words, &mut word);
            words.push(word);
        };
        if let Some(stem) = split {
            let at = span.start + stem.len();
            push(Span::new(span.start, at));
            push(Span::new(at, span.end));
        } else {
            push(span);
        }
        if words.len() > max {
            return Err(Status::Limit);
        }
        i = if is_ref { last } else { i + 1 };
    }
    Ok((words, closed))
}

/// Opt-in calibration snapshot. Over-limit candidates are a diagnostic
/// replay only, never a request to run an oversized chart.
pub struct Profile {
    /// Segment byte bounds.
    pub span: Span,
    /// Token count before grouping references and stripping punctuation.
    pub raw_tokens: usize,
    /// Number of analyzed words, excluding final punctuation.
    pub words: usize,
    /// Offered word, terminal and lexical source triples.
    pub candidates: Vec<(Span, &'static str, &'static str)>,
    /// Phase that exhausted a bound, if any.
    pub limit: Option<&'static str>,
    /// Ordinary parser result.
    pub forest: Forest,
}

/// Profile segments, limiting diagnostic relexing to 4096 tokens per unit.
pub fn profiles<'a>(source: &'a str, tokens: &'a [Token]) -> impl Iterator<Item = Profile> + 'a {
    segments::ranges(source, tokens).map(move |r| {
        let tokens = &tokens[r];
        let span = Span::new(tokens[0].span.start, tokens[tokens.len() - 1].span.end);
        let mut parser = FragmentParser::default();
        let forest = parser.update(source, tokens);
        let words = if parser.limit.is_some() && parser.words.is_empty() {
            prepare(source, tokens, &[], 4096)
                .map(|(w, _)| w)
                .unwrap_or_default()
        } else {
            parser.words
        };
        let candidates = words
            .iter()
            .flat_map(|w| {
                w.candidates
                    .iter()
                    .map(|(&symbol, h)| (w.span, symbol, h.source))
            })
            .collect();
        Profile {
            span,
            raw_tokens: tokens.len(),
            words: words.len(),
            candidates,
            limit: parser.limit,
            forest,
        }
    })
}
