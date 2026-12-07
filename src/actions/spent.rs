//! The `replaced:` lines of the terms file that have done their work.

use super::row;
use crate::ledger::{Ledger, Row};
use crate::record::RecordFile;
use crate::terms::{self, TermsFile};
use std::collections::BTreeSet;

/// The terms file with its spent lines taken out, and the rows that go with
/// the change.
pub(super) struct Spent {
    /// The terms file as it is to be written.
    pub tf: TermsFile,
    /// The text of the file now, to put back when the ledger refuses the
    /// rows.
    before: String,
    /// The file's own `terms` row and a `term` row for each entry whose
    /// text changed, exactly as the approval of the terms file writes them.
    pub rows: Vec<Row>,
}

/// A `replaced:` line is spent when it reaches no current decision any more
/// (per "What does let a word leave a term while a decision pairs it?",
/// a45bcd34 A: a line stands for the decisions pairing the word, and
/// "What does write the word a line of a term's entry names?", b23d52fe A).
/// The command that supersedes the last decision a line reaches takes the
/// line out of the terms file, and its rows go in the same append as that
/// command's own: `rows`, the rows the command writes, are read as written,
/// so the decisions they supersede no longer count as current, and the
/// lines they leave reaching nothing are the ones taken out. `tf` is the
/// terms file `require_terms` returned: approved, so the `terms` row it
/// gets here is the approval of a file that was approved, whose entry texts
/// moved by the lines alone. A line that still reaches a decision (one read
/// and not passed, one not yet superseded) stays. `None` when no line is
/// spent. The one function `adr approve` of a topic file and `adr answer`
/// both go through. An error is the terms file unread, before anything is
/// written.
pub(super) fn take_out(
    tf: &TermsFile,
    records: &[RecordFile],
    led: &Ledger,
    rows: &[Row],
    time: &str,
) -> std::io::Result<Option<Spent>> {
    let reaching = |led: &Ledger| -> BTreeSet<usize> {
        terms::reached(records, &tf.terms, led)
            .iter()
            .flat_map(|r| r.reaching.iter().map(|(_, line)| line.line))
            .collect()
    };
    let before = reaching(led);
    if before.is_empty() {
        return Ok(None);
    }
    let after = Ledger {
        rows: led.rows.iter().chain(rows).cloned().collect(),
        malformed: Vec::new(),
    };
    let still = reaching(&after);
    let spent: Vec<usize> = before.difference(&still).copied().collect();
    if spent.is_empty() {
        return Ok(None);
    }
    let text = std::fs::read_to_string(&tf.path)?;
    let mut lines = tf.lines.clone();
    for line in spent.iter().rev() {
        lines.remove(line - 1);
    }
    let mut new = terms::parse(&lines);
    new.path = tf.path.clone();
    let mut out = vec![row(
        time,
        "terms",
        "-",
        &terms::file_hash(&new),
        crate::repo::TERMS_PATH,
    )];
    out.extend(new.terms.iter().filter_map(|t| {
        let id = t.id.as_deref()?;
        let hash = terms::term_hash(t);
        led.latest_for_id("term", id)
            .is_none_or(|r| r.hash != hash)
            .then(|| row(time, "term", id, &hash, &t.name))
    }));
    Ok(Some(Spent {
        tf: new,
        before: text,
        rows: out,
    }))
}

impl Spent {
    /// Writes the terms file without its spent lines.
    pub fn write(&self) -> std::io::Result<()> {
        terms::save(&self.tf)
    }

    /// Puts the terms file back as it was.
    pub fn put_back(&self) {
        let _ = std::fs::write(&self.tf.path, &self.before);
    }
}
