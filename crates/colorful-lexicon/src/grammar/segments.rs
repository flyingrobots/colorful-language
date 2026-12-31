//! Chunk the optional grammar input without altering Colorful's token spans.
use super::{parse, Forest};
use colorful_core::{Span, Token};
use std::ops::Range;

pub(super) fn artifact(text: &str) -> bool {
    let Some((name, version)) = text.rsplit_once('/') else {
        return false;
    };
    !version.is_empty()
        && version.bytes().all(|c| c.is_ascii_digit())
        && name.contains('.')
        && name.split('.').all(|p| {
            !p.is_empty()
                && p.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b))
        })
}
pub(super) fn ranges<'a>(s: &'a str, t: &'a [Token]) -> impl Iterator<Item = Range<usize>> + 'a {
    let mut end = 0;
    let valid = t.iter().all(|token| {
        let span = token.span;
        let ordered = end <= span.start && span.start < span.end;
        end = span.end;
        ordered && s.get(span.start..span.end).is_some()
    });
    let mut cursor = if valid { 0 } else { t.len() };
    std::iter::from_fn(move || {
        while cursor < t.len() {
            let start = cursor;
            while cursor < t.len() {
                let span = t[cursor].span;
                cursor += 1;
                let Some(next) = t.get(cursor) else { break };
                let tail = &s[span.end..];
                let gap = &s[span.end..next.span.start];
                let punctuation = terminal(span.slice(s))
                    && tail.starts_with(char::is_whitespace)
                    && !placeholder(&s[..span.end]);
                let block = gap.contains(['\n', '\r'])
                    && (gap.replace("\r\n", "\n").matches(['\n', '\r']).count() > 1
                        || matches!(next.span.slice(s), "-" | "#"));
                if punctuation
                    || block
                    || dialogue_boundary(&s[..span.end], gap, &s[next.span.start..])
                {
                    break;
                }
            }
            let mut lo = start;
            if t[lo].span.slice(s) == "-"
                && lo + 1 < cursor
                && t[lo].span.end < t[lo + 1].span.start
            {
                lo += 1;
                if lo + 1 < cursor && t[lo].span.slice(s) == "[" && t[lo + 1].span.slice(s) == "]" {
                    lo += 2;
                }
            }
            if lo < cursor {
                return Some(lo..cursor);
            }
        }
        None
    })
}
/// Analyze one sentence at a time, excluding list markers. Keep internal periods
/// inside names. Token spans must be ordered and point into this source.
pub fn sentences<'a>(
    source: &'a str,
    tokens: &'a [Token],
) -> impl Iterator<Item = (Span, Forest)> + 'a {
    ranges(source, tokens).map(move |r| {
        let span = Span::new(tokens[r.start].span.start, tokens[r.end - 1].span.end);
        (span, parse(source, &tokens[r]))
    })
}
pub(super) fn highlight(source: &str, tokens: &mut [Token]) {
    let units: Vec<_> = ranges(source, tokens).collect();
    for range in units {
        super::refine(source, &mut tokens[range]);
    }
}

pub(super) fn terminal(text: &str) -> bool {
    !text.is_empty() && text.chars().all(is_terminal)
}

fn is_terminal(c: char) -> bool {
    matches!(c, '.' | '!' | '?' | '…' | '。' | '！' | '？')
}

// A quoted exclamation can still be followed by a speech tag.
fn dialogue_boundary(before: &str, gap: &str, after: &str) -> bool {
    if !gap.starts_with(char::is_whitespace) {
        return false;
    }
    let Some(body) = before.strip_suffix(['"', '”', '’', '»', '」', '』']) else {
        return false;
    };
    if body.ends_with(['-', '—']) {
        return gap.contains(['\n', '\r']) && after.starts_with(['"', '“', '‘', '«', '「', '『']);
    }
    body.ends_with(is_terminal) && !named_speech_tag(after)
}

// Keep this English vocabulary outside the chart parser.
fn named_speech_tag(after: &str) -> bool {
    let mut words = after.split_whitespace();
    let Some(name) = words.next() else {
        return false;
    };
    if !name.chars().all(char::is_alphabetic) {
        return false;
    }
    words.next().is_some_and(|word| {
        matches!(
            word.trim_end_matches(['.', ',', '!', '?']),
            "said" | "asked" | "replied" | "shouted" | "cried" | "whispered" | "yelled"
        )
    })
}

/// Detached triple question marks represent a missing piece of prose.
pub(super) fn placeholder(before: &str) -> bool {
    before
        .strip_suffix("???")
        .is_some_and(|p| p.is_empty() || p.ends_with(char::is_whitespace))
}
