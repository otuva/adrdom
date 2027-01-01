//! What the page reads: the whole record as one value, every line in it the
//! line a command prints (per "Does the ui render what the commands print?",
//! a9e9e370 A). Nothing here computes a status, a move, a finding or a change
//! of its own: it reads what `show` and `check` read, and gives each line
//! with the parts the page draws apart. The page computes nothing either: it
//! draws this.
//!
//! The types are the one definition of what goes over: `ui/src/record.ts` is
//! written from them (`tests::the_page_types_are_written_from_these`).
use super::words;
use crate::approval::Side;
use crate::commands::check;
use crate::commands::show::{self, Item, Records, TopicFileLines, Views};
use crate::entry::{Entry, Tail};
use crate::moves::{Move, MoveKind, Mover};
use crate::msg;
use crate::out::{self, visible, Line};
use crate::record::{self, Detail, RecordFile};
use crate::repo;
use crate::status::{self, FileStatus, QuestionStatus};
use crate::terms;
use serde::Serialize;
use std::collections::HashMap;

/// A type of the page, written into `ui/src/record.ts` too.
macro_rules! page_types {
    ($($(#[$meta:meta])* $kind:ident $name:ident { $($body:tt)* })*) => {
        $(
            #[derive(Serialize)]
            #[cfg_attr(test, derive(ts_rs::TS))]
            $(#[$meta])*
            pub(super) $kind $name { $($body)* }
        )*
        #[cfg(test)]
        fn declarations() -> Vec<String> {
            let config = ts_rs::Config::default();
            vec![$(<$name as ts_rs::TS>::decl(&config)),*]
        }
    };
}

page_types! {
/// Everything the page shows.
struct Page {
    /// What an act carries beside the cookie.
    token: String,
    waiting: Waiting,
    topics: Vec<Topic>,
    terms: Option<Terms>,
    /// The blame files, and the topic files gone from disk whose removal
    /// waits, each in its file form.
    others: Vec<Other>,
    check: Check,
}

/// What `adr check` prints.
struct Check {
    /// How many of its lines fail it: none when it passes, whatever it notes.
    fails: usize,
    rows: Vec<Row>,
}

/// What `adr show` prints with no argument.
struct Waiting {
    findings: Vec<Row>,
    work: Vec<Work>,
    /// What `adr show` prints when nothing has a move.
    nothing: String,
}

/// One move, in the order `adr show` prints it.
struct Work {
    key: String,
    mover: Who,
    /// The topic the move is filed under, its path when it has none.
    place: String,
    /// What the act is on; of a move of another, the move with each thing
    /// it names by its name alone.
    title: String,
    /// The key of the question the move is for.
    question: Option<String>,
    /// The move as printed.
    line: Row,
    act: Act,
}

#[derive(Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Who {
    Owner,
    Agent,
    Builder,
    NotYet,
}

/// The owner's act a move names, with what it signs: the page offers no act
/// it does not show the matter of.
#[serde(tag = "kind", rename_all = "snake_case")]
enum Act {
    Approve {
        file: String,
        /// Of the file: a removed one is signed as gone.
        status: State,
        parts: Vec<Part>,
        /// The decisions that stay current through a changed depends line,
        /// apart from every other change.
        stays_current: Vec<Row>,
    },
    ApproveEntry {
        file: String,
        name: String,
        part: Option<Part>,
    },
    /// Of the work's question.
    Answer {},
    /// A move of another.
    None {},
}

/// A thing of a file and the lines printed under it. `head` is absent for
/// the lines of the file as a whole.
struct Part {
    head: Option<Row>,
    /// The key of the question the part is, when the file holds it.
    question: Option<String>,
    change: Change,
    rows: Vec<Row>,
}

/// How a part differs from its latest approval.
#[derive(Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Change {
    Added,
    Removed,
    Changed,
    None,
}

/// A topic file.
struct Topic {
    /// The name of its file without the extension: its address on the page.
    key: String,
    name: String,
    file: String,
    status: State,
    summary: Vec<Row>,
    /// Each question under the question it stands on.
    tree: Vec<Row>,
    /// The questions the tree leaves out: refused, superseded, withdrawn.
    out_of_plan: Vec<Row>,
    /// The findings and moves of the file.
    concerns: Vec<Row>,
    questions: Vec<Question>,
}

/// A question, whole.
struct Question {
    /// Its identifier, its heading while it has none: its address in the
    /// topic.
    key: String,
    heading: Vec<Piece>,
    status: State,
    tier: Option<usize>,
    /// The line on what binds, of an answered question.
    binds: Option<String>,
    problem: Option<Vec<Piece>>,
    standard: Option<Vec<Piece>>,
    options: Vec<Choice>,
    /// Every other line of its text, as the file holds it.
    rest: Vec<String>,
    stands_on: Vec<Row>,
    supersedes: Vec<Row>,
    stands_on_it: Vec<Row>,
    replaced_by: Vec<Row>,
    reader: Vec<Row>,
    neighbours: Vec<Row>,
    /// The terms its words pair, each with the forms it uses.
    terms: Vec<Used>,
    /// Its words that pair no term.
    no_term: Vec<String>,
    /// The findings and moves of the question.
    concerns: Vec<Row>,
    /// The version `adr answer` takes now; absent while it takes none.
    version: Option<String>,
    /// The tests that name the decision.
    tests: Vec<String>,
}

/// An option of a question.
struct Choice {
    letter: char,
    sentence: Vec<Piece>,
    why: Option<Vec<Piece>>,
    costs: Option<Vec<Piece>>,
    picked: bool,
}

/// A run of a text: words, or what names a thing of the records, `names` its
/// key.
struct Piece {
    text: String,
    names: Option<String>,
}

struct Used {
    term: String,
    forms: Vec<String>,
}

/// The terms file.
struct Terms {
    file: String,
    status: State,
    /// The change of the file as a whole, then the entries gone from it.
    parts: Vec<Part>,
    entries: Vec<Term>,
    concerns: Vec<Row>,
}

struct Term {
    key: String,
    name: String,
    definition: String,
    aliases: Vec<String>,
    /// The entry and the lines printed under it.
    part: Part,
    stands_on_it: Vec<Row>,
}

struct Other {
    file: String,
    rows: Vec<Row>,
}

/// A status by its name, with the letter or the version it carries.
struct State {
    /// The name alone: one of a closed list.
    name: String,
    text: String,
}

/// A thing a line names.
struct Thing {
    /// Its identifier, its name while it has none.
    key: String,
    name: String,
    file: String,
    is_term: bool,
    status: Option<State>,
    /// The option picked, or the definition.
    says: Option<String>,
    /// The answer set the line names it with.
    set: Option<String>,
}

/// One line a command prints: `text` is the line, the indent left to the
/// page; the rest is what the page draws apart. The `pieces` are the line
/// with each thing it names by its name and what it says, its identifier and
/// its file left out.
#[serde(tag = "kind", rename_all = "snake_case")]
enum Row {
    Record { text: String, depth: usize, pieces: Vec<Piece> },
    Change { text: String, change: Change },
    Status { text: String, subject: String, status: State, change: Change },
    Word { text: String, word: String, thing: Box<Thing> },
    Entry { text: String, depth: usize, thing: Box<Thing>, change: Change },
    Finding { text: String, pieces: Vec<Piece> },
    Stop { text: String, pieces: Vec<Piece> },
    Move { text: String, pieces: Vec<Piece>, mover: Who },
    Event { text: String, pieces: Vec<Piece> },
}

/// What an act answers: whether it wrote, and the lines its command prints.
struct Done {
    wrote: bool,
    rows: Vec<Row>,
}
}

/// The lines an act prints.
pub(super) fn done(r: &Records, lines: &[Line]) -> Done {
    Done {
        wrote: lines.iter().any(|l| matches!(l, Line::Event(_))),
        rows: Names::of(r).rows(out::present(lines)),
    }
}

/// The lines `adr show '<words>'` prints, `words` one argument.
pub(super) fn search(r: &Records, words: &str) -> Vec<Row> {
    let names = Names::of(r);
    match show::printed(r, &[words.to_string()], false, Views::default()) {
        Ok(lines) => names.rows(&lines),
        Err(refusal) => names.rows(&[out::refusal(crate::rules::Command::Show, &refusal)]),
    }
}

/// `Page` of the records `r`.
pub(super) fn page(r: &Records, token: &str) -> Page {
    let reports: Vec<_> = r
        .topic_files
        .iter()
        .map(|rf| show::topic_file_report_judged(r, rf))
        .collect();
    let judged: Vec<&[crate::rules::Finding]> = reports.iter().map(|(_, j)| &j[..]).collect();
    let names = &Names::of(r);
    let report = check::collect_from(r, &judged);
    Page {
        token: token.to_string(),
        waiting: waiting(r, names),
        topics: r
            .topic_files
            .iter()
            .zip(&reports)
            .map(|(rf, (report, _))| topic(r, names, rf, report))
            .collect(),
        terms: r.terms_file.as_ref().map(|tf| terms(r, names, tf)),
        others: r
            .removed_topic_files()
            .into_iter()
            .chain(r.blame().entries().iter().map(|e| e.rel().to_string()))
            .map(|rel| Other {
                rows: show::file_form(r, &rel, Views::default())
                    .map(|lines| names.rows(&lines))
                    .unwrap_or_default(),
                file: visible(&rel),
            })
            .collect(),
        check: Check {
            fails: report.failures.len() + report.stops.len(),
            rows: names.rows(&check::report_lines(report)),
        },
    }
}

// --- what waits -----------------------------------------------------------

fn waiting(r: &Records, names: &Names) -> Waiting {
    let show::Listing { findings, items } = show::listing(r);
    Waiting {
        findings: names.rows(&findings),
        work: items
            .iter()
            .map(|(file, item)| match item {
                Item::Move(m) => work(r, names, file, m),
                // A tie out of force: the move is in its line.
                Item::Finding(f) => other(r, names, file, &Line::Finding(f.clone()), Who::Agent),
            })
            .collect(),
        nothing: msg::show_nothing_has_a_move(),
    }
}

/// The topic of the file at `rel`, the path of any other file.
fn place(r: &Records, rel: &str) -> String {
    visible(topic_file(r, rel).map_or(rel, show::topic_name))
}

fn topic_file<'a>(r: &'a Records, rel: &str) -> Option<&'a RecordFile> {
    r.topic_files.iter().find(|rf| rf.rel == rel)
}

