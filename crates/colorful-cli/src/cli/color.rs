use super::args::{parse_input_args, Command, ParseOutcome};
use super::format::analysis_source_for;
use colorful_core::{ClassificationError, PosClass, ValidatedClassification};
use colorful_lexicon::{ContextualOpenClassAnnotator, SeedOpenClassLexicon};
use colorful_parse::ProseParser;
use std::io::{self, IsTerminal, Read, Write};

/// The manifest projection for an optional role, or `None` if the role is
/// absent (an uncovered token-axis combination) or itself has no manifest
/// entry (a drifted manifest). Shared by [`sgr`] and [`diagnose_json`] so the
/// "missing role/projection degrades to no styling" contract lives in one
/// place and is directly testable.
pub(super) fn projection_for(
    role: Option<&colorful_ir::vocabulary_v1::VisualRole>,
) -> Option<&'static colorful_ir::vocabulary::RoleProjection> {
    role.and_then(colorful_ir::vocabulary::projection)
}

/// The ANSI SGR parameter used to color a class, or `None` to leave it plain.
///
/// The colors are not chosen here: the class maps to an abstract `VisualRole`,
/// which the `colorful.vocabulary/v1` manifest projects onto ANSI. The same
/// manifest drives the LSP and the graft consumer, so all three surfaces agree.
fn sgr(class: PosClass) -> Option<&'static str> {
    let role = colorful_ir::vocabulary::visual_role_for(class);
    projection_for(role.as_ref())?.ansi.as_deref()
}

pub(super) fn default_annotator() -> ContextualOpenClassAnnotator<SeedOpenClassLexicon> {
    ContextualOpenClassAnnotator::default()
}

/// Render `source` with ANSI color per part of speech.
///
/// When `color` is `false`, `source` is returned unchanged (a faithful
/// passthrough), so piping through the tool never alters the text.
///
/// The built-in parser and annotator are validated before their spans are
/// sliced. If that invariant ever regresses, this compatibility wrapper fails
/// closed to the unchanged source; use [`try_colorize`] to receive the typed
/// error.
#[must_use]
pub fn colorize(source: &str, color: bool) -> String {
    try_colorize(source, color).unwrap_or_else(|_| source.to_string())
}

/// Render `source` with ANSI color after validating built-in adapter output.
///
/// When `color` is `false`, parsing is skipped and `source` is returned
/// unchanged.
///
/// # Errors
///
/// Returns a typed, path-addressed [`ClassificationError`] if the built-in
/// parser or annotator emits malformed spans or inconsistent tree/token data.
pub fn try_colorize(source: &str, color: bool) -> Result<String, ClassificationError> {
    try_colorize_for_name(None, source, color)
}

fn try_colorize_for_name(
    name: Option<&str>,
    source: &str,
    color: bool,
) -> Result<String, ClassificationError> {
    if !color {
        return Ok(source.to_string());
    }

    let analysis_source = analysis_source_for(name, source);
    let classification = ValidatedClassification::from_ports(
        &analysis_source,
        &ProseParser::new(),
        &default_annotator(),
    )?;
    let tokens = classification.tokens();

    let mut out = String::with_capacity(source.len() + tokens.len() * 8);
    let mut prev = 0;
    for token in tokens {
        // Emit the gap (whitespace and anything between tokens) verbatim.
        if token.span.start > prev {
            out.push_str(source.get(prev..token.span.start).unwrap_or(""));
        }
        let text = token.span.slice(source);
        let analysis_text = token.span.slice(&analysis_source);
        let code = (analysis_text == text).then(|| sgr(token.class)).flatten();
        if let Some(code) = code {
            out.push_str("\x1b[");
            out.push_str(code);
            out.push('m');
            out.push_str(text);
            out.push_str("\x1b[0m");
        } else {
            out.push_str(text);
        }
        prev = token.span.end;
    }
    if prev < source.len() {
        out.push_str(source.get(prev..).unwrap_or(""));
    }
    Ok(out)
}

