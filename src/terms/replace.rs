//! What the `replaced:` lines of a term's entry reach, and what is wrong
//! with a line. Pure: it reads the entry, the pairings of the current
//! decisions and the ledger's states, and writes nothing.

use super::{phrase_lookup, Term, TermsFile};
use crate::depends::{resolve_supersedes, supersedes_entries, SupersedesError};
use crate::ledger::Ledger;
use crate::state::{self, DependentEntry, DependentSource};
use std::collections::HashMap;

/// What is wrong with one `replaced:` line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
    /// The word put in is a word of no term that is not retired (per "What
    /// does a line of a term's entry put in the place of a word?", c0ad4052
    /// A: a word of the same term or of another term).
    PutInNoTerm,
    /// The word put in is the word it replaces, which is no other word (per
    /// "What does let a word leave a term while a decision pairs it?",
    /// a45bcd34 A).
    PutInIsWord,
    /// A decision the line names, as written, is no decision that stands
    /// and no decision that is superseded.
    NamedNotFound(String),
    /// The heading of a decision the line names, as written, is the heading
    /// of decisions in more than one topic file (the files, sorted).
    NamedAmbiguous(String, Vec<String>),
    /// A current decision the line names, as written, does not pair the
    /// word to the term.
    NamedNotPairing(String),
    /// The decision (its identifier) is reached by this line and by the
    /// earlier line at `first_line`, which replaces the same word (per
    /// "What does bound the decisions a line of a term's entry reaches?",
    /// 5742d0d1 A).
    ReachedTwice { decision: String, first_line: usize },
    /// The line names no decision and no current decision pairs its word to
    /// the term.
    ReachesNothing,
}

/// One `replaced:` line, what it reaches and what is wrong with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineReach {
    /// Index into the entry's `replaced`.
    pub index: usize,
    /// The identifiers of the current decisions the line reaches: those it
    /// names that pair its word to the term, or, with none named, every
    /// current decision that pairs the word to the term (per 5742d0d1 A).
    pub reached: Vec<String>,
    pub faults: Vec<Fault>,
}

/// The lines of one term's entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TermReach {
    /// Index into `TermsFile::terms`.
    pub term: usize,
    pub lines: Vec<LineReach>,
}

/// The reach of every entry of `tf` that holds a `replaced:` line, in file
/// order. `dependents` is `state::dependent_entries`; only its decisions
/// are read. `cross_file_headings` is `depends::cross_file_heading_index`,
/// the one reading by which a name is a heading or an identifier. A named
/// decision that is superseded is done, no fault: the line stays until its
/// entry is rewritten.
pub fn reach(
    tf: &TermsFile,
    dependents: &[DependentEntry],
    cross_file_headings: &HashMap<String, Vec<(String, String)>>,
    led: &Ledger,
) -> Vec<TermReach> {
    let lookup = phrase_lookup(&tf.terms);
    // The pairs `(word lowercased, term id)` of each current decision, in
    // the order `dependents` lists the decisions.
    let pairings: Vec<(&str, Vec<(String, &str)>)> = dependents
        .iter()
        .filter_map(|d| match &d.source {
            DependentSource::Decision(e) => Some((
                e.id.as_deref()?,
                d.pairs
                    .iter()
                    .map(|(w, u)| (w.to_lowercase(), u.as_str()))
                    .collect(),
            )),
            _ => None,
        })
        .collect();

    tf.terms
        .iter()
        .enumerate()
        .filter(|(_, t)| !t.replaced.is_empty())
        .map(|(term, t)| TermReach {
            term,
            lines: lines_of(t, &lookup, &pairings, cross_file_headings, led),
        })
        .collect()
}

