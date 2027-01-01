//! Ban and unban: the one code path of the command and of the page.
use super::{stop, Outcome, Stops};
use crate::banned::{self, Entry, Given, Scan};
use crate::commands::check::places;
use crate::ledger;
use crate::moves::Cmd;
use crate::msg::{self, Next};
use crate::out::{Event, Line};
use crate::rules::{Class, Command, Finding};
use crate::state;
use std::collections::{BTreeSet, HashMap};
use std::path::Path;

/// The term a phrase is banned under: its identifier, and its name as the
/// terms file holds it, whatever spelling was given.
pub(crate) struct Under {
    id: String,
    name: String,
}

/// The command line a move of `ban` names, each word quoted as a shell reads
/// it, so that it runs as printed.
pub(crate) fn ban_command(term: Option<&str>) -> Cmd {
    let mut words = vec!["ban"];
    if let Some(name) = term {
        words.extend(["--term", name]);
    }
    crate::moves::command(&words)
}

/// The term `ban --term <name>` names, matched case-insensitively by name or
/// alias. Only the term's `id`, `name`, `aliases` and `retired` are read
/// here, so this keeps working whatever else changes in the terms file's
/// shape. A retired term is never matched (per "Does a retired term keep its
/// words?"): this pairing sees current terms only, same as `terms::resolve`.
pub(crate) fn ban_term(root: &Path, name: &str) -> Result<Under, Stops> {
    let Some(tf) = state::load_terms(root) else {
        return Err(stop(Command::Ban, msg::no_terms_file_for_term(name)));
    };
    let needle = name.trim().to_lowercase();
    let is_named = |n: &String| n.trim().to_lowercase() == needle;
    tf.terms
        .iter()
        .filter(|t| !t.retired)
        .find(|t| is_named(&t.name) || t.aliases.iter().any(is_named))
        .and_then(|t| {
            Some(Under {
                id: t.id.clone()?,
                name: t.name.clone(),
            })
        })
        .ok_or_else(|| stop(Command::Ban, msg::no_such_term(name)))
}

/// Bans each line of `input`, one phrase a line, under the term given. What
/// is banned is what the ledger says is banned, the set `unban` reads too: a
/// phrase it already calls banned is skipped, whatever the ban list holds.
pub(crate) fn do_ban(root: &Path, input: &str, under: Option<&Under>) -> Result<Outcome, Stops> {
    let again = ban_command(under.map(|u| u.name.as_str()));
    // A line that gives no phrase is said: nothing of it is banned.
    let given = Given::read(
        input,
        under.map(|u| u.id.as_str()),
        &Next::agent_runs(again.clone()),
    );
    let input_findings: Vec<Line> = given
        .faults
        .values()
        .flat_map(|fault| stop(Command::Ban, fault))
        .collect();
    if given.phrases.is_empty() {
        return Err(input_findings);
    }

    let banned_now = banned::currently_banned(&ledger::read(&root.join(crate::repo::LEDGER_PATH)));
    let mut new: Vec<Entry> = Vec::new();
    for (_, phrase) in given.phrases {
        if !banned_now.iter().chain(&new).any(|e| e.hash == phrase.hash) {
            new.push(phrase);
        }
    }
    if new.is_empty() {
        // Nothing new to ban, but the list can still be stale against the
        // ledger: brought back to it, as `--rebuild` would.
        let mut outcome = rebuild_ban_list(root)?;
        outcome.input_findings = input_findings;
        return Ok(outcome);
    }

    // Refuse before writing anything if any new phrase is already in use
    // anywhere the non-staged `check` scan looks. A path it names hides every
    // banned phrase, not the new ones alone.
    let scan = Scan::of(new.clone());
    let hidden = Scan::of(banned_now.into_iter().chain(new.clone()).collect());
    let finding = |said| Line::Finding(Finding::said(Class::Banned, said));
    let mut in_use = places(root, false, None, &scan, &hidden, &[])
        .into_iter()
        .map(|place| {
            finding(match place.line {
                Some(line) => msg::in_use_at(&msg::location(&place.file, line), again.clone()),
                None => msg::in_use_in_path(&place.file, again.clone()),
            })
        })
        .peekable();
    if in_use.peek().is_some() {
        return Err(input_findings
            .into_iter()
            .chain([finding(msg::already_in_use())])
            .chain(in_use)
            .collect());
    }

    let rows = write_bans(
        root,
        Command::Ban,
        "banned",
        new.into_iter().map(|e| {
            let carried = e.carried();
            (e.hash, carried)
        }),
        msg::after_fix_agent_runs(again),
    )?;
    // A row names a term by its identifier: the term given, when one was.
    let names: HashMap<String, String> = under
        .iter()
        .map(|u| (u.id.clone(), u.name.clone()))
        .collect();
    let mut outcome = Outcome::of_rows(&rows, &names);
    outcome.input_findings = input_findings;
    Ok(outcome)
}

/// Brings the ban list to what the ledger says is banned, and names the file
/// when it wrote it: all of `adr ban --rebuild` (per "Does the tool rewrite
/// the ban list from the ledger?", f422c5db A). It writes no ledger row: this
/// recomputes state the ledger already carries. A list already equal gives
/// nothing to print (per "What does a writing command print?", 8846f6d1 A:
/// one line per file written).
pub(crate) fn rebuild_ban_list(root: &Path) -> Result<Outcome, Stops> {
    let written = write_ban_list(root, Command::Ban)?;
    Ok(Outcome {
        events: written
            .then(|| Event::FileWritten {
                path: banned::BAN_LIST.to_string(),
            })
            .into_iter()
            .collect(),
        input_findings: Vec::new(),
    })
}

