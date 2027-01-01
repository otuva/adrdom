//! The text of a line, the one a terminal prints and the page shows, and what keeps hidden characters out of it.
use super::{Form, Line, INDENT};
use crate::approval::Side;

/// The text of the line, every character that would move the cursor,
/// clear the line or turn the text around written visibly (`visible`).
pub fn text(line: &Line) -> String {
    visible(&match line {
        Line::Record { depth, text } => format!("{}{}", INDENT.repeat(*depth), text),
        Line::Change { side, text } => format!("{}{} {}", INDENT, side.mark(), text),
        Line::Status {
            subject,
            status,
            mark,
        } => format!("{}[{}] {}", mark_of(*mark), status.name(), subject),
        Line::Word { word, entry } => {
            format!("{}[{}] {}", INDENT, word, entry.line(Form::Listed))
        }
        Line::Entry {
            depth,
            entry,
            mark,
            set,
            form,
            ..
        } => format!(
            "{}{}{}{}",
            INDENT.repeat(*depth),
            mark_of(*mark),
            entry.line(*form),
            set.as_ref().map(|s| format!(" {}", s)).unwrap_or_default()
        ),
        Line::Finding(f) => f.text(),
        Line::Stop { command, text } => format!("{}: {}", command, text),
        Line::Move(m) => m.text(),
        Line::Event(e) => e.text(),
    })
}

/// `s` with every control character but the tab, every bidirectional
/// control and every zero-width character written as `\u{..}`: text from
/// the records reaches the terminal and the page as the characters it
/// holds, never as a carriage return, an escape sequence or a reordering
/// that rewrites what is shown.
pub fn visible(s: &str) -> String {
    if !s.chars().any(is_hidden) {
        return s.to_string();
    }
    s.chars()
        .map(|c| {
            if is_hidden(c) {
                format!("\\u{{{:x}}}", c as u32)
            } else {
                c.to_string()
            }
        })
        .collect()
}

/// A character the terminal or the page would act on rather than show: a
/// control character but the tab, a bidirectional control, a zero-width
/// character. `visible` writes each as `\u{..}`; `moves::shell_word` quotes
/// a word holding one so the move still runs as printed.
pub fn is_hidden(c: char) -> bool {
    (c.is_control() && c != '\t')
        || matches!(c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2064}' | '\u{2066}'..='\u{2069}' | '\u{061C}' | '\u{FEFF}')
}

/// A reader's word with the letter of a `closes` word (`closes B`) left off.
pub(super) fn word_class(word: &str) -> &str {
    if word.starts_with("closes ") {
        "closes"
    } else {
        word
    }
}

/// Whether the plain listing of `show` marks a neighbour with this word:
/// `inconsistent`, `same`, or `closes` with its letter.
pub(crate) fn word_is_marked(word: &str) -> bool {
    matches!(word_class(word), "inconsistent" | "same" | "closes")
}

/// The mark a status line leads with: `+ ` or `- `, the marks of the change
/// lines under it; nothing for a thing approved as it stands, or changed in
/// part (its lines carry the marks).
pub(super) fn mark_of(mark: Option<Side>) -> &'static str {
    match mark {
        Some(Side::Added) => "+ ",
        Some(Side::Removed) => "- ",
        Some(Side::Both) | None => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // adr: a9e9e370-7768-4a79-b67b-7fe0926b5670
    //
    // A carriage return and an escape sequence in a record never reach the
    // terminal or the page as themselves: both show the text of the line,
    // which holds them written out.
    #[test]
    fn a_hidden_character_is_written_visibly_in_the_text_of_a_line() {
        let line = Line::Record {
            depth: 1,
            text: "A) ok\r\u{1b}[2K- A) other \u{202e}x\u{200b}y\tz".to_string(),
        };
        let t = text(&line);
        assert_eq!(
            t,
            "  A) ok\\u{d}\\u{1b}[2K- A) other \\u{202e}x\\u{200b}y\tz"
        );
    }
}