/// A move of another than the owner: nothing of it is the page's to do.
fn other(r: &Records, names: &Names, file: &str, line: &Line, mover: Who) -> Work {
    let pieces = names.cut(&said(line), false);
    Work {
        key: said(line),
        mover,
        place: place(r, file),
        title: pieces.iter().map(|p| p.text.as_str()).collect(),
        question: pieces.into_iter().find_map(|p| p.names),
        line: names.row(line),
        act: Act::None {},
    }
}

fn work(r: &Records, names: &Names, file: &str, m: &Move) -> Work {
    let line = Line::Move(m.clone());
    let (key, title, question, act) = match &m.kind {
        MoveKind::Approve { path } => match approval(r, names, path) {
            Some(act) => (format!("approve {path}"), place(r, path), None, act),
            None => return other(r, names, file, &line, who(m)),
        },
        MoveKind::ApproveEntry { name } => (
            format!("approve {} {name}", repo::TERMS_PATH),
            visible(name),
            None,
            Act::ApproveEntry {
                file: repo::TERMS_PATH.to_string(),
                name: name.clone(),
                part: terms_parts(r, true)
                    .into_iter()
                    .find(|p| p.named(name))
                    .map(|p| p.part(names)),
            },
        ),
        MoveKind::Answer { id, .. } => {
            let held = topic_file(r, file)
                .and_then(|rf| rf.sections.iter().find(|s| s.id.as_ref() == Some(id)));
            match held {
                Some(sec) => (
                    format!("answer {id}"),
                    visible(&sec.heading_text),
                    Some(id.clone()),
                    Act::Answer {},
                ),
                None => return other(r, names, file, &line, who(m)),
            }
        }
        _ => return other(r, names, file, &line, who(m)),
    };
    Work {
        key,
        mover: who(m),
        place: place(r, file),
        title,
        question,
        line: names.row(&line),
        act,
    }
}

