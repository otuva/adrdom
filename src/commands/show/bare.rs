//! `adr show` with no argument: what has a move (per "What does show print
//! of the records?", 0b065754 A). The findings of every file, then the first
//! ten moves in the order `out::report` prints them, each after the thing it
//! is for and the lines it reads (per "What does the tool print of a thing
//! in the records that has a move?", 91c63162 A); with more than ten, the
//! count per file and the command for the rest (per "What bounds the
//! questions show prints?", 7ed5147d A). `--all` prints every move.
use super::concern::{subject, For};
use super::file::{blame_file_status_line, file_status, terms_file_lines};
use super::findings::{blame_report, removed_report, terms_report};
use super::listing::{listed_report_judged, unreadable_blame_lines, unreadable_topic_lines};
use super::topic::{parts_of, reader_lines, reference_and_body_lines, Stays};
use super::{Records, Views};
use crate::commands::check::Waiting;
use crate::entry::Entry;
use crate::moves::{self, Move, MoveKind, Report};
use crate::msg::{self};
use crate::out::{self, Line};
use crate::plan;
use crate::record;
use crate::repo;
use crate::rules::{Command, Finding};
use crate::status::{self, FileStatus};

/// The most moves a bare run prints unless `--all` lifts it.
pub(super) const CAP: usize = 10;

/// What has a move in the records: the findings of every file, and after
/// them each move in the order it is printed, with the file it is filed
/// under. What a bare run prints and the page lists (per "Does the ui render
/// what the commands print?", a9e9e370 A).
pub(crate) struct Listing {
    pub(crate) findings: Vec<Line>,
    pub(crate) items: Vec<(String, Item)>,
}

/// `Listing` of the records of `r`.
pub(crate) fn listing(r: &Records) -> Listing {
    // The report of each file with the path of the file: the terms file
    // first, while it waits for its approval, approve, ask and answer stop
    // on it in every topic file (per "Does the tool stop while the terms
    // file waits for approval?"), so its move is the first the reader takes.
    let mut terms_part: Option<(String, Report)> = None;
    if let Some(tf) = &r.terms_file {
        let (_, report) = terms_report(r, tf);
        terms_part = Some((repo::TERMS_PATH.to_string(), report));
    }
    // A finding on the records as a whole is in every topic file's report;
    // it is printed once.
    let mut printed: Vec<String> = Vec::new();
    // The reports hold no untested decision (`builds` false): `check::work`
    // below carries them, with the ties out of force.
    let mut parts: Vec<(String, Report)> = Vec::new();
    for rf in &r.topic_files {
        parts.push((
            rf.rel.clone(),
            listed_report_judged(r, rf, &mut printed, false).0,
        ));
    }
    for rel in r.removed_topic_files() {
        parts.push((rel.clone(), removed_report(r, &rel)));
    }
    for e in r.blame().entries() {
        parts.push((e.rel().to_string(), blame_report(r, e)));
    }

    let mut findings: Vec<Line> = unreadable_topic_lines(r);
    findings.extend(r.terms_unreadable_finding());
    let mut seen: Vec<String> = Vec::new();
    for (_, report) in terms_part.iter().chain(&parts) {
        findings.extend(report.stops.iter().cloned());
        for f in &report.findings {
            let text = f.text();
            if !seen.contains(&text) {
                seen.push(text);
                findings.push(Line::Finding(f.clone()));
            }
        }
    }
    // What waits for a builder comes from the one collector `check` counts
    // from (0ccc4bce A), never from a file's report: the builds and the
    // waits before them, the ties of a test or of the brief on a decision
    // out of force. The failures of the brief are findings of the list.
    let work = crate::commands::check::work(
        &r.root,
        &r.root,
        &r.topic_files,
        &r.terms_list,
        &r.led,
        Some(r.ties()),
        &repo::Source::WorkingTree,
        crate::session::role(&r.root),
        r.builds(),
    );
    findings.extend(work.brief_failures.into_iter().map(Line::Finding));
    let tagged = ordered(r, terms_part.as_ref(), &parts, work.waiting);
    findings.extend(
        r.missing()
            .iter()
            .map(|row| Line::Finding(crate::commands::check::satellite_missing_finding(row))),
    );
    findings.extend(unreadable_blame_lines(r));
    Listing {
        findings,
        items: tagged,
    }
}

