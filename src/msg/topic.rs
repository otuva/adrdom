//! The refusals about the shape, tells, depends lines and tiers of a topic file.

use super::*;
use crate::ledger::Ledger;
use crate::record::RecordFile;

// --- a topic file's own shape/tells/depends/tier refusals ------------------
// Shared by `rules::record_refusals` (approve + check) and, for the
// derive-error variant, by `approve` as well.

pub fn shape_error(rel: &str, e: &str) -> Said {
    if e.starts_with("tier heading") {
        return said(
            &rule::TIER_HEADING_ABSENT,
            format!("{}: {}", rel, e),
            Next::agent(Act::Removes(Part::Heading))
                .then(Act::Writes(Part::LineOf(LineKind::Depends))),
        );
    }
    said(
        &rule::TOPIC_FILE_SHAPE,
        format!("{}: {}", rel, e),
        Next::agent(Act::Rewrites(Part::File(rel.to_string()))),
    )
}

/// A `### ` line that does not end in `?` (per "What does a topic file
/// hold?": a heading is a question).
pub fn heading_not_a_question(rel: &str, line: usize) -> Said {
    said(
        &rule::QUESTION_HEADING_ENDS_IN_MARK,
        format!(
            "{}: line {}: a heading is not a question ending in ?",
            rel, line
        ),
        Next::agent(Act::Rewrites(Part::Line)),
    )
}

pub fn section_shape_error(q: &crate::entry::Entry, e: &str) -> Said {
    let at = format!("{}: ", q.inline());
    if e.starts_with("depends: duplicate entry") {
        return said(
            &rule::DEPENDS_ENTRY_ONCE,
            format!("{}{}", at, e),
            Next::agent(Act::Removes(Part::Entry)),
        );
    }
    if e.starts_with("second answer line") {
        return said(
            &rule::ANSWER_LINE_IS_LAST,
            format!("{}{}", at, e),
            Next::agent(Act::Removes(Part::LineOf(LineKind::Answer))),
        );
    }
    if e.starts_with("answer line not last") {
        return said(
            &rule::ANSWER_LINE_IS_LAST,
            format!("{}{}", at, e),
            Next::agent(Act::Removes(Part::Line)),
        );
    }
    for kind in ["depends", "supersedes", "blame", "terms"] {
        let Some(rest) = e.strip_prefix(&format!("{}: ", kind)) else {
            continue;
        };
        if rest.starts_with("second ") {
            let n = e.rsplit(' ').next().unwrap_or("");
            return said(
                &rule::REFERENCE_LINE_ONCE,
                format!("{}{} second line, line {}", at, kind, n),
                Next::agent(Act::Rewrites(Part::LineOf(line_kind(kind)))),
            );
        }
        return said(
            &rule::REFERENCE_LINE_ONCE,
            format!("{}{}", at, e),
            Next::agent(Act::Rewrites(Part::LineOf(line_kind(kind)))),
        );
    }
    said(
        &rule::QUESTION_SECTION_SHAPE,
        format!("{}{}", at, e),
        Next::agent(Act::Rewrites(Part::Question)),
    )
}

/// What a tell is found in: a question in the one form, or the topic
/// summary of the file.
fn subject_of(q: Option<&Entry>) -> String {
    q.map_or_else(|| "the topic summary".to_string(), Entry::inline)
}

// --- the topic summary ------------------------------------------------------

/// A topic file with a decision and nothing above its first question (per
/// "What is the shape of a topic file?", 58483c6b A).
pub fn topic_summary_missing(rel: &str) -> Said {
    said(
        &rule::TOPIC_FILE_HOLDS_ITS_SUMMARY,
        format!("{}: no topic summary", rel),
        Next::agent(Act::Writes(Part::TopicSummaryForm)),
    )
}

/// A topic file with a decision whose text above the first question names
/// none.
pub fn topic_summary_names_no_decision(rel: &str, line: usize) -> Said {
    said(
        &rule::TOPIC_FILE_HOLDS_ITS_SUMMARY,
        format!(
            "{}:{}: the text above the first question names no decision",
            rel,
            line + 1
        ),
        Next::agent(Act::Rewrites(Part::TopicSummaryForm)),
    )
}

