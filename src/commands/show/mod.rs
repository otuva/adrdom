//! `adr show`: what its arguments name, or with none what has a move (per
//! "What does show print of the records?", 0b065754 A). An argument names a
//! thing by its identifier or the opening of one, its heading, name, topic or
//! file, and one that names nothing is a word (per "What names a thing in the
//! records to show?", d6281523 A); a superseded question is named by its
//! identifier alone (per "What names a superseded question to show?",
//! 414b7128 A). A thing named whole is printed whole (per "What does the tool
//! print of a thing in the records asked for whole?", 8de020ad A), a topic or
//! a file as its entries, and a file approve takes with what it holds beyond
//! its latest approval marked (per "Does show print what changed in a file
//! since its latest approval?", a99d89df A). Words are matched against the
//! questions by `search` and the ten best printed, the line that holds the
//! word under an answered entry that holds it in its body alone, and with no
//! match the three decisions nearest by embedding (per "What do words given
//! to show match?", 87e93b8e A, "What does show print of a question that
//! words match in its body alone?", 91c4dfbb A, "What does show print when
//! words match nothing in the records?", ca2ec4d5 A, "What bounds the
//! questions show prints?", 7ed5147d A). A thing is an `entry` (per "What
//! does the tool print of a thing in the records it names?", d9e7a3fc A),
//! followed by the move it has and what that move reads (per "What does the
//! tool print of a thing in the records that has a move?", 91c63162 A), and
//! a command reads only what it prints (per "Does a command read the records
//! for what it does not print?", 39745cad A). What it computes comes under a
//! flag (per "Does a command keep a computed view under a flag?", 297c6a8f
//! A): `--neighbours`, `--questions` and `--reader`; the reader's word
//! `inconsistent`, `same` or `closes` with its letter on a neighbour comes
//! under a question not yet answered in the plain listing, every word under
//! `--reader` (per "What does show print of the word a reader gave on a
//! question?", 4e2c1edd A), and under `--tree` what each thing named stands
//! on and what stands on it, to the end (`tree`), and `--bans`, every phrase
//! banned now (`bans`). The reference lines of an answered question
//! print when it is asked for whole (per "Does show print an answered
//! question's reference lines?", 852f2fcc A). Every line goes through `out`
//! (per "What does a command print of what it reads in the records?",
//! f699dd2d A).
mod bans;
mod bare;
mod concern;
mod file;
mod findings;
mod listing;
mod name;
mod topic;
mod tree;
mod whole;
mod words;

pub(crate) use bans::{bans, no_bans};
pub(crate) use bare::{listing, Item, Listing};
pub(crate) use concern::of_question;
pub(crate) use file::{
    file_form, neighbours_map, terms_file_lines, topic_file_status_line, topic_name,
};
pub(crate) use findings::{terms_report, topic_file_report_judged};
pub(crate) use topic::{approval_parts, summary_lines, term_dependents, Stays, TopicFileLines};
pub(crate) use tree::{file_lines as tree_file_lines, superseded as tree_superseded};
pub(crate) use whole::blocks;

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
    /// For a blame file: how many of its decision rows a question names and
    /// how many none names (per "What does check do with a decision row
    /// that no question names?", ee27fd4c A).
    pub questions: bool,
    /// Every word the reader gave on every neighbour of each question, with
    /// its reason.
    pub reader: bool,
    /// What each thing named stands on and what stands on it, level after
    /// level to the end, as a tree (`tree`).
    pub tree: bool,
    /// Every phrase banned now (`bans`), a view of the record as a whole that
    /// takes no argument.
    pub bans: bool,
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

    /// The test ties of `ids` alone (`ties::of`).
    pub(crate) fn ties_of(&self, ids: &[&str]) -> HashMap<String, Vec<String>> {
        crate::ties::of(self.code_root(), &repo::Source::WorkingTree, ids)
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
    pub(crate) fn book(&self) -> &crate::entry::Book {
        self.book.get_or_init(|| {
            let removed =
                rules::removed_versions(&self.root, &self.led, &|rel| self.root.join(rel).exists());
            crate::entry::Book::new(&self.topic_files, &removed, &self.terms_list, &self.led)
        })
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
fn show_args(args: &[String], all: bool, views: &Views) -> Vec<String> {
    let mut out: Vec<String> = args.to_vec();
    if all {
        out.push("--all".to_string());
    }
    if views.neighbours {
        out.push("--neighbours".to_string());
    }
    if views.questions {
        out.push("--questions".to_string());
    }
    if views.reader {
        out.push("--reader".to_string());
    }
    if views.tree {
        out.push("--tree".to_string());
    }
    if views.bans {
        out.push("--bans".to_string());
    }
    out
}

pub fn run(args: Vec<String>, all: bool, views: Views) -> i32 {
    let place = match crate::satellite::locate() {
        Located::NotARepo => {
            let given = show_args(&args, all, &views);
            let given: Vec<&str> = given.iter().map(String::as_str).collect();
            out::eprint(&[out::refusal(
                Command::Show,
                &msg::not_a_repo("show", &given, Actor::Agent),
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
    match printed(&r, &args, all, views) {
        Ok(shown) => lines.extend(shown),
        Err(refusal) => {
            out::eprint(&[out::refusal(Command::Show, &refusal)]);
            return 1;
        }
    }
    out::print(&lines);
    0
}

/// The lines `adr show <args>` prints of the records `r`, or the refusal: the
/// terminal prints them, the search of the page lists them.
pub(crate) fn printed(
    r: &Records,
    args: &[String],
    all: bool,
    views: Views,
) -> Result<Vec<Line>, String> {
    let lines = if views.bans {
        bans::lines(r)
    } else if args.is_empty() {
        bare::bare(r, all, views)
    } else {
        match name::resolve(r, args) {
            Some(targets) => whole::targets(r, &targets, views)?,
            None => words::words(r, args, all, views),
        }
    };
    Ok(whole::binds_once(lines))
}
