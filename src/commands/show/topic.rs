//! The file form of a topic file: each question as its entry, then what the move on it reads and what it holds beyond its latest approval.
use super::file::{
    change_entry, change_lines, change_status, reference_and_body, topic_file_status_line,
};
use super::findings::topic_file_report;
use super::whole::binds;
use super::{Records, Views};
use crate::approval::{self};
use crate::entry::Entry;
use crate::msg::{self};
use crate::out::{self, Line, Status};
use crate::plan;
use crate::record::{self, RecordFile};
use crate::status::{self, QuestionStatus};
use crate::terms::{self, Term};
use crate::view::named;
use std::collections::HashMap;

/// One topic file: its status, its topic summary (marked line by line when
/// beyond its latest approval), every question, every question of the
/// approved plan struck from it, then its moves.
pub(super) fn topic_file(r: &Records, rf: &RecordFile, views: Views) -> Vec<Line> {
    let mut lines = topic_file_lines(r, rf, views);
    lines.extend(out::report(&topic_file_report(r, rf)));
    lines
}

/// A topic file in the file form without its findings and moves, for a
/// caller that holds the file's report already: the listing, then the
/// decisions that stay current through a changed depends line.
pub(super) fn topic_file_lines(r: &Records, rf: &RecordFile, views: Views) -> Vec<Line> {
    let TopicFileLines {
        mut listing,
        stays_current,
    } = parts_of(r, rf, views, false);
    listing.extend(stays_current.iter().map(Stays::line));
    listing
}

/// The line a topic summary is printed under: what the lines after it are and
/// what binds (`msg::show_summary_explains`).
fn summary_explains() -> Line {
    Line::Record {
        depth: 0,
        text: msg::show_summary_explains(),
    }
}

/// The line on what binds, then the sentences of the topic summary of `rf`
/// under it (per "What does show print of a topic file?", 8563f049 A, and
/// "Does the tool print what binds where it prints text of the record that
/// does not?", 323021f1 A). The line stands above the sentences: a reader
/// knows what they are before it reads them. The names on its `decisions:`
/// lines are left out: the questions printed after it are those decisions.
/// Nothing for a file with no topic summary.
pub(crate) fn summary_lines(rf: &RecordFile) -> Vec<Line> {
    let summary = record::topic_summary(rf);
    if !summary.is_written() {
        return Vec::new();
    }
    let mut lines = vec![summary_explains()];
    lines.extend(summary.sentences.into_iter().map(|s| Line::Record {
        depth: 1,
        text: s.text,
    }));
    lines
}

/// The file form of a topic file without its findings and moves, in two
/// parts: the listing, and apart from every other change of the plan, one
/// line for each decision that stays current through a changed depends line
/// (per "What does the owner see of a decision that stays current through a
/// changed depends line?"). The terminal prints the second after the first;
/// the page shows it as a block of its own.
pub(crate) struct TopicFileLines {
    pub(crate) listing: Vec<Line>,
    pub(crate) stays_current: Vec<Stays>,
}

/// A decision that stays current through a changed depends line.
pub(crate) struct Stays {
    pub(crate) decision: Entry,
    /// The superseded questions its line stood on and stands on no more.
    pub(crate) off: Vec<Entry>,
    /// The question whose supersedes line carries it, and the answers it
    /// stays current under.
    pub(crate) carried: Option<(Entry, record::AnswerSet)>,
}

impl Stays {
    pub(crate) fn line(&self) -> Line {
        Line::Record {
            depth: 0,
            text: msg::show_stays_current(
                &self.off,
                &self.decision,
                self.carried.as_ref().map(|(by, set)| (by, set)),
            ),
        }
    }
}

/// What the approval of `rf` reads, in the two parts of the file form.
pub(crate) fn approval_parts(r: &Records, rf: &RecordFile) -> TopicFileLines {
    parts_of(r, rf, Views::default(), true)
}

