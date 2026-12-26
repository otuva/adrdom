//! How a listing is presented and dressed: the order and dedupe of its lines, colour, groups and shape.
use super::rendering::{mark_of, text, word_class};
use super::{Line, Status, INDENT};
use crate::approval::Side;
use crate::status::{FileStatus, QuestionStatus, TermStatus};

/// The lines as every output shows them, the terminal's standard output and
/// standard error and the page alike: each run of findings in the one order
/// of `rules::finding_order`, and a finding or stop whose text an earlier
/// line of the call already has left out.
pub fn present(lines: &[Line]) -> Vec<&Line> {
    let mut shown: Vec<&Line> = Vec::with_capacity(lines.len());
    let mut i = 0;
    while i < lines.len() {
        if matches!(lines[i], Line::Finding(_)) {
            let mut run: Vec<&Line> = lines[i..]
                .iter()
                .take_while(|l| matches!(l, Line::Finding(_)))
                .collect();
            i += run.len();
            run.sort_by(|a, b| match (a, b) {
                (Line::Finding(x), Line::Finding(y)) => crate::rules::finding_order(x, y),
                _ => std::cmp::Ordering::Equal,
            });
            shown.extend(run);
        } else {
            shown.push(&lines[i]);
            i += 1;
        }
    }
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    shown.retain(|l| !matches!(l, Line::Finding(_) | Line::Stop { .. }) || seen.insert(text(l)));
    shown
}

/// How a terminal listing is dressed: `colour` paints each kind of line (per
/// "Does the tool colour what it prints to a terminal?", b80e29dc A) and
/// `shape` groups the lines, a blank line between groups and a header per
/// group (per "What does the tool add to the shape of what it prints to a
/// terminal?", f3c9e736 A). Both off is the piped output: one plain line per
/// item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Style {
    pub colour: bool,
    pub shape: bool,
}

impl Style {
    pub const PLAIN: Style = Style {
        colour: false,
        shape: false,
    };
}

/// Whether `NO_COLOR` (set and not empty) or `TERM=dumb` forbids colour.
fn colour_forbidden() -> bool {
    std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty())
        || std::env::var("TERM").is_ok_and(|t| t == "dumb")
}

/// The style of a stream: shaped when it is a terminal, coloured when it is
/// a terminal and colour is not forbidden.
fn style_for(is_terminal: bool) -> Style {
    Style {
        colour: is_terminal && !colour_forbidden(),
        shape: is_terminal,
    }
}

/// The style of standard output, decided once per process.
pub(super) fn stdout_style() -> Style {
    use std::io::IsTerminal;
    static STYLE: std::sync::OnceLock<Style> = std::sync::OnceLock::new();
    *STYLE.get_or_init(|| style_for(std::io::stdout().is_terminal()))
}

/// The style of standard error: dressed as standard output is (a refusal is
/// a group of findings like any other, so on a terminal it opens with the
/// findings header).
pub(super) fn stderr_style() -> Style {
    use std::io::IsTerminal;
    static STYLE: std::sync::OnceLock<Style> = std::sync::OnceLock::new();
    *STYLE.get_or_init(|| style_for(std::io::stderr().is_terminal()))
}

/// The groups of a listing: a maximal run of one kind of line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    Questions,
    Findings,
    Moves,
    Events,
}

impl Group {
    fn of(line: &Line) -> Group {
        match line {
            Line::Record { .. } | Line::Status { .. } | Line::Word { .. } | Line::Entry { .. } => {
                Group::Questions
            }
            Line::Finding(_) | Line::Stop { .. } => Group::Findings,
            Line::Move(_) => Group::Moves,
            Line::Event(_) => Group::Events,
        }
    }

