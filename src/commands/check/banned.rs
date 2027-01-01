use super::Failure;
use crate::banned::{self, Entry, Scan};
use crate::ledger::Ledger;
use crate::msg;
use crate::repo::{self, Source};
use crate::rules::Class;
use crate::state;
use std::collections::{BTreeMap, HashSet};
use std::path::Path;

pub(super) fn check_banned(
    root: &Path,
    staged: bool,
    message: Option<&Path>,
    source: &Source,
    stops: &mut Vec<String>,
) -> Vec<Failure> {
    check_banned_in(root, source, root, staged, message, stops)
}

/// `check_banned` with the ban list and the terms read from `record` through
/// `record_source`, and the targets from `code` through `source` (per "What
/// does check in a satellite read the record from?": a satellite reads the
/// ban list from the primary's working tree). The targets are the staged
/// files, the message or the tracked files, as `collect_targets` reads them.
pub(super) fn check_banned_in(
    record: &Path,
    record_source: &Source,
    root: &Path,
    staged: bool,
    message: Option<&Path>,
    stops: &mut Vec<String>,
) -> Vec<Failure> {
    let mut out = Vec::new();
    // A message file that cannot be read is never scanned: a failure, or
    // the commit would pass with its message unread.
    if let Some(msg_path) = message {
        if let Err(e) = std::fs::read_to_string(msg_path) {
            stops.push(msg::message_file_unreadable(
                &msg_path.display().to_string(),
                e,
            ));
        }
    }
    let entries = read_banned_entries(record, record_source);
    if entries.is_empty() {
        return out;
    }
    let scan = Scan::of(entries);
    let tf = state::load_terms_via(record, record_source);
    let terms_list: &[crate::terms::Term] = tf.as_ref().map(|f| f.terms.as_slice()).unwrap_or(&[]);

    for place in places(root, staged, message, &scan, &scan, terms_list) {
        let suffix = msg::term_suffix(place.term.as_deref());
        let said = match place.line {
            Some(line) => msg::banned_phrase_at(&msg::location(&place.file, line), &suffix),
            None => msg::banned_phrase_in_path(&place.file, &suffix),
        };
        out.push(Failure::said(Class::Banned, said));
    }
    out
}

/// One place a phrase looked for stands in what the scan reads.
pub(crate) struct Place {
    /// The path of the file, each word of a phrase to hide masked in it: a hit
    /// names the file and never the matched text (per "What does the ban
    /// scan read?").
    pub(crate) file: String,
    /// The 1-based line the phrase begins on; `None` when it stands in the
    /// path itself.
    pub(crate) line: Option<usize>,
    /// The name of the term it was banned under, when there is one.
    pub(crate) term: Option<String>,
}

/// Every place a phrase of `scan` stands in the targets, in the path of a
/// file as in its text: a banned phrase fails wherever it appears (per "Does
/// a banned phrase pass when it is only quoted?"). The one reading `check`
/// judges the repository by and `ban` refuses a phrase in use by. `hidden`
/// holds every phrase a path may not print: the ones looked for, and for
/// `ban` the ones banned before too.
pub(crate) fn places(
    root: &Path,
    staged: bool,
    message: Option<&Path>,
    scan: &Scan,
    hidden: &Scan,
    terms_list: &[crate::terms::Term],
) -> Vec<Place> {
    let mut out = Vec::new();
    for target in collect_targets(root, staged, message) {
        let file = hidden.masked(&target.path);
        let place = |line, term| Place {
            file: file.clone(),
            line,
            term,
        };
        // The message is a file of git's own: its path is in no commit.
        if message.is_none() {
            out.extend(
                scan.hits(&target.path, terms_list)
                    .map(|hit| place(None, hit.term)),
            );
        }
        out.extend(
            scan.hits(target.content.as_deref().unwrap_or_default(), terms_list)
                .map(|hit| place(Some(hit.line), hit.term)),
        );
    }
    out
}

