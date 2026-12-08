//! The current decisions the `replaced:` lines of the terms file write in,
//! what stands beside each, and the text the reader reads of the decision
//! written in the new word. Pure: it reads the topic files, the terms, the
//! ledger and the reader's rows, and writes nothing. The one computation
//! `adr plan` (which writes), `approve` and `check` (which gate on it) and
//! the reader file's live set read, so none keeps a second copy of which
//! decisions are written in or what was written.
//!
//! Per "What does write the word a line of a term's entry names?" (b23d52fe
//! A) the tool writes the decision in the word the line names, and the
//! reader reads it; per "What does pass a decision to a word of another
//! term?" (8f2855b6 A) a word of another term passes by the reader's word,
//! consistent or unrelated, on every neighbour.

use super::{
    phrases_of, reach, rewrite, spans, LineReach, Reach, Term, TermReach, TermsFile, Writing,
};
use crate::depends;
use crate::ledger::Ledger;
use crate::reader::{Kind, Row};
use crate::record::{self, RecordFile};
use crate::state;
use std::collections::{BTreeMap, BTreeSet, HashSet};

/// The words of the reader on a pair that pass a decision to a word of
/// another term (8f2855b6 A).
pub const PASSING: [&str; 2] = ["consistent", "unrelated"];

/// The identifier a rewrite is read under: the text the reader reads holds
/// no identifier, and only `adr plan` mints the one a written section gets.
const READ_AS: &str = "00000000-0000-4000-8000-000000000000";

/// A current decision a line of an entry writes in.
pub struct WrittenIn<'a> {
    /// Index into the records of the topic file holding the decision.
    pub file: usize,
    /// Index into that file's sections.
    pub section: usize,
    pub id: String,
    /// Each line that writes in it, with the entry holding it.
    pub writing: Vec<Writing<'a>>,
    /// A line that reaches it has a fault, which approve refuses the entry
    /// on: nothing is written or read for it.
    pub faulty: bool,
    /// A line that writes in it puts in a word of a term other than the one
    /// of its entry.
    pub other_term: bool,
    /// The identifier of the term of each word put in.
    pub put_terms: Vec<String>,
    /// The section the tool wrote beside it, an index into the same file's
    /// sections (`status::written_by_tool`).
    pub written: Option<usize>,
    /// The section beside it is what the tool writes of it from the lines
    /// now (`written_is_what_the_tool_writes`); false with none beside it.
    pub written_matches: bool,
    /// A question not yet answered supersedes it, in any topic file.
    pub superseded: bool,
    /// What the reader reads of the decision written in the new word: its
    /// heading and picked option sentence (`Section::set_text`).
    pub text: String,
}

/// What stands of one decision a line writes in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Standing {
    /// The section in the new word is beside it, and is what the tool writes.
    Written,
    /// A section the tool wrote stands beside it but is not what the tool
    /// writes of it now (`written_is_what_the_tool_writes`): the decision
    /// is not written until the agent removes the section and `adr plan`
    /// writes it again (WRITTEN_SECTION_IS_WHAT_THE_TOOL_WRITES, b23d52fe A).
    WrittenDiffers,
    /// A question not yet answered supersedes it.
    Superseded,
    /// Read for a word of another term and not passed: each neighbour whose
    /// word is not consistent or unrelated, with that word.
    Held(Vec<(String, String)>),
    /// A word put in is a word of an entry with no identifier on disk: the
    /// tool writes nothing before the owner approves that entry, so `adr
    /// plan` cannot clear it. The identifiers of those terms.
    AwaitsEntries(Vec<String>),
    /// Nothing stands: `adr plan` writes it.
    Waiting,
}

/// The lines of `reaches` that reach the decision `id` (in which they
/// write or not), with the entry holding each (`Writing`), and the
/// line's own reach.
fn lines_reaching<'a, 'r>(
    reaches: &'r [TermReach],
    terms_list: &'a [Term],
    id: &str,
) -> Vec<(Writing<'a>, &'r LineReach)> {
    reaches
        .iter()
        .flat_map(|tr| {
            let term = &terms_list[tr.term];
            tr.lines
                .iter()
                .filter(|lr| lr.reached.iter().any(|d| d == id))
                .map(move |lr| ((term, &term.replaced[lr.index]), lr))
        })
        .collect()
}

/// The text the reader reads of the section `lines` hold: its heading and
/// picked option sentence.
fn set_text_of(lines: &[String]) -> String {
    let mut text = vec!["# T".to_string(), String::new()];
    text.extend(lines.iter().cloned());
    record::parse_sections(&text)
        .first()
        .map(record::Section::set_text)
        .unwrap_or_default()
}

/// What the lines of `terms_list` reach and write in the current decisions of
/// `records`.
fn reach_in(records: &[RecordFile], terms_list: &[Term], led: &Ledger) -> Reach {
    let dependents = state::dependent_entries(records, led, terms_list, false, false);
    let cross = depends::cross_file_heading_index(records, led);
    reach(terms_list, records, &dependents, &cross, led)
}

