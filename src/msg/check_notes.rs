//! The notes `check` prints, which are never a failure.

use super::*;

// --- check notes ------------------------------------------------------------

/// The line `check` prints in place of the untested decisions (per "What
/// does check print of a finding that waits for a builder?", 0ccc4bce A):
/// how many answered decisions no tracked file holds the tie of, and the
/// command that lists them. A line with no move, the one a count line is
/// (f699dd2d A).
pub fn waiting_untested(count: usize) -> String {
    let what = if count == 1 {
        "answered decision no tracked file holds the tie of"
    } else {
        "answered decisions no tracked file holds the tie of"
    };
    format!("{} {}; {}", count, what, show_all())
}

/// The line `check` prints in place of the tests tied to a decision that is
/// not current (0ccc4bce A): how many, and the command that lists them.
pub fn waiting_stale_tests(count: usize) -> String {
    let what = if count == 1 {
        "test tied to a decision that is not current"
    } else {
        "tests tied to decisions that are not current"
    };
    format!("{} {}; {}", count, what, show_all())
}

/// The line `check` prints in place of the from-comments of the brief that
/// name a decision that is not current or a retired term (0ccc4bce A): how
/// many, and the command that lists them.
pub fn waiting_brief_comments(count: usize) -> String {
    let what = if count == 1 {
        "from-comment of the brief naming a decision that is not current or a retired term"
    } else {
        "from-comments of the brief naming a decision that is not current or a retired term"
    };
    format!("{} {}; {}", count, what, show_all())
}

/// The line `check` prints for the sentences of the topic summaries that name
/// a decision that left force (0ccc4bce A: one count line for each kind): how
/// many, and the command that lists them. What a summary leaves out is not
/// counted: a count would be a target, and a summary that tells every
/// decision is the decisions again.
pub fn waiting_summary_sentences(count: usize) -> String {
    let what = if count == 1 {
        "sentence of a topic summary naming a decision that left force"
    } else {
        "sentences of a topic summary naming a decision that left force"
    };
    format!("{} {}; {}", count, what, show_all())
}

/// The command that lists what waits for a builder (0ccc4bce A, 0b065754 A):
/// `show` with no argument and no bound.
fn show_all() -> String {
    command(&["show", "--all"]).to_string()
}

/// A topic file `check` cannot read: a `parse` finding.
pub fn topic_file_unreadable(path: &str, e: impl Display) -> String {
    file_unreadable(path, e)
}

/// A file of the records that exists and cannot be read as text: a topic
/// file, or adrdom/terms.md.
pub fn file_unreadable(path: &str, e: impl Display) -> String {
    refuse(
        format!(
            "{}: cannot be read as text (e.g. its encoding): {}",
            path, e
        ),
        Next::agent(Act::Rewrites(Part::File(path.to_string()))),
    )
}

/// The owner's approve of one entry that waits, `adr approve adrdom/terms.md
/// <name>` (per "What does approve take for a terms file holding several
/// entries that wait?", da0dc8b1 A).
pub fn approve_entry_cmd(name: &str) -> Cmd {
    command(&["approve", crate::repo::TERMS_PATH, name])
}

/// The owner's approve of one entry of those the finding names: the owner
/// writes the name in place of `<name>`, as `<letter>` in an answer.
fn approve_one_of() -> Next {
    Next::owner_runs(Cmd::adr("approve adrdom/terms.md").then("<name>"))
}

fn quoted_list(names: &[String]) -> String {
    names
        .iter()
        .map(|n| format!("\"{}\"", n))
        .collect::<Vec<_>>()
        .join(", ")
}

