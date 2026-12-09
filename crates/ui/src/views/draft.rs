//! A draft inked as markdown while it is typed, as the composer's field draws it, in the
//! transcript's own weights and code face (`chat`). A reader for what is half typed, not a parser:
//! a `**` with nothing after it yet stays two characters until its pair arrives. Every mark is a
//! span or a line fill over the field, never a change to the text, so what is sent is what was
//! typed. Pills in the field (a ref an app draws as one) are left alone.

use std::ops::Range;

use rune::{El, LineFill, Span, TextEdit};
use rune_kit::syntax::{SyntaxTheme, highlight};

use crate::color::Colors as C;
use crate::kit::kit;
use crate::text as ty;
use crate::views::chat::{CODE_PAD, CODE_SCALE, HEADING, STRONG, link_underline};

/// The commands a draft knows: every name and alias, which count at the start of the message,
/// and the skills, which count anywhere.
#[derive(Clone, Copy, Default)]
pub(crate) struct Names<'a> {
    pub all: &'a [String],
    pub skills: &'a [String],
}

/// What a run of the draft is drawn as (`DraftInk`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ink {
    Text,
    /// The characters that make it markdown: the hashes, stars, ticks, brackets.
    Marker,
    Strong,
    Emphasis,
    Code,
    /// A line inside a fenced block.
    Fence,
    /// The fence itself, opening or closing, with the language it names.
    FenceMarker,
    Heading,
    Quote,
    Link,
    /// A finished command: any the session knows at the start of the message, a skill anywhere.
    Command,
}

type Runs = Vec<(Range<usize>, Ink)>;

fn push(out: &mut Runs, r: Range<usize>, ink: Ink) {
    if r.is_empty() {
        return;
    }
    if let Some(last) = out.last_mut()
        && last.1 == ink
        && last.0.end == r.start
    {
        last.0.end = r.end;
        return;
    }
    out.push((r, ink));
}

fn word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn before(t: &str, at: usize) -> Option<char> {
    t[..at].chars().next_back()
}

fn after(t: &str, at: usize) -> Option<char> {
    t.get(at..).and_then(|s| s.chars().next())
}

/// The length of a `/name` at the start of `s`.
fn command_len(s: &str) -> Option<usize> {
    let rest = s.strip_prefix('/')?;
    if !rest.starts_with(|c: char| c.is_ascii_alphanumeric()) {
        return None;
    }
    Some(1 + rest.find(|c: char| !(word(c) || matches!(c, ':' | '-'))).unwrap_or(rest.len()))
}

/// A name is marked once it is finished: one the session knows, followed by whitespace, or by a
/// line break when `more` says one follows.
fn finished(t: &str, name: &str, at: usize, knows: impl Fn(&str) -> bool, more: bool) -> bool {
    knows(&name[1..]) && after(t, at + name.len()).map_or(more, char::is_whitespace)
}

/// Where a run of `n` backticks closes, if it does.
fn tick_close(t: &str, from: usize, n: usize) -> Option<usize> {
    let b = t.as_bytes();
    let mut i = from;
    while i < b.len() {
        if b[i] != b'`' {
            i += 1;
            continue;
        }
        let m = b[i..].iter().take_while(|&&c| c == b'`').count();
        if m == n {
            return Some(i);
        }
        i += m;
    }
    None
}

/// A `_` between two word characters is a name, not emphasis.
fn opens(t: &str, at: usize, mark: &str) -> bool {
    if mark.starts_with('_') && before(t, at).is_some_and(word) {
        return false;
    }
    !after(t, at + mark.len()).unwrap_or(' ').is_whitespace()
}

/// Where a mark opened before `from` closes, where an `_` inside a word, like the one in
/// `ses_`, closes nothing.
fn closes(t: &str, from: usize, mark: &str) -> Option<usize> {
    let mut at = t[from..].find(mark).map(|i| i + from)?;
    if mark.starts_with('_') {
        while after(t, at + mark.len()).is_some_and(word) {
            at = t[at + 1..].find(mark).map(|i| i + at + 1)?;
        }
    }
    Some(at)
}

