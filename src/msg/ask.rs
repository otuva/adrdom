//! The messages of `approve` and the lines of its summary.

use super::*;

// --- ask.rs -----------------------------------------------------------------

pub fn missing_answer_set(rel: &str, dependent: &str, target: &str) -> Said {
    said(
        &rule::DEPENDS_ENTRY_HAS_ANSWER_SET,
        format!(
            "{}: \"{}\" depends on \"{}\" without an answer set",
            rel, dependent, target
        ),
        Next::agent(Act::Writes(Part::AnswerSet)).and_owner_runs(command(&["approve", rel])),
    )
}

/// An answered or refused question whose changed depends line names a
/// question of its file with no decision: open, asked or refused (per "What
/// does change the depends line of an answered question?" and "Does answer
/// take a question standing on a question that has no decision?").
pub fn closed_on_undecided_question(rel: &str, dependent: &str, target: &str) -> Said {
    said(
        &rule::CLOSED_STANDS_ON_DECISIONS,
        format!(
            "{}: \"{}\" is closed and depends on \"{}\", which has no decision",
            rel, dependent, target
        ),
        Next::agent(Act::Removes(Part::Entry)).and_owner_runs(command(&["approve", rel])),
    )
}

/// A `depends:` entry that names what an earlier entry of the same line
/// already names, written another way.
pub fn depends_names_twice(rel: &str, dependent: &str, entry: &str) -> Said {
    said(
        &rule::DEPENDS_ENTRY_ONCE,
        format!(
            "{}: \"{}\": the depends entry \"{}\" names what an earlier entry of the line names",
            rel, dependent, entry
        ),
        Next::agent(Act::Removes(Part::Entry)),
    )
}

/// A depends line naming terms beside questions.
pub fn depends_line_two_kinds(rel: &str, dependent: &str) -> Said {
    said(
        &rule::DEPENDS_LINE_ONE_KIND,
        format!(
            "{}: \"{}\": the depends line names terms beside questions",
            rel, dependent
        ),
        Next::agent(Act::Removes(Part::Entry)),
    )
}

/// A supersedes line naming one decision twice.
pub fn supersedes_names_twice(rel: &str, heading: &str, entry: &str) -> Said {
    said(
        &rule::SUPERSEDES_ENTRY_ONCE,
        format!(
            "{}: \"{}\": the supersedes entry \"{}\" names what an earlier entry of the line names",
            rel, heading, entry
        ),
        Next::agent(Act::Removes(Part::Entry)),
    )
}

pub fn set_on_term(rel: &str, dependent: &str) -> Said {
    said(
        &rule::ANSWER_SET_NOT_ON_TERM,
        format!(
            "{}: \"{}\" depends on a term under an answer set",
            rel, dependent
        ),
        Next::agent(Act::Removes(Part::AnswerSet)).and_owner_runs(command(&["approve", rel])),
    )
}

pub fn set_on_answered_question(rel: &str, dependent: &str, target: &str) -> Said {
    said(
        &rule::ANSWER_SET_ON_OPEN_QUESTION_ONLY,
        format!(
            "{}: \"{}\" depends on \"{}\", which is answered, under an answer set",
            rel, dependent, target
        ),
        Next::agent(Act::Removes(Part::AnswerSet)).and_owner_runs(command(&["approve", rel])),
    )
}

pub fn question_without_body(rel: &str, heading: &str) -> Said {
    said(
        &rule::QUESTION_HAS_BODY,
        format!(
            "{}: \"{}\" is [{}]",
            rel,
            heading,
            crate::status::QuestionStatus::NoBody.name()
        ),
        Next::agent(Act::Writes(Part::Body(vec![heading.to_string()]))),
    )
}