/// The hashes banned now: what the ledger says is banned (per "Does check
/// hold the ban list equal to the ledger?"), the set `ban` reads too. A ban
/// list that drifted from it, or cannot be read, changes nothing here.
fn banned_hashes(root: &Path) -> BTreeSet<String> {
    banned::currently_banned(&ledger::read(&root.join(crate::repo::LEDGER_PATH)))
        .into_iter()
        .map(|e| e.hash)
        .collect()
}

/// Lifts the ban on each line of `input`, one phrase a line: the command.
pub(crate) fn do_unban(root: &Path, input: &str) -> Result<Outcome, Stops> {
    let banned_now = banned_hashes(root);

    // Each line given is one phrase, read as `ban` reads it, and lifts that
    // phrase alone: a ban on one of its words is another phrase's. A line
    // that lifts nothing is a finding on the input, in the order of its
    // lines, never dropped without a word.
    let again = Next::owner_runs(Cmd::adr("unban"));
    let Given {
        phrases,
        mut faults,
    } = Given::read(input, None, &again);
    let mut lifted: BTreeSet<String> = BTreeSet::new();
    for (n, phrase) in phrases {
        if banned_now.contains(&phrase.hash) {
            lifted.insert(phrase.hash);
        } else {
            faults.insert(n, msg::unban_not_banned(n, again.clone()));
        }
    }
    let input_findings: Vec<Line> = faults
        .values()
        .flat_map(|fault| stop(Command::Unban, fault))
        .collect();
    if lifted.is_empty() {
        return Err(input_findings);
    }
    let mut outcome = lift(root, lifted)?;
    outcome.input_findings = input_findings;
    Ok(outcome)
}

/// Lifts the one ban `hash` names: the page, where the owner picks it in the
/// list and types no phrase.
pub(crate) fn do_unban_picked(root: &Path, hash: &str) -> Result<Outcome, Stops> {
    if !banned_hashes(root).contains(hash) {
        return Err(stop(
            Command::Unban,
            msg::ban_not_in_force(banned::opening(hash)),
        ));
    }
    lift(root, BTreeSet::from([hash.to_string()]))
}

/// Lifts the bans on `hashes`, each banned now: all that unban writes.
fn lift(root: &Path, hashes: BTreeSet<String>) -> Result<Outcome, Stops> {
    let rows = write_bans(
        root,
        Command::Unban,
        "unbanned",
        hashes.into_iter().map(|hash| (hash, String::new())),
        msg::after_fix_owner_runs(Cmd::adr("unban")),
    )?;
    Ok(Outcome::of_rows(&rows, &HashMap::new()))
}

/// Writes one ledger row of `event`, `banned` or `unbanned`, for each hash
/// and detail of `phrases`, then the ban list from the ledger. The ledger
/// first: it says what is banned, and a list a failed write leaves behind is
/// brought back from it, where a hash on the list with no row is lost at the
/// next rebuild. `next` is the move after a ledger that refused the rows.
fn write_bans(
    root: &Path,
    cmd: Command,
    event: &str,
    phrases: impl Iterator<Item = (String, String)>,
    next: Next,
) -> Result<Vec<ledger::Row>, Stops> {
    let ledger_path = root.join(crate::repo::LEDGER_PATH);
    // One time for every row this run writes (per "Does a command write a
    // time later than the last ledger row?", aefa7f3c-70c3-412e-8d73-16ff9e2b703a
    // A), whichever hash each row names.
    let time = ledger::write_time(&ledger::read(&ledger_path));
    let rows: Vec<ledger::Row> = phrases
        .map(|(hash, detail)| ledger::Row {
            time: time.clone(),
            event: event.to_string(),
            id: "-".to_string(),
            hash,
            detail,
            version: crate::version::VERSION.to_string(),
        })
        .collect();
    ledger::append(&ledger_path, &rows)
        .map_err(|e| stop(cmd, msg::update_failed(crate::repo::LEDGER_PATH, e, next)))?;
    write_ban_list(root, cmd)?;
    Ok(rows)
}

/// `banned::write_list`, its failure the stop of `cmd`.
fn write_ban_list(root: &Path, cmd: Command) -> Result<bool, Stops> {
    banned::write_list(root).map_err(|e| {
        let next = msg::after_fix_agent_runs(Cmd::adr("ban --rebuild"));
        stop(cmd, msg::update_failed("banned list", e, next))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // adr: b0e865b4-9204-4c55-9f5b-dcb755b3a03b
    //
    // The command line a move of ban names is the one it ran with, so it
    // runs as printed: the term kept, a term name of several words quoted.
    #[test]
    fn the_command_a_move_names_runs_as_printed() {
        for (term, line) in [
            (None, "adr ban"),
            (Some("widget"), "adr ban --term widget"),
            (Some("answer set"), "adr ban --term 'answer set'"),
            (Some("owner's act"), "adr ban --term 'owner'\\''s act'"),
            (Some("a;b"), "adr ban --term 'a;b'"),
        ] {
            assert_eq!(ban_command(term).to_string(), line);
        }
    }
}