    /// The class of a group's element on the page.
    pub fn class(self) -> &'static str {
        match self {
            Group::Questions => "questions",
            Group::Findings => "findings",
            Group::Moves => "moves",
            Group::Events => "events",
        }
    }

    /// The header word of a group; the questions group is headed by the
    /// topic or file line it opens with, and events get none.
    pub fn header(self) -> Option<String> {
        match self {
            Group::Findings => Some(crate::msg::group_findings()),
            Group::Moves => Some(crate::msg::group_moves()),
            Group::Questions | Group::Events => None,
        }
    }
}

/// `lines` in maximal runs of one group, in order.
pub fn groups<'a>(lines: &[&'a Line]) -> Vec<(Group, Vec<&'a Line>)> {
    let mut out: Vec<(Group, Vec<&'a Line>)> = Vec::new();
    for l in lines {
        let g = Group::of(l);
        match out.last_mut() {
            Some((last, run)) if *last == g => run.push(l),
            _ => out.push((g, vec![l])),
        }
    }
    out
}

const RESET: &str = "\u{1b}[0m";
const BOLD: &str = "1";
const DIM: &str = "2";
const RED: &str = "31";
const GREEN: &str = "32";
const YELLOW: &str = "33";

fn sgr(code: &str, s: &str) -> String {
    format!("\u{1b}[{}m{}{}", code, s, RESET)
}

/// The colour of a status name: settled green, refused or removed red, open
/// or changed yellow, gone dim, the rest default.
fn status_colour(status: &Status) -> Option<&'static str> {
    match status {
        Status::Question { status, .. } => match status {
            QuestionStatus::Answered => Some(GREEN),
            QuestionStatus::Refused => Some(RED),
            QuestionStatus::Asked | QuestionStatus::ChangedSinceAsked => Some(YELLOW),
            QuestionStatus::Superseded | QuestionStatus::Withdrawn | QuestionStatus::Dropped => {
                Some(DIM)
            }
            QuestionStatus::NoBody | QuestionStatus::NotAsked => None,
        },
        Status::File(s) => match s {
            FileStatus::Approved => Some(GREEN),
            FileStatus::Removed => Some(RED),
            FileStatus::New | FileStatus::Changed => Some(YELLOW),
        },
        Status::Term(s) => match s {
            TermStatus::Approved => Some(GREEN),
            TermStatus::Retired | TermStatus::Removed => Some(RED),
            TermStatus::New | TermStatus::Changed => Some(YELLOW),
        },
    }
}

/// `line` for a terminal with colour: `text(line)` (already free of escapes)
/// with the escape codes of its kind added around it.
fn painted(line: &Line) -> String {
    let t = text(line);
    match line {
        Line::Record { .. } => t,
        Line::Status { status, mark, .. } => {
            let Some(code) = status_colour(status) else {
                return t;
            };
            let start = mark_of(*mark).len();
            match t[start..].find(']') {
                Some(i) => {
                    let end = start + i + 1;
                    format!("{}{}{}", &t[..start], sgr(code, &t[start..end]), &t[end..])
                }
                None => t,
            }
        }
        Line::Word { word, .. } => match word_class(word) {
            "inconsistent" | "closes" => sgr("1;31", &t),
            "same" => sgr("1;33", &t),
            _ => sgr(DIM, &t),
        },
        Line::Entry {
            depth,
            entry,
            mark,
            set,
            form,
            ..
        } => entry_lines(
            *depth,
            entry,
            *form,
            *mark,
            set.as_deref(),
            Style {
                colour: true,
                shape: false,
            },
            None,
        )
        .concat(),
        Line::Finding(_) => sgr(YELLOW, &t),
        Line::Stop { .. } => sgr(RED, &t),
        Line::Move(m) => match m.actor() {
            crate::moves::Mover::Owner => sgr(BOLD, &t),
            crate::moves::Mover::NotYet => sgr(DIM, &t),
            crate::moves::Mover::Agent | crate::moves::Mover::Builder => t,
        },
        Line::Event(_) => sgr(GREEN, &t),
    }
}

