//! What a move is for, and the findings and moves of the things a command
//! printed: a command that prints some things prints the moves of those
//! alone (per "What does the tool print of a thing in the records that has a
//! move?", 91c63162 A) and reads the test ties of the decisions it printed
//! alone (per "Does a command read the records for what it does not print?",
//! 39745cad A).
use super::findings::{terms_report, topic_file_report_with};
use super::Records;
use crate::entry::Entry;
use crate::moves::{Move, MoveKind, Report};
use crate::out::{self, Line};
use crate::record::{RecordFile, Section};
use crate::rules::{Finding, Subject};
use crate::status::{self, QuestionStatus};
use crate::terms::Term;

/// What a move is for: the one place a kind of move is read for its subject.
pub(super) enum For<'a> {
    /// A question, by its identifier.
    Id(&'a str),
    /// A question, by its entry.
    Entry(&'a Entry),
    /// Questions, by their entries.
    Entries(&'a [Entry]),
    /// A file, by its path.
    File(&'a str),
    /// A term, by its name.
    Term(&'a str),
    /// Nothing a command prints as an entry.
    Nothing,
}

pub(super) fn subject(m: &Move) -> For<'_> {
    match &m.kind {
        MoveKind::Answer { id, .. } => For::Id(id),
        MoveKind::Build { entry }
        | MoveKind::AnswerWaits { entry, .. }
        | MoveKind::Refused { entry }
        | MoveKind::BuildWaits { entry, .. }
        | MoveKind::BuildWaitsRefused { entry, .. }
        | MoveKind::BuildWaitsTiers { entry } => For::Entry(entry),
        MoveKind::WriteBodies { questions } => For::Entries(questions),
        MoveKind::Approve { path } => For::File(path),
        MoveKind::ApproveEntry { name } => For::Term(name),
        _ => For::Nothing,
    }
}

/// A question a command printed: its file, its place in it.
pub(super) type Printed<'a> = (&'a RecordFile, usize);

/// Whether the move `m` is for the question `sec` of `rf`: the move names it,
/// or is the approval of its file while the question waits for it.
fn is_for(m: &Move, rf: &RecordFile, sec: &Section, st: QuestionStatus) -> bool {
    match subject(m) {
        For::Id(id) => sec.id.as_deref() == Some(id),
        For::Entry(e) => names(e, rf, sec),
        For::Entries(es) => es.iter().any(|e| names(e, rf, sec)),
        For::File(path) => {
            path == rf.rel
                && matches!(
                    st,
                    QuestionStatus::NoBody
                        | QuestionStatus::NotAsked
                        | QuestionStatus::ChangedSinceAsked
                )
        }
        For::Term(_) | For::Nothing => false,
    }
}

/// Whether `e` is the question `sec` of `rf`: by identifier when it has one,
/// else by heading in its file.
fn names(e: &Entry, rf: &RecordFile, sec: &Section) -> bool {
    match &e.id {
        Some(id) => sec.id.as_deref() == Some(id.as_str()),
        None => e.file == rf.rel && e.name == sec.heading_text,
    }
}

/// The findings and moves of the questions `questions` and the terms
/// `terms`, as `out::report` prints them: those whose subject is a thing
/// printed, judged with the test ties of the printed decisions alone. A
/// finding about a file as a whole names no question and is left out.
pub(super) fn of_printed(r: &Records, questions: &[Printed], terms: &[&Term]) -> Vec<Line> {
    let status_of = |rf: &RecordFile, sec: &Section| status::question_status_in(&r.led, rf, sec);
    let answered: Vec<&str> = questions
        .iter()
        .filter(|(rf, i)| status_of(rf, &rf.sections[*i]) == QuestionStatus::Answered)
        .filter_map(|(rf, i)| rf.sections[*i].id.as_deref())
        .collect();
    let mut merged = Report::default();
    if !questions.is_empty() {
        let ties = r.ties_of(&answered);
        let mut done: Vec<&str> = Vec::new();
        for (rf, _) in questions {
            if done.contains(&rf.rel.as_str()) {
                continue;
            }
            done.push(&rf.rel);
            let mine: Vec<usize> = questions
                .iter()
                .filter(|(f, _)| f.rel == rf.rel)
                .map(|(_, i)| *i)
                .collect();
            let (report, _) = topic_file_report_with(r, rf, &ties, r.builds());
            let report = of_questions(r, &report, rf, &mine);
            merged.moves.extend(report.moves);
            merged.findings.extend(report.findings);
        }
    }
    if let (Some(tf), false) = (&r.terms_file, terms.is_empty()) {
        let (_, report) = terms_report(r, tf);
        merged.moves.extend(report.moves.into_iter().filter(|m| {
            matches!(subject(m), For::Term(name)
                if terms.iter().any(|t| t.name.eq_ignore_ascii_case(name)))
        }));
    }
    dedupe(&mut merged.findings);
    out::report(&merged)
}

/// The findings and moves of `report`, the report of `rf`, whose subject is
/// one of the questions `mine` of it.
fn of_questions(r: &Records, report: &Report, rf: &RecordFile, mine: &[usize]) -> Report {
    let is_mine = |m: &Move| {
        mine.iter().any(|i| {
            let sec = &rf.sections[*i];
            is_for(m, rf, sec, status::question_status_in(&r.led, rf, sec))
        })
    };
    let names_mine = |f: &Finding| {
        f.subject == Subject::TopicFile(rf.rel.clone())
            && mine.iter().any(|i| f.sections.contains(i))
    };
    Report {
        stops: Vec::new(),
        findings: report
            .findings
            .iter()
            .filter(|f| names_mine(f))
            .cloned()
            .collect(),
        moves: report
            .moves
            .iter()
            .filter(|m| is_mine(m))
            .cloned()
            .collect(),
    }
}

/// The findings and moves of the question `idx` of `rf` in `report`, the
/// report of `rf` a caller holds already: the lines `show` prints last of a
/// question asked for whole.
pub(crate) fn of_question(r: &Records, report: &Report, rf: &RecordFile, idx: usize) -> Vec<Line> {
    let mut mine = of_questions(r, report, rf, &[idx]);
    dedupe(&mut mine.findings);
    out::report(&mine)
}

fn dedupe(findings: &mut Vec<Finding>) {
    let mut seen: Vec<String> = Vec::new();
    findings.retain(|f| {
        let text = f.text();
        let fresh = !seen.contains(&text);
        seen.push(text);
        fresh
    });
}
