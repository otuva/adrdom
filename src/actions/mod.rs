//! One code path for every owner act: the CLI and the page both call these
//! (per "Does the adr binary serve the ui?").
mod answer;
mod approve;
mod approve_record;
mod approve_terms;
mod ask;
mod spent;

pub use answer::{do_answer, do_refuse};
pub use approve::do_approve;

use crate::ledger::{self, Ledger};
use crate::msg;
use crate::out::Line;
use crate::record::{self, RecordFile};
use crate::rules::{self, Class, Command, Finding};
use crate::state::{self, TermsLoad};
use crate::terms;
use std::collections::HashMap;
use std::path::Path;

/// What an owner act wrote: one event per ledger row it appended, in the
/// order written (per "What does a command that writes print?", 069a6b4a
/// A). The terminal prints each as one line; the page renders the same
/// events.
pub struct Outcome {
    pub events: Vec<crate::out::Event>,
    /// Findings on what the owner gave the act that stopped none of it
    /// (a word given to unban that was not banned), each with its move:
    /// printed apart from the events, on standard error.
    pub input_findings: Vec<Line>,
}

impl Outcome {
    /// The events of `rows`, each named in words by `names` (`event_names_in`).
    pub fn of_rows(rows: &[ledger::Row], names: &HashMap<String, String>) -> Outcome {
        Outcome {
            events: rows
                .iter()
                .filter_map(|r| crate::out::Event::from_row(r, names))
                .collect(),
            input_findings: Vec::new(),
        }
    }
}

/// What stopped an act, line by line: a finding whole as `Line::Finding`,
/// anything else as `Line::Stop` of the command that was stopped.
pub type Stops = Vec<Line>;

/// `text` as the stop of `cmd`, one line per line of `text`.
pub(super) fn stop(cmd: Command, text: impl std::fmt::Display) -> Stops {
    crate::out::stop(cmd, &text.to_string())
}

/// What a message function said of a finding, as the one line of a stop.
pub(super) fn finding(class: Class, said: msg::Said) -> Stops {
    vec![Line::Finding(Finding::said(class, said))]
}

/// Refuses when a closed section of `rf` named by `ids` is not its in-force
/// text (`state::ClosedMatch::Current`): a command that turns the depends
/// line of a closed decision writes a `depends` row of the section as it
/// stands, which would take an edit nobody approved into the record (per "Does
/// a decision change after it is answered?" and "What does change the depends
/// line of an answered question?"). The refusal is the finding `check` prints
/// for that section, with its move. The one gate of `answer`'s carry
/// (76d61368) and of the turn at an approval (e4a046f8).
pub(super) fn closed_sections_current(
    root: &Path,
    led: &Ledger,
    rf: &RecordFile,
    ids: &[&str],
) -> Result<(), Stops> {
    for (si, sec) in rf.sections.iter().enumerate() {
        let Some(id) = sec.id.as_deref().filter(|id| ids.contains(id)) else {
            continue;
        };
        let cur = record::section_hash(&rf.lines, sec);
        let q = crate::entry::Entry::of_section(led, rf, sec);
        let said = match state::closed_match(root, led, rf, &cur, sec, id) {
            state::ClosedMatch::Current => continue,
            state::ClosedMatch::DependsLineChanged => msg::depends_line_changed(&q),
            state::ClosedMatch::Edited if sec.is_refused() => msg::refused_text_changed(&q),
            state::ClosedMatch::Edited => msg::answered_text_changed(&q),
            state::ClosedMatch::NotClosed if sec.is_refused() => msg::refusal_without_row(&q),
            state::ClosedMatch::NotClosed => msg::answer_without_row(&q),
        };
        return Err(vec![Line::Finding(
            Finding::said(Class::Answers, said).in_section(si),
        )]);
    }
    Ok(())
}

/// `findings`, each whole.
pub(super) fn findings_of(findings: Vec<Finding>) -> Stops {
    findings.into_iter().map(Line::Finding).collect()
}

/// Every question heading of `all` and term name of `terms` by
/// identifier: what turns the identifiers of the rows an act wrote into
/// words, from what the act already holds; and for a question no topic file holds (a superseded
/// section struck) the heading its `asked` row carries.
pub fn event_names_in(
    all: &[RecordFile],
    terms: &[terms::Term],
    led: &Ledger,
) -> HashMap<String, String> {
    let mut names = crate::view::heading_names(all, led);
    names.extend(
        terms
            .iter()
            .filter_map(|t| Some((t.id.clone()?, t.name.clone()))),
    );
    names
}

