//! The messages about `adrdom/terms.md`, shared by `actions` and `check/terms.rs`.

use super::*;
use crate::status::FileStatus;
use crate::terms;

// --- adrdom/terms.md: shared by actions, check/terms.rs ------------------

pub fn terms_missing() -> Said {
    said(
        &crate::rule::TERMS_FILE_EXISTS,
        "adrdom/terms.md missing",
        Next::agent(Act::Writes(Part::File(crate::repo::TERMS_PATH.to_string())))
            .and_owner_runs(Cmd::adr("approve adrdom/terms.md")),
    )
}

/// A read/parse failure on `adrdom/terms.md` itself (an I/O error, not one
/// of its shape rules) -- rare enough that the caller's own context decides
/// who fixes it.
pub fn terms_load_error(e: &str, next: Next) -> String {
    refuse(
        format!("adrdom/terms.md: {}", e),
        next.on(Part::File(crate::repo::TERMS_PATH.to_string())),
    )
}

/// One of `adrdom/terms.md`'s shape errors (from `terms::parse`): always
/// the agent's fix, regardless of which command found it.
pub fn terms_shape_error(e: &str) -> Said {
    let fault = e.split_once(": ").map(|(_, f)| f).unwrap_or(e);
    let found = format!("adrdom/terms.md: {}", e);
    if fault.contains("used in both") {
        said(
            &crate::rule::WORD_NAMES_ONE_TERM,
            found,
            Next::agent(Act::Removes(Part::Word)),
        )
    } else if fault.starts_with("missing h1")
        || fault.starts_with("duplicate h1")
        || fault == "unknown line"
    {
        said(
            &crate::rule::TERMS_FILE_SHAPE,
            found,
            Next::agent(Act::Rewrites(Part::Line)),
        )
    } else if fault.starts_with("duplicate id ") {
        said(
            &crate::rule::TERM_IDENTIFIER_IS_UNIQUE,
            found,
            Next::agent(Act::Rewrites(Part::Entry)),
        )
    } else {
        said(
            &crate::rule::TERM_ENTRY_FIELDS,
            found,
            Next::agent(Act::Rewrites(Part::Entry)),
        )
    }
}

/// `adrdom/terms.md` exists and parses, but isn't approved at its current
/// hash -- named from a dependent topic file's own path (`rel`), the way
/// `approve`/`answer` all report it.
pub fn terms_not_approved(rel: &str, status: FileStatus) -> Said {
    said(
        &crate::rule::TERMS_FILE_APPROVED,
        format!("{}: adrdom/terms.md is {}", rel, status.name()),
        Next::owner_runs(Cmd::adr("approve adrdom/terms.md")),
    )
}

/// `adrdom/terms.md` exists and parses, but isn't approved at its current
/// hash (per "Does the tool stop while the terms file waits for approval?",
/// aa475aa3 A): `check`'s own report of the same fact `terms_not_approved`
/// names from a dependent topic file -- this one names the file itself,
/// since `check` judges it on its own, not on behalf of one dependent.
pub fn terms_file_not_approved(status: FileStatus) -> Said {
    said(
        &crate::rule::TERMS_FILE_APPROVED,
        format!("adrdom/terms.md is {}", status.name()),
        Next::owner_runs(Cmd::adr("approve adrdom/terms.md")),
    )
}

/// `check`: no terms brief where the terms file is approved (per "Does
/// check hold the terms brief to the terms file?", ec3f875c A). `approve`
/// is the one writer (per "Does approve write the terms brief?", fcab4bf9
/// A), so the move is the owner's.
pub fn terms_brief_missing() -> Said {
    said(
        &crate::rule::TERMS_BRIEF_MATCHES_TERMS,
        format!("{} missing", crate::repo::TERMS_BRIEF_PATH),
        Next::owner_runs(Cmd::adr("approve adrdom/terms.md")),
    )
}

/// `check`: the terms brief does not hold what the terms file gives.
pub fn terms_brief_differs() -> Said {
    said(
        &crate::rule::TERMS_BRIEF_MATCHES_TERMS,
        format!(
            "{} differs from adrdom/terms.md",
            crate::repo::TERMS_BRIEF_PATH
        ),
        Next::owner_runs(Cmd::adr("approve adrdom/terms.md")),
    )
}