/// Decide whether to emit color, honoring `--no-color` and the `NO_COLOR`
/// convention (<https://no-color.org/>): color is on unless either is set.
#[must_use]
pub fn decide_color(no_color_flag: bool, no_color_env: bool) -> bool {
    !no_color_flag && !no_color_env
}

fn rainbow_colorful_mentions(input: &str) -> String {
    const SGR: [&str; 8] = ["31", "33", "32", "36", "34", "35", "91", "95"];
    const NEEDLE: &[u8] = b"colorful";
    let bytes = input.as_bytes();
    let mut out = String::with_capacity(input.len() + 64);
    let mut i = 0;
    let mut last_plain_byte: Option<u8> = None;

    while i < bytes.len() {
        // Preserve ANSI CSI sequences verbatim without treating 'm' as a word char.
        if bytes[i] == 0x1b && i + 1 < bytes.len() && bytes[i + 1] == b'[' {
            let start = i;
            i += 2;
            while i < bytes.len() && !(0x40..=0x7e).contains(&bytes[i]) {
                i += 1;
            }
            if i < bytes.len() {
                i += 1;
            }
            out.push_str(&input[start..i]);
            continue;
        }

        let prev_is_alnum = last_plain_byte.is_some_and(|b| b.is_ascii_alphanumeric());
        let after = i + NEEDLE.len();
        let next_is_alnum = after < bytes.len() && bytes[after].is_ascii_alphanumeric();

        if !prev_is_alnum
            && !next_is_alnum
            && after <= bytes.len()
            && bytes[i..after].eq_ignore_ascii_case(NEEDLE)
        {
            for (idx, ch) in input[i..after].chars().enumerate() {
                out.push_str("\x1b[");
                out.push_str(SGR[idx]);
                out.push('m');
                out.push(ch);
            }
            out.push_str("\x1b[0m");
            last_plain_byte = Some(bytes[after - 1]);
            i = after;
            continue;
        }

        let ch = input[i..].chars().next().expect("valid utf-8 boundary");
        out.push(ch);
        last_plain_byte = Some(bytes[i]);
        i += ch.len_utf8();
    }

    out
}

/// Print a command's `--help` text, syntax-colored by `colorful` itself when
/// stdout is an interactive terminal (or `CLICOLOR_FORCE` is active) and
/// `NO_COLOR` is unset.
pub(super) fn print_help(command: Command, no_color_flag: bool) -> io::Result<()> {
    let text = command.help_text();
    let force = std::env::var("CLICOLOR_FORCE").is_ok_and(|v| !v.is_empty() && v != "0");
    let use_color = (std::io::stdout().is_terminal() || force)
        && decide_color(no_color_flag, std::env::var_os("NO_COLOR").is_some());
    if use_color {
        let colored = try_colorize(&text, true).map_err(io::Error::other)?;
        print!("{}", rainbow_colorful_mentions(&colored));
    } else {
        print!("{text}");
    }
    Ok(())
}

/// Colorize prose to ANSI in the terminal (the default subcommand).
pub(super) fn run_color<I>(args: I) -> io::Result<()>
where
    I: IntoIterator<Item = String>,
{
    let parsed = match parse_input_args(Command::Color, args)? {
        ParseOutcome::Help { no_color } => return print_help(Command::Color, no_color),
        ParseOutcome::Run(parsed) => parsed,
    };

    let color = decide_color(
        parsed.has_flag("--no-color"),
        std::env::var_os("NO_COLOR").is_some(),
    );
    let input = match parsed.path.as_deref() {
        Some(path) => std::fs::read_to_string(path)?,
        None => {
            let mut buf = String::new();
            io::stdin().read_to_string(&mut buf)?;
            buf
        }
    };
    let mut stdout = io::stdout().lock();
    let output = try_colorize_for_name(parsed.path.as_deref(), &input, color)
        .map_err(classification_io_error)?;
    stdout.write_all(output.as_bytes())?;
    stdout.flush()
}

pub(super) fn classification_io_error(error: ClassificationError) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, error)
}
