//! The rules on the topic summary of a topic file.
use super::{Class, Finding, Subject};
use crate::entry::{Book, Entry};
use crate::ledger::Ledger;
use crate::msg;
use crate::record::{self, RecordFile};
use crate::state::{self, SummaryName};
use crate::tells;

/// Every fault of the text above the first question of `rf` (per "What is
/// the shape of a topic file?", 58483c6b A, "Does every sentence of a topic
/// summary come from a decision?", 11e89c94 A, and "What is the word limit of
/// a topic summary?", dbed7677 A).
///
/// A file with a decision and no topic summary earns one finding, a text that
/// names no decision counting as none; while a question of the file waits for
/// its answer it earns none, since the answer changes what the summary tells.
/// A sentence whose decision left force is no fault here
/// (`stale_summary_sentences`).
pub(super) fn summary_findings(
    rel: &str,
    rf: &RecordFile,
    book: &Book,
    led: &Ledger,
) -> Vec<Finding> {
    let summary = record::topic_summary(rf);
    let parse = |said| Finding::said(Class::Parse, said);
    if !summary.is_written() && summary.loose.is_empty() {
        let first = summary.sentences.first().map(|s| s.line);
        if state::holds_a_decision(led, rf) {
            if answer_waits(rf, led) {
                return Vec::new();
            }
            return vec![parse(match first {
                None => msg::topic_summary_missing(rel),
                Some(line) => msg::topic_summary_names_no_decision(rel, line),
            })];
        }
        return first
            .map(|line| parse(msg::topic_summary_without_decision(rel, line)))
            .into_iter()
            .collect();
    }
    let mut out = Vec::new();
    for sentence in &summary.sentences {
        let count = crate::terms::sentence_count(&sentence.text);
        if count > 1 {
            out.push(parse(msg::summary_line_holds_sentences(
                rel,
                sentence.line,
                count,
            )));
        }
        let Some(decisions) = &sentence.decisions else {
            out.push(parse(msg::summary_sentence_names_no_decision(
                rel,
                sentence.line,
            )));
            continue;
        };
        if decisions.entries.is_empty() {
            out.push(parse(msg::decisions_line_is_empty(rel, decisions.line)));
        }
        for entry in &decisions.entries {
            if state::summary_name(led, rf, entry) == SummaryName::Unknown {
                out.push(parse(msg::decisions_entry_is_no_decision(
                    rel,
                    decisions.line,
                    entry,
                    book.of_id(entry).as_ref(),
                )));
            }
        }
    }
    for &line in &summary.loose {
        out.push(parse(msg::decisions_line_under_no_sentence(rel, line)));
    }
    let words = summary.words();
    if words > tells::SUMMARY_WORD_LIMIT && !state::context_approved(led, rf, rel) {
        out.push(Finding::said(
            Class::Tells,
            msg::topic_summary_too_long(rel, words),
        ));
    }
    out
}

/// Whether a question of `rf` is asked and not yet answered.
fn answer_waits(rf: &RecordFile, led: &Ledger) -> bool {
    rf.sections.iter().any(|sec| {
        sec.id
            .as_deref()
            .and_then(|id| led.latest_state(id))
            .is_some_and(|r| r.event == "asked")
    })
}

/// The sentences of the topic summary of `rf` that name a decision that left
/// force, each with the decisions of this file that took its place. No
/// command stops on one: the owner's answer is what made it so, and `check`
/// counts them (per "What does check print of a finding that waits for a
/// builder?", 0ccc4bce A, one count line for each kind).
pub fn stale_summary_sentences(
    rel: &str,
    rf: &RecordFile,
    book: &Book,
    led: &Ledger,
) -> Vec<Finding> {
    let mut out = Vec::new();
    for sentence in record::topic_summary(rf).sentences {
        let entries = sentence.decisions.map(|d| d.entries).unwrap_or_default();
        let left: Vec<String> = entries
            .iter()
            .filter_map(|e| match state::summary_name(led, rf, e) {
                SummaryName::Left(id) => Some(id),
                _ => None,
            })
            .collect();
        if left.is_empty() {
            continue;
        }
        let mut now: Vec<String> = Vec::new();
        for id in left
            .iter()
            .flat_map(|id| state::current_successors(led, id))
        {
            let here = rf.place_of_id(&id).is_some();
            if here && !now.contains(&id) {
                now.push(id);
            }
        }
        let entries_of =
            |ids: &[String]| -> Vec<Entry> { ids.iter().map(|id| book.entry(id)).collect() };
        out.push(
            Finding::said(
                Class::Parse,
                msg::summary_sentence_left_force(
                    rel,
                    sentence.line,
                    &sentence.text,
                    &entries_of(&left),
                    entries_of(&now),
                    !state::holds_a_decision(led, rf),
                ),
            )
            .about(Subject::TopicFile(rel.to_string())),
        );
    }
    out
}