/// Text above the first question of a topic file with no decision.
pub fn topic_summary_without_decision(rel: &str, line: usize) -> Said {
    said(
        &rule::SUMMARY_SENTENCE_NAMES_ITS_DECISIONS,
        format!(
            "{}:{}: text above the first question of a file with no decision",
            rel,
            line + 1
        ),
        Next::agent(Act::Removes(Part::Text)),
    )
}

/// A line of a topic summary that holds several sentences.
pub fn summary_line_holds_sentences(rel: &str, line: usize, count: usize) -> Said {
    said(
        &rule::SUMMARY_SENTENCE_NAMES_ITS_DECISIONS,
        format!(
            "{}:{}: a line of the topic summary holds {} sentences, the most is 1",
            rel,
            line + 1,
            count
        ),
        Next::agent(Act::Rewrites(Part::Line)),
    )
}

/// A sentence of a topic summary with no `decisions:` line under it (per
/// "Does every sentence of a topic summary come from a decision?", 11e89c94
/// A).
pub fn summary_sentence_names_no_decision(rel: &str, line: usize) -> Said {
    said(
        &rule::SUMMARY_SENTENCE_NAMES_ITS_DECISIONS,
        format!(
            "{}:{}: a sentence of the topic summary names no decision",
            rel,
            line + 1
        ),
        Next::agent(Act::Rewrites(Part::SentenceFromDecisions)),
    )
}

/// A `decisions:` line with nothing after it.
pub fn decisions_line_is_empty(rel: &str, line: usize) -> Said {
    said(
        &rule::SUMMARY_SENTENCE_NAMES_ITS_DECISIONS,
        format!("{}:{}: the decisions line names nothing", rel, line + 1),
        Next::agent(Act::Rewrites(Part::SentenceFromDecisions)),
    )
}

/// An entry of a `decisions:` line that names no current decision of the
/// file; `named` is what an identifier stands for.
pub fn decisions_entry_is_no_decision(
    rel: &str,
    line: usize,
    entry: &str,
    named: Option<&Entry>,
) -> Said {
    let written = match named {
        Some(e) => e.inline(),
        None => format!("\"{}\"", entry),
    };
    said(
        &rule::SUMMARY_SENTENCE_NAMES_ITS_DECISIONS,
        format!(
            "{}:{}: {} is no current decision of this file",
            rel,
            line + 1,
            written
        ),
        Next::agent(Act::Rewrites(Part::SentenceFromDecisions)),
    )
}

/// A `decisions:` line with no sentence above it, or second under one.
pub fn decisions_line_under_no_sentence(rel: &str, line: usize) -> Said {
    said(
        &rule::SUMMARY_SENTENCE_NAMES_ITS_DECISIONS,
        format!(
            "{}:{}: a decisions line stands under no sentence of its own",
            rel,
            line + 1
        ),
        Next::agent(Act::Removes(Part::Line)),
    )
}

/// A topic summary over its word limit (per "What is the word limit of a
/// topic summary?", dbed7677 A).
pub fn topic_summary_too_long(rel: &str, words: usize) -> Said {
    said(
        &rule::SUMMARY_WORD_LIMIT,
        format!(
            "{}: the topic summary has {} words, the most is {}",
            rel,
            words,
            crate::tells::SUMMARY_WORD_LIMIT
        ),
        Next::agent(Act::Rewrites(Part::TopicSummary)),
    )
}