/// An entry as `style` writes it: one line, `<id> "<name>" <file>: <tail>`,
/// or with shape the tail on a line of its own under the rest (per "What
/// does the tool add to the shape of a terminal listing?", a5503032 A). With
/// colour the id is dim and the status bracket of the tail takes the colour
/// of a status line; the option picked and the definition stay plain. The
/// words are `visible`, as `text` writes them.
fn entry_lines(
    depth: usize,
    entry: &crate::entry::Entry,
    form: super::Form,
    mark: Option<Side>,
    set: Option<&str>,
    style: Style,
    branch: Option<&Branch>,
) -> Vec<String> {
    let dim = |s: String| if style.colour { sgr(DIM, &s) } else { s };
    let indent = match branch {
        Some(b) => dim(b.head.clone()),
        None => INDENT.repeat(depth),
    };
    let under = match branch {
        Some(b) => dim(b.under.clone()),
        None => format!("{}{}", indent, INDENT),
    };
    let id = entry
        .id_in(form)
        .map(|id| dim(super::visible(id)))
        .unwrap_or_default();
    // A thing the records hold nothing of is its identifier alone.
    if entry.is_unheld() {
        let set = set.map(|s| format!(" {}", s)).unwrap_or_default();
        return vec![format!("{}{}{}{}", indent, mark_of(mark), id, set)];
    }
    let space = if id.is_empty() { "" } else { " " };
    let mut head = format!(
        "{}{}{}{}{}",
        indent,
        mark_of(mark),
        id,
        space,
        super::visible(&entry.quoted_in(form))
    );
    let set = set.map(|s| format!(" {}", s)).unwrap_or_default();
    let tail = super::visible(&entry.tail_text());
    let tail = match &entry.tail {
        crate::entry::Tail::Status(st) if style.colour => match status_colour(st) {
            Some(code) => sgr(code, &tail),
            None => tail,
        },
        _ => tail,
    };
    if style.shape {
        head.push_str(&set);
        vec![head, format!("{}{}", under, tail)]
    } else {
        vec![format!("{}: {}{}", head, tail, set)]
    }
}

/// What a terminal draws before a node of a tree: `head` before the entry,
/// `under` before the line its tail takes.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Branch {
    head: String,
    under: String,
}

/// The branch of each line of `run` that is a node of a tree, `None` for any
/// other line. A tree is a maximal run of nodes; its least depth is the
/// depth of its roots, which are drawn at their indent with no branch. A
/// node deeper than that hangs by `├─ `, or by `└─ ` when no later node of
/// the tree is at its depth before one above it, and a `│` stands at each
/// depth above it that a later node still hangs at.
fn branches(run: &[&Line]) -> Vec<Option<Branch>> {
    let depth_of = |l: &Line| match l {
        Line::Entry {
            depth, tree: true, ..
        } => Some(*depth),
        _ => None,
    };
    let depths: Vec<Option<usize>> = run.iter().map(|l| depth_of(l)).collect();
    let mut out: Vec<Option<Branch>> = vec![None; run.len()];
    let mut start = 0;
    while start < run.len() {
        if depths[start].is_none() {
            start += 1;
            continue;
        }
        let end = (start..run.len())
            .find(|&i| depths[i].is_none())
            .unwrap_or(run.len());
        let tree: Vec<usize> = depths[start..end].iter().flatten().copied().collect();
        let base = tree.iter().copied().min().unwrap_or(0);
        // Whether a node after `i` hangs at `level` before one above it.
        let later_at = |i: usize, level: usize| {
            tree[i + 1..]
                .iter()
                .find(|&&d| d <= level)
                .is_some_and(|&d| d == level)
        };
        for (i, &d) in tree.iter().enumerate() {
            let mut stem = INDENT.repeat(base);
            for level in base + 1..d {
                stem.push_str(if later_at(i, level) { "│  " } else { "   " });
            }
            let (mut head, mut under) = (stem.clone(), stem);
            if d > base {
                let more = later_at(i, d);
                head.push_str(if more { "├─ " } else { "└─ " });
                under.push_str(if more { "│  " } else { "   " });
            }
            let has_children = tree.get(i + 1).is_some_and(|&n| n > d);
            under.push_str(if has_children { "│ " } else { INDENT });
            out[start + i] = Some(Branch { head, under });
        }
        start = end;
    }
    out
}

