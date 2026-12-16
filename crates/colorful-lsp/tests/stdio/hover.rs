//! Hover requests over the real editor transport. Await diagnostics as the
//! acceptance barrier for each edit, without relying on debounce timing.

use super::{json, LspProcess, Value};

const URI: &str = "file:///hover.md";
// The package witness compares this copy with the lexicon fixture.
const QUOTES: &str = include_str!("../fixtures/quoted-mention-vs-utterance.txt");

fn request(server: &mut LspProcess, method: &str, params: Value) -> Value {
    // Requests are strictly sequential, so each ID is free before reuse.
    server.send(json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params}));
    let reply = server.receive(method, |message| message["id"] == 1);
    reply
        .get("result")
        .unwrap_or_else(|| panic!("{method} failed: {reply}"))
        .clone()
}

fn initialize(server: &mut LspProcess) -> Value {
    let initialized = request(
        server,
        "initialize",
        json!({
            "processId": null, "rootUri": null, "capabilities": {}
        }),
    );
    server.send(json!({"jsonrpc": "2.0", "method": "initialized", "params": {}}));
    initialized
}

fn open(server: &mut LspProcess, language: &str, text: &str) -> Value {
    initialize(server);
    server.send(json!({
        "jsonrpc": "2.0", "method": "textDocument/didOpen",
        "params": {"textDocument": {
            "uri": URI, "languageId": language, "version": 1, "text": text
        }}
    }));
    diagnostics(server, json!(1))
}

fn diagnostics(server: &mut LspProcess, version: Value) -> Value {
    let message = server.receive("document diagnostics", |message| {
        message["method"] == "textDocument/publishDiagnostics"
            && message["params"]["uri"] == URI
            && message["params"]["version"] == version
    });
    message["params"]["diagnostics"].clone()
}

fn hover(server: &mut LspProcess, line: u32, character: u32) -> Value {
    request(
        server,
        "textDocument/hover",
        json!({
            "textDocument": {"uri": URI}, "position": {"line": line, "character": character}
        }),
    )
}

fn expected(line: u32, start: u32, end: u32, value: &str) -> Value {
    json!({
        "contents": {"kind": "plaintext", "value": value},
        "range": {
            "start": {"line": line, "character": start},
            "end": {"line": line, "character": end}
        }
    })
}

fn shutdown(mut server: LspProcess) {
    server.send(json!({"jsonrpc": "2.0", "id": 1, "method": "shutdown"}));
    let reply = server.receive("shutdown", |message| message["id"] == 1);
    assert_eq!(reply.get("result"), Some(&Value::Null), "{reply}");
    server.send(json!({"jsonrpc": "2.0", "method": "exit"}));
    assert!(server.finish().success());
}

#[test]
fn advertises_hover() {
    let mut server = LspProcess::spawn();
    let initialized = initialize(&mut server);
    shutdown(server);
    assert_eq!(initialized["capabilities"]["hoverProvider"], true);
}

#[test]
fn quoted_verbs_keep_their_class_across_readings() {
    let mut server = LspProcess::spawn();
    open(&mut server, "plaintext", QUOTES);
    assert_eq!(
        hover(&mut server, 0, 1),
        expected(0, 1, 10, "Verb\nSubject · Mention")
    );
    assert_eq!(
        hover(&mut server, 1, 3),
        expected(1, 1, 4, "Verb\nUtterance")
    );
    assert_eq!(hover(&mut server, 0, 10), Value::Null); // closing mark
    assert_eq!(hover(&mut server, 1, 4), Value::Null); // bang
    assert_eq!(hover(&mut server, 1, 6), Value::Null); // space
    assert_eq!(hover(&mut server, 1, 99), Value::Null);
    assert_eq!(hover(&mut server, 99, 2), Value::Null);
    shutdown(server);
}

#[test]
fn straight_quotes_preserve_function_classes_and_numeric_roles() {
    let mut server = LspProcess::spawn();
    open(
        &mut server,
        "plaintext",
        "She said, \"This is not for you and me.\"\n\n'42' is a numeral.",
    );
    assert_eq!(
        hover(&mut server, 0, 11),
        expected(0, 11, 15, "Determiner\nUtterance")
    );
    assert_eq!(
        hover(&mut server, 0, 16),
        expected(0, 16, 18, "Auxiliary\nUtterance")
    );
    assert_eq!(
        hover(&mut server, 0, 19),
        expected(0, 19, 22, "Negator\nUtterance")
    );
    assert_eq!(
        hover(&mut server, 0, 23),
        expected(0, 23, 26, "Preposition\nUtterance")
    );
    assert_eq!(
        hover(&mut server, 0, 27),
        expected(0, 27, 30, "Pronoun\nUtterance")
    );
    assert_eq!(
        hover(&mut server, 0, 31),
        expected(0, 31, 34, "Conjunction\nUtterance")
    );
    assert_eq!(
        hover(&mut server, 2, 1),
        expected(2, 1, 3, "Number\nSubject · Mention")
    );
    shutdown(server);
}