/// A bare address at the start of `s`, without the punctuation that ends a sentence after it.
fn url_len(s: &str) -> Option<usize> {
    let head = ["https://", "http://", "www."].into_iter().find(|h| s.starts_with(h))?.len();
    let mut end = s.find(|c: char| c.is_whitespace() || c == '<' || c == '>').unwrap_or(s.len());
    while end > head && s[..end].ends_with(['.', ',', ';', ':', '!', '?', ')', ']']) {
        end -= 1;
    }
    (end > head).then_some(end)
}

/// One line's words, at `off` in the draft, in `base` ink where nothing marks them.
fn inline(t: &str, off: usize, base: Ink, out: &mut Runs, known: Names, more: bool) {
    let b = t.as_bytes();
    let (mut plain, mut i) = (0, 0);
    let upto = |out: &mut Runs, plain: usize, end: usize| push(out, off + plain..off + end, base);
    while i < b.len() {
        match b[i] {
            b'`' => {
                let n = b[i..].iter().take_while(|&&c| c == b'`').count();
                if let Some(close) = tick_close(t, i + n, n) {
                    upto(out, plain, i);
                    push(out, off + i..off + i + n, Ink::Marker);
                    push(out, off + i + n..off + close, Ink::Code);
                    push(out, off + close..off + close + n, Ink::Marker);
                    i = close + n;
                    plain = i;
                    continue;
                }
                i += n;
                continue;
            }
            ch @ (b'*' | b'_') => {
                let len = if b.get(i + 1) == Some(&ch) { 2 } else { 1 };
                let mark = &t[i..i + len];
                let close = if opens(t, i, mark) { closes(t, i + len, mark) } else { None };
                if let Some(close) = close.filter(|&c| c > i + len) {
                    upto(out, plain, i);
                    push(out, off + i..off + i + len, Ink::Marker);
                    push(out, off + i + len..off + close, if len == 2 { Ink::Strong } else { Ink::Emphasis });
                    push(out, off + close..off + close + len, Ink::Marker);
                    i = close + len;
                    plain = i;
                    continue;
                }
                i += len;
                continue;
            }
            b'[' => {
                let shut = t[i + 1..].find(']').map(|s| s + i + 1);
                let target = shut.filter(|&s| b.get(s + 1) == Some(&b'(')).and_then(|s| t[s + 2..].find(')').map(|e| e + s + 2));
                if let (Some(shut), Some(target)) = (shut, target) {
                    upto(out, plain, i);
                    push(out, off + i..off + i + 1, Ink::Marker);
                    push(out, off + i + 1..off + shut, Ink::Link);
                    push(out, off + shut..off + target + 1, Ink::Marker);
                    i = target + 1;
                    plain = i;
                    continue;
                }
            }
            b'/' if before(t, i).is_none_or(char::is_whitespace) => {
                if let Some(n) = command_len(&t[i..])
                    && finished(t, &t[i..i + n], i, |name| known.skills.iter().any(|k| k == name), more)
                {
                    upto(out, plain, i);
                    push(out, off + i..off + i + n, Ink::Command);
                    i += n;
                    plain = i;
                    continue;
                }
            }
            b'h' | b'w' if before(t, i).is_none_or(|c| c.is_whitespace() || c == '(') => {
                if let Some(n) = url_len(&t[i..]) {
                    upto(out, plain, i);
                    push(out, off + i..off + i + n, Ink::Link);
                    i += n;
                    plain = i;
                    continue;
                }
            }
            _ => {}
        }
        i += 1;
    }
    upto(out, plain, b.len());
}

fn indent(t: &str) -> usize {
    t.len() - t.trim_start().len()
}

/// A fence's mark (three or more backticks or tildes) when the line opens with one.
fn fence_mark(t: &str) -> Option<&str> {
    let s = t.trim_start();
    let ch = s.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let n = s.len() - s.trim_start_matches(ch).len();
    (n >= 3).then(|| &s[..n])
}

fn rule(t: &str) -> bool {
    let s = t.trim();
    s.len() >= 3 && s.starts_with(['-', '*', '_']) && s.chars().all(|c| s.starts_with(c))
}

