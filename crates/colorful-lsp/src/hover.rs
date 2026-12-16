//! Project the accepted tokens and their enclosing quotations once. A hover
//! request searches the resulting ranges without retaining a copy of the text.

use colorful_core::{FunctionKind, OpenClassKind, PosClass, SyntacticRole, SyntacticSpan, Token};
use tower_lsp::lsp_types::{Hover, HoverContents, MarkupContent, MarkupKind, Position, Range};

use super::LineIndex;

#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct Index(Vec<Word>);

#[derive(Debug, Clone, PartialEq)]
struct Word {
    range: Range,
    class: PosClass,
    roles: Roles,
}

// ADR-0008 permits three distinct labels, inherited from outer to inner.
// Keep them inline so a quoted paragraph needs no per-word allocations.
type Roles = [Option<SyntacticRole>; 3];

impl Index {
    pub(super) fn build(lines: &LineIndex<'_>, tokens: &[Token], spans: &[SyntacticSpan]) -> Self {
        // Tokens are validated and ordered. Advance through each line just
        // once, even on a long line of unstyled words.
        let mut starts = lines.line_starts.iter().copied().enumerate().peekable();
        let mut previous = 0;
        let mut position = Position::default();
        let mut advance = |byte| {
            while let Some((line, start)) = starts.next_if(|(_, start)| *start <= byte) {
                previous = start;
                position = Position::new(u32::try_from(line).ok()?, 0);
            }
            let units = lines.text.get(previous..byte)?.encode_utf16().count();
            position.character = position.character.checked_add(u32::try_from(units).ok()?)?;
            previous = byte;
            Some(position)
        };

        let mut words = Vec::new();
        for token in tokens.iter().filter(|token| is_word_or_number(token)) {
            let Some(start) = advance(token.span.start) else {
                return Self::default();
            };
            let Some(end) = advance(token.span.end) else {
                return Self::default();
            };
            words.push(Word {
                range: Range::new(start, end),
                class: token.class,
                roles: Roles::default(),
            });
        }
        if !spans.is_empty() && assign_roles(lines.text, tokens, spans, &mut words).is_none() {
            // An invalid optional annotation cannot invalidate lexical data
            // or leave labels from a seemingly valid prefix.
            for word in &mut words {
                word.roles = Roles::default();
            }
        }
        Self(words)
    }

    pub(super) fn at(&self, position: Position) -> Option<Hover> {
        let word = self
            .0
            .get(self.0.partition_point(|word| word.range.end <= position))?;
        if position < word.range.start {
            return None;
        }
        let mut value = class_label(word.class)?.to_owned();
        for (index, role) in word.roles.iter().flatten().enumerate() {
            value.push_str(if index == 0 { "\n" } else { " · " });
            value.push_str(match role {
                SyntacticRole::Subject => "Subject",
                SyntacticRole::Mention => "Mention",
                SyntacticRole::Utterance => "Utterance",
            });
        }
        Some(Hover {
            range: Some(word.range),
            contents: HoverContents::Markup(MarkupContent {
                kind: MarkupKind::PlainText,
                value,
            }),
        })
    }
}

fn is_word_or_number(token: &Token) -> bool {
    !matches!(token.class, PosClass::Punctuation | PosClass::Quote)
}

struct Frame {
    end: usize,
    closer: &'static str,
    roles: Roles,
}

impl Frame {
    fn enter(
        source: &str,
        opener: &Token,
        span: &SyntacticSpan,
        parent: Option<&Self>,
    ) -> Option<Self> {
        use SyntacticRole::{Mention, Subject, Utterance};

        let end = span.span.end;
        if opener.class != PosClass::Quote
            || end <= opener.span.end
            || parent.is_some_and(|outer| end >= outer.end)
            || !matches!(span.roles.as_slice(), [_] | [Subject, Mention | Utterance])
        {
            return None;
        }
        let closer = match opener.span.slice(source) {
            "“" => "”",
            "‘" => "’",
            "\"" => "\"",
            "'" => "'",
            _ => return None,
        };
        let mut roles = parent.map(|outer| outer.roles).unwrap_or_default();
        for role in &span.roles {
            if !roles.contains(&Some(*role)) {
                *roles.iter_mut().find(|slot| slot.is_none())? = Some(*role);
            }
        }
        Some(Self { end, closer, roles })
    }
}

// The annotator owns mate identity and the readings. Its spans include both
// delimiters and arrive in opener order. Check the nesting against this
// generation's tokens as we enter and leave each span once.
fn assign_roles(
    source: &str,
    tokens: &[Token],
    spans: &[SyntacticSpan],
    words: &mut [Word],
) -> Option<()> {
    const MAX_DEPTH: usize = 8;

    let mut pending = spans.iter().peekable();
    let mut active = Vec::with_capacity(MAX_DEPTH);
    let mut words = words.iter_mut();
    for token in tokens {
        if let Some(span) = pending.next_if(|span| span.span.start == token.span.start) {
            if active.len() >= MAX_DEPTH {
                return None;
            }
            active.push(Frame::enter(source, token, span, active.last())?);
        }
        if is_word_or_number(token) {
            let word = words.next()?;
            if let Some(frame) = active.last() {
                word.roles = frame.roles;
            }
        }
        if let Some(frame) = active.last().filter(|frame| token.span.end >= frame.end) {
            if token.span.end != frame.end
                || token.class != PosClass::Quote
                || token.span.slice(source) != frame.closer
            {
                return None;
            }
            active.pop();
        }
    }
    (active.is_empty() && pending.next().is_none()).then_some(())
}

fn class_label(class: PosClass) -> Option<&'static str> {
    Some(match class {
        PosClass::Function(FunctionKind::Article) => "Article",
        PosClass::Function(FunctionKind::Preposition) => "Preposition",
        PosClass::Function(FunctionKind::Conjunction) => "Conjunction",
        PosClass::Function(FunctionKind::Pronoun) => "Pronoun",
        PosClass::Function(FunctionKind::Auxiliary) => "Auxiliary",
        PosClass::Function(FunctionKind::Determiner) => "Determiner",
        PosClass::Function(FunctionKind::Negator) => "Negator",
        PosClass::Open(OpenClassKind::Noun) => "Noun",
        PosClass::Open(OpenClassKind::Verb) => "Verb",
        PosClass::Open(OpenClassKind::Adjective) => "Adjective",
        PosClass::Open(OpenClassKind::Adverb) => "Adverb",
        PosClass::Content => "Content word",
        PosClass::ProperNoun => "Proper noun candidate",
        PosClass::Number => "Number",
        PosClass::Punctuation | PosClass::Quote => return None,
    })
}
