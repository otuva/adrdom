//! What is next in a topic file, and the lines of the `show` listing.

// --- what is next in a topic file (`moves::of_topic_file`) ----------------
// One line per move, each opening with who makes it, in the words a
// refusal uses. `show` prints them under the file, `approve` when it has
// nothing to ask.

// --- show: the lines of its listing ----------------------------------------
use crate::entry::Entry;
// Labels and layout, no refusal among them: a note carries no `Next`.

/// The header of a group of findings on a terminal (per "What does the tool
/// add to the shape of what it prints to a terminal?", f3c9e736 A).
pub fn group_findings() -> String {
    "Findings".to_string()
}

/// The header of a group of moves on a terminal.
pub fn group_moves() -> String {
    "Moves".to_string()
}

/// What binds in the text around it (per "Does the tool print what binds
/// where it prints text of the record that does not?", 323021f1 A): the option
/// the owner picked. Every print of a decision's body carries it, once.
pub fn show_binds() -> String {
    "the decision is the option the owner picked; the rest explains it".to_string()
}

/// The line a topic summary is printed under (per the same decision): it
/// says what the lines after it are and what binds, before they are read.
pub fn show_summary_explains() -> String {
    "topic summary: explains the decisions".to_string()
}

/// Under a question asked for whole: the things it stands on, as entries.
pub fn show_stands_on() -> String {
    "stands on:".to_string()
}

/// Under a question asked for whole: the questions it supersedes.
pub fn show_supersedes() -> String {
    "supersedes:".to_string()
}

/// Under a question or a term asked for whole: the current or open
/// questions whose depends line names it, as entries.
pub fn show_stands_on_it() -> String {
    "stands on it:".to_string()
}

/// Under a superseded question asked for whole: what replaced it, as
/// entries.
pub fn show_replaced_by() -> String {
    "replaced by:".to_string()
}

/// Under a term asked for whole: its aliases.
pub fn show_aliases(aliases: &[String]) -> String {
    format!("aliases: {}", aliases.join(", "))
}

/// With no finding and no move to print (per "What does show print of the
/// records?", 0b065754 A, a bare run prints what has a move).
pub fn show_nothing_has_a_move() -> String {
    "nothing has a move".to_string()
}

/// A phrase banned now: the opening of its hash, which names it, and what
/// `ban_says` says of it.
pub fn show_ban(opening: &str, says: &str) -> String {
    format!("{} {}", opening, says)
}

/// What is said of a phrase banned now: the day it was banned, how many words
/// it holds when its row says so, and the name of its term when it has one.
pub fn ban_says(day: &str, words: Option<usize>, term: Option<&str>) -> String {
    let words = match words {
        Some(1) => " of 1 word".to_string(),
        Some(n) => format!(" of {} words", n),
        None => String::new(),
    };
    let term = term
        .map(|t| format!(", term \"{}\"", t))
        .unwrap_or_default();
    format!("banned {}: a phrase{}{}", day, words, term)
}

/// With no phrase banned.
pub fn show_nothing_is_banned() -> String {
    "nothing is banned".to_string()
}

/// When the words given to show match no question (per "What does show print
/// when words match nothing in the records?", ca2ec4d5 A).
pub fn show_no_match(words: &[String]) -> String {
    format!("no question holds {}", words.join(" or "))
}

/// Above the questions nearest by embedding to words that match nothing: the
/// mark that they are near, not matches.
pub fn show_near() -> String {
    "near by embedding, none holds the words:".to_string()
}

/// The line that closes a list cut at ten (per "What bounds the questions
/// show prints?", 7ed5147d A): how many of the total were printed, the count
/// per file (`per_file`; none for a list that has no files), the command for
/// the rest.
/// `adr plan` closes the reader rows it left out with the same line.
pub fn show_cut(
    printed: usize,
    total: usize,
    per_file: Option<&[(String, usize)]>,
    rest: &str,
) -> String {
    let mut parts = vec![format!("{} of {}", printed, total)];
    if let Some(per_file) = per_file.filter(|p| !p.is_empty()) {
        let files: Vec<String> = per_file
            .iter()
            .map(|(file, n)| format!("{} {}", file, n))
            .collect();
        parts.push(files.join(", "));
    }
    parts.push(rest.to_string());
    parts.join("; ")
}

/// Under a question not yet asked: no neighbour of its heading and no word of
/// the reader on its body is on record.
/// The move that reads them is the file's own (`moves::of_planning`), not
/// computed here a second time.
pub fn show_no_records() -> String {
    "neighbours: none on record yet".to_string()
}

/// After the rows of a blame file under `show --questions`: how many of its
/// `decision` rows a question names and how many none names (per "Does check
/// report a decision row that no question names?", ee27fd4c A).
pub fn show_decision_rows(with: usize, without: usize) -> String {
    format!(
        "decision rows: {} with a question, {} with none",
        with, without
    )
}

/// Above the lines of a changed part whose approved text no commit holds:
/// every line is shown as added, and why.
pub fn show_no_baseline() -> String {
    "the approved text is in no commit: every line shows as added".to_string()
}

/// Above the questions struck from a plan whose approved version no commit
/// holds, when the ledger alone cannot tell which of them the latest plan
/// held.
pub fn show_struck_unsure() -> String {
    "the approved plan is in no commit: every question approved for this file and gone from it is named, some may have left by an earlier approval".to_string()
}

/// Under a question gone from a topic file that another topic file holds now
/// (per "What does leave a topic file by a plan change?"): it moved, it is
/// not struck.
pub fn show_moved_to(file: &str) -> String {
    format!("moved to {}", file)
}

/// A decision that stays current through a changed depends line, apart from
/// every other change of the plan (per "What does the owner see of a
/// decision that stays current through a changed depends line?"): the
/// headings of the superseded questions its line left, then its own. A
/// decision a `supersedes:` entry carries under an answer set (`carried`:
/// the question superseding and the set, per "What does keep current a
/// decision a supersedes line names for standing on its target?", 76d61368 A)
/// names them before the headings.
pub fn show_stays_current(
    off: &[Entry],
    decision: &Entry,
    carried: Option<(&Entry, &crate::record::AnswerSet)>,
) -> String {
    let off: Vec<String> = off.iter().map(Entry::inline).collect();
    let carry = carried.map_or(String::new(), |(by, set)| {
        format!(
            ", carried at an answer in {} of {}",
            crate::record::canonical_set(set),
            by.inline()
        )
    });
    format!(
        "stays current{}, off {}: {}",
        carry,
        off.join(", "),
        decision.inline()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    // adr: a469ecb9-a4f1-4a2a-89c5-7378cc1138b4
    //
    // The words of the count `show --questions` prints.
    #[test]
    fn the_count_of_decision_rows_reads_word_for_word() {
        assert_eq!(
            show_decision_rows(1, 2),
            "decision rows: 1 with a question, 2 with none"
        );
    }
}
