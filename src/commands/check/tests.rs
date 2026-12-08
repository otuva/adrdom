use super::waiting::{Wait, Waiting};
use crate::entry::{Book, Entry};
use crate::ledger::Ledger;
use crate::msg;
use crate::record::RecordFile;
use crate::repo::Source;
use crate::rules::Class;
use crate::rules::Finding;
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// The note for a satellite with no checkout at its path.
pub(crate) fn satellite_missing_finding(row: &crate::satellite::Row) -> Finding {
    Finding::said(Class::Untested, msg::satellite_missing(&row.path, &row.url))
}

/// The answered decisions no test names and the tests naming a decision that
/// is not current, each as one thing that waits for a builder. `code` is
/// where the ties are read when `tests` is none; `root` holds the record.
#[allow(clippy::too_many_arguments)]
pub(super) fn check_tests(
    code: &Path,
    root: &Path,
    records: &[RecordFile],
    led: &Ledger,
    tests: Option<&HashMap<String, Vec<String>>>,
    source: &Source,
    role: crate::session::Role,
    builds: bool,
) -> Vec<Waiting> {
    let mut waiting = Vec::new();

    let current: HashSet<String> = records
        .iter()
        .flat_map(|rf| rf.sections.iter().filter_map(|s| s.id.clone()))
        .filter(|id| matches!(led.latest_state(id), Some(row) if row.event == "answered"))
        .collect();

    let owned;
    let test_ids: &HashMap<String, Vec<String>> = match tests {
        Some(t) => t,
        None => {
            owned = crate::ties::all(code, source);
            &owned
        }
    };

    // Where each question sits: a line that names an identifier names the
    // question beside it, whatever its state.
    let mut place: HashMap<&str, (&RecordFile, usize)> = HashMap::new();
    for rf in records {
        for (i, s) in rf.sections.iter().enumerate() {
            if let Some(id) = &s.id {
                place.insert(id.as_str(), (rf, i));
            }
        }
    }

    // In the order of the topic files and of the questions in them, so two
    // runs list the same decisions in the order a file reads.
    let order: HashMap<&str, usize> = records
        .iter()
        .flat_map(|rf| rf.sections.iter().filter_map(|s| s.id.as_deref()))
        .enumerate()
        .map(|(n, id)| (id, n))
        .collect();
    let mut untested: Vec<&String> = current
        .iter()
        .filter(|id| builds && !test_ids.contains_key(*id))
        .collect();
    untested.sort_by_key(|id| order.get(id.as_str()).copied());
    for id in untested {
        // Per "What does check do with an untested current decision?": a
        // note on every run, never a failure, with the move that builds it
        // (per "What does a command print of what it reads in the records?",
        // f699dd2d A).
        let Some(&(rf, i)) = place.get(id.as_str()) else {
            continue;
        };
        // Two standing answers: nothing stands to build; the conflict's own
        // finding names the move, as `show` names it.
        if crate::state::conflicting_rulings(led, id).is_some() {
            continue;
        }
        // A file whose tiers do not derive has no tier to wait on yet: its
        // own finding names the move, and `show` names no build for it;
        // the untested line says so.
        let mv = if rf.tiers.is_none() {
            crate::moves::Move::new(crate::moves::MoveKind::BuildWaitsTiers {
                entry: Entry::of_section(led, rf, &rf.sections[i]),
            })
        } else {
            crate::moves::of_untested(led, rf, i, role)
        };
        waiting.push(Waiting {
            kind: Wait::Untested,
            file: rf.rel.clone(),
            finding: None,
            mv,
        });
    }

    let removed = crate::rules::removed_versions(root, led, &|rel| source.exists(root, rel));
    let book = Book::new(records, &removed, &[], led);
    let mut stale: Vec<(&String, &Vec<String>)> = test_ids
        .iter()
        .filter(|(id, _)| !current.contains(*id))
        .collect();
    stale.sort();
    for (id, locations) in stale {
        // A superseded question no file holds is named by what its `asked`
        // and `approved` rows carry (adr-code: eb8546f6-0653-4c69-a6b0-65cb7dd6b4e0).
        let decision = book.of_id(id);
        // The tie moves to the current decisions that took the decision's
        // place, or goes when none did (2381d759): a note, never a failure.
        let to: Vec<Entry> = crate::state::current_successors(led, id)
            .into_iter()
            .filter_map(|n| {
                place
                    .get(n.as_str())
                    .map(|&(rf, i)| Entry::of_section(led, rf, &rf.sections[i]))
            })
            .collect();
        let mv = crate::moves::Move::new(crate::moves::MoveKind::Retie { to }).in_session(role);
        let file = decision
            .as_ref()
            .map(|e| e.file.clone())
            .or_else(|| {
                locations
                    .first()
                    .map(|l| l.split(':').next().unwrap_or(l).to_string())
            })
            .unwrap_or_default();
        waiting.push(Waiting {
            kind: Wait::StaleTest,
            file,
            finding: Some(Finding::said(
                Class::Tested,
                msg::stale_test(id, decision.as_ref(), locations, mv.clause()),
            )),
            mv,
        });
    }

    waiting
}
