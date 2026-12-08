//! The findings and moves of each file, computed once for the terminal and the page.
use super::Records;
use crate::blame;
use crate::moves::{self, Report};
use crate::record::RecordFile;
use crate::rules::Command;
use crate::rules::{self, Finding};
use crate::status::{self, FileStatus};
use crate::terms::TermsFile;
use std::collections::HashMap;

// --- findings and moves -----------------------------------------------------

pub(crate) fn topic_file_report(r: &Records, rf: &RecordFile) -> Report {
    topic_file_report_judged(r, rf).0
}

/// The findings and moves of a topic file (`moves::of_topic_file_judged`),
/// each move and finding with the planner notes its move is for
/// (`moves::with_notes`), and the file's own judgement.
pub(crate) fn topic_file_report_judged(r: &Records, rf: &RecordFile) -> (Report, Vec<Finding>) {
    topic_file_report_with(r, rf, r.ties(), r.builds())
}

/// `topic_file_report_judged` with the test ties `ties` in place of every
/// tie of the repository: a command that prints some things reads the ties
/// of those alone (per "Does a command read the records for what it does not
/// print?", 39745cad A), and every decision beside them reads as untested.
pub(super) fn topic_file_report_with(
    r: &Records,
    rf: &RecordFile,
    ties: &HashMap<String, Vec<String>>,
    builds: bool,
) -> (Report, Vec<Finding>) {
    let (mut report, judged) = moves::of_topic_file_judged(
        &r.root,
        rf,
        &r.topic_files,
        &r.terms_list,
        &r.led,
        ties,
        r.index(),
        builds,
    );
    moves::with_notes(&mut report, rf, r.notes());
    (report, judged)
}

pub(super) fn removed_report(r: &Records, rel: &str) -> Report {
    moves::of_removed_topic_file(
        rel,
        rules::judge_removed_topic_file(&r.root, rel, &r.led, &r.present_ids()),
    )
}

/// The status of the terms file and its findings and moves
/// (`moves::of_terms_file`), judged as `approve` judges it.
pub(crate) fn terms_report(r: &Records, tf: &TermsFile) -> (FileStatus, Report) {
    let st = status::terms_file_status(&r.led, tf);
    let Some(minted) = r.minted_terms() else {
        return (st, Report::default());
    };
    if st == FileStatus::Approved {
        return (st, Report::default());
    }
    let findings = rules::terms_file_findings(&r.root, &r.topic_files, minted, &r.led);
    let waiting: Vec<String> = crate::state::waiting_terms(&r.led, tf)
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    let gates = rules::entry_gates(
        &r.root,
        &crate::repo::Source::WorkingTree,
        &r.topic_files,
        tf,
        &minted.terms,
        &r.led,
    );
    (st, moves::of_terms_file(findings, gates, st, &waiting))
}

/// The findings and moves of a blame file (`moves::of_blame_file`).
pub(super) fn blame_report(r: &Records, e: &blame::Entry) -> Report {
    moves::of_blame_file(&r.root, e, r.blame(), Command::Show)
}