/// The lines as `style` writes them, one string per line of output (a blank
/// line is the empty string). With `Style::PLAIN` these are exactly the
/// `text` of each presented line.
pub fn render_lines(lines: &[Line], style: Style) -> Vec<String> {
    render_after(lines, style, &mut None)
}

/// Like `render_lines` for a call that follows earlier calls on the same
/// stream: `last` is the group the stream's latest line was in. A first group
/// equal to it continues it, with no blank line and no header; any other
/// first group starts as a later group does. `last` is left at the group of
/// the final line rendered. Not used without shape.
fn render_after(lines: &[Line], style: Style, last: &mut Option<Group>) -> Vec<String> {
    let shown = present(lines);
    let paint = |l: &Line| if style.colour { painted(l) } else { text(l) };
    if !style.shape {
        return shown.into_iter().map(paint).collect();
    }
    let mut out: Vec<String> = Vec::new();
    for (group, run) in groups(&shown) {
        let continued = out.is_empty() && *last == Some(group);
        if !continued && (!out.is_empty() || last.is_some()) {
            out.push(String::new());
        }
        if !continued {
            if let Some(h) = group.header() {
                out.push(if style.colour { sgr(BOLD, &h) } else { h });
            }
        }
        let branches = branches(&run);
        for (l, branch) in run.iter().zip(&branches) {
            match l {
                Line::Entry {
                    depth,
                    entry,
                    mark,
                    set,
                    form,
                    ..
                } => out.extend(entry_lines(
                    *depth,
                    entry,
                    *form,
                    *mark,
                    set.as_deref(),
                    style,
                    branch.as_ref(),
                )),
                _ => out.push(paint(l)),
            }
        }
        *last = Some(group);
    }
    out
}

/// The group last written to each stream by this process, for a terminal.
pub(super) static LAST_STDOUT: std::sync::Mutex<Option<Group>> = std::sync::Mutex::new(None);
pub(super) static LAST_STDERR: std::sync::Mutex<Option<Group>> = std::sync::Mutex::new(None);

pub(super) fn render_stream(
    lines: &[Line],
    style: Style,
    last: &std::sync::Mutex<Option<Group>>,
) -> Vec<String> {
    let mut g = last.lock().unwrap_or_else(|e| e.into_inner());
    render_after(lines, style, &mut g)
}

