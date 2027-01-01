//! The one printer: every line a command prints is a `Line`, and a line has
//! one text (`text`), which the terminal prints and the page shows (per "Does
//! the ui render what the commands print?", a9e9e370 A). A command that
//! writes nothing prints what it read, with the findings and the moves (per
//! "What does show print of the records?", 0b065754 A); a command that writes
//! prints one event per row or file it wrote, or the finding that stopped it
//! (per "What does a writing command print?", 8846f6d1 A).
mod kinds;
mod rendering;
mod style;

pub use crate::entry::Form;
pub use kinds::{Event, Status};
pub(crate) use rendering::word_is_marked;
pub use rendering::{is_hidden, text, visible};
pub use style::{groups, present, render, render_lines, Group, Style};

use crate::approval::Side;
use crate::moves::Move;
use crate::rules::{Command, Finding};
use std::io::Write;
use style::{render_stream, stderr_style, stdout_style, LAST_STDERR, LAST_STDOUT};

/// One line a command prints.
#[derive(Debug, Clone)]
pub enum Line {
    /// Text the command read from the records, at a depth under what holds
    /// it (a decision's heading at 1, its picked option at 2).
    Record {
        depth: usize,
        text: String,
    },
    /// A line of a part of a file beyond its latest approval: the side of the
    /// change it is on and the line as the file holds it, printed with the
    /// marks of a diff (per "Does show print what changed in a file since its
    /// latest approval?", a99d89df A).
    Change {
        side: Side,
        text: String,
    },
    /// A thing in the records and its status; `mark` is the side of a
    /// change beyond its latest approval the thing is on as a whole: a thing
    /// new since that approval (`Added`) or struck from it (`Removed`), the
    /// marks of a diff (per "Does show print what changed in a file since its
    /// latest approval?", a99d89df A).
    Status {
        subject: String,
        status: Status,
        mark: Option<Side>,
    },
    /// The reader's word on a neighbour of a question, one line under the
    /// question (per "What does show print of the word a reader gave on a
    /// question?", 4e2c1edd A). A view: no move stands on it. The reader's
    /// words are not statuses (a closed list), so the line is no `Status`.
    Word {
        word: String,
        entry: crate::entry::Entry,
    },
    /// A thing in the records in the one form every command prints it in
    /// (per "What does the tool print of a thing in the records it names?",
    /// d9e7a3fc A): `<id> "<name>" <file>: <tail>`, on a terminal the tail on
    /// a line of its own under it. `mark` is the side of a change beyond its
    /// latest approval the thing is on as a whole, as on a `Status`.
    Entry {
        depth: usize,
        entry: crate::entry::Entry,
        mark: Option<Side>,
        /// The answer set a reference to the thing carries (`=A`, `=A|B`,
        /// `=*`), written after the entry's head on its line.
        set: Option<String>,
        /// A node of a tree (`show --tree`): the entries at a greater depth
        /// that follow it hang under it. A terminal draws the branches, a
        /// pipe keeps the indent of `depth`, the page nests the entries.
        tree: bool,
        /// How much of the thing the line prints: the identifier in full or
        /// its opening, with its file or without.
        form: Form,
    },
    /// A rule one thing in the records breaks: found and the move.
    Finding(Finding),
    /// What stopped a command on its own input, files, environment or gate:
    /// `<command>: <what>; <move>`.
    Stop {
        command: Command,
        text: String,
    },
    Move(Move),
    Event(Event),
}

const INDENT: &str = "  ";

impl Line {
    /// `entry` at `depth` in a listing, on no side of a change.
    pub fn entry(depth: usize, entry: crate::entry::Entry) -> Line {
        Line::Entry {
            depth,
            entry,
            mark: None,
            set: None,
            tree: false,
            form: Form::Listed,
        }
    }

    /// `entry` asked for whole: the line that heads its text.
    pub fn whole(entry: crate::entry::Entry) -> Line {
        Line::Entry {
            depth: 0,
            entry,
            mark: None,
            set: None,
            tree: false,
            form: Form::Whole,
        }
    }

    /// `entry` as a node of a tree at `depth`.
    pub fn node(depth: usize, entry: crate::entry::Entry) -> Line {
        Line::Entry {
            depth,
            entry,
            mark: None,
            set: None,
            tree: true,
            form: Form::Listed,
        }
    }

    /// The entry of an entry line.
    #[cfg(test)]
    pub(crate) fn entry_of(self) -> crate::entry::Entry {
        match self {
            Line::Entry { entry, .. } => entry,
            other => panic!("no entry: {:?}", other),
        }
    }

    /// This line with `set` as the answer set its entry carries; any other
    /// line is returned as it is.
    pub fn with_set(self, set: String) -> Line {
        match self {
            Line::Entry {
                depth,
                entry,
                mark,
                tree,
                form,
                ..
            } => Line::Entry {
                depth,
                entry,
                mark,
                set: Some(set),
                tree,
                form,
            },
            other => other,
        }
    }
}