/// A sentence of a topic summary, `text`, that names a decision that left
/// force: `left` those it names, `now` the current decisions of the file in
/// their place. In a file that holds no decision any more (`none_left`) there
/// is nothing for a summary to tell, so the move takes the text out.
pub fn summary_sentence_left_force(
    rel: &str,
    line: usize,
    text: &str,
    left: &[Entry],
    now: Vec<Entry>,
    none_left: bool,
) -> Said {
    let names: Vec<String> = left.iter().map(Entry::inline).collect();
    said(
        &rule::SUMMARY_SENTENCE_NAMES_ITS_DECISIONS,
        format!(
            "{}:{}: \"{}\" stands on {}, out of force",
            rel,
            line + 1,
            text,
            names.join(" and ")
        ),
        if none_left {
            Next::agent(Act::Removes(Part::Text))
        } else if now.is_empty() {
            Next::agent(Act::Rewrites(Part::SentenceFromDecisions))
        } else {
            Next::agent(Act::Rewrites(Part::SentenceFrom(now)))
        },
    )
}

/// One provenance/code-state/date/loaded-heading tell (per "Does the tool
/// stop loaded phrases in a question?").
pub fn tell(
    rel: &str,
    line: usize,
    q: Option<&Entry>,
    phrase: &str,
    kind: crate::tells::TellKind,
) -> Said {
    use crate::tells::TellKind;
    let at = format!("{}:{}: {}: ", rel, line + 1, subject_of(q));
    let (r, found, mv) = match kind {
        TellKind::Provenance => (
            &rule::TELL_NAMES_SPEAKER,
            format!("\"{}\" names who said it", phrase),
            Part::Line,
        ),
        TellKind::CodeState => (
            &rule::TELL_STATES_CODE_NOW,
            format!("\"{}\" states what the code does", phrase),
            Part::Line,
        ),
        TellKind::Date => (
            &rule::TELL_CARRIES_DATE,
            format!("\"{}\" is a date", phrase),
            Part::Line,
        ),
        TellKind::LoadedOpening => (
            &rule::TELL_ASSUMES_ANSWER,
            format!("the heading opens with \"{}\"", phrase),
            Part::Heading,
        ),
        TellKind::Join => (
            &rule::TELL_JOINS_TWO_QUESTIONS,
            format!("the heading holds \"{}\"", phrase),
            Part::Heading,
        ),
    };
    said(
        r,
        format!("{}{}", at, found),
        Next::agent(Act::Rewrites(mv)),
    )
}

/// An option, Why line or Costs line over the length rule (per "Does ask
/// refuse an option over a word limit?"); `words` is the line's word count.
pub fn too_long(
    rel: &str,
    line: usize,
    q: &Entry,
    kind: crate::tells::LengthKind,
    words: usize,
) -> Said {
    use crate::tells::LengthKind;
    let (r, thing, most, part) = match kind {
        LengthKind::Why => (
            &rule::WHY_WORD_LIMIT,
            "Why line",
            crate::tells::WORD_LIMIT,
            Part::Line,
        ),
        LengthKind::Costs => (
            &rule::COSTS_WORD_LIMIT,
            "Costs line",
            crate::tells::WORD_LIMIT,
            Part::Line,
        ),
        LengthKind::OneWordOption => (&rule::DOES_OPTION_IS_ONE_WORD, "option", 1, Part::Option),
        LengthKind::Option => (
            &rule::OPTION_WORD_LIMIT,
            "option",
            crate::tells::WORD_LIMIT,
            Part::Option,
        ),
    };
    said(
        r,
        format!(
            "{}:{}: {}: the {} has {} words, the most is {}",
            rel,
            line + 1,
            q.inline(),
            thing,
            words,
            most
        ),
        Next::agent(Act::Rewrites(part)),
    )
}

pub fn no_depends_line(q: &Entry) -> Said {
    said(
        &rule::QUESTION_HAS_DEPENDS_LINE,
        format!("{} has no depends line", q.inline()),
        Next::agent(Act::Writes(Part::LineUnder(LineKind::Depends, q.clone()))),
    )
}

pub fn dep_not_current_decision(q: &Entry, id: &str, named: Option<&Entry>) -> Said {
    said(
        &rule::DEPENDS_ENTRY_RESOLVES,
        format!(
            "{} depends on {} which names no term and no question of this file",
            q.inline(),
            entry_or_id(id, named)
        ),
        Next::agent(Act::Rewrites(Part::Entry)),
    )
}

