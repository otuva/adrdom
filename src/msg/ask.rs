//! The messages of `approve` and the lines of its summary.

use super::*;

// --- ask.rs -----------------------------------------------------------------

pub fn missing_answer_set(dependent: &Entry, target: &Entry) -> Said {
    said(
        &rule::DEPENDS_ENTRY_HAS_ANSWER_SET,
        format!(
            "{} depends on {} without an answer set",
            dependent.inline(),
            target.inline()
        ),
        Next::agent(Act::Writes(Part::AnswerSet))
            .and_owner_runs(command(&["approve", &dependent.file])),
    )
}

/// An answered or refused question whose changed depends line names a
/// question of its file with no decision: open, asked or refused (per "What
/// does change the depends line of an answered question?" and "Does answer
/// take a question standing on a question that has no decision?").
pub fn closed_on_undecided_question(dependent: &Entry, target: &Entry) -> Said {
    said(
        &rule::CLOSED_STANDS_ON_DECISIONS,
        format!(
            "{} is closed and depends on {}, which has no decision",
            dependent.inline(),
            target.inline()
        ),
        Next::agent(Act::Removes(Part::Entry))
            .and_owner_runs(command(&["approve", &dependent.file])),
    )
}

/// A `depends:` entry that names what an earlier entry of the same line
/// already names, written another way.
pub fn depends_names_twice(dependent: &Entry, entry: &str) -> Said {
    said(
        &rule::DEPENDS_ENTRY_ONCE,
        format!(
            "{}: the depends entry \"{}\" names what an earlier entry of the line names",
            dependent.inline(),
            entry
        ),
        Next::agent(Act::Removes(Part::Entry)),
    )
}

/// A depends line naming terms beside questions.
pub fn depends_line_two_kinds(dependent: &Entry) -> Said {
    said(
        &rule::DEPENDS_LINE_ONE_KIND,
        format!(
            "{}: the depends line names terms beside questions",
            dependent.inline()
        ),
        Next::agent(Act::Removes(Part::Entry)),
    )
}

/// A supersedes line naming one decision twice.
pub fn supersedes_names_twice(q: &Entry, entry: &str) -> Said {
    said(
        &rule::SUPERSEDES_ENTRY_ONCE,
        format!(
            "{}: the supersedes entry \"{}\" names what an earlier entry of the line names",
            q.inline(),
            entry
        ),
        Next::agent(Act::Removes(Part::Entry)),
    )
}

pub fn set_on_term(dependent: &Entry) -> Said {
    said(
        &rule::ANSWER_SET_NOT_ON_TERM,
        format!(
            "{} depends on a term under an answer set",
            dependent.inline()
        ),
        Next::agent(Act::Removes(Part::AnswerSet))
            .and_owner_runs(command(&["approve", &dependent.file])),
    )
}

pub fn set_on_answered_question(dependent: &Entry, target: &Entry) -> Said {
    said(
        &rule::ANSWER_SET_ON_OPEN_QUESTION_ONLY,
        format!(
            "{} depends on {}, which is answered, under an answer set",
            dependent.inline(),
            target.inline()
        ),
        Next::agent(Act::Removes(Part::AnswerSet))
            .and_owner_runs(command(&["approve", &dependent.file])),
    )
}

pub fn question_without_body(q: &Entry) -> Said {
    said(
        &rule::QUESTION_HAS_BODY,
        q.inline(),
        Next::agent(Act::Writes(Part::Body(vec![q.clone()]))),
    )
}