/// What the approval of the file at `path` signs; of a file `show` cannot
/// list, nothing.
fn approval(r: &Records, names: &Names, path: &str) -> Option<Act> {
    let rf = topic_file(r, path);
    let TopicFileLines {
        listing,
        stays_current,
    } = match rf {
        Some(rf) => show::approval_parts(r, rf),
        None => TopicFileLines {
            listing: if path == repo::TERMS_PATH {
                terms_lines(r, true)
            } else {
                show::file_form(r, path, Views::default()).unwrap_or_default()
            },
            stays_current: Vec::new(),
        },
    };
    let (first, parts) = groups(listing, rf);
    let Some(Line::Status { status, .. }) = &first else {
        return None;
    };
    // Of a file gone from disk the listing marks the file alone: everything
    // in it goes with it. The lines of a new file under no head are new.
    let whole = |p: &Part| match status {
        out::Status::File(FileStatus::Removed) => Change::Removed,
        out::Status::File(FileStatus::New) if p.head.is_none() && p.change != Change::None => {
            Change::Added
        }
        _ => p.change,
    };
    Some(Act::Approve {
        file: path.to_string(),
        status: state(status),
        parts: parts
            .into_iter()
            .map(|g| g.part(names))
            .map(|p| Part {
                change: whole(&p),
                ..p
            })
            .collect(),
        stays_current: names.rows(&stays_current),
    })
}

