//! Pairing and recovery on ordered parser leaves, independent of interpretation.
use super::{decision::Cue, Work};
use colorful_core::{Node, Span, Tree};

const DEPTH: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mark {
    Open(char),
    Close(char),
    Straight(char),
    OtherQuote,
    End,
    Ordinary,
}

impl Mark {
    fn of(text: &str) -> Self {
        match text {
            "“" => Self::Open('”'),
            "‘" => Self::Open('’'),
            "”" => Self::Close('”'),
            "’" => Self::Close('’'),
            "'" => Self::Straight('\''),
            "\"" => Self::Straight('"'),
            "«" | "»" | "„" | "‚" => Self::OtherQuote,
            _ if !text.is_empty() && text.bytes().all(|b| matches!(b, b'.' | b'!' | b'?')) => {
                Self::End
            }
            _ => Self::Ordinary,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Leaf {
    pub span: Span,
    pub cue: Cue,
    pub paragraph: bool,
    pub period: bool,
    pub bang: bool,
    mark: Mark,
    // Populated only for surviving pairs, so a discarded index cannot alias a later pair.
    pub pair: Option<usize>,
}

impl Leaf {
    pub fn terminator(self) -> bool {
        self.mark == Mark::End
    }
    pub fn fence(self) -> bool {
        self.mark != Mark::Ordinary
    }
}

pub(super) struct Pair {
    pub open: usize,
    pub close: usize,
    pub parent: Option<usize>,
    pub eligible: bool,
    pub first: usize,
    pub last: usize,
}

struct Frame {
    id: usize,
    closer: char,
    words: usize,
}

pub(super) struct Index {
    pub leaves: Vec<Leaf>,
    pub pairs: Vec<Pair>,
    pub work: Work,
}

fn paragraph(gap: &str) -> bool {
    let mut breaks = 0;
    let mut carriage = false;
    for c in gap.chars() {
        if !c.is_whitespace() {
            return false;
        }
        if c == '\r' || (c == '\n' && !carriage) {
            breaks += 1usize;
        }
        carriage = c == '\r';
    }
    breaks >= 2
}

fn leaves(source: &str, tree: &Tree, work: &mut Work) -> Vec<Leaf> {
    let mut result = Vec::new();
    let Node::Document(sentences) = &tree.root else {
        return result;
    };
    let mut end = 0;
    for sentence in sentences {
        let Node::Sentence { parts, .. } = sentence else {
            return vec![];
        };
        for part in parts {
            let (span, word) = match part {
                Node::Word { span } => (*span, true),
                Node::Punct { span } => (*span, false),
                _ => return vec![],
            };
            let Some(gap) = source.get(end..span.start) else {
                return vec![];
            };
            let Some(text) = source.get(span.start..span.end) else {
                return vec![];
            };
            if text.is_empty() {
                return vec![];
            }
            work.classified += 1;
            work.indexed_bytes += gap.len() + text.len();
            end = span.end;
            result.push(Leaf {
                span,
                cue: Cue::new(text, word),
                paragraph: paragraph(gap),
                period: text.bytes().all(|b| b == b'.'),
                bang: !word && text == "!",
                mark: if word { Mark::Ordinary } else { Mark::of(text) },
                pair: None,
            });
        }
    }
    result
}

enum Action {
    Open(char),
    Close,
    Discard,
    Ignore,
}

impl Index {
    pub fn build(source: &str, tree: &Tree) -> Self {
        let mut work = Work::default();
        let mut index = Self {
            leaves: leaves(source, tree, &mut work),
            pairs: Vec::new(),
            work,
        };
        index.pair();
        for (id, pair) in index.pairs.iter().enumerate() {
            index.leaves[pair.open].pair = Some(id);
            index.leaves[pair.close].pair = Some(id);
        }
        index
    }

    fn action(&self, at: usize, stack: &[Frame]) -> Action {
        let current = self.leaves[at];
        let previous = at.checked_sub(1).map(|i| self.leaves[i]);
        let next = self.leaves.get(at + 1);
        let touches_left = previous.is_some_and(|p| p.span.end == current.span.start);
        let after_word = touches_left && previous.is_some_and(|p| p.cue.word);
        let matching = |c| stack.last().is_some_and(|top| top.closer == c);
        let active = |c| stack.iter().any(|frame| frame.closer == c);
        match current.mark {
            Mark::Open(c) => Action::Open(c),
            Mark::Close(c) if matching(c) => Action::Close,
            Mark::Close('’') if after_word && !active('’') => Action::Ignore,
            Mark::Close(_) if !stack.is_empty() => Action::Discard,
            Mark::Straight(c) => {
                let touches_right = next.is_some_and(|n| n.span.start == current.span.end);
                if matching(c)
                    && touches_left
                    && (!touches_right || next.is_some_and(|n| !n.cue.word))
                {
                    Action::Close
                } else if !after_word && touches_right && !active(c) {
                    Action::Open(c)
                } else {
                    Action::Ignore
                }
            }
            _ => Action::Ignore,
        }
    }

    fn discard(&mut self, stack: &mut Vec<Frame>) {
        if let Some(root) = stack.first() {
            self.work.discarded += self.pairs.len() - root.id;
            self.pairs.truncate(root.id);
            stack.clear();
        }
    }

    fn pair(&mut self) {
        let mut stack = Vec::with_capacity(DEPTH);
        let mut words = 0usize;
        let mut quarantine = false;
        for at in 0..self.leaves.len() {
            self.work.visits += 1;
            let leaf = self.leaves[at];
            if leaf.paragraph {
                self.discard(&mut stack);
                quarantine = false;
            }
            if quarantine {
                continue;
            }
            if leaf.cue.word {
                words += 1;
                continue;
            }
            match self.action(at, &stack) {
                Action::Open(closer) if stack.len() < DEPTH => {
                    let id = self.pairs.len();
                    self.pairs.push(Pair {
                        open: at,
                        close: at,
                        parent: stack.last().map(|f| f.id),
                        eligible: false,
                        first: id,
                        last: id,
                    });
                    stack.push(Frame { id, closer, words });
                    self.work.depth = self.work.depth.max(stack.len());
                }
                Action::Close => {
                    if let Some(frame) = stack.pop() {
                        let pair = &mut self.pairs[frame.id];
                        pair.close = at;
                        pair.eligible = words > frame.words;
                    }
                }
                Action::Open(_) | Action::Discard => {
                    self.discard(&mut stack);
                    quarantine = true;
                }
                Action::Ignore => {}
            }
        }
        self.discard(&mut stack);
    }

    // The next opener must be exactly two leaves after the closer. Descendants
    // may intervene in the pair vector, so use the endpoint index directly.
    fn sibling(&self, id: usize) -> Option<usize> {
        let pair = &self.pairs[id];
        let link = self.leaves.get(pair.close + 1)?;
        let open = self.leaves.get(pair.close + 2)?;
        let next = open.pair?;
        let other = &self.pairs[next];
        (pair.eligible
            && other.eligible
            && pair.parent == other.parent
            && other.open == pair.close + 2
            && link.cue.connector
            && !link.paragraph
            && !open.paragraph)
            .then_some(next)
    }

    pub fn group(&mut self) {
        for id in 0..self.pairs.len() {
            if let Some(next) = self.sibling(id) {
                self.pairs[next].first = self.pairs[id].first;
                self.work.transfers += 1;
            }
        }
        for id in (0..self.pairs.len()).rev() {
            if let Some(next) = self.sibling(id) {
                self.pairs[id].last = self.pairs[next].last;
                self.work.transfers += 1;
            }
        }
    }

    pub fn verified_span(&self, open: usize, close: usize) -> Option<Span> {
        let a = self.leaves.get(open)?;
        let b = self.leaves.get(close)?;
        let pair = self.pairs.get(a.pair?)?;
        (a.pair == b.pair && pair.open == open && pair.close == close && pair.eligible)
            .then(|| Span::new(a.span.start, b.span.end))
    }
}