/// `check` at a commit: the working tree holds the right terms brief and
/// the staged files do not.
pub fn terms_brief_not_staged() -> Said {
    said(
        &crate::rule::STAGED_FILES_ARE_JUDGED_FILES,
        format!("{} not staged", crate::repo::TERMS_BRIEF_PATH),
        Next::agent(Act::RunsAgain),
    )
}

/// A cycle's names, in traversal order, closed by repeating the first at
/// the end: "a -> b -> a" -- what `circular_definition` names, and what the
/// page's own display of the same cycle names too.
pub fn cycle_chain(names: &[String]) -> String {
    let mut chain = names.to_vec();
    if let Some(first) = names.first() {
        chain.push(first.clone());
    }
    chain.join(" -> ")
}

pub fn circular_definition(names: &[String]) -> Said {
    let mut all = names.to_vec();
    if let Some(first) = names.first() {
        all.push(first.clone());
    }
    let last = all.pop().unwrap_or_default();
    let run = if all.is_empty() {
        last
    } else {
        format!("{} and {}", all.join(", "), last)
    };
    said(
        &crate::rule::DEFINITION_NOT_CIRCULAR,
        format!(
            "adrdom/terms.md: circular definition: a cycle runs through {}",
            run
        ),
        Next::agent(Act::Rewrites(Part::OneOf(Many::Definitions))),
    )
}

/// A dependent (a decision's or a term's own `terms:` line) still names a
/// uuid that no longer exists in `adrdom/terms.md` at all.
/// `word` is the word `source` names the term by, when it names it by a
/// word (its terms line); a depends line names it by the identifier alone.
/// `decision` says the dependent is a current decision. Marking the term retired is not offered: a retire is held while
/// the dependent stands (per "What does hold back a retire of a term?"), so the move
/// is restoring the term as it was, then superseding the decision.
pub fn term_removed_but_carried(
    uuid: &str,
    word: Option<&str>,
    source: &Entry,
    decision: bool,
) -> Said {
    let next = if decision {
        Next::agent(Act::Restores(Part::Term)).then(Act::Writes(Part::Question))
    } else {
        Next::agent(Act::Restores(Part::Term)).and_owner_runs(Cmd::adr("approve adrdom/terms.md"))
    };
    said(
        &crate::rule::TERM_LEAVES_BY_LINES_FOR_ITS_WORDS,
        format!(
            "adrdom/terms.md: term {} removed but used by {}",
            match word {
                Some(w) => format!("{} \"{}\"", uuid, w),
                None => uuid.to_string(),
            },
            source.inline()
        ),
        next,
    )
}

/// A dependent still names a term that is now retired. `next` differs by
/// dependent kind: a decision supersedes itself with a new question
/// (built by the caller, which knows the decision's id); a term's own
/// definition is reworded by the agent and re-approved by the owner --
/// terms are never superseded (per "What does hold back a retire of a term?"; the fix for a term-dependent is
/// always this same pair, so it's fixed here).
pub fn term_retired_but_carried(term: &Entry, source: &Entry, user: RetiredUser) -> Said {
    let name = &term.name;
    let found = format!(
        "adrdom/terms.md: term {} retired but used by {}",
        term.inline(),
        source.inline()
    );
    match user {
        RetiredUser::Decision => said(
            &crate::rule::TERM_NOT_RETIRED_WHILE_NAMED,
            found,
            Next::agent(Act::Rewrites(Part::EntryOf(name.to_string())))
                .then(Act::Writes(Part::Question)),
        ),
        // Its text holds no word of the term: the depends line moves to the
        // term the decision stands on now, and nothing is answered again.
        RetiredUser::DecisionStandsOn => said(
            &crate::rule::TERM_NOT_RETIRED_WHILE_NAMED,
            found,
            Next::agent(Act::Rewrites(Part::LineOf(LineKind::Depends))),
        ),
        RetiredUser::Asked(rel) => said(
            &crate::rule::TERM_NOT_RETIRED_WHILE_NAMED,
            found,
            Next::agent(Act::Rewrites(Part::Question)).and_owner_runs(command(&["approve", rel])),
        ),
        RetiredUser::PlanHeading(rel) => said(
            &crate::rule::TERM_NOT_RETIRED_WHILE_NAMED,
            found,
            Next::agent(Act::Rewrites(Part::Heading)).and_owner_runs(command(&["approve", rel])),
        ),
        RetiredUser::Definition => said(
            &crate::rule::DEFINITION_USES_LIVE_TERMS,
            found,
            Next::agent(Act::Rewrites(Part::Definition))
                .and_owner_runs(Cmd::adr("approve adrdom/terms.md")),
        ),
    }
}