/// A head of a listing and the lines under it.
struct Group {
    head: Option<Line>,
    question: Option<String>,
    lines: Vec<Line>,
}

impl Group {
    /// Whether the head names `name`.
    fn named(&self, name: &str) -> bool {
        match &self.head {
            Some(Line::Entry { entry, .. }) => entry.name == name,
            Some(Line::Status { subject, .. }) => subject == name,
            _ => false,
        }
    }

    fn part(self, names: &Names) -> Part {
        let whole = self.head.as_ref().map_or(Change::None, |h| match h {
            Line::Entry { mark, .. } | Line::Status { mark, .. } => change(*mark),
            _ => Change::None,
        });
        let touched = self
            .lines
            .iter()
            .any(|l| matches!(l, Line::Change { side, .. } if *side != Side::Both));
        Part {
            change: if whole == Change::None && touched {
                Change::Changed
            } else {
                whole
            },
            head: self.head.as_ref().map(|l| names.row(l)),
            question: self.question,
            rows: names.rows(&self.lines),
        }
    }
}

/// The listing of a file in two: the line that heads it, and each thing of
/// the file with the lines under it. The findings and moves of the file are
/// left out: the page shows them as the file's own.
fn groups(lines: Vec<Line>, rf: Option<&RecordFile>) -> (Option<Line>, Vec<Group>) {
    let mut lines = lines.into_iter();
    let first = lines.next();
    let mut out = vec![Group {
        head: None,
        question: None,
        lines: Vec::new(),
    }];
    for l in lines {
        match &l {
            Line::Finding(_) | Line::Stop { .. } | Line::Move(_) => {}
            // Said of the questions struck, not of the one it stands after.
            Line::Record { text, .. } if *text == msg::show_struck_unsure() => out.push(Group {
                head: None,
                question: None,
                lines: vec![l],
            }),
            Line::Status { .. } | Line::Entry { depth: 0, .. } => {
                let question = match &l {
                    Line::Entry { entry, .. } => rf
                        .and_then(|rf| {
                            rf.sections.iter().find(|s| match &entry.id {
                                Some(id) => s.id.as_ref() == Some(id),
                                None => s.heading_text == entry.name,
                            })
                        })
                        .map(question_key),
                    _ => None,
                };
                out.push(Group {
                    head: Some(l),
                    question,
                    lines: Vec::new(),
                });
            }
            _ => out.last_mut().expect("one group at least").lines.push(l),
        }
    }
    out.retain(|g| g.head.is_some() || !g.lines.is_empty());
    (first, out)
}

