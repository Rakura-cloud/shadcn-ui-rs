//! Rust syntax colours for the code blocks. A small lexer: comments, strings, numbers, keywords,
//! macros, types and calls. shortcut: not a parser, so a rare edge (raw strings with quotes,
//! lifetimes) is coloured plainly. Upgrade to `rune-highlights` if it matters.

use rune::{Color, El, Span, TextStyle, col, color::hex, rich};
use shadcn_ui_rs::Theme;

const KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "else", "enum", "false", "fn", "for", "if", "impl", "in", "let", "loop",
    "match", "mod", "move", "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type", "use",
    "where", "while",
];

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Plain,
    Keyword,
    Str,
    Comment,
    Number,
    Macro,
    Type,
    Call,
}

fn palette(dark: bool, kind: Kind, fg: Color, muted: Color) -> Color {
    let pick = |light: &str, dark_: &str| hex(if dark { dark_ } else { light }).unwrap_or(fg);
    match kind {
        Kind::Plain => fg,
        Kind::Keyword => pick("#cf222e", "#ff7b72"),
        Kind::Str => pick("#0a3069", "#a5d6ff"),
        Kind::Comment => muted,
        Kind::Number => pick("#0550ae", "#79c0ff"),
        Kind::Macro | Kind::Call => pick("#8250df", "#d2a8ff"),
        Kind::Type => pick("#953800", "#ffa657"),
    }
}

fn lex(line: &str) -> Vec<(usize, usize, Kind)> {
    let b = line.as_bytes();
    let (mut out, mut i) = (Vec::new(), 0);
    while i < b.len() {
        let start = i;
        let kind = if b[i] == b'/' && b.get(i + 1) == Some(&b'/') {
            i = b.len();
            Kind::Comment
        } else if b[i] == b'"' {
            i += 1;
            while i < b.len() && b[i] != b'"' {
                i += if b[i] == b'\\' { 2 } else { 1 };
            }
            i = (i + 1).min(b.len());
            Kind::Str
        } else if b[i].is_ascii_digit() {
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'.' || b[i] == b'_') {
                i += 1;
            }
            Kind::Number
        } else if b[i].is_ascii_alphabetic() || b[i] == b'_' {
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            let word = &line[start..i];
            if KEYWORDS.contains(&word) {
                Kind::Keyword
            } else if b.get(i) == Some(&b'!') {
                Kind::Macro
            } else if word.as_bytes()[0].is_ascii_uppercase() {
                Kind::Type
            } else if b.get(i) == Some(&b'(') {
                Kind::Call
            } else {
                Kind::Plain
            }
        } else {
            i += line[i..].chars().next().map_or(1, char::len_utf8);
            Kind::Plain
        };
        out.push((start, i, kind));
    }
    out
}

/// A block of code, one non-wrapping line per row.
pub fn code(theme: &Theme, src: &str) -> El {
    let c = &theme.colors;
    let mut block = col().gap(0.0);
    for line in src.split('\n') {
        let spans: Vec<Span> = lex(line)
            .into_iter()
            .map(|(a, z, k)| Span::new(a, z).mono().color(palette(theme.dark, k, c.foreground, c.muted_foreground)))
            .collect();
        let row = if line.is_empty() { rune::text(" ") } else { rich(line, spans) };
        block = block.child(row.font(TextStyle::new(13.0, 400.0).lh(20.0)).color(c.foreground).single_line());
    }
    block
}