/// A live section's depends line names, by identifier, a term that is
/// retired.
pub fn dep_retired_term_id(q: &Entry, id: &str, term: Option<&Entry>) -> Said {
    said(
        &rule::DEPENDS_TERM_IS_LIVE,
        format!(
            "{} depends on the term {}, which is retired",
            q.inline(),
            entry_or_id(id, term)
        ),
        Next::agent(Act::Rewrites(Part::Entry)),
    )
}

pub fn dep_no_term(q: &Entry, text: &str) -> Said {
    said(
        &rule::DEPENDS_TERM_EXISTS,
        format!("{} depends on \"{}\" which is no term", q.inline(), text),
        Next::agent(Act::Writes(Part::Term)),
    )
}

/// A `depends:` entry, on a question being judged, names a current decision
/// of another topic file by its identifier.
pub fn dep_names_decision_of_other_file(q: &Entry, id: &str, named: Option<&Entry>) -> Said {
    dep_names_other_file(q, &entry_or_id(id, named))
}

/// The same, written as the heading of that decision.
pub fn dep_names_heading_of_other_file(q: &Entry, text: &str) -> Said {
    dep_names_other_file(q, &format!("\"{}\"", text))
}

fn dep_names_other_file(q: &Entry, target: &str) -> Said {
    said(
        &rule::DEPENDS_ENTRY_NAMES_TERM_OR_FILE_QUESTION,
        format!(
            "{} depends on {}, a decision of another topic file",
            q.inline(),
            target
        ),
        Next::agent(Act::Rewrites(Part::LineUnder(LineKind::Depends, q.clone()))),
    )
}

/// A `depends:` entry names a decision that left this topic file by a plan
/// change (per "What does leave a topic file by a plan change?"): the
/// question moves too, or takes another depends line.
pub fn dep_names_decision_moved_out(q: &Entry, id: &str, named: Option<&Entry>) -> Said {
    said(
        &rule::DEPENDS_ENTRY_NAMES_MOVED_DECISION,
        format!(
            "{} depends on {}, a decision that moved to another topic file",
            q.inline(),
            entry_or_id(id, named)
        ),
        Next::agent(Act::Rewrites(Part::LineUnder(LineKind::Depends, q.clone()))),
    )
}

/// The depends line of a question being judged names more questions than the
/// cap: `names` are the questions its entries name, in line order.
pub fn depends_line_over_limit(q: &Entry, names: &[Entry], cap: usize) -> Said {
    let list = names
        .iter()
        .map(Entry::inline)
        .collect::<Vec<_>>()
        .join(", ");
    said(
        &rule::DEPENDS_LINE_QUESTION_LIMIT,
        format!(
            "{} depends on {} questions, the most is {}: {}",
            q.inline(),
            names.len(),
            cap,
            list
        ),
        Next::agent(Act::Rewrites(Part::LineUnder(LineKind::Depends, q.clone()))),
    )
}

/// `show <file>` on a file that is not one of the topic files.
/// `show` names a path approve does not take (per "Does show print what a file
/// holds past its latest approval?": show takes every file approve
/// takes).
/// `approve` names a path that is no topic file: it asks the questions of topic
/// files alone.
pub fn plan_not_a_topic_file(rel: &str) -> String {
    refuse(
        format!("{} is not a topic file", rel),
        Next::agent(Act::Rewrites(Part::Path)),
    )
}

/// `adr approve` on a path outside the repository or outside what approve
/// takes: the owner names one it takes.
pub fn approve_not_a_file_approve_takes(path: &str) -> String {
    refuse(
        format!("{} is not a file approve takes", path),
        Next::owner(Act::Rewrites(Part::Path)),
    )
}

pub fn dep_retired_term(q: &Entry, text: &str) -> Said {
    said(
        &rule::DEPENDS_TERM_IS_LIVE,
        format!("{} names the retired term \"{}\"", q.inline(), text),
        Next::agent(Act::Rewrites(Part::Entry)),
    )
}

pub(super) fn ambiguous_heading_next() -> Next {
    Next::agent(Act::Writes(Part::Entry))
}