/// The length of a heading's hashes, when they open the line.
fn heading(t: &str) -> Option<usize> {
    let n = t.len() - t.trim_start_matches('#').len();
    ((1..=6).contains(&n) && after(t, n).is_some_and(char::is_whitespace)).then_some(n)
}

/// The length of a quote's opening: any indent, its `>`s and one space.
fn quote(t: &str) -> Option<usize> {
    let at = indent(t);
    let n = t[at..].len() - t[at..].trim_start_matches('>').len();
    if n == 0 {
        return None;
    }
    let end = at + n;
    Some(end + after(t, end).filter(|c| c.is_whitespace()).map_or(0, char::len_utf8))
}

/// The length of a list item's opening: a bullet, a number or a letter or a numeral, then space.
fn bullet(t: &str) -> Option<usize> {
    let at = indent(t);
    let s = &t[at..];
    let head = if s.starts_with(['-', '*', '+']) {
        1
    } else {
        let digits = s.len() - s.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        let letters = s.len() - s.trim_start_matches(|c: char| c.is_ascii_alphabetic()).len();
        let numeral = |set: &str| s[..letters].chars().all(|c| set.contains(c));
        let n = if digits > 0 { digits } else if letters == 1 || (letters > 0 && (numeral("ivxlcdm") || numeral("IVXLCDM"))) { letters } else { return None };
        if !s[n..].starts_with(['.', ')']) {
            return None;
        }
        n + 1
    };
    let gap = s[head..].len() - s[head..].trim_start().len();
    (gap > 0).then_some(at + head + gap)
}

/// One line, at `off`: a fence it is inside, a hash that opens it or the slash that makes the
/// message a command is decided at its start.
fn line(t: &str, off: usize, first: bool, out: &mut Runs, known: Names, more: bool) {
    if rule(t) {
        return push(out, off..off + t.len(), Ink::Marker);
    }
    let (opening, base) = if let Some(n) = heading(t) {
        (n, Ink::Heading)
    } else if let Some(n) = quote(t) {
        (n, Ink::Quote)
    } else if let Some(n) = bullet(t) {
        (n, Ink::Text)
    } else {
        // Any command at the start of the message, which is where the menu offers all of them.
        if first
            && let Some(n) = command_len(t)
            && finished(t, &t[..n], 0, |name| known.all.iter().any(|k| k == name), more)
        {
            push(out, off..off + n, Ink::Command);
            return inline(&t[n..], off + n, Ink::Text, out, known, more);
        }
        return inline(t, off, Ink::Text, out, known, more);
    };
    push(out, off..off + opening, Ink::Marker);
    inline(&t[opening..], off + opening, base, out, known, more);
}

/// A fenced block: its lines, its code, and the language its fence names.
struct Block {
    lines: Range<usize>,
    code: Range<usize>,
    lang: String,
}

/// The draft cut into inked runs that cover it exactly, and its fenced blocks.
fn read(text: &str, known: Names) -> (Runs, Vec<Block>) {
    let mut out = Runs::new();
    let mut blocks = Vec::new();
    // The fence that is open: its mark, where its block starts, where its code starts, its language.
    let mut open: Option<(&str, usize, usize, String)> = None;
    let count = text.split('\n').count();
    let mut off = 0;
    for (i, one) in text.split('\n').enumerate() {
        let more = i + 1 < count;
        let end = off + one.len();
        let mark = fence_mark(one);
        let ink = if let Some(fence) = open.as_ref().map(|o| o.0) {
            let shut = mark.is_some() && one.trim().starts_with(fence);
            if (shut || !more)
                && let Some((_, from, body, lang)) = open.take()
            {
                // Shut, the code ends at the break before the closing fence; open, at the end.
                let to = if shut { (off - 1).max(body) } else { end };
                blocks.push(Block { lines: from..end, code: body..to, lang });
            }
            if shut { Ink::FenceMarker } else { Ink::Fence }
        } else if let Some(m) = mark {
            let lang = one.trim_start()[m.len()..].split_whitespace().next().unwrap_or_default().to_owned();
            if more {
                open = Some((m, off, end + 1, lang));
            } else {
                blocks.push(Block { lines: off..end, code: end..end, lang });
            }
            Ink::FenceMarker
        } else {
            line(one, off, i == 0, &mut out, known, more);
            Ink::Text
        };
        if ink != Ink::Text {
            push(&mut out, off..end, ink);
        }
        // The break after a closing fence is the block's, so its ground ends where the fence does.
        if more {
            push(&mut out, end..end + 1, ink);
        }
        off = end + 1;
    }
    (out, blocks)
}