// --- the topic files ------------------------------------------------------

/// The address of a topic file: the name of its file without the extension,
/// as `adr show` takes it.
fn topic_key(rf: &RecordFile) -> String {
    std::path::Path::new(&rf.rel)
        .file_stem()
        .map(|s| visible(&s.to_string_lossy()))
        .unwrap_or_default()
}

fn question_key(sec: &record::Section) -> String {
    sec.id.clone().unwrap_or_else(|| visible(&sec.heading_text))
}

fn topic(r: &Records, names: &Names, rf: &RecordFile, report: &crate::moves::Report) -> Topic {
    let st = |i: usize| status::question_status_in(&r.led, rf, &rf.sections[i]);
    let open = |i: usize| {
        matches!(
            st(i),
            QuestionStatus::NoBody | QuestionStatus::NotAsked | QuestionStatus::Asked
        )
    };
    // The neighbours `show --neighbours` prints, of the questions it prints
    // them under, read only for a file that holds one.
    let mut neighbours = if (0..rf.sections.len()).any(open) {
        show::neighbours_map(r, rf)
    } else {
        HashMap::new()
    };
    let status_line = show::topic_file_status_line(&r.led, rf);
    Topic {
        key: topic_key(rf),
        name: visible(show::topic_name(rf)),
        file: visible(&rf.rel),
        status: match &status_line {
            Line::Status { status, .. } => state(status),
            _ => unreachable!("the status line of a file is a status"),
        },
        summary: names.rows(&show::summary_lines(rf)),
        tree: names.rows(
            show::tree_file_lines(r, rf)
                .iter()
                .filter(|l| matches!(l, Line::Entry { .. })),
        ),
        out_of_plan: names.rows(
            &(0..rf.sections.len())
                .filter(|&i| st(i).is_dead() || st(i) == QuestionStatus::Refused)
                .map(|i| Line::whole(Entry::of_section(&r.led, rf, &rf.sections[i])))
                .collect::<Vec<_>>(),
        ),
        concerns: names.rows(&out::report(report)),
        questions: (0..rf.sections.len())
            .map(|i| {
                let near = if open(i) {
                    neighbours
                        .remove(&rf.sections[i].heading_text)
                        .unwrap_or_default()
                } else {
                    Vec::new()
                };
                question(r, names, rf, i, report, near)
            })
            .collect(),
    }
}