/// `TopicFileLines` of `rf`; with `open_only`, a question answered and
/// unchanged since its approval is left out: what the approval of the file
/// reads (per "What does the tool print of a thing in the records that has
/// a move?", 91c63162 A).
pub(super) fn parts_of(
    r: &Records,
    rf: &RecordFile,
    views: Views,
    open_only: bool,
) -> TopicFileLines {
    let led = &r.led;
    let mut lines = vec![topic_file_status_line(led, rf)];
    let changes = approval::topic_file(&r.root, rf, &r.topic_files, led);
    match &changes.summary {
        Some(summary) => {
            lines.push(change_status(
                "topic summary",
                Status::File(summary.status),
                Some(summary),
            ));
            if crate::state::holds_a_decision(led, rf) {
                lines.push(summary_explains());
            }
            lines.extend(change_lines(summary, None, r.names()));
        }
        None if !open_only => lines.extend(summary_lines(rf)),
        None => {}
    }
    let shown = (views.neighbours)
        .then(|| plan::load_shown_with(rf, &r.terms_list, led, &r.index().planning));
    // Built on the first question that reads the reader's words.
    let by_body = std::cell::OnceCell::new();
    for (i, sec) in rf.sections.iter().enumerate() {
        let st = status::question_status(led, sec);
        let change = changes.questions.get(i).and_then(Option::as_ref);
        // A superseded question is read by no move and is not listed; one
        // changed since its approval is what approve reads, and prints
        // marked as every change does. An answered one with nothing beyond
        // its approval prints as its entry alone.
        if st == QuestionStatus::Superseded && change.is_none() {
            continue;
        }
        if open_only && is_answered(st) && change.is_none() {
            continue;
        }
        lines.push(change_entry(Entry::of_section(led, rf, sec), change));
        match change {
            Some(change) => {
                // A decision printed with its Why and Costs says what binds,
                // here too.
                if crate::state::is_told(led, rf, sec) {
                    lines.push(binds());
                }
                lines.extend(change_lines(
                    change,
                    Some(&format!("### {}", sec.heading_text)),
                    r.names(),
                ))
            }
            None => lines.extend(reference_and_body_lines(
                &record::question_lines(rf, sec),
                st,
                r.names(),
                !is_answered(st),
            )),
        }
        if views.reader || !is_answered(st) {
            lines.extend(reader_lines(
                r,
                rf,
                i,
                views.reader,
                by_body.get_or_init(|| plan::BodyIndex::of(rf)),
            ));
        }
        if views.neighbours
            && matches!(
                st,
                QuestionStatus::NoBody | QuestionStatus::NotAsked | QuestionStatus::Asked
            )
        {
            if let Some(q) = shown
                .as_ref()
                .and_then(|p| p.questions.iter().find(|q| q.heading == sec.heading_text))
            {
                lines.extend(plan::neighbour_lines(q).into_iter().map(|l| Line::Record {
                    depth: 1,
                    text: l.trim_start().to_string(),
                }));
            }
        }
    }
    if changes.struck_unsure {
        lines.push(Line::Record {
            depth: 0,
            text: msg::show_struck_unsure(),
        });
    }
    for struck in &changes.struck {
        let change = &struck.change;
        // A struck question whose approved text no commit holds is named by
        // the heading its asked row carries, when it was asked.
        let name = struck
            .heading
            .clone()
            .or_else(|| r.book().of_id(&struck.id).map(|e| e.name));
        match &name {
            Some(name) => lines.push(change_entry(
                Entry {
                    id: Some(struck.id.clone()),
                    name: name.clone(),
                    file: rf.rel.clone(),
                    tail: crate::entry::Tail::Status(Status::File(change.status)),
                },
                Some(change),
            )),
            None => lines.push(change_status(
                &struck.id,
                Status::File(change.status),
                Some(change),
            )),
        }
        if let Some(to) = &struck.moved_to {
            lines.push(Line::Record {
                depth: 1,
                text: msg::show_moved_to(to),
            });
        }
        lines.extend(change_lines(
            change,
            Some(&format!("### {}", name.as_deref().unwrap_or(&struck.id))),
            r.names(),
        ));
    }
    let stays_current = changes
        .stays_current
        .iter()
        .map(|d| Stays {
            decision: Entry::of_heading(led, rf, &d.heading),
            off: d.off.iter().filter_map(|id| r.book().of_id(id)).collect(),
            carried: d
                .carried
                .as_ref()
                .map(|c| (Entry::of_heading(led, rf, &c.by), c.set.clone())),
        })
        .collect();
    TopicFileLines {
        listing: out::listing(&rf.rel, lines),
        stays_current,
    }
}