/// The missing/unreadable half of the terms.md gate, shared by every
/// `require_terms` caller: missing entirely, or present but a read/shape
/// error, each refuses the same way regardless of which caller hit it. The
/// next move is the agent's either way (agents edit `adrdom/terms.md`, per
/// "ask's next step is right" -- there is no owner re-run that fixes a
/// file only an edit can fix).
fn load_terms_or_refuse(root: &Path, cmd: Command) -> Result<terms::TermsFile, Stops> {
    match state::load_terms_checked(root) {
        TermsLoad::Missing => Err(finding(Class::Terms, msg::terms_missing())),
        TermsLoad::LoadError(e) => Err(stop(
            cmd,
            msg::terms_load_error(
                &e,
                msg::fix_then_same_command(msg::Part::File(crate::repo::TERMS_PATH.to_string())),
            ),
        )),
        TermsLoad::Ok(tf) => Ok(tf),
    }
}

/// The strict terms.md gates (5): missing, present but unreadable/
/// shape-invalid, or not approved, each refusing with the same message the
/// caller would print. `rel` is the topic file's path, named in the
/// not-approved message exactly as the caller already prints it. On
/// success, the loaded, approved terms file is returned. The one gate for
/// `approve`, `answer`, `refuse`, and approve-of-a-topic-file (per "Does the
/// tool stop while the terms file waits for approval?", aa475aa3 A).
pub fn require_terms(
    root: &Path,
    led: &Ledger,
    rel: &str,
    cmd: Command,
) -> Result<terms::TermsFile, Stops> {
    let tf = load_terms_or_refuse(root, cmd)?;
    if !tf.errors.is_empty() {
        return Err(tf
            .errors
            .iter()
            .flat_map(|e| finding(Class::Terms, msg::terms_shape_error(e)))
            .collect());
    }
    if !state::terms_approved(led, &tf) {
        // What approve of the terms file would refuse comes first: the
        // owner's approve is named only when approve would take the file.
        let records = record::load_all(root);
        let minted = terms::minted_copy(&tf);
        let findings = rules::terms_file_findings(root, &records, &minted, led);
        if !findings.is_empty() {
            return Err(findings_of(findings));
        }
        let waiting = state::waiting_terms(led, &tf);
        if waiting.is_empty() {
            return Err(finding(
                Class::Terms,
                msg::terms_not_approved(rel, crate::status::terms_file_status(led, &tf)),
            ));
        }
        // An entry whose lines reach decisions the tool has not written
        // names the agent's plan before the owner's approve (per "What does
        // write the word a line of a term's entry names?", b23d52fe A).
        let gates = rules::entry_gates(
            root,
            &crate::repo::Source::WorkingTree,
            &records,
            &tf,
            &minted.terms,
            led,
        );
        return Err(waiting
            .iter()
            .flat_map(
                |(name, st)| match gates.iter().find(|(gated, _)| gated == name) {
                    Some((_, gate)) => findings_of(vec![gate.clone()]),
                    None => finding(Class::Terms, msg::terms_entry_waits(Some(rel), name, *st)),
                },
            )
            .collect());
    }
    Ok(tf)
}

/// A ledger row written by this binary at `time`.
fn row(time: &str, event: &str, id: &str, hash: &str, detail: &str) -> ledger::Row {
    ledger::Row {
        time: time.to_string(),
        event: event.to_string(),
        id: id.to_string(),
        hash: hash.to_string(),
        detail: detail.to_string(),
        version: crate::version::VERSION.to_string(),
    }
}

/// The `answered` row of question `id`: its text's hash and the letter the
/// owner picked. `answer` writes it for the owner's pick; `approve` writes
/// it for a decision the tool wrote, with the letter of the one it
/// supersedes (per "What does the decision written in another word keep of
/// the one it supersedes?", e4a046f8 A).
fn answered_row(time: &str, id: &str, hash: &str, letter: &str) -> ledger::Row {
    row(time, "answered", id, hash, letter)
}

/// The `superseded` row of the decision `old`, replaced by the answered
/// question `by`.
fn superseded_row(time: &str, old: &str, by: &str) -> ledger::Row {
    row(time, "superseded", old, "-", by)
}

/// The `depends` row an answer, a refusal or an approval writes beside its
/// own (per "What does the ledger hold of the depends lines of an answered
/// question?", 68982893 A): the depends line question `idx` of `rf` has
/// then, its entries as written, under `hash` and the time of the row it
/// goes with.
fn depends_row(rf: &RecordFile, idx: usize, id: &str, hash: &str, time: &str) -> ledger::Row {
    row(
        time,
        "depends",
        id,
        hash,
        &record::depends_entries_text(&rf.lines, &rf.sections[idx]),
    )
}

