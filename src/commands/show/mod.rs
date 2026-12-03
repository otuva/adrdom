//! `adr show`: what the records hold and every move. With no file, every
//! current decision and every move (per "What does show print when no file
//! is named?", c5e10ae8 A). With a file approve takes -- a topic file, the
//! terms file or a blame file -- every question or entry with its
//! status (a blame file: its origin and each row as written), every depends
//! and supersedes line and the body of an asked question, with what the file
//! holds beyond its latest approval marked (per "Does show print what a file
//! holds past its latest approval?", 91f9652a A), then the moves of that
//! file. What it computes from the records comes under a flag (per
//! "Does a command print a computed view under a flag?", cdc905a2 A):
//! `--neighbours`, `--dependents`, `--questions`, `--reader`
//! and `--superseded`. The reference lines of an
//! answered question are one of them: printed under `--dependents` (per "Does
//! show print the reference lines of a question that is answered?", d1d6fed2 A).
//! What the next move on the file reads is in the plain listing, the rest
//! under a flag (per "What does show print for a file under adrdom?",
//! b0acc95b A): the option picked prints under an answered question, what
//! the build move reads; a superseded question, which no move reads, prints
//! under `--superseded` with what replaced it. The reader's word
//! `inconsistent`, `same` or `closes` with its letter on a neighbour comes
//! under a question not yet answered in the plain listing, every word under
//! `--reader` (per "What does show print of a reader's word on a question?",
//! 6e72f34e A). Every line goes through
//! `out` (per "What does a command print when it writes nothing?", 1af76f91 A).
mod file;
mod findings;
mod listing;
mod topic;

pub(crate) use file::{
    file_form, file_form_lines, neighbours_map, neighbours_of, topic_file_status_line,
};
pub(crate) use findings::{terms_report, topic_file_report_judged};
pub(crate) use listing::{
    decision_lines, listed_report_judged, rest, summary, unreadable_topic_lines,
};
pub(crate) use topic::{term_dependents, topic_file_parts};

use file::whole;

use crate::blame;
use crate::ledger::{self, Ledger};
use crate::msg::{self, Actor};
use crate::out::{self, Line};
use crate::record::{self, RecordFile};
use crate::repo;
use crate::rules::Command;
use crate::rules::{self};
use crate::satellite::{Located, Place};
use crate::state;
use crate::terms::{self, Term, TermsFile};
use crate::view;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

/// The computed views `show` prints under a flag.
#[derive(Debug, Clone, Copy, Default)]
pub struct Views {
    /// Each neighbour of a question not yet answered, with the reader's word
    /// and the agent's line.
    pub neighbours: bool,
    /// What stands on each question or term entry.
    pub dependents: bool,
    /// Each superseded question of a topic file, with what replaced it.
    pub superseded: bool,
    /// For a blame file: how many of its decision rows a question names and
    /// how many none names (per "What does check do with a decision row
    /// that no question names?", ee27fd4c A).
    pub questions: bool,
    /// Every word the reader gave on every neighbour of each question, with
    /// its reason.
    pub reader: bool,
    /// Each decision's id under its heading, the one a test tie names (a
    /// computed view under a flag, per "Does a command print a computed view
    /// under a flag?", cdc905a2 A).
    pub ids: bool,
}

/// Everything `show` reads, loaded once; the page reads its lines from the
/// same (per "Does the ui show what the terminal prints?", 7857d633 A).
pub(crate) struct Records {
    pub(crate) root: PathBuf,
    pub(crate) led: Ledger,
    pub(crate) terms_file: Option<TermsFile>,
    /// The error of an adrdom/terms.md that exists and cannot be read:
    /// named, never skipped in silence.
    terms_unreadable: Option<String>,
    pub(crate) terms_list: Vec<Term>,
    pub(crate) topic_files: Vec<RecordFile>,
    pub(crate) unreadable_topic_files: Vec<(String, String)>,
    /// The blame files and the ones that cannot be read, read the first time
    /// a form prints something of them (per "Does a command read the records
    /// for what it does not print?", 39745cad A).
    blame: std::cell::OnceCell<(blame::Index, Vec<(String, String)>)>,
    /// The test ties, read the first time a form prints one.
    tests: std::cell::OnceCell<HashMap<String, Vec<String>>>,
    /// Where `show` runs when that is a satellite: `root` is then the
    /// primary's.
    pub(crate) satellite: Option<Place>,
    /// The satellites the record's list names that have no checkout, read
    /// the first time a form prints one.
    missing: std::cell::OnceCell<Vec<crate::satellite::Row>>,
    /// Every question's heading, every term's name and every blame file's
    /// name by its identifier: what turns an identifier on a line back into
    /// words.
    names: std::cell::OnceCell<HashMap<String, String>>,
    /// Every thing with an identifier in the form `entry` prints.
    #[allow(dead_code)] // read by the forms that print entries, converted next
    book: std::cell::OnceCell<crate::entry::Book>,
    /// What the judgement of every topic file reads of the whole
    /// repository, read the first time a file is judged and kept for the
    /// rest (`rules::RepoIndex`).
    index: std::cell::OnceCell<rules::RepoIndex>,
    /// The terms file with an identifier on every entry
    /// (`terms::minted_copy`), minted the first time it is needed: the one
    /// list the terms judgement reads, as in `check`.
    minted_terms: std::cell::OnceCell<Option<TermsFile>>,
    /// The planner notes beside the record and what each names
    /// (`notes::Notes`), read the first time a topic file's moves are.
    notes: std::cell::OnceCell<crate::notes::Notes>,
}