/// The command a draft opens with, once it is finished: the word the composer's field sweeps.
pub(crate) fn opening(text: &str, known: Names) -> Option<String> {
    let (runs, _) = read(text, known);
    runs.first().filter(|(r, ink)| r.start == 0 && *ink == Ink::Command).map(|(r, _)| text[r.clone()].to_owned())
}

/// The field, inked as its draft reads: markers recede, words stay, code is set in the code face
/// a step up from the field's ground, and a fenced block is a card coloured as its language. The
/// field sits on the surface, so the step up is the hover ground, where the transcript's code,
/// on the page, takes the surface.
pub(crate) fn ink(field: El, edit: &TextEdit, known: Names, c: &C) -> El {
    let text = &edit.text;
    let (runs, blocks) = read(text, known);
    let pills: Vec<Range<usize>> = edit.pills().map(|(r, _)| r).collect();
    let mut spans: Vec<Span> = runs
        .into_iter()
        .filter(|(r, _)| !pills.iter().any(|p| p.start < r.end && r.start < p.end))
        .filter_map(|(r, ink)| {
            let s = Span::new(r.start, r.end);
            Some(match ink {
                Ink::Text => return None,
                Ink::Marker => s.color(c.text_faint),
                Ink::Strong => s.weight(STRONG),
                Ink::Heading => s.weight(HEADING),
                Ink::Emphasis => s.italic(),
                Ink::Code => s.mono().size(ty::body().size * CODE_SCALE).bg(c.hover, CODE_PAD),
                Ink::Fence => s.mono().size(ty::mono().size),
                Ink::FenceMarker => s.mono().size(ty::mono().size).color(c.text_faint),
                Ink::Quote => s.color(c.text_muted),
                Ink::Link => s.underline(link_underline(c)),
                Ink::Command => s.color(c.caret),
            })
        })
        .collect();
    let syntax = (!blocks.is_empty()).then(|| SyntaxTheme::from_kit(&kit(c)));
    let mut fills = Vec::new();
    for b in &blocks {
        fills.push(LineFill::new(b.lines.start, b.lines.end).bg(c.hover));
        if let Some(theme) = &syntax
            && !b.code.is_empty()
        {
            let lang = (!b.lang.is_empty()).then_some(b.lang.as_str());
            spans.extend(theme.spans(&highlight(lang, &text[b.code.clone()]), b.code.start));
        }
    }
    field.decorations(spans).line_fills(fills)
}

#[cfg(test)]
mod tests {
    use super::*;

    thread_local! {
        static ALL: Vec<String> = vec!["review".into(), "tidy".into()];
        static SKILLS: Vec<String> = vec!["tidy".into()];
    }

    fn with<T>(f: impl FnOnce(Names) -> T) -> T {
        ALL.with(|all| SKILLS.with(|skills| f(Names { all, skills })))
    }

    /// The runs as (text, ink), for reading a case at a glance.
    fn runs(text: &str) -> Vec<(&str, Ink)> {
        let (r, _) = with(|k| read(text, k));
        let joined: String = r.iter().map(|(r, _)| &text[r.clone()]).collect();
        assert_eq!(joined, text, "the runs cover the draft exactly");
        r.into_iter().map(|(r, i)| (&text[r], i)).collect()
    }

    use Ink::*;

    #[test]
    fn plain_words_are_one_run() {
        assert_eq!(runs("just words"), vec![("just words", Text)]);
        assert_eq!(runs(""), vec![]);
    }

