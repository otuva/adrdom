//! What the listing with no argument reads of the records beside the topic files: the files that cannot be read, the removed topic files and the blame files, and the findings of a topic file once.
use super::file::file_status;
use super::findings::{blame_report, removed_report, topic_file_report_with};
use super::Records;
use crate::moves::{self, Report};
use crate::msg::{self};
use crate::out::{self, Line};
use crate::record::RecordFile;
use crate::rules::Command;
use crate::rules::{self, Finding};
use crate::status::FileStatus;

/// The findings of the blame files that cannot be read.
pub(super) fn unreadable_blame_lines(r: &Records) -> Vec<Line> {
    r.unreadable_blame_files()
        .iter()
        .map(|(rel, _)| out::refusal(Command::Show, &msg::blame_file_unreadable(rel)))
        .collect()
}

/// The findings of the topic files that cannot be read.
pub(crate) fn unreadable_topic_lines(r: &Records) -> Vec<Line> {
    r.unreadable_topic_files
        .iter()
        .map(|(rel, e)| out::refusal(Command::Show, &msg::topic_file_unreadable(rel, e)))
        .collect()
}

/// The findings and moves of `rf` as the listing prints them, and the file's
/// own judgement as `moves::of_topic_file_judged` returns it: a finding on
/// the terms file (while that file's own lines stand) and a finding an
/// earlier file printed (`printed`) are left out. `builds` is whether an
/// untested decision has a build move in it (`moves::untested`).
pub(crate) fn listed_report_judged(
    r: &Records,
    rf: &RecordFile,
    printed: &mut Vec<String>,
    builds: bool,
) -> (Report, Vec<Finding>) {
    let (mut report, judged) = topic_file_report_with(r, rf, r.ties(), builds);
    report.findings.retain(|f| {
        let text = f.text();
        if f.subject == rules::Subject::TermsFile && r.terms_file.is_some()
            || printed.contains(&text)
        {
            return false;
        }
        printed.push(text);
        true
    });
    // The terms file's own report names the commit that waits on it.
    if r.terms_file.is_some() {
        report
            .moves
            .retain(|m| m.kind != moves::MoveKind::CommitWaits);
    }
    (report, judged)
}

/// What the page lists after the topic files: each removed topic file with
/// its report, each blame file with a report, and the blame files that
/// cannot be read.
pub(crate) fn rest(r: &Records) -> Vec<Line> {
    let mut lines = Vec::new();
    for rel in r.removed_topic_files() {
        lines.push(file_status(&rel, FileStatus::Removed));
        lines.extend(out::report(&removed_report(r, &rel)));
    }
    for e in r.blame().entries() {
        let report = blame_report(r, e);
        if !out::report(&report).is_empty() {
            lines.push(file_status(e.rel(), e.status));
            lines.extend(out::report(&report));
        }
    }
    lines.extend(unreadable_blame_lines(r));
    lines
}