/// What still names a retired term, with the part of it a move needs.
pub enum RetiredUser<'a> {
    /// A current decision whose text pairs a word to the term.
    Decision,
    /// A current decision that names the term on its depends line alone.
    DecisionStandsOn,
    /// An asked question, by its topic file.
    Asked(&'a str),
    /// A heading of an approved plan, by its topic file.
    PlanHeading(&'a str),
    /// Another term's definition.
    Definition,
}

/// A dependent's pairing (`word=uuid`) no longer resolves that word to
/// that term at all -- the wording moved, without the term being retired
/// or removed. A current decision is never re-asked: its pairing follows a
/// `replaced:` line of the entry that names another word for it (per "What
/// does let a word leave a term while a decision pairs it?", a45bcd34 A),
/// so the move is that line. `next` for a term's own definition mirrors
/// `term_retired_but_carried`'s split.
pub fn word_moved_off_term(word: &str, term: &Entry, source: &Entry, decision: bool) -> Said {
    let next = if decision {
        Next::agent(Act::Writes(Part::LineOfEntry(
            LineKind::Replaced,
            term.name.clone(),
        )))
    } else {
        Next::agent(Act::Rewrites(Part::Definition))
            .and_owner_runs(Cmd::adr("approve adrdom/terms.md"))
    };
    said(
        &crate::rule::WORD_LEAVES_TERM_BY_A_LINE,
        format!(
            "adrdom/terms.md: word \"{}\" no longer names term {}, used by {}",
            word,
            term.inline(),
            source.inline()
        ),
        next,
    )
}

/// Where a `replaced:` line of an entry is, for the findings below.
fn replaced_at(term: &Entry, line: usize, raw: &str) -> String {
    format!(
        "adrdom/terms.md:{}: \"{}\" of term {}",
        line,
        raw,
        term.inline()
    )
}

/// The text of a `replaced:` line holds no word of its term (2aeb2a98 A: a
/// text holding a word of the term).
pub fn replaced_holds_no_word_of_the_term(
    term: &Entry,
    line: usize,
    raw: &str,
    text: &str,
) -> Said {
    said(
        &crate::rule::REPLACED_TEXTS_HOLD_A_WORD_OF_A_TERM,
        format!(
            "{}: \"{}\" holds no word of the term",
            replaced_at(term, line, raw),
            text
        ),
        Next::agent(Act::Rewrites(Part::LineOfEntry(
            LineKind::Replaced,
            term.name.clone(),
        ))),
    )
}

/// What a `replaced:` line is put in place of the text holds no word of a
/// term (2aeb2a98 A: a text holding a word of a term).
pub fn replaced_puts_in_no_term(term: &Entry, line: usize, raw: &str, put: &str) -> Said {
    said(
        &crate::rule::REPLACED_TEXTS_HOLD_A_WORD_OF_A_TERM,
        format!(
            "{}: \"{}\" holds no word of a term",
            replaced_at(term, line, raw),
            put
        ),
        Next::agent(Act::Rewrites(Part::LineOfEntry(
            LineKind::Replaced,
            term.name.clone(),
        ))),
    )
}

/// A `replaced:` line puts in the text it replaces (a45bcd34 A: another
/// word).
pub fn replaced_puts_in_its_own_word(term: &Entry, line: usize, raw: &str) -> Said {
    said(
        &crate::rule::REPLACED_TEXTS_HOLD_A_WORD_OF_A_TERM,
        format!(
            "{}: puts in the text it replaces",
            replaced_at(term, line, raw)
        ),
        Next::agent(Act::Rewrites(Part::LineOfEntry(
            LineKind::Replaced,
            term.name.clone(),
        ))),
    )
}

/// What a `replaced:` line names as a decision is none that stands or is
/// superseded.
pub fn replaced_names_no_decision(term: &Entry, line: usize, raw: &str, named: &str) -> Said {
    said(
        &crate::rule::REPLACED_REACHES_EACH_NAMED_DECISION_ONCE,
        format!(
            "{}: \"{}\" names no decision",
            replaced_at(term, line, raw),
            named
        ),
        Next::agent(Act::Rewrites(Part::LineOfEntry(
            LineKind::Replaced,
            term.name.clone(),
        ))),
    )
}

/// What a `replaced:` line names as a heading is the heading of decisions
/// in several topic files.
pub fn replaced_names_a_heading_of_several_files(
    term: &Entry,
    line: usize,
    raw: &str,
    named: &str,
    files: &[String],
) -> Said {
    said(
        &crate::rule::REPLACED_REACHES_EACH_NAMED_DECISION_ONCE,
        format!(
            "{}: \"{}\" is the heading of decisions in {}",
            replaced_at(term, line, raw),
            named,
            files.join(", ")
        ),
        Next::agent(Act::Rewrites(Part::LineOfEntry(
            LineKind::Replaced,
            term.name.clone(),
        ))),
    )
}

/// A decision a `replaced:` line names holds no place the line writes in
/// (8fe9ed40 A: one whose text does not hold the text is refused).
pub fn replaced_names_a_decision_not_holding(
    term: &Entry,
    line: usize,
    raw: &str,
    named: &str,
    text: &str,
) -> Said {
    said(
        &crate::rule::REPLACED_NAMED_DECISION_HOLDS_THE_TEXT,
        format!(
            "{}: \"{}\" does not hold \"{}\"",
            replaced_at(term, line, raw),
            named,
            text
        ),
        Next::agent(Act::Rewrites(Part::LineOfEntry(
            LineKind::Replaced,
            term.name.clone(),
        ))),
    )
}

/// Two `replaced:` lines of one text reach one decision (5742d0d1 A: a
/// line reaches the decisions it names, or every decision pairing the word
/// when it names none).
pub fn replaced_reaches_a_decision_twice(
    term: &Entry,
    line: usize,
    raw: &str,
    decision: &Entry,
    first_line: usize,
) -> Said {
    said(
        &crate::rule::REPLACED_REACHES_EACH_NAMED_DECISION_ONCE,
        format!(
            "{}: reaches {}, which line {} reaches too",
            replaced_at(term, line, raw),
            decision.inline(),
            first_line
        ),
        Next::agent(Act::Rewrites(Part::LineOfEntry(
            LineKind::Replaced,
            term.name.clone(),
        ))),
    )
}

/// A `replaced:` line reaches no decision.
pub fn replaced_reaches_nothing(term: &Entry, line: usize, raw: &str) -> Said {
    said(
        &crate::rule::REPLACED_REACHES_EACH_NAMED_DECISION_ONCE,
        format!("{}: reaches no decision", replaced_at(term, line, raw)),
        Next::agent(Act::Rewrites(Part::LineOfEntry(
            LineKind::Replaced,
            term.name.clone(),
        ))),
    )
}

/// A term's definition runs past two sentences (fcc1c1ec-d8e8-428e-9731-9817cdeb8e76:
/// a definition says what a thing is "in one or two sentences").
pub fn definition_too_long(name: &str, count: usize) -> Said {
    said(
        &crate::rule::DEFINITION_SENTENCE_LIMIT,
        format!(
            "adrdom/terms.md: term \"{}\" definition has {} sentences, the most is 2",
            name, count
        ),
        Next::agent(Act::Rewrites(Part::Definition)),
    )
}

/// A definition an agent wrote over the word limit (per "Does approve
/// refuse a definition over the word limit?", da2947b8 A).
pub fn definition_over_word_limit(name: &str, count: usize, limit: usize) -> Said {
    said(
        &crate::rule::DEFINITION_WORD_LIMIT,
        format!(
            "adrdom/terms.md: term \"{}\" definition has {} words, the most is {}",
            name, count, limit
        ),
        Next::agent(Act::Rewrites(Part::Definition)),
    )
}

pub fn terms_banned_phrase(line: usize, suffix: &str) -> Said {
    said(
        &crate::rule::BANNED_PHRASE_ABSENT_FROM_RECORDS,
        format!("adrdom/terms.md:{}: banned phrase{}", line, suffix),
        Next::agent(Act::Rewrites(Part::Line)),
    )
}

/// An entry whose `replaced:` lines reach decisions the tool has not
/// written (per "What does write the word a line of a term's entry names?",
/// b23d52fe A, and "What does a topic file wait for once the tool writes a
/// word of a term into it?", e109f056 A): the agent runs plan on each topic
/// file holding one; the approval of the entry comes after, then the
/// approval of each file.
pub fn entry_waits_for_its_written_decisions(name: &str, waits: &terms::Waits) -> Said {
    let mut plans = waits.plan.iter().map(|f| command(&["plan", f]));
    let mut clauses = Vec::new();
    if let Some(first) = plans.next() {
        clauses.push(plans.fold(Next::agent_runs(first), |n, c| n.then(Act::Runs(c))));
    }
    // A section the tool wrote that is not what it writes: the agent removes
    // it, then plan writes it again (WRITTEN_SECTION_IS_WHAT_THE_TOOL_WRITES).
    clauses.extend(
        waits.differing.iter().map(|f| {
            Next::agent(Act::Removes(Part::Section)).then(Act::Runs(command(&["plan", f])))
        }),
    );
    // A word put in that belongs to an entry the owner has not approved: the
    // tool writes nothing before that approval, so the agent has no move.
    clauses.extend(
        waits
            .entries
            .iter()
            .map(|u| Next::not_yet(format!("the approval of \"{}\"", u))),
    );
    clauses.push(Next::not_yet(format!("the approval of \"{}\"", name)));
    clauses.extend(
        waits
            .files
            .iter()
            .map(|f| Next::not_yet(format!("the approval of {}", f))),
    );
    said(
        &crate::rule::ENTRY_WAITS_FOR_ITS_WRITTEN_DECISIONS,
        format!(
            "adrdom/terms.md: \"{}\" has lines that reach decisions of {} the tool has not written",
            name,
            waits.files.iter().cloned().collect::<Vec<_>>().join(", ")
        ),
        Next::all(clauses),
    )
}

/// A current decision a line reaches whose reading in the word put in did
/// not pass: the neighbours the reader gave a word other than consistent or
/// unrelated, each with that word (per "What does pass a decision to a word
/// of another term?", 8f2855b6 A).
pub fn decision_not_passed_to_a_word(
    decision: &Entry,
    put: &[String],
    unpassed: &[(Entry, String)],
) -> Said {
    let said_of = unpassed
        .iter()
        .map(|(n, word)| format!("{} is {}", n.inline(), word))
        .collect::<Vec<_>>()
        .join(", ");
    said(
        &crate::rule::DECISION_PASSES_TO_A_WORD_OF_ANOTHER_TERM,
        format!(
            "{}: the reader did not pass it to {}: {}",
            decision.inline(),
            put.iter()
                .map(|w| format!("\"{}\"", w))
                .collect::<Vec<_>>()
                .join(", "),
            said_of
        ),
        Next::agent(Act::Writes(Part::Question)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_duplicate_term_identifier_is_judged_by_its_own_rule() {
        let said = terms_shape_error("line 9: duplicate id \"u\" (also used at line 3)");
        assert_eq!(said.rule.name, "term_identifier_is_unique");
        assert_eq!(
            terms_shape_error("line 4: duplicate field \"id\"")
                .rule
                .name,
            "term_entry_fields"
        );
    }
}