/// A heading `depends:` entry's `=A|B` set names a letter its target
/// doesn't have.
pub fn bad_option_letter(dependent: &Entry, target: &Entry, letter: char) -> Said {
    said(
        &rule::ANSWER_SET_NAMES_TARGET_OPTIONS,
        format!(
            "{} depends on {} under an answer set naming option {}, which it does not have",
            dependent.inline(),
            target.inline(),
            letter
        ),
        Next::agent(Act::Rewrites(Part::AnswerSet)),
    )
}

// --- the answer set on a supersedes entry -----------------------------------
// A carried decision is judged at the approval of its topic file as the
// depends entry it becomes (per "What does keep current a decision a
// supersedes line names for standing on its target?", 76d61368 A), by
// `rules::supersedes_refusals`.

/// A carried decision whose depends line names nothing the line supersedes.
pub fn carry_stands_on_nothing_of_the_line(q: &Entry, carried: &Entry) -> Said {
    said(
        &rule::SUPERSEDES_CARRY_JUDGED_AS_DEPENDS_ENTRY,
        format!(
            "{} carries {} under an answer set, which stands on nothing its supersedes line names",
            q.inline(),
            carried.inline()
        ),
        Next::agent(Act::Removes(Part::AnswerSet)),
    )
}

/// A carried decision that is not a question of the superseding question's
/// topic file.
pub fn carry_in_another_file(q: &Entry, carried: &Entry) -> Said {
    said(
        &rule::SUPERSEDES_CARRY_JUDGED_AS_DEPENDS_ENTRY,
        format!(
            "{} carries {} under an answer set, which is in {}, not in its topic file",
            q.inline(),
            carried.inline(),
            carried.file
        ),
        Next::agent(Act::Removes(Part::AnswerSet)),
    )
}

/// An answer set on a supersedes entry that names a letter the superseding
/// question has no option for.
pub fn carry_names_a_missing_option(q: &Entry, carried: &Entry, letter: char) -> Said {
    said(
        &rule::SUPERSEDES_CARRY_JUDGED_AS_DEPENDS_ENTRY,
        format!(
            "{} carries {} under an answer set naming option {}, which it does not have",
            q.inline(),
            carried.inline(),
            letter
        ),
        Next::agent(Act::Rewrites(Part::AnswerSet)),
    )
}

/// A carried decision whose depends line, turned onto the superseding
/// question, names more questions than a line may.
pub fn carry_line_over_limit(q: &Entry, carried: &Entry, count: usize, cap: usize) -> Said {
    said(
        &rule::SUPERSEDES_CARRY_JUDGED_AS_DEPENDS_ENTRY,
        format!(
            "{} carries {} under an answer set, whose depends line would name {} questions, the most is {}",
            q.inline(),
            carried.inline(),
            count,
            cap
        ),
        Next::agent(Act::Removes(Part::AnswerSet)),
    )
}

/// `parent` is the question the group stands on, `None` for terms alone.
/// `open` are the questions of the group an agent wrote since its last
/// approval (45dde93e A), in file order; `answered` counts the others, which
/// stood approved before and hold their place.
pub fn stand_cap_exceeded(
    rel: &str,
    parent: Option<&Entry>,
    open: &[Entry],
    answered: usize,
    cap: usize,
) -> Said {
    let names = open
        .iter()
        .map(Entry::inline)
        .collect::<Vec<_>>()
        .join(", ");
    let on = match parent {
        Some(q) => format!("on {}", q.inline()),
        None => "on terms alone".to_string(),
    };
    let found = if answered == 0 {
        format!(
            "{}: {} questions stand {}, the most is {}: {}",
            rel,
            open.len(),
            on,
            cap,
            names
        )
    } else {
        format!(
            "{}: {} questions stand {}, {} approved, the most is {}: {}",
            rel,
            open.len() + answered,
            on,
            answered,
            cap,
            names
        )
    };
    let next = Next::agent(Act::Writes(Part::Question));
    said(&rule::STAND_QUESTION_LIMIT, found, next)
}

