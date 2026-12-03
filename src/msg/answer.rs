//! The messages of `answer` and `refuse` (`actions.rs`).

use super::*;

// --- actions.rs: answer/refuse --------------------------------------------

pub fn id_not_found(id: &str) -> String {
    refuse(
        format!(
            "id {} not found in any topic file; show prints the id of every question that waits for an answer",
            id
        ),
        Next::owner_runs(Cmd::adr("show")),
    )
}

/// The id was in no topic file that could be read, and `unread` (paths,
/// never empty) could not be read at all: the question may be in one of
/// them.
pub fn id_not_found_some_unread(id: &str, unread: &[String]) -> String {
    refuse(
        format!(
            "id {} not found in the topic files that could be read; cannot read {}",
            id,
            unread.join(", ")
        ),
        Next::agent(Act::Rewrites(Part::File(unread.join(", ")))),
    )
}

/// The question `answer` was given is closed: its latest ledger state is
/// `st`, an answer, a refusal, a supersede, a withdrawal or a drop.
pub fn already_closed(q: &Entry, st: crate::status::QuestionStatus) -> String {
    refuse(
        format!(
            "{} is already {}; show prints every question that waits for an answer",
            q.inline(),
            st.name()
        ),
        Next::owner_runs(Cmd::adr("show")),
    )
}

/// `letters` are the letters of the question's options; `id` and `version`
/// are the ones the owner gave, both good when this is printed.
pub fn letter_not_an_option(
    letter: char,
    q: &Entry,
    letters: &[char],
    id: &str,
    version: &str,
) -> String {
    let has: Vec<String> = letters.iter().map(|c| c.to_string()).collect();
    refuse(
        format!(
            "letter {} does not name an option in {}; its options are {}",
            letter,
            q.inline(),
            has.join(", ")
        ),
        crate::moves::clause(MoveKind::Answer {
            id: id.to_string(),
            version: version.to_string(),
            entry: Some(q.clone()),
        }),
    )
}

/// `report`: what the rules find in the question's file and its moves
/// (`moves::of_unasked_question_in`).
pub fn not_in_asked_state(q: &Entry, report: &crate::moves::Report) -> String {
    format!(
        "{} is changed since it was asked; {}",
        q.inline(),
        report
            .moves_tail(Next::agent(Act::Restores(Part::Question)))
            .render()
    )
}

/// A question with a body that the approve of its file has not put to the owner.
/// `report`: what the rules find in the question's file and its moves
/// (`moves::of_unasked_question_in`).
pub fn not_asked_yet(q: &Entry, report: &crate::moves::Report) -> String {
    format!(
        "{}; {}",
        q.inline(),
        report
            .moves_tail(Next::owner_runs(command(&["approve", &q.file])))
            .render()
    )
}

/// An answer that would remove a question with no identifier.
pub fn drop_without_id(q: &Entry) -> Said {
    said(
        &crate::rule::DROP_NAMES_AN_IDENTIFIER,
        format!(
            "answering would remove {}, which has no identifier",
            q.inline()
        ),
        Next::owner_runs(command(&["approve", &q.file])),
    )
}

/// An answer that would remove a question that holds a decision or a
/// refusal (per "Does a decision change after it is answered?").
pub fn drop_of_closed(q: &Entry) -> Said {
    said(
        &crate::rule::ANSWER_NEVER_REMOVES_CLOSED_QUESTION,
        format!("answering would remove {}", q.inline()),
        Next::agent(Act::Writes(Part::Question)).and_owner_runs(command(&["approve", &q.file])),
    )
}

/// An answer that would remove a question whose text matches no approval row.
pub fn drop_not_approved(q: &Entry) -> Said {
    said(
        &crate::rule::DROP_HAS_APPROVED_TEXT,
        format!(
            "answering would remove {}, whose text matches no approved row of {}",
            q.inline(),
            q.file
        ),
        Next::owner_runs(command(&["approve", &q.file])),
    )
}