/// The ban list against the ledger's `banned`/`unbanned` history (per "Does
/// check hold the ban list equal to the ledger?"): the file must hold
/// exactly the hashes the ledger says are banned now, no more and no
/// fewer. Every hash the ledger currently considers banned (a `banned` row
/// with no later `unbanned` row) must be in the file; every hash in the
/// file must trace back to some `banned` row; and every hash in the file
/// that the ledger's own latest row calls `unbanned` is flagged too, since
/// the file and the ledger's current state must agree, not just the
/// file and the ledger's history.
///
/// A hash both hold is judged on its number of words too (per "Does a line
/// of the ban list hold the number of words of its phrase?"): the scan
/// hashes runs of the lengths the list holds, so a phrase whose number is
/// missing or wrong is one no scan finds.
pub(super) fn check_banned_ledger(led: &Ledger, root: &Path, source: &Source) -> Vec<Failure> {
    let mut out = Vec::new();
    let by_hash = |entries: Vec<Entry>| -> BTreeMap<String, Entry> {
        entries.into_iter().map(|e| (e.hash.clone(), e)).collect()
    };
    let in_file = by_hash(read_banned_entries(root, source));

    let mut ever_banned: HashSet<String> = HashSet::new();
    for row in &led.rows {
        if row.event == "banned" {
            ever_banned.insert(row.hash.clone());
        }
    }
    // Shared with `adr ban --rebuild` (`banned::currently_banned`), so the
    // two can never disagree about what "banned now" means.
    let currently_banned = by_hash(banned::currently_banned(led));

    for h in currently_banned
        .keys()
        .filter(|h| !in_file.contains_key(*h))
    {
        out.push(Failure::said(
            Class::Banned,
            msg::banned_missing_from_file(hash_prefix(h)),
        ));
    }

    for h in in_file.keys().filter(|h| !ever_banned.contains(*h)) {
        out.push(Failure::said(
            Class::Banned,
            msg::banned_missing_from_ledger(hash_prefix(h)),
        ));
    }

    for h in in_file
        .keys()
        .filter(|h| ever_banned.contains(*h) && !currently_banned.contains_key(*h))
    {
        out.push(Failure::said(
            Class::Banned,
            msg::banned_unbanned_but_in_file(hash_prefix(h)),
        ));
    }

    for (h, row) in &currently_banned {
        if row.words.is_none() {
            out.push(Failure::said(
                Class::Banned,
                msg::banned_row_without_words(hash_prefix(h)),
            ));
        } else if in_file.get(h).is_some_and(|line| line.words != row.words) {
            out.push(Failure::said(
                Class::Banned,
                msg::banned_words_differ(hash_prefix(h)),
            ));
        }
    }

    out
}

fn hash_prefix(h: &str) -> &str {
    &h[..h.len().min(12)]
}

/// `adrdom/state/banned.sha256` through `source` (per "Does check at a
/// commit read the staged files?"): a staged edit to the ban list is
/// judged, not whatever is left on disk. Every entry; empty when the file
/// doesn't exist in `source` at all.
fn read_banned_entries(root: &Path, source: &Source) -> Vec<Entry> {
    banned::read_entries_via(root, source)
}

/// A file the scan reads.
struct Target {
    path: String,
    /// Its text; `None` when it holds none to read, an image say.
    content: Option<String>,
}

fn collect_targets(root: &Path, staged: bool, message: Option<&Path>) -> Vec<Target> {
    let mut out = Vec::new();
    if let Some(msg_path) = message {
        if let Ok(content) = std::fs::read_to_string(msg_path) {
            out.push(Target {
                path: msg_path.display().to_string(),
                content: Some(content),
            });
        }
        return out;
    }
    if staged {
        if let Some(list) = repo::staged_paths(root, false) {
            for path in list {
                if skip_path(&path) {
                    continue;
                }
                out.push(Target {
                    content: Source::Index.read(root, &path),
                    path,
                });
            }
        }
        return out;
    }

    let mut paths: Vec<String> = Vec::new();
    if let Some(list) = repo::git_paths(root, &["ls-files"]) {
        paths.extend(list);
    }
    for p in paths {
        // A file renamed or removed on disk and not staged yet is read as the
        // working tree has it, by its name too.
        if skip_path(&p) || root.join(&p).symlink_metadata().is_err() {
            continue;
        }
        out.push(Target {
            content: Source::WorkingTree.read(root, &p),
            path: p,
        });
    }
    out
}

fn skip_path(p: &str) -> bool {
    p == banned::BAN_LIST || p == repo::LEDGER_PATH || p.starts_with(".git/")
}
