//! A text as the tokens a compiler reads, so two texts can be proven to differ only in layout
//! or comments: whitespace kept only where it separates tokens (or where the language reads
//! line breaks or indentation), and strings, numbers and regexes kept exactly.

use crate::syntax::{Highlight, Paint, Syntax};

/// What whitespace a language reads, for the languages whose layout can be proven not to
/// matter. Any other language gets no proofs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Layout {
    /// Line breaks and indentation mean nothing (C, Rust, Java, JSON).
    Free,
    /// Line breaks can end statements (Go, JavaScript, Kotlin, Swift): they're kept, blank
    /// lines and indentation aren't.
    Lines,
    /// Indentation is syntax (Python): line breaks and each line's indentation are kept.
    Indent,
}

/// The layout rules of `lang` (a highlighter language name), when its layout can be proven
/// not to matter.
pub(crate) fn layout(lang: Option<&str>) -> Option<Layout> {
    Some(match lang? {
        "rust" | "rs" | "c" | "h" | "cpp" | "cc" | "cxx" | "hpp" | "csharp" | "cs" | "java" | "json" | "jsonc" | "json5" | "glsl" | "hlsl"
        | "wgsl" | "zig" | "proto" | "protobuf" | "dart" => Layout::Free,
        "go" | "javascript" | "js" | "mjs" | "cjs" | "jsx" | "typescript" | "ts" | "mts" | "cts" | "tsx" | "kotlin" | "kt" | "kts" | "swift"
        | "scala" => Layout::Lines,
        "python" | "py" | "pyi" => Layout::Indent,
        _ => return None,
    })
}

/// Whether a language is indentation-sensitive or otherwise reads leading whitespace, so a
/// block that moved and changed its indentation is not the same code.
pub(crate) fn reads_indentation(lang: Option<&str>) -> bool {
    matches!(
        lang,
        Some(
            "python" | "py" | "pyi" | "yaml" | "yml" | "makefile" | "mk" | "haskell" | "hs" | "lhs" | "coffee" | "nim" | "fsharp" | "fs" | "fsx"
                | "pug" | "jade" | "sass" | "stylus" | "styl" | "haml" | "elm" | "gdscript" | "gd" | "mojo" | "purs" | "markdown" | "md" | "mdx"
                | "rst" | "asciidoc" | "adoc"
        )
    )
}

/// Whether comments are dropped or kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Comments {
    Keep,
    Drop,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Class {
    Word,
    Punct,
    Verbatim,
}

/// Whether whitespace between tokens of these classes keeps them apart: `a b` isn't `ab`,
/// `- -` isn't `--`, but `a +` is `a+`.
fn separates(a: Class, b: Class) -> bool {
    !matches!((a, b), (Class::Word, Class::Punct) | (Class::Punct, Class::Word) | (Class::Verbatim, Class::Punct) | (Class::Punct, Class::Verbatim))
}

fn class(c: char) -> Class {
    if c.is_alphanumeric() || c == '_' || c == '$' || !c.is_ascii() { Class::Word } else { Class::Punct }
}

/// Whether the highlights are ones whose kinds can be read (a custom highlighter that paints
/// colours names no kinds, so nothing can be proven with it).
pub(crate) fn has_kinds(hl: &[Highlight]) -> bool {
    hl.iter().all(|(_, p)| matches!(p, Paint::Kind(_)))
}

fn verbatim(p: &Paint) -> Option<bool> {
    match p {
        Paint::Kind(Syntax::String | Syntax::Number | Syntax::Regex) => Some(false),
        Paint::Kind(Syntax::Comment) => Some(true),
        _ => None,
    }
}