/// A report as lines: the builds of what is answered first, as the moves
/// are taken (what is answered is built before anything new is written),
/// then each finding, then the other moves.
pub fn report(r: &crate::moves::Report) -> Vec<Line> {
    let is_build = |m: &&Move| matches!(m.kind, crate::moves::MoveKind::Build { .. });
    r.moves
        .iter()
        .filter(is_build)
        .cloned()
        .map(Line::Move)
        .chain(r.stops.iter().cloned())
        .chain(r.findings.iter().cloned().map(Line::Finding))
        .chain(
            r.moves
                .iter()
                .filter(|m| !is_build(m))
                .cloned()
                .map(Line::Move),
        )
        .collect()
}

/// What stopped the command `cmd`, whole: the command's own name leads the
/// line once, whether or not `text` already starts with it.
pub fn refusal(cmd: Command, text: &str) -> Line {
    let prefix = format!("{}: ", cmd);
    let text = text.strip_prefix(&prefix).unwrap_or(text);
    Line::Stop {
        command: cmd,
        text: text.to_string(),
    }
}

/// What stopped the command `cmd`, one line per line of `stop`, the
/// command's name leading each once: what the terminal prints on standard
/// error and the page shows in its banner, the same lines (per "Does the ui
/// show what the terminal prints?", 7857d633 A).
pub fn stop(cmd: Command, stop: &str) -> Vec<Line> {
    stop.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| refusal(cmd, l))
        .collect()
}

/// The exit code of a command whose reader went away, as a shell reports a
/// process ended by a closed pipe (128 + 13).
const READER_GONE: i32 = 141;

/// Prints `lines` to standard output, one terminal line each, dressed as a
/// terminal gets them (`stdout_style`). The reader
/// gone (`adr show | head`) is no fault of the tool: the process ends
/// without a word, with `READER_GONE`, so a pipeline that watches exit codes
/// never reads it as a pass.
///
/// Any other write error leaves the output incomplete: the command says so
/// on standard error, once, and ends with 1, so a run whose lines did not
/// all reach their reader never passes.
pub fn print(lines: &[Line]) {
    let mut out = std::io::stdout().lock();
    for l in render_stream(lines, stdout_style(), &LAST_STDOUT) {
        if let Err(e) = writeln!(out, "{}", l) {
            unwritable(e);
        }
    }
    if let Err(e) = out.flush() {
        unwritable(e);
    }
}

/// Ends the process on a failed write to standard output.
fn unwritable(e: std::io::Error) -> ! {
    if e.kind() == std::io::ErrorKind::BrokenPipe {
        std::process::exit(READER_GONE);
    }
    // The command as it was run, by whoever runs it: the move runs as
    // printed once standard output can be written.
    let args: Vec<String> = std::env::args().skip(1).collect();
    let owner = args
        .first()
        .is_some_and(|a| crate::commands::OWNER_COMMANDS.contains(&a.as_str()));
    let mut words = Vec::<&str>::new();
    words.extend(args.iter().map(String::as_str));
    let actor = if owner {
        crate::msg::Actor::Owner
    } else {
        crate::msg::Actor::Agent
    };
    let _ = writeln!(
        std::io::stderr().lock(),
        "{}",
        crate::msg::stdout_write_failed(&e, actor, crate::moves::command(&words))
    );
    std::process::exit(1);
}

/// Prints `lines` to standard error: the findings that stopped a command,
/// dressed on a terminal as standard output is (`stderr_style`).
pub fn eprint(lines: &[Line]) {
    let mut err = std::io::stderr().lock();
    for l in render_stream(lines, stderr_style(), &LAST_STDERR) {
        let _ = writeln!(err, "{}", l);
    }
}

/// `lines` as the listing of the file `rel`, whose first line names the
/// file: every listed entry of that file leaves its file out. The one place
/// that says so: each function that builds the listing of a file returns its
/// lines through this, and none marks an entry itself.
pub fn listing(rel: &str, lines: Vec<Line>) -> Vec<Line> {
    lines
        .into_iter()
        .map(|mut l| {
            if let Line::Entry { entry, form, .. } = &mut l {
                if *form == Form::Listed && entry.file == rel {
                    *form = Form::InFile;
                }
            }
            l
        })
        .collect()
}

/// Prints the events a writing command wrote, one line each (per "What
/// does a command that writes print?", 069a6b4a A): nothing when it wrote
/// nothing.
pub fn print_events(events: &[Event]) {
    let lines: Vec<Line> = events.iter().cloned().map(Line::Event).collect();
    print(&lines);
}

/// Prints to standard error what stopped the command `cmd`: `out::stop` of
/// the refusal text, so every line of a refusal of several lines leads with
/// the command's name once.
pub fn eprint_stop(cmd: Command, text: &str) {
    eprint(&stop(cmd, text));
}