impl Records {
    pub(crate) fn load(root: PathBuf) -> Records {
        Records::load_in(root, None)
    }

    /// The records of `place`: read from its record root, the ties from its
    /// code root (the same root in a primary).
    pub(crate) fn load_at(place: Place) -> Records {
        let satellite = place.is_satellite().then(|| place.clone());
        Records::load_in(place.record, satellite)
    }

    fn load_in(root: PathBuf, satellite: Option<Place>) -> Records {
        let led = ledger::read(&root.join(repo::LEDGER_PATH));
        let (terms_file, terms_unreadable) = match state::load_terms_checked(&root) {
            state::TermsLoad::Ok(tf) => (Some(tf), None),
            state::TermsLoad::LoadError(e) => (None, Some(e)),
            state::TermsLoad::Missing => (None, None),
        };
        // The terms every topic file is judged against, as check judges
        // them: one minted copy, so an entry with no id yet carries one
        // identifier.
        let minted = terms_file.as_ref().map(terms::minted_copy);
        let terms_list: Vec<Term> = minted
            .as_ref()
            .map(|tf| tf.terms.clone())
            .unwrap_or_default();
        let (topic_files, unreadable) = record::load_all_via(&root, &repo::Source::WorkingTree);
        let unreadable_topic_files = unreadable
            .into_iter()
            .map(|(f, e)| (state::rel_path(&root, &f), e.to_string()))
            .collect();
        Records {
            root,
            led,
            terms_file,
            terms_unreadable,
            terms_list,
            topic_files,
            unreadable_topic_files,
            blame: std::cell::OnceCell::new(),
            tests: std::cell::OnceCell::new(),
            satellite,
            missing: std::cell::OnceCell::new(),
            names: std::cell::OnceCell::new(),
            book: std::cell::OnceCell::new(),
            index: std::cell::OnceCell::new(),
            minted_terms: std::cell::OnceCell::from(minted),
            notes: std::cell::OnceCell::new(),
        }
    }

    /// The finding on an adrdom/terms.md that exists and cannot be read.
    pub(crate) fn terms_unreadable_finding(&self) -> Option<Line> {
        let e = self.terms_unreadable.as_ref()?;
        Some(out::refusal(
            Command::Show,
            &msg::file_unreadable(repo::TERMS_PATH, e),
        ))
    }

    pub(crate) fn minted_terms(&self) -> Option<&TermsFile> {
        self.minted_terms
            .get_or_init(|| self.terms_file.as_ref().map(terms::minted_copy))
            .as_ref()
    }

    /// Whether a decision with no test has a build move
    /// (`satellite::builds`).
    pub(crate) fn builds(&self) -> bool {
        crate::satellite::builds(self.satellite.is_some(), self.missing())
    }

    /// The satellites of the record's list with no checkout.
    pub(crate) fn missing(&self) -> &[crate::satellite::Row] {
        self.missing
            .get_or_init(|| crate::satellite::missing(&self.root))
    }

    /// The root the test ties are read from: the checkout `show` runs in.
    fn code_root(&self) -> &std::path::Path {
        self.satellite.as_ref().map_or(&self.root, |p| &p.code)
    }

    /// Every test tie (`ties::all`).
    pub(crate) fn ties(&self) -> &HashMap<String, Vec<String>> {
        self.tests
            .get_or_init(|| crate::ties::all(self.code_root(), &repo::Source::WorkingTree))
    }

    fn blame_read(&self) -> &(blame::Index, Vec<(String, String)>) {
        self.blame.get_or_init(|| {
            let (files, unreadable) = blame::load_all_with_errors(&self.root);
            (blame::Index::of(files, &self.led), unreadable)
        })
    }

    pub(crate) fn blame(&self) -> &blame::Index {
        &self.blame_read().0
    }

    pub(crate) fn unreadable_blame_files(&self) -> &[(String, String)] {
        &self.blame_read().1
    }