/// A question's reference lines with identifiers turned back into words,
/// and its body when it is asked: what the file form prints under a
/// question approved as it stands, what approve and answer read.
/// `show_refs` is whether the reference lines print: those of an answered
/// question do not (per "Does show print an answered question's reference
/// lines?", 852f2fcc A); they print when it is asked for whole.
pub(super) fn reference_and_body_lines(
    qlines: &[String],
    st: QuestionStatus,
    names: &HashMap<String, String>,
    show_refs: bool,
) -> Vec<Line> {
    // The `id:` line is printed only as part of a change (what approve signs
    // beyond its latest approval), never in the listing of a question.
    let qlines: Vec<String> = qlines
        .iter()
        .filter(|l| !l.starts_with("id: "))
        .cloned()
        .collect();
    let (refs, body) = reference_and_body(&qlines);
    let refs: Vec<String> = if show_refs { refs } else { Vec::new() };
    let body = if st == QuestionStatus::Asked {
        body
    } else {
        Vec::new()
    };
    refs.iter()
        .map(|l| Line::Record {
            depth: 1,
            text: named(l, names),
        })
        .chain(body.iter().map(|l| Line::Record {
            depth: 1,
            text: l.clone(),
        }))
        .collect()
}

/// Whether the owner has acted on the question: picked an option or
/// refused it. A superseded question was answered first.
pub(super) fn is_answered(st: QuestionStatus) -> bool {
    matches!(
        st,
        QuestionStatus::Answered | QuestionStatus::Refused | QuestionStatus::Superseded
    )
}

/// The reader's words under question `idx` of `rf`: with `all`, every word
/// on every neighbour, the reason a line under at depth 2; otherwise the
/// neighbours the reader marked `inconsistent`, `same` or `closes` with its
/// letter that the question's `supersedes:` line does not name (per "What
/// does show print of the word a reader gave on a question?", 4e2c1edd A). A
/// view: no move stands on a line.
pub(super) fn reader_lines(
    r: &Records,
    rf: &RecordFile,
    idx: usize,
    all: bool,
    by_body: &plan::BodyIndex,
) -> Vec<Line> {
    let words = r
        .index()
        .planning
        .reader_words(rf, idx, &r.terms_list, &r.led, by_body);
    let mut lines = Vec::new();
    for w in words {
        if all {
            lines.push(Line::Word {
                word: w.word,
                entry: w.entry,
            });
            lines.push(Line::Record {
                depth: 2,
                text: w.reason,
            });
        } else if w.is_shown() {
            lines.push(Line::Word {
                word: w.word,
                entry: w.entry,
            });
        }
    }
    lines
}

/// The current decisions that stand on the term `t`, as entries: those
/// whose terms line pairs a word to it, or whose depends line names it, by
/// its identifier or by its name or an alias.
pub(crate) fn term_dependents(r: &Records, t: &Term) -> Vec<Entry> {
    let mut out = Vec::new();
    for rf in &r.topic_files {
        for sec in rf
            .sections
            .iter()
            .filter(|s| status::question_status(&r.led, s) == QuestionStatus::Answered)
        {
            let on_terms_line = t.id.as_deref().is_some_and(|id| {
                sec.terms_line
                    .and_then(|i| rf.lines.get(i))
                    .and_then(|l| terms::parse_terms_line(l))
                    .is_some_and(|pairs| pairs.iter().any(|(_, tid)| tid == id))
            });
            let on_depends_line = sec
                .depends
                .iter()
                .any(|d| crate::depends::entry_names_term(d, t));
            if on_terms_line || on_depends_line {
                out.push(Entry::of_section(&r.led, rf, sec));
            }
        }
    }
    out
}