/// A question with no body yet: nothing to ask or answer.
pub fn not_written(q: &Entry, report: &crate::moves::Report) -> String {
    format!(
        "{}; {}",
        q.inline(),
        report
            .moves_tail(Next::agent(Act::Writes(Part::Body(vec![q.clone()]))))
            .render()
    )
}

/// `adr answer <id> <letter>` with no `@<version>` (per "Does an answer
/// carry the version of the question the owner read?"): a bare id is
/// refused before it is ever looked up, since there is nothing yet to
/// check it against.
/// `asked` is the question and the version of the question `id` names, when
/// it names one that is asked: the command is then printed whole.
pub fn answer_missing_version(id: &str, asked: Option<(&Entry, &str)>) -> String {
    match asked {
        Some((q, version)) => refuse(
            format!("{}: no version given", q.inline()),
            crate::moves::clause(MoveKind::Answer {
                id: id.to_string(),
                version: version.to_string(),
                entry: Some(q.clone()),
            }),
        ),
        None => refuse(
            format!("{}: no version given", id),
            Next::owner_runs(Cmd::adr("show")),
        ),
    }
}

/// The version on an answer (from the terminal's `<id>@<version>` or the
/// page's hidden field) no longer matches the question's current text (per
/// "Does an answer carry the version of the question the owner read?"):
/// the question moved -- usually a re-ask after an edit -- since that
/// version was read.
///
/// The refusal never prints the current version: the version on an answer
/// is the owner's receipt of having read the text, so the owner is sent to
/// read the file as it is now.
pub fn stale_version(q: &Entry) -> String {
    refuse(
        format!(
            "{} has moved since that version was read; show prints it as it is now",
            q.inline()
        ),
        Next::owner_runs(command(&["show", &q.file])),
    )
}

/// The version on `<id>@<version>` is not exactly `record::VERSION_LEN`
/// hex characters once lowercased (per "Does an answer carry the version
/// of the question the owner read?"): a malformed argument, never a
/// question that moved after being read, so it gets its own message
/// instead of `stale_version`.
pub fn invalid_version_format(version: &str) -> String {
    refuse(
        format!(
            "\"{}\" is not a valid version; show prints the id and version of every question that waits for an answer",
            version
        ),
        Next::owner_runs(Cmd::adr("show")),
    )
}

/// The move that writes an asked question's terms line again: the approve of
/// its file, which rewrites the line in place.
pub(super) fn ask_again(rel: &str) -> Next {
    Next::owner_runs(command(&["approve", rel]))
}

pub fn no_terms_line(q: &Entry) -> Said {
    said(
        &crate::rule::ASKED_QUESTION_HAS_TERMS_LINE,
        format!("{}: no terms line", q.inline()),
        ask_again(&q.file),
    )
}

pub fn malformed_terms_line(q: &Entry) -> Said {
    said(
        &crate::rule::ASKED_TERMS_LINE_PARSES,
        format!("{}: malformed terms line", q.inline()),
        ask_again(&q.file),
    )
}

/// `uuid` is the identifier the line names and `word` the word of the
/// question it was named by: the records hold no term for it.
pub fn terms_line_names_gone_term(q: &Entry, uuid: &str, word: &str) -> Said {
    said(
        &crate::rule::ANSWERED_TERMS_LINE_TERM_EXISTS,
        format!(
            "{}: terms line names term {} \"{}\" that no longer exists",
            q.inline(),
            uuid,
            word
        ),
        ask_again(&q.file),
    )
}

/// `term` is the retired term the line names.
pub fn terms_line_names_retired_term(q: &Entry, term: &Entry) -> Said {
    said(
        &crate::rule::ANSWERED_TERMS_LINE_TERM_IS_LIVE,
        format!(
            "{}: terms line names retired term {}",
            q.inline(),
            term.inline()
        ),
        ask_again(&q.file),
    )
}

/// A thing of the records in the one form when the records hold it, the
/// identifier alone when nothing holds it: there is nothing else of it to
/// print.
pub fn entry_or_id(id: &str, entry: Option<&Entry>) -> String {
    match entry {
        Some(e) => e.inline(),
        None => id.to_string(),
    }
}