/// Turns each decision a `replaced:` line names by its heading into its
/// identifier, in the lines of the entry named `only` (every entry with
/// `None`), the way approve turns the headings of a `depends:` line; the
/// file is parsed again from the lines it now holds. A name that resolves
/// to no current decision (an identifier of a superseded decision, or a
/// fault `reach` reports) stays as written.
pub fn name_decisions_by_id(
    tf: &mut TermsFile,
    only: Option<&str>,
    cross_file_headings: &HashMap<String, Vec<(String, String)>>,
    led: &Ledger,
) {
    let mut changed = false;
    for t in tf.terms.iter().filter(|t| only.is_none_or(|n| n == t.name)) {
        for r in t.replaced.iter().filter(|r| !r.named.is_empty()) {
            let ids: Vec<String> = supersedes_entries(&r.named, cross_file_headings, led)
                .into_iter()
                .map(|text| resolve_supersedes(&text, cross_file_headings, led).unwrap_or(text))
                .collect();
            if ids.join(", ") != r.named.join(", ") {
                tf.lines[r.line - 1] =
                    format!("replaced: {} = {}; {}", r.word, r.put, ids.join(", "));
                changed = true;
            }
        }
    }
    if changed {
        let reparsed = super::parse(&tf.lines);
        tf.terms = reparsed.terms;
        tf.errors = reparsed.errors;
    }
}

fn lines_of(
    t: &Term,
    lookup: &HashMap<String, String>,
    pairings: &[(&str, Vec<(String, &str)>)],
    cross: &HashMap<String, Vec<(String, String)>>,
    led: &Ledger,
) -> Vec<LineReach> {
    let tid = t.id.as_deref().unwrap_or_default();
    let pairing = |word: &str| -> Vec<&str> {
        pairings
            .iter()
            .filter(|(_, pairs)| pairs.iter().any(|(w, u)| w == word && *u == tid))
            .map(|(id, _)| *id)
            .collect()
    };
    // (word lowercased, decision) -> the line that reached it first.
    let mut first: HashMap<(String, String), usize> = HashMap::new();
    let mut out = Vec::new();
    for (index, r) in t.replaced.iter().enumerate() {
        let word = r.word.to_lowercase();
        let pairing = pairing(&word);
        let mut faults = Vec::new();
        if r.put.to_lowercase() == word {
            faults.push(Fault::PutInIsWord);
        } else if !lookup.contains_key(&r.put.to_lowercase()) {
            faults.push(Fault::PutInNoTerm);
        }
        let mut reached: Vec<String> = Vec::new();
        if r.named.is_empty() {
            reached.extend(pairing.iter().map(|id| id.to_string()));
            if reached.is_empty() {
                faults.push(Fault::ReachesNothing);
            }
        }
        for text in supersedes_entries(&r.named, cross, led) {
            match resolve_supersedes(&text, cross, led) {
                Ok(id) if pairing.contains(&id.as_str()) => {
                    if !reached.contains(&id) {
                        reached.push(id);
                    }
                }
                Ok(_) => faults.push(Fault::NamedNotPairing(text)),
                Err(SupersedesError::Ambiguous(files)) => {
                    faults.push(Fault::NamedAmbiguous(text, files))
                }
                Err(SupersedesError::NotCurrent) if state::is_superseded(led, &text) => {}
                Err(SupersedesError::NotCurrent) => faults.push(Fault::NamedNotFound(text)),
            }
        }
        for id in &reached {
            match first.get(&(word.clone(), id.clone())) {
                Some(&first_line) => faults.push(Fault::ReachedTwice {
                    decision: id.clone(),
                    first_line,
                }),
                None => {
                    first.insert((word.clone(), id.clone()), r.line);
                }
            }
        }
        out.push(LineReach {
            index,
            reached,
            faults,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terms::parse;

    fn file(text: &str) -> TermsFile {
        parse(&crate::record::split_lines(text))
    }

    fn reach_of(text: &str) -> Vec<TermReach> {
        reach(&file(text), &[], &HashMap::new(), &Ledger::default())
    }

    const TWO: &str = "# Terms\n\n\
## apple\nid: 11111111-1111-1111-1111-111111111111\ndefinition: A fruit.\naliases: \n\
replaced: pome = fruit\nreplaced: pome = fruit\nreplaced: x = x\n\n\
## fruit\nid: 22222222-2222-2222-2222-222222222222\ndefinition: A thing.\naliases: \n";

    #[test]
    fn a_line_putting_in_no_word_of_a_term_or_its_own_word_is_faulty() {
        let r = reach_of(TWO);
        assert_eq!(r.len(), 1);
        let lines = &r[0].lines;
        assert_eq!(lines.len(), 3);
        assert!(!lines[0].faults.contains(&Fault::PutInNoTerm));
        assert_eq!(lines[0].faults, vec![Fault::ReachesNothing]);
        assert_eq!(
            lines[2].faults,
            vec![Fault::PutInIsWord, Fault::ReachesNothing]
        );
    }
}