    pub(crate) fn names(&self) -> &HashMap<String, String> {
        self.names.get_or_init(|| {
            let mut names: HashMap<String, String> = self
                .terms_list
                .iter()
                .filter_map(|t| Some((t.id.clone()?, t.name.clone())))
                .collect();
            // A question no topic file holds any more (struck, or its file
            // removed) by the heading its latest `asked` row carries; one a
            // topic file holds by its heading there.
            for row in self
                .led
                .rows
                .iter()
                .filter(|r| r.event == "asked" && !r.detail.is_empty())
            {
                names.insert(row.id.clone(), row.detail.clone());
            }
            names.extend(view::heading_texts(&self.topic_files));
            // A blame file by the name its path gives, under the identifier
            // its id line holds: what turns the identifier of a `blame:` line
            // back into the name approve turned (a copy of a file's id names
            // nothing, and no blame file's name replaces a question's or a
            // term's).
            let blame = self.blame();
            for e in blame.entries() {
                let Some(id) = e.id() else { continue };
                if blame.keeper_of(id).is_some_and(|k| k.rel() == e.rel()) {
                    names
                        .entry(id.to_ascii_lowercase())
                        .or_insert_with(|| e.name.clone());
                }
            }
            names
        })
    }

    /// Every thing with an identifier, for the form `entry` prints.
    #[allow(dead_code)] // read by the forms that print entries, converted next
    pub(crate) fn book(&self) -> &crate::entry::Book {
        self.book
            .get_or_init(|| crate::entry::Book::new(&self.topic_files, &self.terms_list, &self.led))
    }

    pub(crate) fn index(&self) -> &rules::RepoIndex {
        self.index.get_or_init(|| {
            rules::RepoIndex::new_with_blame(
                &self.root,
                &self.topic_files,
                &self.terms_list,
                &self.led,
                &repo::Source::WorkingTree,
                self.blame().clone(),
            )
        })
    }

    /// The planner notes of the record, each path as printed in the
    /// checkout `show` runs in: a satellite's, or the record's own.
    pub(crate) fn notes(&self) -> &crate::notes::Notes {
        self.notes.get_or_init(|| {
            let here = self.satellite.as_ref().map_or(&self.root, |p| &p.code);
            crate::notes::Notes::load(&self.root, here)
        })
    }

    fn present_ids(&self) -> HashSet<String> {
        rules::held_ids(&self.topic_files)
            .into_iter()
            .map(str::to_string)
            .collect()
    }

    pub(crate) fn removed_topic_files(&self) -> Vec<String> {
        rules::removal_awaiting(&self.led, &|rel| self.root.join(rel).exists())
    }
}

/// The arguments `show` ran with, as the command line names them: what a
/// refusal's move names to run again (per "Does a refusal name the command
/// that clears it?").
fn show_args(record_arg: Option<&std::path::Path>, all: bool, views: &Views) -> Vec<String> {
    let mut args: Vec<String> = Vec::new();
    if let Some(p) = record_arg {
        args.push(p.display().to_string());
    }
    if all {
        args.push("--all".to_string());
    }
    if views.neighbours {
        args.push("--neighbours".to_string());
    }
    if views.dependents {
        args.push("--dependents".to_string());
    }
    if views.questions {
        args.push("--questions".to_string());
    }
    if views.reader {
        args.push("--reader".to_string());
    }
    if views.superseded {
        args.push("--superseded".to_string());
    }
    if views.ids {
        args.push("--ids".to_string());
    }
    args
}

pub fn run(record_arg: Option<PathBuf>, all: bool, views: Views) -> i32 {
    let place = match crate::satellite::locate() {
        Located::NotARepo => {
            let args = show_args(record_arg.as_deref(), all, &views);
            let args: Vec<&str> = args.iter().map(String::as_str).collect();
            out::eprint(&[out::refusal(
                Command::Show,
                &msg::not_a_repo("show", &args, Actor::Agent),
            )]);
            return 1;
        }
        Located::RecordMissing { primary, .. } => {
            out::eprint(&[out::refusal(
                Command::Show,
                &msg::record_missing("show", &primary),
            )]);
            return 1;
        }
        Located::Here(place) => place,
    };
    let r = Records::load_at(place);
    let mut lines = Vec::new();
    // Per "Does show in a satellite name its primary?" the first line of
    // every form names the primary; per "Does show in a satellite print the
    // directory it read the record from?" (7e248514-25f8-46ed-936e-2849cd27cf86
    // A) it prints the directory the record was read from.
    if r.satellite.as_ref().is_some_and(|p| p.primary.is_some()) {
        lines.push(Line::Record {
            depth: 0,
            text: msg::record_line(&r.root.display().to_string()),
        });
    }
    match &record_arg {
        Some(p) => match file_form(
            &r,
            &state::given_rel(&r.root, p).unwrap_or_else(|| p.display().to_string()),
            views,
        ) {
            Ok(shown) => lines.extend(shown),
            Err(refusal) => {
                out::eprint(&[out::refusal(Command::Show, &refusal)]);
                return 1;
            }
        },
        None if all => lines.extend(whole(&r, views)),
        None => lines.extend(summary(&r, views.ids)),
    };
    out::print(&lines);
    0
}