/// The line numbers in the terms file of the lines that reach a current
/// decision, whether they write in it or not: a line is spent once it
/// reaches none (per "What does let a word leave a term while a decision
/// pairs it?", a45bcd34 A).
pub fn reaching_lines(
    records: &[RecordFile],
    terms_list: &[Term],
    led: &Ledger,
) -> BTreeSet<usize> {
    reach_in(records, terms_list, led)
        .entries
        .iter()
        .flat_map(|tr| {
            let t = &terms_list[tr.term];
            tr.lines
                .iter()
                .filter(|lr| !lr.reached.is_empty())
                .map(move |lr| t.replaced[lr.index].line)
        })
        .collect()
}

/// Every current decision of `records` a line of `terms_list` writes in, in
/// file order, over the terms with an identifier on every entry
/// (`terms::minted_copy`): a word put in that names an entry still waiting
/// for its first approval is a word of a term then, as in every judgement.
pub fn written_in<'a>(
    records: &[RecordFile],
    terms_list: &'a [Term],
    led: &Ledger,
) -> Vec<WrittenIn<'a>> {
    if terms_list.iter().all(|t| t.replaced.is_empty()) {
        return Vec::new();
    }
    let reaches = reach_in(records, terms_list, led).entries;
    let ids: HashSet<&str> = reaches
        .iter()
        .flat_map(|tr| tr.lines.iter())
        .flat_map(|lr| lr.wrote.iter().map(String::as_str))
        .collect();
    if ids.is_empty() {
        return Vec::new();
    }
    let all_files: HashSet<String> = records.iter().map(|rf| rf.rel.clone()).collect();
    let open = depends::replaced_base(
        records,
        &all_files,
        &depends::cross_file_heading_index(records, led),
        led,
    );
    let phrases = phrases_of(terms_list);
    let mut out = Vec::new();
    for (file, rf) in records.iter().enumerate() {
        for (section, sec) in rf.sections.iter().enumerate() {
            let Some(id) = sec.id.as_deref().filter(|id| ids.contains(id)) else {
                continue;
            };
            let lines = lines_reaching(&reaches, terms_list, id);
            let faulty = lines.iter().any(|(_, lr)| !lr.faults.is_empty());
            let writing: Vec<Writing> = lines
                .into_iter()
                .filter(|(_, lr)| lr.wrote.iter().any(|d| d == id))
                .map(|(r, _)| r)
                .collect();
            // The terms of the words each text put in holds.
            let put_words: Vec<(&Term, String)> = writing
                .iter()
                .flat_map(|(t, r)| {
                    spans(&r.put.trim().to_lowercase(), &phrases)
                        .into_iter()
                        .map(move |s| (*t, s.id))
                })
                .collect();
            let put_terms: Vec<String> = put_words.iter().map(|(_, id)| id.clone()).collect();
            let other_term = put_words.iter().any(|(t, id)| Some(id) != t.id.as_ref());
            let text = set_text_of(&rewrite(&rf.lines, sec, &writing, &phrases, READ_AS));
            let written = rf
                .sections
                .iter()
                .position(|s| crate::status::written_by_tool(led, rf, s) == Some(section));
            // A question not yet answered supersedes the decision (the
            // written section itself counts for none, `replaced_base`): the
            // tool writes nothing of it, so a section beside it is not what
            // the tool writes (b23d52fe A, e4a046f8 A).
            let written_matches = written.is_some_and(|w| {
                !open.contains(id)
                    && written_is_what_the_tool_writes(
                        &rf.lines,
                        sec,
                        &rf.sections[w],
                        &writing,
                        &phrases,
                    )
            });
            out.push(WrittenIn {
                file,
                section,
                id: id.to_string(),
                writing,
                faulty,
                other_term,
                put_terms,
                written,
                written_matches,
                superseded: open.contains(id),
                text,
            });
        }
    }
    out
}

/// True when `written`, the section the tool wrote beside the decision `old`
/// (both of `lines`), is what the tool writes of `old` from the lines that
/// write in it now, compared trimmed (per "What does the decision written in
/// another word keep of the one it supersedes?", e4a046f8 A). The one
/// equality `check` (`written_section_findings`) and the gate on the entry
/// (`WrittenIn::standing`) both read.
pub fn written_is_what_the_tool_writes(
    lines: &[String],
    old: &record::Section,
    written: &record::Section,
    writing: &[Writing],
    phrases: &[(String, String)],
) -> bool {
    let trimmed = |lines: &[String]| -> Vec<String> {
        let mut out: Vec<String> = lines.iter().map(|l| l.trim().to_string()).collect();
        while out.last().is_some_and(String::is_empty) {
            out.pop();
        }
        out
    };
    let new_id = written.id.as_deref().unwrap_or_default();
    trimmed(&rewrite(lines, old, writing, phrases, new_id))
        == trimmed(&lines[written.start..written.end])
}