#[test]
fn unquoted_words_show_only_the_lexical_class() {
    let mut server = LspProcess::spawn();
    open(
        &mut server,
        "plaintext",
        "The careful cat sees Ada and a zebra.",
    );
    assert_eq!(hover(&mut server, 0, 0), expected(0, 0, 3, "Article"));
    assert_eq!(hover(&mut server, 0, 4), expected(0, 4, 11, "Adjective"));
    assert_eq!(hover(&mut server, 0, 12), expected(0, 12, 15, "Noun"));
    assert_eq!(
        hover(&mut server, 0, 21),
        expected(0, 21, 24, "Proper noun candidate")
    );
    assert_eq!(
        hover(&mut server, 0, 31),
        expected(0, 31, 36, "Content word")
    );
    shutdown(server);
}

#[test]
fn nested_roles_are_ordered_distinct_and_evidence_bound() {
    let mut server = LspProcess::spawn();
    // ADR-0008. Bare "four" supplies no unit, and two reports give one label.
    open(
        &mut server,
        "plaintext",
        concat!(
            "She said, “The ‘runs’ has four.”\n\n",
            "She said, “The word ‘runs’ has four letters.”\n\n",
            "He said, “She asked, ‘Can you record the record?’”"
        ),
    );
    assert_eq!(
        hover(&mut server, 0, 16),
        expected(0, 16, 20, "Verb\nUtterance")
    );
    assert_eq!(
        hover(&mut server, 2, 21),
        expected(2, 21, 25, "Verb\nUtterance · Mention")
    );
    assert_eq!(
        hover(&mut server, 4, 30),
        expected(4, 30, 36, "Verb\nUtterance")
    );
    shutdown(server);
}

#[test]
fn markdown_preserves_utf16_ranges_and_excludes_code() {
    let mut server = LspProcess::spawn();
    open(
        &mut server,
        "markdown",
        concat!(
            "```\r\n“42” is a numeral.\r\n```\r\n\r\n",
            "`“42”`\r\n\r\n`😀` “42” is a numeral."
        ),
    );
    // The masked emoji still occupies two UTF-16 code units.
    assert_eq!(
        hover(&mut server, 6, 7),
        expected(6, 6, 8, "Number\nSubject · Mention")
    );
    assert_eq!(hover(&mut server, 1, 1), Value::Null);
    assert_eq!(hover(&mut server, 4, 2), Value::Null);
    shutdown(server);
}

#[test]
fn incremental_change_replaces_the_cached_reading() {
    let mut server = LspProcess::spawn();
    let original = open(&mut server, "plaintext", "“42” is a numeral.\rReally.");
    assert_eq!(original[0]["code"], "weak-word");
    let params = json!({"textDocument": {"uri": URI}});
    let tokens = request(
        &mut server,
        "textDocument/semanticTokens/full",
        params.clone(),
    );
    assert_eq!(
        hover(&mut server, 0, 1),
        expected(0, 1, 3, "Number\nSubject · Mention")
    );
    assert_eq!(hover(&mut server, 1, 3), expected(1, 0, 6, "Adverb"));
    assert_eq!(
        request(&mut server, "textDocument/semanticTokens/full", params),
        tokens
    );
    server.send(json!({
        "jsonrpc": "2.0", "method": "textDocument/didChange",
        "params": {
            "textDocument": {"uri": URI, "version": 2},
            "contentChanges": [{"range": {
                "start": {"line": 0, "character": 4},
                "end": {"line": 0, "character": 17}
            }, "text": ""}]
        }
    }));
    assert_eq!(diagnostics(&mut server, json!(2)), original);
    assert_eq!(hover(&mut server, 0, 1), expected(0, 1, 3, "Number"));
    assert_eq!(
        request(&mut server, "colorful/metrics", Value::Null)["computationsStarted"],
        2
    );
    shutdown(server);
}

#[test]
fn oversized_documents_have_no_hover() {
    let mut server = LspProcess::spawn();
    let oversized = format!("“42” is a numeral.{}", " ".repeat(5 * 1024 * 1024));
    let warnings = open(&mut server, "plaintext", &oversized);
    assert_eq!(warnings[0]["code"], "colorful/document-too-large");
    assert_eq!(hover(&mut server, 0, 1), Value::Null);
    shutdown(server);
}

#[test]
fn missing_and_closed_documents_have_no_hover() {
    let mut server = LspProcess::spawn();
    open(&mut server, "plaintext", QUOTES);
    let unknown = request(
        &mut server,
        "textDocument/hover",
        json!({
            "textDocument": {"uri": "file:///never-opened.txt"},
            "position": {"line": 0, "character": 1}
        }),
    );
    assert_eq!(unknown, Value::Null);
    assert_eq!(
        hover(&mut server, 0, 1),
        expected(0, 1, 10, "Verb\nSubject · Mention")
    );
    server.send(json!({
        "jsonrpc": "2.0", "method": "textDocument/didClose",
        "params": {"textDocument": {"uri": URI}}
    }));
    assert_eq!(diagnostics(&mut server, Value::Null), json!([]));
    assert_eq!(hover(&mut server, 0, 1), Value::Null);
    shutdown(server);
}
