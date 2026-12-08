//! What waits for a builder (per "What does check print of a finding that
//! waits for a builder?", 0ccc4bce A): the findings that fail nothing and
//! whose move is a build. One collector reads them for `check`, which prints
//! a count line for each kind, and for `show`, which lists them as moves
//! (per "What does show print of the records?", 0b065754 A).
use super::{brief, tests};
use crate::ledger::Ledger;
use crate::moves::Move;
use crate::msg;
use crate::out::Line;
use crate::record::RecordFile;
use crate::repo::Source;
use crate::rules::Finding;
use crate::terms::Term;
use std::collections::HashMap;
use std::path::Path;

/// The kinds of what waits for a builder, in the order `check` counts them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wait {
    /// An answered decision no tracked file holds the tie of, whatever move
    /// it carries (the build, or the wait before it).
    Untested,
    /// A test tied to a decision that is not current.
    StaleTest,
    /// A from-comment of the brief naming a decision that is not current or
    /// a retired term.
    BriefComment,
}

/// One thing that waits for a builder.
#[derive(Debug, Clone)]
pub struct Waiting {
    pub kind: Wait,
    /// The file it concerns: the topic file of the decision, or the brief.
    pub file: String,
    /// The finding as `check` printed it before it counted, what was found
    /// and the move that clears it: a tie out of force. An untested decision
    /// is its move alone.
    pub finding: Option<Finding>,
    /// The move that clears it.
    pub mv: Move,
}

/// What the builder's findings of one run hold: the failures of the brief
/// (a sentence with no from-comment, a malformed one, one naming nothing)
/// and what waits for a builder.
pub(crate) struct Work {
    pub brief_failures: Vec<Finding>,
    pub waiting: Vec<Waiting>,
}

/// Every finding that waits for a builder, and the brief's failures beside
/// them. `records` are the topic files of the record at `record_root`; `code`
/// is where the tests and the brief are read; `builds` is whether a decision
/// with no test has a build move (`satellite::builds`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn work(
    code: &Path,
    record_root: &Path,
    records: &[RecordFile],
    terms: &[Term],
    led: &Ledger,
    ties: Option<&HashMap<String, Vec<String>>>,
    source: &Source,
    role: crate::session::Role,
    builds: bool,
) -> Work {
    let (brief_failures, brief_waiting) =
        brief::check_brief(code, source, records, terms, led, role);
    let mut waiting = brief_waiting;
    waiting.extend(tests::check_tests(
        code,
        record_root,
        records,
        led,
        ties,
        source,
        role,
        builds,
    ));
    Work {
        brief_failures,
        waiting,
    }
}

/// The line `check` prints for each kind that has something waiting: the
/// count and the command that lists them (0ccc4bce A). A line with no move.
pub(crate) fn count_lines(waiting: &[Waiting]) -> Vec<Line> {
    type Text = fn(usize) -> String;
    let kinds: [(Wait, Text); 3] = [
        (Wait::Untested, msg::waiting_untested),
        (Wait::StaleTest, msg::waiting_stale_tests),
        (Wait::BriefComment, msg::waiting_brief_comments),
    ];
    kinds
        .iter()
        .filter_map(|(kind, text)| {
            let n = waiting.iter().filter(|w| w.kind == *kind).count();
            (n > 0).then(|| Line::Record {
                depth: 0,
                text: text(n),
            })
        })
        .collect()
}