fn question(
    r: &Records,
    names: &Names,
    rf: &RecordFile,
    idx: usize,
    report: &crate::moves::Report,
    neighbours: Vec<String>,
) -> Question {
    let sec = &rf.sections[idx];
    let blocks = show::blocks(r, rf, idx, Views::default());
    let pairs = words::pairs(rf, sec, &r.terms_list);
    let said = |text: &str| pieces(text, &pairs);
    let mut q = Question {
        key: question_key(sec),
        heading: said(sec.heading_text.trim()),
        status: state(&crate::entry::question_status_of(&r.led, rf, sec)),
        tier: rf.tier_of(idx),
        binds: blocks.binds.as_ref().map(out::text),
        problem: None,
        standard: None,
        options: Vec::new(),
        rest: Vec::new(),
        stands_on: entries(names, &blocks.stands_on),
        supersedes: entries(names, &show::tree_superseded(r, sec)),
        stands_on_it: entries(names, &blocks.stands_on_it),
        replaced_by: entries(names, &blocks.replaced_by),
        reader: names.rows(&blocks.reader),
        neighbours: names.rows(
            &neighbours
                .into_iter()
                .map(|text| Line::Record { depth: 0, text })
                .collect::<Vec<_>>(),
        ),
        terms: used(rf, sec, &pairs),
        no_term: words::no_entry_words(rf, sec, &pairs, &r.terms_list),
        concerns: names.rows(&show::of_question(r, report, rf, idx)),
        version: report.moves.iter().find_map(|m| match &m.kind {
            MoveKind::Answer { id, version, .. } if sec.id.as_ref() == Some(id) => {
                Some(version.clone())
            }
            _ => None,
        }),
        tests: sec
            .id
            .as_ref()
            .and_then(|id| r.ties().get(id))
            .map(|at| at.iter().map(|t| visible(t)).collect())
            .unwrap_or_default(),
    };
    // The lines of its text, each where the page draws it; one that is no
    // line of a question's shape is kept as it is, never dropped.
    for line in &blocks.text {
        let Line::Record { text, .. } = line else {
            continue;
        };
        // The option picked is marked at the head of its line.
        let (picked, line) = match text.strip_prefix("* ") {
            Some(line) => (true, line),
            None => (false, text.strip_prefix("  ").unwrap_or(text)),
        };
        if let Some(t) = line
            .strip_prefix("Problem: ")
            .filter(|_| q.problem.is_none())
        {
            q.problem = Some(said(t));
        } else if let Some(t) = line
            .strip_prefix("Standard: ")
            .filter(|_| q.standard.is_none())
        {
            q.standard = Some(said(t));
        } else if let Some((letter, sentence)) = record::parse_option_line(line) {
            q.options.push(Choice {
                letter,
                sentence: said(&sentence),
                why: None,
                costs: None,
                picked,
            });
        } else {
            let detail = record::detail_line(line).zip(q.options.last_mut());
            match detail {
                Some(((Detail::Why, t), o)) if o.why.is_none() => o.why = Some(said(t)),
                Some(((Detail::Costs, t), o)) if o.costs.is_none() => o.costs = Some(said(t)),
                _ => q.rest.push(visible(line)),
            }
        }
    }
    q
}

/// The entries of a block, the label that heads it left to the page.
fn entries(names: &Names, lines: &[Line]) -> Vec<Row> {
    names.rows(lines.iter().skip(1))
}

/// The terms of `pairs`, each once with the forms the question uses.
fn used(rf: &RecordFile, sec: &record::Section, pairs: &[(String, String)]) -> Vec<Used> {
    let text = crate::state::section_text_excluding_terms_line(&rf.lines, sec);
    let mut out: Vec<Used> = Vec::new();
    for span in terms::spans(&text, pairs) {
        let form = visible(&span.phrase);
        match out.iter_mut().find(|u| u.term == span.id) {
            Some(u) if u.forms.contains(&form) => {}
            Some(u) => u.forms.push(form),
            None => out.push(Used {
                term: span.id,
                forms: vec![form],
            }),
        }
    }
    out
}

/// `text` in runs: the words that pair a term, and what stands between.
fn pieces(text: &str, pairs: &[(String, String)]) -> Vec<Piece> {
    let chars: Vec<char> = text.chars().collect();
    let run = |from: usize, to: usize| visible(&chars[from..to].iter().collect::<String>());
    let mut out = Vec::new();
    let mut at = 0;
    for span in terms::spans(text, pairs) {
        if span.start > at {
            out.push(Piece {
                text: run(at, span.start),
                names: None,
            });
        }
        out.push(Piece {
            text: run(span.start, span.end),
            names: Some(span.id),
        });
        at = span.end;
    }
    if at < chars.len() {
        out.push(Piece {
            text: run(at, chars.len()),
            names: None,
        });
    }
    out
}

// --- the terms file -------------------------------------------------------

/// The listing of the terms file; with `open_only`, of the entries beyond
/// their latest approval alone.
fn terms_lines(r: &Records, open_only: bool) -> Vec<Line> {
    r.terms_file.as_ref().map_or_else(Vec::new, |tf| {
        show::terms_file_lines(r, tf, status::terms_file_status(&r.led, tf), open_only)
    })
}

fn terms_parts(r: &Records, open_only: bool) -> Vec<Group> {
    groups(terms_lines(r, open_only), None).1
}

fn term_key(t: &terms::Term) -> String {
    t.id.clone().unwrap_or_else(|| visible(&t.name))
}

