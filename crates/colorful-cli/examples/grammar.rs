//! Render optional clause-aware ANSI highlighting, or print packed readings.
use colorful_core::{Annotator, Parser};
use colorful_lexicon::{
    grammar::{sentences, FragmentParser, Grammar, Status, VERSION},
    ContextualOpenClassAnnotator,
};
use colorful_parse::ProseParser;
use serde_json::json;
use std::io::{self, BufRead, Read};

fn main() -> io::Result<()> {
    let mode = std::env::args().nth(1);
    if mode.as_deref() == Some("--forms") {
        for line in io::stdin().lock().lines() {
            for word in line?.split_whitespace() {
                let forms = colorful_lexicon::grammar::morphology::analyze(word)
                    .into_iter()
                    .map(|a| {
                        json!({
                            "lemma": a.lemma, "form": format!("{:?}",a.form), "guessed": a.guessed
                        })
                    })
                    .collect::<Vec<_>>();
                println!("{}", json!({"word":word,"forms":forms}));
            }
        }
        return Ok(());
    }
    if mode.as_deref() == Some("--edits") {
        let mut previous = None;
        let mut parser = FragmentParser::default();
        let annotator = ContextualOpenClassAnnotator::default();
        for line in io::stdin().lock().lines() {
            let source = line?;
            let tokens = annotator.annotate(&source, &ProseParser::new().parse(&source));
            let f = parser.update(&source, &tokens);
            println!(
                "{}",
                json!({
                    "grammar": VERSION, "status": format!("{:?}", f.status),
                    "reused_words": parser.reused_words(), "expected": f.expected,
                    "complete": f.status==Status::Parsed, "previous_status": previous,
                    "lexical_evidence": f.lexical_evidence(),
                    "cover_recomputed": f.status==Status::Partial, "pending_frames": f.pending.len()
                })
            );
            previous = Some(format!("{:?}", f.status));
        }
        return Ok(());
    }
    let mut source = String::new();
    io::stdin().read_to_string(&mut source)?;
    let tree = ProseParser::new().parse(&source);
    match mode.as_deref() {
        Some("--profiles") => {
            let tokens = ContextualOpenClassAnnotator::default().annotate(&source, &tree);
            for p in colorful_lexicon::grammar::profiles(&source, &tokens) {
                let candidates = p
                    .candidates
                    .iter()
                    .map(|(span, label, origin)| json!([span.start, span.end, label, origin]))
                    .collect::<Vec<_>>();
                println!(
                    "{}",
                    json!({"start":p.span.start,"end":p.span.end,"status":format!("{:?}",p.forest.status),
                    "tokens":p.raw_tokens,"words":p.words,"candidates":candidates,"limit":p.limit})
                );
            }
        }
        Some("--forest") => {
            let tokens = ContextualOpenClassAnnotator::default().annotate(&source, &tree);
            for (span, f) in sentences(&source, &tokens) {
                let nodes = f
                    .nodes
                    .iter()
                    .map(|n| {
                        json!({
                            "symbol": n.label, "start": n.span.start, "end": n.span.end,
                            "children": n.alternatives,
                            "lexical_source": n.lexical.as_ref().map(|h|h.source),
                            "lexical_rule": n.lexical.as_ref().map(|h|h.rule),
                            "class": n.lexical.as_ref().map(|h|format!("{:?}",h.class)),
                            "lemmas": n.lexical.as_ref().map(|h|&h.lemmas),
                            "synthetic": matches!(n.label,"Fragment"|"UnparsedSpan")
                        })
                    })
                    .collect::<Vec<_>>();
                let pending = f
                    .pending
                    .iter()
                    .map(|p| {
                        json!({
                            "head": p.head, "start_word": p.start, "cursor": p.cursor, "children": p.children,
                            "remaining": p.remaining
                        })
                    })
                    .collect::<Vec<_>>();
                println!(
                    "{}",
                    json!({
                        "grammar": VERSION, "status": format!("{:?}", f.status),
                        "start": span.start, "end": span.end, "root": f.root, "nodes": nodes,
                        "expected": f.expected, "pending": pending,
                        "complete_root": f.root.filter(|_|f.status==Status::Parsed),
                        "lexical_evidence": f.lexical_evidence(),
                        "extendable": !f.expected.is_empty()
                    })
                );
            }
        }
        None => {
            let mut last = 0;
            for token in Grammar.annotate(&source, &tree) {
                print!("{}", &source[last..token.span.start]);
                let text = token.span.slice(&source);
                let ansi = colorful_ir::vocabulary::visual_role_for(token.class)
                    .as_ref()
                    .and_then(colorful_ir::vocabulary::projection)
                    .and_then(|p| p.ansi.as_deref());
                if let Some(code) = ansi {
                    print!("\x1b[{code}m{text}\x1b[0m");
                } else {
                    print!("{text}");
                }
                last = token.span.end;
            }
            print!("{}", &source[last..]);
        }
        Some(_) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "usage: grammar [--forest|--edits|--forms|--profiles]",
            ))
        }
    }
    Ok(())
}