/// What a bare run prints.
pub(super) fn bare(r: &Records, all: bool, views: Views) -> Vec<Line> {
    if let Some(place) = &r.satellite {
        return satellite(r, place);
    }
    let Listing {
        findings,
        items: tagged,
    } = listing(r);
    if findings.is_empty() && tagged.is_empty() {
        return vec![Line::Record {
            depth: 0,
            text: msg::show_nothing_has_a_move(),
        }];
    }
    let shown = if all {
        tagged.len()
    } else {
        tagged.len().min(CAP)
    };
    let mut lines: Vec<Line> = Vec::new();
    for (_, item) in &tagged[..shown] {
        if let Item::Move(m) = item {
            lines.extend(reads(r, m, views));
        }
    }
    lines.extend(findings);
    for (_, item) in &tagged[..shown] {
        if let Item::Finding(f) = item {
            lines.push(Line::Finding(f.clone()));
        }
    }
    for (_, item) in &tagged[..shown] {
        if let Item::Move(m) = item {
            lines.push(Line::Move(m.clone()));
        }
    }
    if shown < tagged.len() {
        let files: Vec<String> = tagged.iter().map(|(f, _)| f.clone()).collect();
        lines.push(cut_line(shown, &files, &[]));
    }
    lines
}

/// The list a bare run prints, in the one order: the terms file's moves,
/// the builds, then of each topic file its own moves, the builds that wait,
/// and the answers that wait, and last the ties out of force. `parts` hold
/// the reports of the files without their untested decisions, which
/// `waiting` (`check::work`) carries.
fn ordered(
    r: &Records,
    terms: Option<&(String, Report)>,
    parts: &[(String, Report)],
    waiting: Vec<Waiting>,
) -> Vec<(String, Item)> {
    let mut untested: Vec<(String, Move)> = Vec::new();
    let mut ties: Vec<(String, Item)> = Vec::new();
    for w in waiting {
        match w {
            Waiting::Untested { file, mut mv } => {
                moves::with_build_notes(&mut mv, r.notes());
                untested.push((file, mv));
            }
            Waiting::StaleTest { file, finding } | Waiting::BriefComment { file, finding } => {
                ties.push((file, Item::Finding(finding)));
            }
            // The report of the file prints it.
            Waiting::SummarySentence { .. } => {}
        }
    }
    let is_build = |m: &Move| matches!(m.kind, MoveKind::Build { .. });
    let answer_waits = |m: &Move| matches!(m.kind, MoveKind::AnswerWaits { .. });
    let item = |file: &String, m: &Move| (file.clone(), Item::Move(m.clone()));
    let mut list: Vec<(String, Item)> = Vec::new();
    if let Some((file, report)) = terms {
        list.extend(report.moves.iter().map(|m| item(file, m)));
    }
    list.extend(
        untested
            .iter()
            .filter(|(_, m)| is_build(m))
            .map(|(f, m)| item(f, m)),
    );
    for (file, report) in parts {
        list.extend(
            report
                .moves
                .iter()
                .filter(|m| !answer_waits(m))
                .map(|m| item(file, m)),
        );
        list.extend(
            untested
                .iter()
                .filter(|(f, m)| f == file && !is_build(m))
                .map(|(f, m)| item(f, m)),
        );
        list.extend(
            report
                .moves
                .iter()
                .filter(|m| answer_waits(m))
                .map(|m| item(file, m)),
        );
    }
    list.extend(ties);
    list
}

/// One thing of the list a bare run prints: a move, or a finding whose
/// move its own line names (a tie out of force).
pub(crate) enum Item {
    Move(Move),
    Finding(Finding),
}