fn terms(r: &Records, names: &Names, tf: &terms::TermsFile) -> Terms {
    let (st, report) = show::terms_report(r, tf);
    let mut parts = terms_parts(r, false);
    let entries = r
        .terms_list
        .iter()
        .filter_map(|t| {
            let at = parts.iter().position(
                |p| matches!(&p.head, Some(Line::Entry { entry, .. }) if entry.name == t.name),
            )?;
            Some(Term {
                key: term_key(t),
                name: visible(&t.name),
                definition: visible(&t.definition),
                aliases: t.aliases.iter().map(|a| visible(a)).collect(),
                part: parts.remove(at).part(names),
                stands_on_it: names.rows(
                    &show::term_dependents(r, t)
                        .into_iter()
                        .map(|e| Line::entry(1, e))
                        .collect::<Vec<_>>(),
                ),
            })
        })
        .collect();
    Terms {
        file: repo::TERMS_PATH.to_string(),
        status: state(&out::Status::File(st)),
        parts: parts.into_iter().map(|g| g.part(names)).collect(),
        entries,
        concerns: names.rows(&out::report(&report)),
    }
}

// --- lines ----------------------------------------------------------------

/// The line as a command prints it, its indent left to the page.
fn said(line: &Line) -> String {
    out::text(line).trim_start().to_string()
}

/// The questions and the terms of the records, each in the forms a line
/// names it in, the longest first.
struct Names(Vec<Name>);

struct Name {
    key: String,
    name: String,
    /// What the line says of it after its name, in brackets.
    tail: String,
    /// The first form holds the tail.
    forms: [String; 3],
}

impl Names {
    fn of(r: &Records) -> Names {
        let questions = r
            .topic_files
            .iter()
            .flat_map(|rf| rf.sections.iter().map(move |sec| (rf, sec)))
            .map(|(rf, sec)| (question_key(sec), Entry::of_section(&r.led, rf, sec)));
        let terms = r
            .terms_list
            .iter()
            .map(|t| (term_key(t), Entry::of_term(t)));
        Names(
            questions
                .chain(terms)
                .map(|(key, e)| Name {
                    key,
                    name: format!("\"{}\"", visible(&e.name)),
                    tail: e
                        .inline()
                        .strip_prefix(&e.head())
                        .map(visible)
                        .unwrap_or_default(),
                    forms: [e.inline(), e.head(), e.quoted()].map(|f| visible(&f)),
                })
                .collect(),
        )
    }

    /// `text` with each thing it names by its name, and with `says` what the
    /// text says of it.
    fn cut(&self, text: &str, says: bool) -> Vec<Piece> {
        let words = |t: &str| Piece {
            text: t.to_string(),
            names: None,
        };
        let mut out = Vec::new();
        let mut rest = text;
        // Every form quotes the name: a text with no quote names nothing.
        while rest.contains('"') {
            let first = self
                .0
                .iter()
                .flat_map(|n| n.forms.iter().enumerate().map(move |(i, f)| (n, i, f)))
                .filter_map(|(n, i, f)| Some((rest.find(f.as_str())?, f.len(), n, i == 0)))
                .min_by_key(|(at, len, ..)| (*at, std::cmp::Reverse(*len)));
            let Some((at, len, n, whole)) = first else {
                break;
            };
            if at > 0 {
                out.push(words(&rest[..at]));
            }
            out.push(Piece {
                text: n.name.clone(),
                names: Some(n.key.clone()),
            });
            if says && whole && !n.tail.is_empty() {
                out.push(words(&n.tail));
            }
            rest = &rest[at + len..];
        }
        if !rest.is_empty() {
            out.push(words(rest));
        }
        out
    }