/// Puts back each file written as it was: its path, its text, its name.
fn restore_files(files: &[(std::path::PathBuf, String, String)]) {
    for (path, was, _) in files {
        let _ = std::fs::write(path, was);
    }
}

/// Exactly one ASCII uppercase character; anything else (empty, more than
/// one character, lowercase, a digit, punctuation) is not a letter. Shared
/// by the CLI (`commands/answer.rs`) and the page (`commands/serve/mod.rs`)
/// so "answer takes that version from the terminal and the page alike"
/// extends to how the letter itself is read: the page refuses a lowercase
/// or multi-character selection the same way the CLI does.
pub fn parse_letter(s: &str) -> Option<char> {
    let mut chars = s.chars();
    let c = chars.next()?;
    if chars.next().is_some() {
        return None;
    }
    if c.is_ascii_uppercase() {
        Some(c)
    } else {
        None
    }
}

pub fn do_unban(root: &Path, input: &str) -> Result<Outcome, Stops> {
    let banned_path = root.join(crate::banned::BAN_LIST);
    let ledger_path = root.join(crate::repo::LEDGER_PATH);
    let led = ledger::read(&ledger_path);
    // What is banned is what the ledger says is banned (per "Does check hold
    // the ban list equal to the ledger?"), the set `ban` reads too: a ban
    // list that drifted from it, or cannot be read, changes nothing here.
    let banned_now = crate::banned::currently_banned(&led);
    let is_banned = |h: &str| banned_now.iter().any(|(b, _)| b == h);

    // Each line given is one word (or phrase) and the hashes `ban` wrote
    // for it: the line, and each run of letters in it.
    let mut to_remove: Vec<String> = Vec::new();
    let mut not_banned = 0;
    for line in input.lines() {
        let hashes: Vec<String> = crate::banned::tokenize(line)
            .iter()
            .map(|t| record::sha256_hex(t))
            .collect();
        if hashes.is_empty() {
            continue;
        }
        let hit: Vec<String> = hashes.into_iter().filter(|h| is_banned(h)).collect();
        if hit.is_empty() {
            not_banned += 1;
        }
        for h in hit {
            if !to_remove.contains(&h) {
                to_remove.push(h);
            }
        }
    }
    to_remove.sort();
    // The words given that were not banned: a finding on the input, as a
    // count of the words given, never dropped without a word.
    let input_findings: Vec<Line> = if not_banned == 0 {
        Vec::new()
    } else {
        stop(Command::Unban, msg::unban_not_banned(not_banned))
    };

    if to_remove.is_empty() {
        return Ok(Outcome {
            events: Vec::new(),
            input_findings,
        });
    }

    // One time for every row this run writes (per "Does a command write a
    // time later than the last ledger row?", aefa7f3c-70c3-412e-8d73-16ff9e2b703a
    // A), whichever hash each row names. The ledger first: a ban list left
    // behind by a failed write after it is brought back by the move check
    // names (`adr ban --rebuild`), from the ledger.
    let write_time = ledger::write_time(&led);
    let rows: Vec<ledger::Row> = to_remove
        .iter()
        .map(|h| ledger::Row {
            time: write_time.clone(),
            event: "unbanned".to_string(),
            id: "-".to_string(),
            hash: h.clone(),
            detail: String::new(),
            version: crate::version::VERSION.to_string(),
        })
        .collect();
    ledger::append(&ledger_path, &rows).map_err(|e| {
        stop(
            Command::Unban,
            msg::update_failed(
                crate::repo::LEDGER_PATH,
                e,
                msg::after_fix_owner_runs(crate::moves::Cmd::adr("unban")),
            ),
        )
    })?;
    let remaining: Vec<(String, Option<String>)> = banned_now
        .into_iter()
        .filter(|(h, _)| !to_remove.contains(h))
        .collect();
    crate::banned::write_sorted(&banned_path, remaining).map_err(|e| {
        stop(
            Command::Unban,
            msg::update_failed(
                "banned list",
                e,
                msg::after_fix_agent_runs(crate::moves::Cmd::adr("ban --rebuild")),
            ),
        )
    })?;

    let mut outcome = Outcome::of_rows(&rows, &HashMap::new());
    outcome.input_findings = input_findings;
    Ok(outcome)
}