/// `render_lines` joined by newlines, each line ended by one.
pub fn render(lines: &[Line], style: Style) -> String {
    render_lines(lines, style)
        .into_iter()
        .map(|l| l + "\n")
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::moves::{Move, MoveKind};
    use crate::out::Event;
    use crate::out::{html, word_is_marked};
    use crate::rules::{Command, Finding};

    #[test]
    fn a_closes_word_prints_with_its_letter_in_red_and_one_page_class() {
        let l = Line::Word {
            word: "closes B".to_string(),
            entry: crate::entry::Entry::bare("Does it?", "x.md", QuestionStatus::NotAsked),
        };
        assert_eq!(text(&l), "  [closes B] \"Does it?\" x.md (not asked)");
        assert_eq!(painted(&l), format!("\x1b[1;31m{}\x1b[0m", text(&l)));
        assert!(
            html(&l).starts_with("<p class=\"word word-closes\">"),
            "{}",
            html(&l)
        );
        assert!(
            word_is_marked("closes B") && word_is_marked("same") && !word_is_marked("unrelated")
        );
    }

    fn sample() -> Vec<Line> {
        vec![
            Line::Record {
                depth: 0,
                text: "# Example (x.md)".to_string(),
            },
            Line::Status {
                subject: "Does it?".to_string(),
                status: Status::Question {
                    status: QuestionStatus::Answered,
                    letter: Some('A'),
                    version: None,
                },
                mark: None,
            },
            Line::Word {
                word: "inconsistent".to_string(),
                entry: crate::entry::Entry::bare("Does it not?", "x.md", QuestionStatus::NotAsked),
            },
            Line::Finding(Finding::new(
                &crate::rule::TOPIC_FILE_SHAPE,
                "x.md: a fault".to_string(),
                crate::msg::Next::agent(crate::msg::Act::Rewrites(crate::msg::Part::Line)),
            )),
            Line::Move(Move::new(MoveKind::Approve {
                path: "x.md".to_string(),
            })),
            Line::Record {
                depth: 0,
                text: "# Other (y.md)".to_string(),
            },
            Line::Event(Event::Asked {
                heading: "Does it?".to_string(),
            }),
        ]
    }

    // adr: 17059963-8eb3-479c-8f12-1df7b25b19f6
    //
    // With colour on, each kind of line carries the code of its kind; text
    // from the records still comes out with its escape written out; with
    // colour off the lines are exactly the plain text.
    #[test]
    fn colour_paints_each_kind_and_never_lets_a_record_escape() {
        let on = Style {
            colour: true,
            shape: false,
        };
        let lines = render_lines(&sample(), on);
        assert_eq!(lines[0], "# Example (x.md)");
        assert!(
            lines[1].starts_with("\u{1b}[32m[answered A]\u{1b}[0m Does it?"),
            "{:?}",
            lines[1]
        );
        assert!(
            lines[2].starts_with("\u{1b}[1;31m") && lines[2].contains("[inconsistent]"),
            "{:?}",
            lines[2]
        );
        assert!(lines[3].starts_with("\u{1b}[33m"), "{:?}", lines[3]);
        assert!(
            lines[4].starts_with("\u{1b}[1m") && lines[4].contains("owner runs:"),
            "{:?}",
            lines[4]
        );
        assert!(lines[6].starts_with("\u{1b}[32masked"), "{:?}", lines[6]);
        let stop = render_lines(
            &[Line::Stop {
                command: Command::Show,
                text: "no".to_string(),
            }],
            on,
        );
        assert_eq!(stop[0], "\u{1b}[31mshow: no\u{1b}[0m");
        let agent = Line::Move(Move::new(MoveKind::Plan {
            rel: "x.md".to_string(),
        }));
        assert!(!render_lines(&[agent], on)[0].contains('\u{1b}'));
        let hostile = Line::Record {
            depth: 1,
            text: "a\u{1b}[2Kb".to_string(),
        };
        assert_eq!(
            render_lines(std::slice::from_ref(&hostile), on),
            vec!["  a\\u{1b}[2Kb".to_string()]
        );
        let off: Vec<String> = render_lines(&sample(), Style::PLAIN);
        assert_eq!(
            off,
            present(&sample()).into_iter().map(text).collect::<Vec<_>>()
        );
        assert!(off.iter().all(|l| !l.contains('\u{1b}')));
    }

    // adr: a5503032-f7f1-45a2-874a-5580d1211d37
    //
    // A refusal on standard error is a findings group: with shape on it
    // opens with the findings header.
    #[test]
    fn a_shaped_refusal_opens_with_the_findings_header() {
        let stop = [Line::Stop {
            command: Command::Show,
            text: "no".to_string(),
        }];
        assert_eq!(
            render_lines(
                &stop,
                Style {
                    colour: false,
                    shape: true
                }
            ),
            vec!["Findings".to_string(), "show: no".to_string()]
        );
        assert_eq!(
            render_lines(&stop, Style::PLAIN),
            vec!["show: no".to_string()]
        );
    }

    // adr: a5503032-f7f1-45a2-874a-5580d1211d37
    //
    // With shape on, a blank line separates the groups and a header heads
    // the findings and the moves; with shape off the lines are the plain
    // lines, one per item.
    #[test]
    fn shape_separates_the_groups_with_a_blank_line_and_a_header() {
        let shaped = render_lines(
            &sample(),
            Style {
                colour: false,
                shape: true,
            },
        );
        let plain = render_lines(&sample(), Style::PLAIN);
        assert_eq!(plain.len(), 7);
        assert!(plain.iter().all(|l| !l.is_empty()));
        let at = |h: &str| shaped.iter().position(|l| l == h).unwrap();
        assert_eq!(shaped[at("Findings") - 1], "");
        assert_eq!(shaped[at("Moves") - 1], "");
        assert_eq!(shaped[0], "# Example (x.md)");
        let other = shaped
            .iter()
            .position(|l| l.starts_with("# Other"))
            .unwrap();
        assert_eq!(shaped[other - 1], "");
        let events = shaped.iter().position(|l| l.starts_with("asked:")).unwrap();
        assert_eq!(shaped[events - 1], "");
        assert_eq!(
            shaped
                .iter()
                .filter(|l| !l.is_empty())
                .filter(|l| *l != "Findings" && *l != "Moves")
                .cloned()
                .collect::<Vec<_>>(),
            plain
        );
    }

    // adr: a5503032-f7f1-45a2-874a-5580d1211d37
    //
    // A later call on a terminal stream continues the group the stream
    // ended in, and starts another group with a blank line and its header.
    #[test]
    fn a_later_call_continues_or_starts_a_group_on_one_stream() {
        let shaped = Style {
            colour: false,
            shape: true,
        };
        let stop = |t: &str| {
            [Line::Stop {
                command: Command::Show,
                text: t.to_string(),
            }]
        };
        let mut last = None;
        assert_eq!(
            render_after(&stop("a"), shaped, &mut last),
            vec!["Findings", "show: a"]
        );
        assert_eq!(render_after(&stop("b"), shaped, &mut last), vec!["show: b"]);
        let ev = [Line::Event(Event::TermsApproved)];
        let got = render_after(&ev, shaped, &mut last);
        assert_eq!(got[0], "");
        assert_eq!(got.len(), 2);
        assert_eq!(
            render_after(&stop("c"), shaped, &mut last),
            vec!["", "Findings", "show: c"]
        );
        // Piped output ignores the state.
        let mut none = None;
        assert_eq!(
            render_after(&stop("a"), Style::PLAIN, &mut none),
            vec!["show: a"]
        );
        assert_eq!(none, None);
    }

    // adr: d9e7a3fc-1539-4aeb-a83a-d2332e3cedee
    //
    // An entry that carries an answer set keeps its shape: the set ends the
    // head line and the tail stays on the line under it.
    #[test]
    fn an_entry_with_an_answer_set_ends_its_head_line_with_the_set() {
        use crate::entry::{Entry, Tail};
        let entry = Entry {
            id: Some("11111111-1111-4111-8111-111111111111".to_string()),
            name: "Does it?".to_string(),
            file: "x.md".to_string(),
            tail: Tail::Status(Status::Question {
                status: QuestionStatus::Answered,
                letter: Some('A'),
                version: None,
            }),
        };
        let l = [Line::entry(1, entry).with_set("=A|B".to_string())];
        let shaped = Style {
            colour: false,
            shape: true,
        };
        assert_eq!(
            render_lines(&l, shaped),
            vec!["  11111111 \"Does it?\" x.md =A|B", "    [answered A]"]
        );
        assert_eq!(
            render_lines(&l, Style::PLAIN),
            vec!["  11111111 \"Does it?\" x.md (answered A) =A|B"]
        );
    }

    // adr: d9e7a3fc-1539-4aeb-a83a-d2332e3cedee
    // A thing the records hold nothing of keeps the answer set its reference carries.
    #[test]
    fn an_identifier_alone_keeps_its_answer_set() {
        let id = "11111111-1111-4111-8111-111111111111";
        let l = [Line::entry(1, crate::entry::Entry::unheld(id)).with_set("=A".to_string())];
        let shaped = Style {
            colour: false,
            shape: true,
        };
        let want = vec![format!("  {} =A", id)];
        assert_eq!(render_lines(&l, shaped), want);
        assert_eq!(render_lines(&l, Style::PLAIN), want);
        assert!(super::super::html(&l[0]).contains("<span class=\"set\">=A</span>"));
    }

    // adr: d9e7a3fc-1539-4aeb-a83a-d2332e3cedee
    // adr: a5503032-f7f1-45a2-874a-5580d1211d37
    // adr: 17059963-8eb3-479c-8f12-1df7b25b19f6
    //
    // An entry is one line piped, two on a terminal (the tail under the
    // rest), and with colour the id is dim and a status bracket takes its
    // colour; the page shows the same words.
    #[test]
    fn an_entry_is_one_line_piped_two_shaped_and_coloured_by_its_status() {
        use crate::entry::{Entry, Tail};
        let entry = Entry {
            id: Some("11111111-1111-4111-8111-111111111111".to_string()),
            name: "Does it?".to_string(),
            file: "adrdom/decisions/x.md".to_string(),
            tail: Tail::Status(Status::Question {
                status: QuestionStatus::Answered,
                letter: Some('A'),
                version: None,
            }),
        };
        let l = [Line::entry(1, entry)];
        assert_eq!(
            render_lines(&l, Style::PLAIN),
            vec!["  11111111 \"Does it?\" adrdom/decisions/x.md (answered A)"]
        );
        let shaped = Style {
            colour: false,
            shape: true,
        };
        assert_eq!(
            render_lines(&l, shaped),
            vec![
                "  11111111 \"Does it?\" adrdom/decisions/x.md",
                "    [answered A]"
            ]
        );
        let both = render_lines(
            &l,
            Style {
                colour: true,
                shape: true,
            },
        );
        assert!(both[0].contains("\u{1b}[2m11111111\u{1b}[0m"));
        assert_eq!(both[1], "    \u{1b}[32m[answered A]\u{1b}[0m");
        let page = html(&l[0]);
        assert!(
            page.starts_with("<p class=\"entry depth-1\"><span class=\"id\">1111")
                && page.contains("tail s-answered\">[answered A]</span>"),
            "{}",
            page
        );
    }

    // adr: d9e7a3fc-1539-4aeb-a83a-d2332e3cedee
    //
    // A thing asked for whole prints its identifier in full, with its file.
    // In a listing it prints the opening of the identifier, the one show
    // takes; in the listing of its own file it leaves the file out too, the
    // line that heads the listing names it. The page shows the same words.
    #[test]
    fn an_entry_prints_its_identifier_and_its_file_as_its_form_says() {
        use crate::entry::{Entry, Tail};
        let id = "11111111-1111-4111-8111-111111111111";
        let entry = Entry {
            id: Some(id.to_string()),
            name: "Does it?".to_string(),
            file: "x.md".to_string(),
            tail: Tail::Option("Yes.".to_string()),
        };
        let whole = [Line::whole(entry.clone())];
        let listed = [Line::entry(0, entry.clone())];
        let in_file = super::super::listing("x.md", vec![Line::entry(0, entry.clone())]);
        let elsewhere = super::super::listing("y.md", vec![Line::entry(0, entry)]);
        assert_eq!(
            render_lines(&whole, Style::PLAIN),
            vec![format!("{id} \"Does it?\" x.md (Yes.)")]
        );
        assert_eq!(
            render_lines(&listed, Style::PLAIN),
            vec!["11111111 \"Does it?\" x.md (Yes.)"]
        );
        assert_eq!(
            render_lines(&in_file, Style::PLAIN),
            vec!["11111111 \"Does it?\" (Yes.)"]
        );
        assert_eq!(
            render_lines(&elsewhere, Style::PLAIN),
            render_lines(&listed, Style::PLAIN)
        );
        let shaped = Style {
            colour: false,
            shape: true,
        };
        assert_eq!(
            render_lines(&in_file, shaped),
            vec!["11111111 \"Does it?\"", "  Yes."]
        );
        assert!(html(&whole[0]).contains(&format!("<span class=\"id\">{id}</span>")));
        let page = html(&in_file[0]);
        assert!(
            page.contains("<span class=\"id\">11111111</span>") && !page.contains("class=\"file\""),
            "{}",
            page
        );
    }

    // adr: d9e7a3fc-1539-4aeb-a83a-d2332e3cedee
    //
    // An entry with no file leaves the file out, and a bare identifier is
    // the identifier alone, on a terminal and on the page.
    #[test]
    fn an_entry_with_no_file_or_only_an_identifier_leaves_out_what_it_lacks() {
        use crate::entry::Entry;
        let id = "11111111-1111-4111-8111-111111111111";
        let bare = Entry::unheld(id);
        let l = [Line::entry(0, bare)];
        assert_eq!(render_lines(&l, Style::PLAIN), vec![id]);
        let shaped = Style {
            colour: false,
            shape: true,
        };
        assert_eq!(render_lines(&l, shaped), vec![id]);
        assert_eq!(
            html(&l[0]),
            format!("<p class=\"entry depth-0\"><span class=\"id\">{id}</span></p>")
        );
        let no_file = Entry::bare("Does x hold?", "", QuestionStatus::NotAsked);
        let l = [Line::entry(0, no_file)];
        assert_eq!(
            render_lines(&l, Style::PLAIN),
            vec!["\"Does x hold?\" (not asked)".to_string()]
        );
        assert_eq!(
            render_lines(&l, shaped),
            vec!["\"Does x hold?\"", "  [not asked]"]
        );
        assert!(!html(&l[0]).contains("class=\"file\""), "{}", html(&l[0]));
    }
}