/// `text`, lexed into `hl`, as the token stream `layout` reads, with comments kept or dropped.
/// Literal tokens come out wrapped in `\u{1}`…`\u{2}` so their text can't run into the code
/// around them.
pub(crate) fn units(text: &str, hl: &[Highlight], layout: Layout, comments: Comments) -> String {
    let mut out = String::with_capacity(text.len());
    let mut last: Option<Class> = None;
    let mut ws_start: Option<usize> = None;
    // Whitespace between two tokens, as the layout reads it.
    let flush = |out: &mut String, last: Option<Class>, ws: Option<&str>, next: Class| {
        let Some(ws) = ws else { return };
        match layout {
            Layout::Indent => {
                if let Some(i) = ws.rfind('\n') {
                    out.push('\n');
                    out.push_str(&ws[i + 1..]);
                    return;
                }
                if last.is_none() {
                    out.push_str(ws);
                    return;
                }
            }
            Layout::Lines if ws.contains('\n') => {
                if last.is_some() {
                    out.push('\n');
                }
                return;
            }
            _ => {}
        }
        if last.is_some_and(|l| separates(l, next)) {
            out.push(' ');
        }
    };
    // Indentation of the very first line counts where indentation is syntax.
    if layout == Layout::Indent && text.starts_with([' ', '\t']) {
        ws_start = Some(0);
    }
    let mut pos = 0;
    let code = |out: &mut String, last: &mut Option<Class>, ws_start: &mut Option<usize>, seg_start: usize, seg: &str| {
        for (i, c) in seg.char_indices() {
            let at = seg_start + i;
            if c.is_whitespace() {
                ws_start.get_or_insert(at);
                continue;
            }
            let k = class(c);
            let ws = ws_start.take().map(|s| &text[s..at]);
            flush(out, *last, ws, k);
            out.push(c);
            *last = Some(k);
        }
    };
    for (r, p) in hl {
        let Some(is_comment) = verbatim(p) else { continue };
        // Lexers fold the whitespace around a token into it; that whitespace is layout.
        let (mut a, mut b) = (r.start.min(text.len()), r.end.min(text.len()));
        while a < b && text[a..b].starts_with(char::is_whitespace) {
            a += text[a..].chars().next().map_or(1, char::len_utf8);
        }
        while b > a && text[a..b].ends_with(char::is_whitespace) {
            b -= text[..b].chars().next_back().map_or(1, char::len_utf8);
        }
        if a < pos || a >= b {
            continue;
        }
        code(&mut out, &mut last, &mut ws_start, pos, &text[pos..a]);
        if is_comment && comments == Comments::Drop {
            // A dropped comment reads as whitespace.
            ws_start.get_or_insert(a);
        } else {
            let ws = ws_start.take().map(|s| &text[s..a]);
            flush(&mut out, last, ws, Class::Verbatim);
            out.push('\u{1}');
            out.push_str(&text[a..b]);
            out.push('\u{2}');
            last = Some(Class::Verbatim);
        }
        pos = b;
    }
    code(&mut out, &mut last, &mut ws_start, pos, &text[pos..]);
    out
}

/// Comment text that changes what tools do with the code (lint and type-checker switches,
/// build tags, encoding and magic comments, bundler hints), so dropping or changing it is not
/// "comments only".
pub(crate) fn is_directive(comment: &str) -> bool {
    let c = comment.to_ascii_lowercase();
    let body = c.trim_start_matches(['/', '*', '#', '-', '!', ' ', '\t']);
    const STARTS: &[&str] = &["go:", "+build", "export ", "line ", "@ts-", "@flow", "@jsx", "#region", "-*-", "fmt:", "type:", "cython:"];
    const ANYWHERE: &[&str] = &[
        "eslint", "prettier-ignore", "noqa", "nolint", "pragma", "istanbul", "c8 ignore", "jshint", "tslint", "biome-ignore", "deno-lint",
        "swiftlint", "rubocop", "pylint", "mypy", "pyright", "flake8", "nosec", "clang-format", "clang-tidy", "frozen_string_literal",
        "coding:", "coding=", "encoding:", "@preserve", "@license", "webpack", "@vite-ignore", "sourcemappingurl", "@generated", "nocheck",
        "@refresh", "rustfmt", "lint:", "spell-checker", "cspell", "lint-ignore", "lint-disable", "noinspection", "resharper",
    ];
    c.starts_with("#!") || STARTS.iter().any(|s| body.starts_with(s)) || ANYWHERE.iter().any(|s| c.contains(s))
}

/// The comment texts `hl` marks in `text[range]`.
pub(crate) fn comments_in<'a>(text: &'a str, hl: &[Highlight], range: std::ops::Range<usize>) -> impl Iterator<Item = &'a str> {
    hl.iter()
        .filter(|(_, p)| matches!(p, Paint::Kind(Syntax::Comment)))
        .filter(move |(r, _)| r.start < range.end && r.end > range.start)
        .map(move |(r, _)| &text[r.start.min(text.len())..r.end.min(text.len())])
        .collect::<Vec<_>>()
        .into_iter()
}