    fn rows<'a>(&self, lines: impl IntoIterator<Item = &'a Line>) -> Vec<Row> {
        lines.into_iter().map(|l| self.row(l)).collect()
    }

    fn row(&self, line: &Line) -> Row {
        let text = said(line);
        match line {
            Line::Record { depth, .. } => Row::Record {
                pieces: self.cut(&text, true),
                text,
                depth: *depth,
            },
            Line::Change { side, .. } => Row::Change {
                text,
                change: change(Some(*side)),
            },
            Line::Status {
                subject,
                status,
                mark,
            } => Row::Status {
                text,
                subject: visible(subject),
                status: state(status),
                change: change(*mark),
            },
            Line::Word { word, entry } => Row::Word {
                text,
                word: visible(word),
                thing: Box::new(thing(entry, None)),
            },
            Line::Entry {
                depth,
                entry,
                mark,
                set,
                ..
            } => Row::Entry {
                text,
                depth: *depth,
                thing: Box::new(thing(entry, set.as_deref())),
                change: change(*mark),
            },
            Line::Finding(_) => Row::Finding {
                pieces: self.cut(&text, true),
                text,
            },
            Line::Stop { .. } => Row::Stop {
                pieces: self.cut(&text, true),
                text,
            },
            Line::Move(m) => Row::Move {
                pieces: self.cut(&text, true),
                text,
                mover: who(m),
            },
            Line::Event(_) => Row::Event {
                pieces: self.cut(&text, true),
                text,
            },
        }
    }
}

fn change(side: Option<Side>) -> Change {
    match side {
        Some(Side::Added) => Change::Added,
        Some(Side::Removed) => Change::Removed,
        Some(Side::Both) | None => Change::None,
    }
}

fn who(m: &Move) -> Who {
    match m.actor() {
        Mover::Owner => Who::Owner,
        Mover::Agent => Who::Agent,
        Mover::Builder => Who::Builder,
        Mover::NotYet => Who::NotYet,
    }
}

fn state(status: &out::Status) -> State {
    State {
        name: match status {
            out::Status::Question { status, .. } => status.name(),
            out::Status::File(s) => s.name(),
            out::Status::Term(s) => s.name(),
        }
        .to_string(),
        text: status.name(),
    }
}

fn thing(entry: &Entry, set: Option<&str>) -> Thing {
    let (status, says) = match &entry.tail {
        Tail::Status(s) => (Some(state(s)), None),
        Tail::Option(s) | Tail::Definition(s) => (None, Some(visible(s))),
        Tail::Unheld => (None, None),
    };
    Thing {
        key: entry.id.clone().unwrap_or_else(|| visible(&entry.name)),
        name: visible(if entry.is_unheld() {
            entry.id.as_deref().unwrap_or_default()
        } else {
            &entry.name
        }),
        file: visible(&entry.file),
        is_term: matches!(entry.tail, Tail::Definition(_)),
        status,
        says,
        set: set.map(visible),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where the types of the page are written for it.
    const TYPES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/ui/src/record.ts");

    // The page reads these types and no copy of them written by hand: the
    // file is the one these write. `ADR_WRITE_TYPES=1 cargo test` writes it.
    #[test]
    fn the_page_types_are_written_from_these() {
        let mut want = String::from(
            "// Written from src/commands/serve/page.rs: ADR_WRITE_TYPES=1 cargo test the_page_types\n",
        );
        for d in declarations() {
            want.push_str(&format!("\nexport {d}\n"));
        }
        if std::env::var_os("ADR_WRITE_TYPES").is_some() {
            std::fs::write(TYPES, &want).unwrap();
        }
        let held = std::fs::read_to_string(TYPES).unwrap_or_default();
        assert!(
            held == want,
            "ui/src/record.ts is not what the types write: run ADR_WRITE_TYPES=1 cargo test the_page_types"
        );
    }

    #[test]
    fn a_text_is_cut_at_the_words_of_its_terms() {
        let pairs = [
            ("topic".to_string(), "t1".to_string()),
            ("topic file".to_string(), "t2".to_string()),
        ];
        let cut: Vec<(String, Option<String>)> =
            pieces("Read the Topic file, a topic\u{202e}.", &pairs)
                .into_iter()
                .map(|p| (p.text, p.names))
                .collect();
        let id = |s: &str| Some(s.to_string());
        assert_eq!(
            cut,
            vec![
                ("Read the ".to_string(), None),
                ("Topic file".to_string(), id("t2")),
                (", a ".to_string(), None),
                ("topic".to_string(), id("t1")),
                ("\\u{202e}.".to_string(), None),
            ]
        );
    }
}