#[cfg(test)]
mod tree_tests {
    use super::*;
    use crate::entry::{Entry, Tail};

    fn node(depth: usize, name: &str) -> Line {
        Line::node(
            depth,
            Entry {
                id: None,
                name: name.to_string(),
                file: "f.md".to_string(),
                tail: Tail::Option("Yes.".to_string()),
            },
        )
    }

    // adr: 297c6a8f-227d-4e31-9132-7cd6ff7ac3ad
    //
    // On a terminal the nodes of a tree hang by branches, the tail of each
    // under it; piped, each node is one line at the indent of its depth.
    #[test]
    fn a_terminal_draws_the_branches_of_a_tree_and_a_pipe_keeps_the_indent() {
        let lines = vec![
            Line::Record {
                depth: 0,
                text: "stands on it:".to_string(),
            },
            node(1, "a"),
            node(2, "b"),
            node(3, "c"),
            node(2, "d"),
            node(1, "e"),
            Line::entry(1, node(0, "plain").entry_of()),
        ];
        let shaped = render_lines(
            &lines,
            Style {
                colour: false,
                shape: true,
            },
        );
        assert_eq!(
            shaped,
            vec![
                "stands on it:",
                "  \"a\" f.md",
                "  │ Yes.",
                "  ├─ \"b\" f.md",
                "  │  │ Yes.",
                "  │  └─ \"c\" f.md",
                "  │       Yes.",
                "  └─ \"d\" f.md",
                "       Yes.",
                "  \"e\" f.md",
                "    Yes.",
                "  \"plain\" f.md",
                "    Yes.",
            ]
        );
        assert_eq!(
            render_lines(&lines, Style::PLAIN),
            vec![
                "stands on it:",
                "  \"a\" f.md (Yes.)",
                "    \"b\" f.md (Yes.)",
                "      \"c\" f.md (Yes.)",
                "    \"d\" f.md (Yes.)",
                "  \"e\" f.md (Yes.)",
                "  \"plain\" f.md (Yes.)",
            ]
        );
    }
}
