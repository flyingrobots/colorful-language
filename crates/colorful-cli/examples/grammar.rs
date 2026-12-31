//! Render optional clause-aware ANSI highlighting, or print packed readings.
use colorful_core::{Annotator, Parser};
use colorful_lexicon::{
    grammar::{sentences, Grammar, VERSION},
    ContextualOpenClassAnnotator,
};
use colorful_parse::ProseParser;
use serde_json::json;
use std::io::{self, Read};

fn main() -> io::Result<()> {
    let mut source = String::new();
    io::stdin().read_to_string(&mut source)?;
    let tree = ProseParser::new().parse(&source);
    match std::env::args().nth(1).as_deref() {
        Some("--forest") => {
            let tokens = ContextualOpenClassAnnotator::default().annotate(&source, &tree);
            for (span, f) in sentences(&source, &tokens) {
                let nodes = f
                    .nodes
                    .iter()
                    .map(|n| {
                        json!({
                            "symbol": n.label, "start": n.span.start, "end": n.span.end,
                            "children": n.alternatives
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
                        "expected": f.expected, "pending": pending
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
                "usage: grammar [--forest]",
            ))
        }
    }
    Ok(())
}