/// The line that closes a list cut at `shown` of `files.len()`: the count of
/// `files` per file, the most first, and the command for the rest, `adr show
/// --all` with the `words` the run was given.
pub(super) fn cut_line(shown: usize, files: &[String], words: &[String]) -> Line {
    let mut per_file: Vec<(String, usize)> = Vec::new();
    for f in files {
        match per_file.iter_mut().find(|(g, _)| g == f) {
            Some((_, n)) => *n += 1,
            None => per_file.push((f.clone(), 1)),
        }
    }
    per_file.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    let mut given: Vec<&str> = vec!["show", "--all"];
    given.extend(words.iter().map(String::as_str));
    Line::Record {
        depth: 0,
        text: msg::show_cut(
            shown,
            files.len(),
            Some(&per_file),
            &crate::moves::command(&given).to_string(),
        ),
    }
}

/// A satellite prints the findings and notes of its own report at the working
/// tree (per "What does check in a satellite read the record from?"): no
/// untested decision and no move; what waits for a builder is listed whole.
fn satellite(r: &Records, place: &crate::satellite::Place) -> Vec<Line> {
    let report = crate::commands::check::satellite_report(place, false, None, Some(r.ties()));
    let mut lines: Vec<Line> = report
        .stops
        .into_iter()
        .map(|s| out::refusal(Command::Check, &s))
        .collect();
    lines.extend(
        report
            .failures
            .into_iter()
            .chain(report.waiting.iter().filter_map(Waiting::tie).cloned())
            .map(Line::Finding),
    );
    if lines.is_empty() {
        lines.push(Line::Record {
            depth: 0,
            text: msg::show_nothing_has_a_move(),
        });
    }
    lines
}

/// The thing the move `m` is for and what the move reads of it: an answer,
/// the question and its body; the approval of a file, the file's status and
/// the entries it holds beyond its latest approval; the approval of an
/// entry of the terms file, the entry. A build is read from the decision its
/// own line names.
fn reads(r: &Records, m: &Move, views: Views) -> Vec<Line> {
    match (&m.kind, subject(m)) {
        (MoveKind::Answer { .. }, For::Id(id)) => answered_for(r, id, views),
        (_, For::File(path)) => approval_of(r, path, views),
        (_, For::Term(name)) => r
            .terms_file
            .as_ref()
            .and_then(|tf| tf.terms.iter().find(|t| t.name == name))
            .map(|t| vec![Line::entry(0, Entry::of_term(t))])
            .unwrap_or_default(),
        _ => Vec::new(),
    }
}

/// The asked question `id` with its body and the reader's words under it.
fn answered_for(r: &Records, id: &str, views: Views) -> Vec<Line> {
    for rf in &r.topic_files {
        let Some(idx) = rf.sections.iter().position(|s| s.id.as_deref() == Some(id)) else {
            continue;
        };
        let sec = &rf.sections[idx];
        let st = status::question_status_in(&r.led, rf, sec);
        let mut lines = vec![Line::entry(0, Entry::of_section(&r.led, rf, sec))];
        lines.extend(reference_and_body_lines(
            &record::question_lines(rf, sec),
            st,
            r.names(),
            false,
        ));
        lines.extend(reader_lines(
            r,
            rf,
            idx,
            views.reader,
            &plan::BodyIndex::of(rf),
        ));
        return lines;
    }
    Vec::new()
}

/// The file at `path` and what its approval signs.
fn approval_of(r: &Records, path: &str, views: Views) -> Vec<Line> {
    if let Some(rf) = r.topic_files.iter().find(|rf| rf.rel == path) {
        let parts = parts_of(r, rf, views, true);
        let mut lines = parts.listing;
        lines.extend(parts.stays_current.iter().map(Stays::line));
        return lines;
    }
    if path == repo::TERMS_PATH {
        return match &r.terms_file {
            Some(tf) => terms_file_lines(r, tf, status::terms_file_status(&r.led, tf), true),
            None => Vec::new(),
        };
    }
    if let Some(e) = r.blame().entries().iter().find(|e| e.rel() == path) {
        return vec![blame_file_status_line(e)];
    }
    vec![file_status(path, FileStatus::Removed)]
}