impl WrittenIn<'_> {
    /// The hash of the text the reader reads of the decision written in the
    /// new word: the text its rows are keyed by.
    pub fn text_hash(&self) -> String {
        record::sha256_hex(&self.text)
    }

    /// Each neighbour the reader gave a word that does not pass, with that
    /// word (`set_words`).
    pub fn unpassed(&self, rows: &[Row], model: &str, led: &Ledger) -> Vec<(String, String)> {
        set_words(rows, &self.text_hash(), model, led)
            .into_iter()
            .filter(|r| !PASSING.contains(&r.word.as_str()))
            .map(|r| (r.neighbour.clone(), r.word.clone()))
            .collect()
    }

    /// What stands of the decision: written, superseded, waiting for the
    /// approval of the entry of a word put in (`unapproved`, the
    /// identifiers of terms with none on disk, `unapproved_ids`), read and
    /// not passed, or waiting for `adr plan`.
    pub fn standing(
        &self,
        rows: &[Row],
        model: &str,
        led: &Ledger,
        unapproved: &HashSet<String>,
    ) -> Standing {
        if self.written.is_some() {
            return if self.written_matches {
                Standing::Written
            } else {
                Standing::WrittenDiffers
            };
        }
        if self.superseded {
            return Standing::Superseded;
        }
        let awaited: Vec<String> = self
            .put_terms
            .iter()
            .filter(|id| unapproved.contains(*id))
            .cloned()
            .collect();
        if !awaited.is_empty() {
            return Standing::AwaitsEntries(awaited);
        }
        if self.other_term {
            let unpassed = self.unpassed(rows, model, led);
            if !unpassed.is_empty() {
                return Standing::Held(unpassed);
            }
        }
        Standing::Waiting
    }
}

/// The words of the reader on the text of a decision written in another
/// word, by its hash (`WrittenIn::text_hash`): the latest row of each current
/// decision, in the order the neighbours first appear, written with the
/// prompt and model that read a pair now. A row whose neighbour is no
/// current decision is no word on it. The one selection the gate on the
/// entry and the view of the written decision read.
pub fn set_words<'a>(rows: &'a [Row], text_hash: &str, model: &str, led: &Ledger) -> Vec<&'a Row> {
    let prompt = Kind::Set.prompt_hash();
    let mut order: Vec<&str> = Vec::new();
    let mut last: BTreeMap<&str, &Row> = BTreeMap::new();
    for r in rows
        .iter()
        .filter(|r| r.text_hash == text_hash && r.prompt_hash == prompt && r.model == model)
        .filter(|r| state::is_current(led, &r.neighbour))
    {
        if last.insert(r.neighbour.as_str(), r).is_none() {
            order.push(r.neighbour.as_str());
        }
    }
    order.into_iter().map(|n| last[n]).collect()
}

/// The identifiers (as `minted` holds them) of the terms whose entry has no
/// identifier in `on_disk`, the terms file as it is on disk: entries the
/// owner has not approved.
pub fn unapproved_ids(on_disk: &TermsFile, minted: &[Term]) -> HashSet<String> {
    on_disk
        .terms
        .iter()
        .zip(minted)
        .filter(|(raw, _)| raw.id.is_none())
        .filter_map(|(_, m)| m.id.clone())
        .collect()
}

/// What keeps the approval of one entry.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Waits {
    /// The topic files `adr plan` has a decision to write in.
    pub plan: BTreeSet<String>,
    /// The topic files holding a section the tool wrote that is not what it
    /// writes: the agent removes it, then runs `adr plan` on the file.
    pub differing: BTreeSet<String>,
    /// The entries a word put in belongs to that the owner approves first.
    pub entries: BTreeSet<String>,
    /// Every topic file holding a decision of the entry that waits.
    pub files: BTreeSet<String>,
}

/// What waits for each entry (by its name) whose lines write in a decision the
/// tool has not written: what keeps the approval of the entry (per "What
/// does write the word a line of a term's entry names?", b23d52fe A: the
/// tool writes the decisions before the approval). A decision with a line
/// that has a fault is no decision that waits: the fault is approve's
/// refusal.
pub fn waiting_files(
    written: &[WrittenIn],
    records: &[RecordFile],
    terms_list: &[Term],
    rows: &[Row],
    model: &str,
    led: &Ledger,
    unapproved: &HashSet<String>,
) -> BTreeMap<String, Waits> {
    let mut out: BTreeMap<String, Waits> = BTreeMap::new();
    for r in written.iter().filter(|r| !r.faulty) {
        let rel = records[r.file].rel.clone();
        let standing = r.standing(rows, model, led, unapproved);
        for (t, _) in &r.writing {
            let w = match &standing {
                Standing::Waiting => {
                    let w = out.entry(t.name.clone()).or_default();
                    w.plan.insert(rel.clone());
                    w
                }
                Standing::WrittenDiffers => {
                    let w = out.entry(t.name.clone()).or_default();
                    w.differing.insert(rel.clone());
                    w
                }
                Standing::AwaitsEntries(ids) => {
                    let w = out.entry(t.name.clone()).or_default();
                    w.entries.extend(
                        terms_list
                            .iter()
                            .filter(|u| u.id.as_ref().is_some_and(|id| ids.contains(id)))
                            .map(|u| u.name.clone()),
                    );
                    w
                }
                _ => continue,
            };
            w.files.insert(rel.clone());
        }
    }
    out
}