    #[test]
    fn inline_marks() {
        assert_eq!(runs("a **b** c"), vec![("a ", Text), ("**", Marker), ("b", Strong), ("**", Marker), (" c", Text)]);
        assert_eq!(runs("*x*"), vec![("*", Marker), ("x", Emphasis), ("*", Marker)]);
        assert_eq!(runs("run `ls -la` now"), vec![("run ", Text), ("`", Marker), ("ls -la", Code), ("`", Marker), (" now", Text)]);
        assert_eq!(runs("[docs](https://x.dev)"), vec![("[", Marker), ("docs", Link), ("](https://x.dev)", Marker)]);
    }

    #[test]
    fn half_typed_marks_stay_characters() {
        assert_eq!(runs("a **b"), vec![("a **b", Text)]);
        assert_eq!(runs("`open"), vec![("`open", Text)]);
        assert_eq!(runs("** b**"), vec![("** b**", Text)]);
    }

    #[test]
    fn underscores_inside_words_are_names() {
        assert_eq!(runs("see ses_abc and snake_case_name"), vec![("see ses_abc and snake_case_name", Text)]);
        assert_eq!(runs("_it_"), vec![("_", Marker), ("it", Emphasis), ("_", Marker)]);
    }

    #[test]
    fn line_openings() {
        assert_eq!(runs("## Plan"), vec![("##", Marker), (" Plan", Heading)]);
        assert_eq!(runs("> said"), vec![("> ", Marker), ("said", Quote)]);
        assert_eq!(runs("- one\n2. two"), vec![("- ", Marker), ("one\n", Text), ("2. ", Marker), ("two", Text)]);
        assert_eq!(runs("iv) four"), vec![("iv) ", Marker), ("four", Text)]);
        assert_eq!(runs("---"), vec![("---", Marker)]);
        assert_eq!(runs("#tag"), vec![("#tag", Text)]);
    }

    #[test]
    fn addresses() {
        assert_eq!(runs("see https://x.dev/a."), vec![("see ", Text), ("https://x.dev/a", Link), (".", Text)]);
        assert_eq!(runs("(www.x.dev)"), vec![("(", Text), ("www.x.dev", Link), (")", Text)]);
        assert_eq!(runs("thttp://x"), vec![("thttp://x", Text)]);
    }

    #[test]
    fn commands_once_finished() {
        assert_eq!(runs("/review now"), vec![("/review", Command), (" now", Text)]);
        assert_eq!(runs("/review"), vec![("/review", Text)]);
        assert_eq!(runs("/revi"), vec![("/revi", Text)]);
        assert_eq!(runs("/review\nmore"), vec![("/review", Command), ("\nmore", Text)]);
        // Past the first word, only a skill means anything.
        assert_eq!(runs("then /tidy it and /review it"), vec![("then ", Text), ("/tidy", Command), (" it and /review it", Text)]);
    }

    #[test]
    fn the_opening_command() {
        assert_eq!(with(|k| opening("/review now", k)).as_deref(), Some("/review"));
        assert_eq!(with(|k| opening("/review", k)), None);
        assert_eq!(with(|k| opening("/reviewer x", k)), None);
        assert_eq!(with(|k| opening("say /tidy x", k)), None);
    }

    #[test]
    fn fences() {
        let t = "look:\n```rust\nlet x = 1;\n```\nafter";
        assert_eq!(runs(t), vec![("look:\n", Text), ("```rust\n", FenceMarker), ("let x = 1;\n", Fence), ("```\n", FenceMarker), ("after", Text)]);
        let (_, blocks) = with(|k| read(t, k));
        assert_eq!(blocks.len(), 1);
        assert_eq!(&t[blocks[0].code.clone()], "let x = 1;");
        assert_eq!(&t[blocks[0].lines.clone()], "```rust\nlet x = 1;\n```");
        assert_eq!(blocks[0].lang, "rust");
        // No markdown inside one.
        assert_eq!(runs("```\n**x**"), vec![("```\n", FenceMarker), ("**x**", Fence)]);
        // Still open at the end: the block runs to it.
        let (_, open) = with(|k| read("```py\nprint(1)", k));
        assert_eq!(open[0].code, 6..14);
    }
}