/// One entry of `adrdom/terms.md` waits for the owner's approve (per "Does
/// the tool stop while the terms file waits for approval?", aa475aa3 A, and
/// "What does approve take for a terms file holding several entries that
/// wait?", da0dc8b1 A): one finding per entry, each with its own approve.
/// `rel` is the topic file a gated command named, as `terms_not_approved`.
pub fn terms_entry_waits(rel: Option<&str>, name: &str, status: crate::status::TermStatus) -> Said {
    let at = rel.map(|r| format!("{}: ", r)).unwrap_or_default();
    said(
        &crate::rule::TERMS_FILE_APPROVED,
        format!("{}adrdom/terms.md: \"{}\" is {}", at, name, status.name()),
        Next::owner_runs(approve_entry_cmd(name)),
    )
}

/// `adr approve adrdom/terms.md` with no name while entries wait: the
/// owner names one (per da0dc8b1 A).
pub fn approve_terms_names_no_entry(waiting: &[String]) -> Said {
    said(
        &crate::rule::APPROVE_NAMES_ONE_TERM_ENTRY,
        format!(
            "adrdom/terms.md: {} wait, and approve names none of them",
            quoted_list(waiting)
        ),
        approve_one_of(),
    )
}

/// `adr approve adrdom/terms.md <name>` for a name no entry that waits
/// holds; with none waiting, the file is approved as a whole.
pub fn approve_terms_entry_not_waiting(name: &str, waiting: &[String]) -> Said {
    let (found, next) = if waiting.is_empty() {
        (
            format!(
                "adrdom/terms.md: \"{}\" does not wait, and no entry does",
                name
            ),
            Next::owner_runs(Cmd::adr("approve adrdom/terms.md")),
        )
    } else {
        (
            format!(
                "adrdom/terms.md: \"{}\" does not wait; {} wait",
                name,
                quoted_list(waiting)
            ),
            approve_one_of(),
        )
    };
    said(&crate::rule::APPROVE_NAMES_ONE_TERM_ENTRY, found, next)
}

/// An entry name given to approve of a file other than the terms file.
pub fn approve_entry_on_other_file(rel: &str) -> Said {
    said(
        &crate::rule::APPROVE_NAMES_ONE_TERM_ENTRY,
        format!(
            "{}: approve takes an entry name for adrdom/terms.md only",
            rel
        ),
        Next::owner_runs(command(&["approve", rel])),
    )
}

/// The finding on line `n` of unban's input, whose phrase is not banned. By
/// its line and never the phrase: one given here may be a misspelling of a
/// banned one.
pub fn unban_not_banned(n: usize, next: Next) -> String {
    refuse(format!("line {} of the input: not banned", n), next)
}

/// A ban the owner picked that is lifted: `opening` is the opening of its
/// hash.
pub fn ban_not_in_force(opening: &str) -> String {
    refuse(
        format!("{}: not banned", opening),
        Next::owner_runs(Cmd::adr("show --bans")),
    )
}

/// The finding on line `n` of the input of `ban` or `unban`, which holds text
/// and no word: nothing a phrase is made of.
pub fn input_line_without_word(n: usize, next: Next) -> String {
    refuse(format!("line {} of the input: holds no word", n), next)
}

/// `ban` or `unban` with no phrase on its input.
pub fn no_phrase_given(next: Next) -> String {
    refuse("no phrase given".to_string(), next)
}

/// `check --message <file>` could not read the commit message file.
pub fn message_file_unreadable(path: &str, e: impl Display) -> String {
    refuse(
        format!("cannot read the commit message file {}: {}", path, e),
        Next::agent(Act::Rewrites(Part::File(path.to_string()))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    // adr: 0ccc4bce-6254-46cf-9880-1a61973bccf0
    #[test]
    fn a_count_line_names_how_many_and_the_command_that_lists_them() {
        assert_eq!(
            waiting_untested(1),
            "1 answered decision no tracked file holds the tie of; adr show --all"
        );
        assert_eq!(
            waiting_untested(12),
            "12 answered decisions no tracked file holds the tie of; adr show --all"
        );
        assert_eq!(
            waiting_stale_tests(2),
            "2 tests tied to decisions that are not current; adr show --all"
        );
        assert_eq!(
            waiting_brief_comments(1),
            "1 from-comment of the brief naming a decision that is not current or a retired term; adr show --all"
        );
    }
}