// `derive_tiers`' three failure shapes (record::DeriveError), each with two
// wordings: the plain one (`approve`/`check`'s `plan` category) and the one approve's asking uses,
// which always points at re-approving afterward.

use crate::record::DeriveError;

fn derive_what(
    rf: &RecordFile,
    led: &Ledger,
    e: &DeriveError,
) -> (&'static rule::Rule, String, Next) {
    let q = |h: &str| Entry::of_heading(led, rf, h).inline();
    match e {
        DeriveError::Dangling { section, entry } => (
            &rule::DEPENDS_ENTRY_RESOLVES,
            format!(
                "{} depends on \"{}\" which is no heading in this file",
                q(&rf.sections[*section].heading_text),
                entry
            ),
            Next::agent(Act::Rewrites(Part::Entry)),
        ),
        DeriveError::Cycle(names) => (
            &rule::DEPENDS_LINES_HAVE_NO_CYCLE,
            format!(
                "{}: depends lines lead back to their own question: {}",
                rf.rel,
                names.iter().map(|n| q(n)).collect::<Vec<_>>().join(", ")
            ),
            Next::agent(Act::Rewrites(Part::LineOf(LineKind::Depends))),
        ),
        DeriveError::SelfDep(h) => (
            &rule::QUESTION_NOT_ON_ITSELF,
            format!("{} depends on itself", q(h)),
            Next::agent(Act::Removes(Part::Entry)),
        ),
    }
}

pub fn derive_error(rf: &RecordFile, led: &Ledger, e: &DeriveError) -> Said {
    let (r, found, next) = derive_what(rf, led, e);
    said(r, found, next)
}

pub fn answered_id_missing(q: &Entry) -> Said {
    said(
        &crate::rule::ANSWERED_QUESTION_STAYS_IN_FILES,
        format!("{} is missing from every topic file", q.inline()),
        Next::agent(Act::Restores(Part::Section)),
    )
}

/// The kind of a reference line by the word that opens it.
fn line_kind(word: &str) -> LineKind {
    match word {
        "depends" => LineKind::Depends,
        "supersedes" => LineKind::Supersedes,
        "blame" => LineKind::Blame,
        _ => LineKind::Terms,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // adr: b0554224-15e4-4e91-a2bb-9ae5667803f4
    #[test]
    fn a_second_blame_line_is_a_reference_line_given_twice() {
        assert_eq!(
            section_shape_error(
                &Entry::bare("Does X?", "x.md", crate::status::QuestionStatus::NotAsked),
                "blame: second blame line, line 6"
            )
            .text(),
            "\"Does X?\" x.md (not asked): blame second line, line 6; agent rewrites the blame line"
        );
    }

    #[test]
    fn a_tell_and_a_length_hit_pick_their_rule_from_their_kind() {
        use crate::tells::{LengthKind, TellKind};
        let e = Entry::bare("H?", "x.md", crate::status::QuestionStatus::NotAsked);
        assert_eq!(
            tell("x.md", 1, Some(&e), "said", TellKind::Provenance)
                .rule
                .name,
            rule::TELL_NAMES_SPEAKER.name
        );
        assert_eq!(
            tell("x.md", 1, Some(&e), "and", TellKind::Join).rule.name,
            rule::TELL_JOINS_TWO_QUESTIONS.name
        );
        assert_eq!(
            too_long("x.md", 1, &e, LengthKind::OneWordOption, 3)
                .rule
                .name,
            rule::DOES_OPTION_IS_ONE_WORD.name
        );
        assert_eq!(
            too_long("x.md", 1, &e, LengthKind::Option, 30).rule.name,
            rule::OPTION_WORD_LIMIT.name
        );
        assert_eq!(
            too_long("x.md", 1, &e, LengthKind::Why, 30).rule.name,
            rule::WHY_WORD_LIMIT.name
        );
        assert_eq!(
            too_long("x.md", 1, &e, LengthKind::Costs, 30).rule.name,
            rule::COSTS_WORD_LIMIT.name
        );
    }
}
