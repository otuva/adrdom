//! Approve of a topic file's headings and topic summary.
use super::approve::{insert_missing_ids, rewrite_dep_entry};
use super::{
    answered_row, closed_sections_current, depends_row, findings_of, require_terms, restore_files,
    stop, superseded_row, Outcome, Stops,
};
use crate::blame;
use crate::depends;
use crate::ledger::{self, Ledger};
use crate::msg;
use crate::record::{self, RecordFile};
use crate::repo;
use crate::rules::{self, removal_holds, Command};
use crate::state;
use crate::terms;
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// A topic file: parse, refuse on shape errors; resolve every `depends:`
/// entry (per "What does a reference in a topic file carry?": the file holds ids, the agent writes
/// words, and `approve` is what turns one into the other); check every ledger id that now appears
/// in no topic file, refusing on a current (answered) one, before anything is written --
/// withdrawing an asked/refused one and allowing a superseded one silently happen after, since
/// neither is a refusal; only then mint an id for every heading that lacks one, compute plan hash
/// and context hash over the rewritten file, write an `approved` row if it differs from the latest
/// for the path, a `context` row likewise, then ask every question open to ask (its `terms:` line,
/// its `asked` and `assumes` rows), a `depends` row for each answered or refused question whose
/// depends line it takes, and finally write the withdrawn rows, all in one append. The decisions
/// the tool wrote in another word take the place of the ones they supersede in the same append
/// (`take_written`), and a `replaced:` line left reaching nothing leaves the terms file with it
/// (`spent::take_out`). A
/// question in conflict is asked again first and alone. Nothing is written to disk (file or
/// ledger) when any check refuses.
pub(super) fn do_approve_record(
    root: &Path,
    file: &Path,
    rel: &str,
    led: &Ledger,
    ledger_path: &Path,
) -> Result<Outcome, Stops> {
    let mut rf = record::load(file).map_err(|e| {
        stop(
            Command::Approve,
            msg::read_failed(
                rel,
                e,
                msg::after_fix_owner_runs(crate::moves::command(&["approve", &*rel])),
            ),
        )
    })?;
    // The file as the repository names it, whatever path it was loaded by:
    // every rule that compares a ledger row's path with `rf.rel` reads the
    // same path for it whichever spelling the command was given.
    rf.rel = rel.to_string();

    // Refuse up front, before a single `depends:` entry is resolved, when
    // adrdom/terms.md is missing, shape-broken, or not yet approved: the
    // same gate `approve`/`answer`/`refuse` apply via `require_terms`. Without
    // this, a real term with no id minted yet (an unapproved terms.md mints
    // nothing to disk) silently fails to resolve and every depends entry
    // naming it refuses "which is no term" instead of the one clear "terms
    // not approved" line.
    let tf = require_terms(root, led, rel, Command::Approve)?;
    // A question in conflict is asked again first and alone (per "Does
    // check fail a question answered with two different options?",
    // e3200081 A): none of the gates below bears on text that never moved.
    if let Some((idx, id)) = super::ask::conflicted_section(&rf, led) {
        return super::ask::reask_conflict(root, rf, led, idx, &id);
    }
    // Read off the file as written.
    let planning = rules::planning_rules_apply(led, &rf, rel);
    let terms_list: &[terms::Term] = &tf.terms;
    // Built once per command run (not per depends entry): `resolve_dep`
    // used to call `terms::resolve_word`, which rebuilt this same map from
    // scratch on every entry.
    let phrase_lookup = terms::phrase_lookup(terms_list);

    // Every topic file, loaded once here rather than twice: this used to be
    // loaded again, further down, only for `missing_answered_refusals` --
    // after `cross_file_heading_index` had already loaded every file
    // itself to build its own copy of the same thing. Loaded via
    // `record::load_all` (root-relative `.rel`, matching what `cross_file_heading_index`
    // always printed) straight off disk, still unwritten at this point, so
    // its ids are exactly what's on disk; minting new ids for skeleton
    // headings below never removes an id already in the ledger's
    // `state_ids`, so loading before that rewrite changes nothing either
    // read below depends on.
    let all_records: Vec<RecordFile> = record::load_all(root);
    // Every current decision's heading text, repo-wide (the index a
    // `supersedes:` entry is resolved against): built once here, from
    // `all_records` above.
    let cross_file_headings = depends::cross_file_heading_index(&all_records, led);

    // Every refusal this file can earn -- shape, tells, a missing
    // depends line, depends resolution (including a frozen section's
    // edit and the derived-tiers error), and the stand cap -- collected
    // here (`record_refusals`, shared with `check`) instead of returned at
    // the first, so one `approve` call tells the agent everything it owes
    // the owner before asking again.
    // `all_records` is still as loaded, so its plan hashes are the raw ones.
    let replaced_base = depends::replaced_base(
        &all_records,
        &depends::approved_plan_rels(&all_records, led),
        &cross_file_headings,
        led,
    );
    let replaced = depends::replaced_ids(&replaced_base, &rf, &cross_file_headings, led);
    // Every blame file, read off the working tree like the topic files: the
    // `blame:` lines are judged against it and turned to identifiers by it.
    let (blame_index, _) = blame::Index::read(root, &repo::Source::WorkingTree, led);
    // Every rule this file breaks, judged once (`rules::judge_topic_file`,
    // the judgement `check` reads too), and the rules on the records as a
    // whole (`rules::judge_records`): collected, not returned at the first,
    // so one `approve` call tells the agent everything it owes the owner
    // before asking again. Nothing is written while one stands.
    let book = crate::entry::Book::new(&all_records, &[], terms_list, led);
    let judge = rules::TopicFileJudge {
        root,
        rel,
        rf: &rf,
        all: &all_records,
        terms_list,
        phrase_lookup: &phrase_lookup,
        cross_file_headings: &cross_file_headings,
        replaced: &replaced,
        blame: &blame_index,
        book: &book,
        led,
        planning,
        shared: None,
        directory: true,
    };
    let refusals = findings_of(
        rules::judge_topic_file(&judge)
            .into_iter()
            .chain(rules::judge_records(&all_records, led))
            .collect(),
    );

    // Per "Does approve turn the supersedes line into identifiers?" (B):
    // each entry of a `supersedes:` line is the heading of a current
    // decision (in any topic file) or its id, and becomes the id, the way
    // a `depends:` entry does. A section that is already frozen keeps its
    // line as it is: its target is superseded by now, and the section's
    // own hash guards the line.
    let mut supersedes_ids: HashMap<usize, Vec<String>> = HashMap::new();
    for (i, sec) in rf.sections.iter().enumerate() {
        // Once asked, the line is frozen with the body (per "Does one
        // decision supersede several?"): a split sibling's target may be
        // superseded by now, and approve leaves the line as it is.
        // An asked section whose text no longer stands as asked is being
        // edited to be asked again: its line is turned like an unasked one's.
        let stands_as_asked = crate::view::asked_text_stands(led, &rf, sec);
        if sec.supersedes.is_empty() || stands_as_asked || state::is_frozen(led, sec) {
            continue;
        }
        // A target that names no decision (or several) is `record_refusals`'
        // refusal above; only the ones that resolve are turned.
        // An answer set stays on the entry it was written on (per "What does
        // keep current a decision a supersedes line names for standing on its
        // target?", 76d61368 A).
        let ids: Vec<String> =
            depends::supersedes_entries(&sec.supersedes, &cross_file_headings, led)
                .iter()
                .filter_map(|old| {
                    let id = depends::resolve_supersedes(old, &cross_file_headings, led).ok()?;
                    Some(format!(
                        "{}{}",
                        id,
                        record::set_suffix(&record::supersedes_set(old))
                    ))
                })
                .collect();
        supersedes_ids.insert(i, ids);
    }

    let present_ids: HashSet<String> = rules::held_ids(&all_records)
        .into_iter()
        .map(str::to_string)
        .collect();
    let state_ids = led.state_ids();

    // One time for every row this run writes (per "Does a command write a
    // time later than the last ledger row?", aefa7f3c-70c3-412e-8d73-16ff9e2b703a
    // A), taken once here from `led` (loaded before this run made any
    // change) and reused below for both the withdrawn rows and, further
    // down, the approved/context rows -- two separate `append` calls this
    // one run can make, both carrying this same time.
    let write_time = ledger::write_time(led);

    // Always computed (harmless when `refusals` is already non-empty from
    // an earlier category): only acted on -- ledger rows appended -- once
    // every category above has been confirmed clean, below.
    let mut withdrawn_rows: Vec<ledger::Row> = Vec::new();
    // An id of a removed file awaiting its removal's approval is settled by
    // that approval (per "What does leave a topic file by a plan change?"),
    // never by the approval of an unrelated file.
    let removed_held: HashSet<String> =
        rules::removal_awaiting(led, &|rel| root.join(rel).exists())
            .iter()
            .flat_map(|rel| removal_holds(root, rel, led, &present_ids).held)
            .map(|(id, _)| id)
            .collect();
    for id in &state_ids {
        if present_ids.contains(id) || removed_held.contains(id) {
            continue;
        }
        // A refused id absent from every file is withdrawn exactly like a
        // struck asked one (per "Does approve withdraw an asked question
        // struck from the plan?"): the refusal already closed it with no
        // decision, so there's nothing left to protect. An answered one is
        // handled above, by `missing_answered_refusals`.
        if let Some(r) = led.latest_state(id) {
            if r.event == "asked" || r.event == "refused" {
                withdrawn_rows.push(ledger::Row {
                    time: write_time.clone(),
                    event: "withdrawn".to_string(),
                    id: id.clone(),
                    hash: "-".to_string(),
                    detail: r.detail.clone(),
                    version: crate::version::VERSION.to_string(),
                });
            }
        }
    }

    if !refusals.is_empty() {
        return Err(refusals);
    }

    // Every check above passed: mint an id for every heading that lacks one
    // (skeletons included), reparse so every heading's id is available, then
    // rewrite each section's single `depends:` line to one line of ids
    // (per "Does a reference line hold its whole list on one line?"), entry
    // by entry, keeping any `=set` suffix. Only a line judged as an open
    // line is (`state::depends_line_judged`) is rewritten: an answered or
    // refused question's line is taken only when it alone changed (per "What
    // does change the depends line of an answered question?").
    let work_lines = insert_missing_ids(&rf, rf.lines.clone())?;
    let mut work_rf = record::build(rf.path.clone(), rel.to_string(), work_lines);

    let sections_snapshot = work_rf.sections.clone();
    let judged: Vec<bool> = sections_snapshot
        .iter()
        .map(|sec| state::depends_line_judged(root, led, &work_rf, sec))
        .collect();
    let mut taken: std::collections::HashSet<String> = sections_snapshot
        .iter()
        .filter(|sec| {
            state::depends_line_changed(root, led, &work_rf, sec)
                || state::moved(led, &work_rf, sec)
        })
        .filter_map(|sec| sec.id.clone())
        .collect();
    for (sec, _) in sections_snapshot.iter().zip(&judged).filter(|(_, j)| **j) {
        let Some(line_idx) = record::depends_line_at(&work_rf.lines, sec) else {
            continue;
        };
        let parts: Vec<String> = sec
            .depends
            .iter()
            .map(|d| rewrite_dep_entry(d, sec, &work_rf, terms_list, &phrase_lookup, led))
            .collect();
        work_rf.lines[line_idx] = format!("depends: {}", parts.join(", "));
    }
    // The `supersedes:` line, kept where the writer put it (under `id:`
    // and `terms:` once asked), holds ids from here on.
    for (i, sec) in sections_snapshot.iter().enumerate() {
        let Some(ids) = supersedes_ids.get(&i) else {
            continue;
        };
        if let Some(j) =
            (sec.start + 1..sec.end).find(|&j| work_rf.lines[j].starts_with("supersedes: "))
        {
            work_rf.lines[j] = format!("supersedes: {}", ids.join(", "));
        }
    }
    // The `blame:` line holds identifiers too (per "What does a question
    // carry of the blame file it came from?"): each name becomes the
    // identifier on the blame file's id line, the ranges as written. Only a
    // question whose text can still change is turned; an asked question that
    // stands as asked, an answered one and the rest keep their line.
    for (i, sec) in sections_snapshot.iter().enumerate() {
        if sec.blame.is_empty() || !crate::status::open_to_ask_text(led, &rf, &rf.sections[i]) {
            continue;
        }
        let Some(j) = (sec.start + 1..sec.end).find(|&j| work_rf.lines[j].starts_with("blame: "))
        else {
            continue;
        };
        let entries: Vec<String> = sec
            .blame
            .iter()
            .map(|e| {
                let file = blame_index
                    .named(&e.file)
                    .and_then(|b| b.id())
                    .unwrap_or(&e.file);
                std::iter::once(file.to_string())
                    .chain(e.ranges.iter().map(|(from, to)| format!("{}-{}", from, to)))
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect();
        work_rf.lines[j] = format!("blame: {}", entries.join(", "));
    }
    // So does each `decisions:` line of the topic summary (per "What does a
    // reference in a topic file carry?", 7c0b9fe3 A): a heading becomes the
    // identifier of the decision of this file that bears it.
    turn_summary(&mut work_rf, |entry| {
        match state::summary_name(led, &rf, entry) {
            state::SummaryName::Decision(id) => id,
            _ => entry.to_string(),
        }
    });
    // Reparse once more so the ask below and `plan_hash`/`context_hash` see
    // the file exactly as it will be written.
    let work_rf = record::build(work_rf.path.clone(), rel.to_string(), work_rf.lines.clone());

    // The decisions the tool wrote in another word stand in the place of the
    // ones they supersede from this approval (per "What does the decision
    // written in another word keep of the one it supersedes?", e4a046f8 A):
    // each depends entry naming the old one names the new one, the old
    // section leaves the file, and the rows that make the new one current go
    // in this append.
    let written = take_written(root, &rf, work_rf, &all_records, led, &write_time)?;
    let mut work_rf = written.file;
    taken.extend(written.turned);

    // The plan accepted, approve asks every question of it open to ask (per
    // "Does approve ask the questions of the file?", 3762e14b A): its
    // `terms:` line written into the file, its rows written with the
    // approval's below. The ledger it reads holds the rows of the written
    // decisions, so none of them is asked.
    let after_take = Ledger {
        rows: led.rows.iter().chain(&written.rows).cloned().collect(),
        malformed: Vec::new(),
        ..Default::default()
    };
    let asked_rows =
        super::ask::ask_open_questions(&mut work_rf, terms_list, &after_take, &write_time)?;

    let plan_hash = record::plan_hash(&work_rf);
    let context_hash = record::context_hash(&work_rf);

    // Whether the save below changes the file's bytes (ids written in, a
    // reference line rewritten to identifiers, line ends made one kind).
    let original = std::fs::read_to_string(&work_rf.path).ok();
    let bytes_change = original.as_deref() != Some(record::join_lines(&work_rf.lines).as_str());
    record::save(&work_rf).map_err(|e| {
        stop(
            Command::Approve,
            msg::write_failed(
                &file.display().to_string(),
                e,
                msg::after_fix_owner_runs(crate::moves::command(&["approve", &*rel])),
            ),
        )
    })?;

    // The other topic files whose depends entries were turned, as they were,
    // so a ledger that cannot take the rows puts them all back.
    let mut others: Vec<(std::path::PathBuf, String, String)> = Vec::new();
    for other in &written.others {
        let was = std::fs::read_to_string(&other.path).unwrap_or_default();
        others.push((other.path.clone(), was, other.rel.clone()));
        if let Err(e) = record::save(other) {
            restore_files(&others);
            if bytes_change {
                if let Some(original) = &original {
                    let _ = std::fs::write(&work_rf.path, original);
                }
            }
            return Err(stop(
                Command::Approve,
                msg::write_failed(
                    &other.rel,
                    e,
                    msg::after_fix_owner_runs(crate::moves::command(&["approve", rel])),
                ),
            ));
        }
    }

    // The rows of the written decisions come before the approval's: the
    // decisions they supersede are in no plan this approval holds.
    let mut rows: Vec<ledger::Row> = written.rows.clone();

    // One row per question (per "Does approve hash each question on its
    // own?"): its id and its own hash, written when that differs from the
    // question's latest row for this file; then the file's row, whose hash
    // is derived from the sorted question hashes.
    let question_hashes = record::question_hashes(&work_rf);
    for (sec, qh) in work_rf.sections.iter().zip(&question_hashes) {
        let Some(id) = &sec.id else { continue };
        let unchanged = led
            .rows
            .iter()
            .rfind(|r| r.event == "approved" && &r.id == id)
            .is_some_and(|r| &r.hash == qh && r.detail == rel);
        if !unchanged {
            rows.push(ledger::Row {
                time: write_time.clone(),
                event: "approved".to_string(),
                id: id.clone(),
                hash: qh.clone(),
                detail: rel.to_string(),
                version: crate::version::VERSION.to_string(),
            });
        }
    }
    // An answered or refused question whose depends line alone changed, or
    // that moved here from another topic file (`taken`; per "What does leave
    // a topic file by a plan change?"): this approval takes the line, and the ledger holds it as it
    // stands now, after the rewrite (per "What does change the depends line
    // of an answered question?" and "What does the ledger hold of the
    // depends lines of an answered question?").
    for sec in &work_rf.sections {
        let Some(id) = sec.id.as_ref().filter(|id| taken.contains(*id)) else {
            continue;
        };
        let hash = record::section_hash(&work_rf.lines, sec);
        if state::in_force_hash(led, id) == Some(hash.as_str()) {
            continue;
        }
        let at = work_rf
            .sections
            .iter()
            .position(|s| s.id.as_ref() == Some(id))
            .expect("the section is in its file");
        rows.push(depends_row(&work_rf, at, id, &hash, &write_time));
    }
    // A set approved while its in-file target is asked and not yet answered
    // stays after the answer (per "Does a depends entry on a question in its
    // file carry an answer set?"): the `assumes` row `approve` writes for an
    // entry, written here for an entry that came after the ask.
    for sec in &work_rf.sections {
        let Some(dep_id) = &sec.id else { continue };
        if led.latest_asked(dep_id).is_some() {
            continue;
        }
        for d in &sec.depends {
            let record::Dep::Id {
                id: tid,
                set: Some(set),
            } = d
            else {
                continue;
            };
            let waiting = work_rf.sections.iter().any(|t| t.id.as_ref() == Some(tid))
                && led.latest_state(tid).is_some_and(|r| r.event == "asked");
            let hash = record::assumes_hash(dep_id, set);
            let written = led
                .assumes_for(tid)
                .iter()
                .any(|r| &r.detail == dep_id && r.hash == hash);
            if waiting && !written {
                rows.push(ledger::Row {
                    time: write_time.clone(),
                    event: "assumes".to_string(),
                    id: tid.clone(),
                    hash,
                    detail: dep_id.clone(),
                    version: crate::version::VERSION.to_string(),
                });
            }
        }
    }
    let plan_changed = led
        .latest_for_path("approved", rel)
        .map(|r| r.hash.as_str())
        != Some(plan_hash.as_str());
    if plan_changed {
        rows.push(ledger::Row {
            time: write_time.clone(),
            event: "approved".to_string(),
            id: "-".to_string(),
            hash: plan_hash.clone(),
            detail: rel.to_string(),
            version: crate::version::VERSION.to_string(),
        });
    }

    // The event of the topic summary, over its own hash (per "What does approve
    // write for a topic summary?", c882254e A): none for a file that has none.
    if !state::context_approved_hash(led, rel, &context_hash) {
        rows.push(ledger::Row {
            time: write_time.clone(),
            event: "context".to_string(),
            id: "-".to_string(),
            hash: context_hash.clone(),
            detail: rel.to_string(),
            version: crate::version::VERSION.to_string(),
        });
    }

    // The rows of the ask, then the withdrawn rows, in one append with the
    // approval's: an `assumes` row approve wrote above for a target asked
    // again in this run is not written twice.
    for r in asked_rows {
        let twice = r.event == "assumes"
            && rows.iter().any(|w| {
                w.event == r.event && w.id == r.id && w.hash == r.hash && w.detail == r.detail
            });
        if !twice {
            rows.push(r);
        }
    }
    rows.extend(withdrawn_rows);
    // A `replaced:` line that reaches no decision once this approval's rows
    // stand is taken out of the terms file, with its rows in the same append.
    // A failure of the terms file puts the files back as they stood.
    let terms_failed = |e: std::io::Error| {
        restore_files(&others);
        if bytes_change {
            if let Some(original) = &original {
                let _ = std::fs::write(&work_rf.path, original);
            }
        }
        stop(
            Command::Approve,
            msg::write_failed(
                crate::repo::TERMS_PATH,
                e,
                msg::after_fix_owner_runs(crate::moves::command(&["approve", rel])),
            ),
        )
    };
    let spent = if written.rows.is_empty() {
        None
    } else {
        super::spent::take_out(&tf, &all_records, led, &rows, &write_time).map_err(terms_failed)?
    };
    if let Some(spent) = &spent {
        spent.write().map_err(terms_failed)?;
        rows.extend(spent.rows.iter().cloned());
    }
    // The file as it stood goes back when the ledger refuses the rows: never
    // a file rewritten for rows no ledger holds.
    if let Err(e) = ledger::append(ledger_path, &rows) {
        restore_files(&others);
        if let Some(spent) = &spent {
            spent.put_back();
        }
        if bytes_change {
            if let Some(original) = &original {
                let _ = std::fs::write(&work_rf.path, original);
            }
        }
        return Err(stop(
            Command::Approve,
            msg::update_failed(
                crate::repo::LEDGER_PATH,
                e,
                msg::after_fix_owner_runs(crate::moves::command(&["approve", rel])),
            ),
        ));
    }

    // Every heading and term by identifier, this file's as written: a
    // depends line names terms as well as questions.
    let mut names = super::event_names_in(&all_records, terms_list, led);
    names.extend(crate::view::heading_texts(std::slice::from_ref(&work_rf)));
    let mut outcome = Outcome::of_rows(&rows, &names);
    // A file written that no row of this run covers is named by one line of
    // its own (per "What does a command that writes print?", 069a6b4a A).
    let covered = rows.iter().any(|r| {
        ((r.event == "approved" || r.event == "context") && r.detail == rel) || r.event == "asked"
    });
    if bytes_change && !covered {
        outcome.events.push(crate::out::Event::FileWritten {
            path: rel.to_string(),
        });
    }
    for (_, _, path) in others {
        outcome.events.push(crate::out::Event::FileWritten { path });
    }
    Ok(outcome)
}

/// What approve of a topic file takes of the decisions the tool wrote in
/// another word (`status::written_by_tool`).
struct Taken {
    /// The file with each depends entry naming a superseded decision turned
    /// to the one that supersedes it, and the superseded sections gone.
    file: RecordFile,
    /// The ids of the answered or refused sections of `file` whose depends
    /// line was turned.
    turned: Vec<String>,
    /// Every other topic file with an entry turned, as it is to be written.
    others: Vec<RecordFile>,
    /// What makes each written decision current: its `answered` row with
    /// the letter of the one it supersedes, its `depends` row, a
    /// `superseded` row for the old one, and a `depends` row for each
    /// answered or refused section of another file whose line was turned.
    rows: Vec<ledger::Row>,
}

/// The decisions the tool wrote in `rf` take the place of the ones they
/// supersede (per "What does the decision written in another word keep of
/// the one it supersedes?", e4a046f8 A: its section, its letter and its
/// place; each decision standing on the old one stands on it from the
/// approval). `rf` is the file as loaded, which tells the written sections
/// by their shape; `work` is the same file as this approval is about to
/// write it; `all` is every topic file as loaded. Every depends entry naming
/// a superseded decision is turned in `work` and in every other file, the
/// answer set kept, before any hash of the written decisions is taken, and
/// the answered, `depends` and `superseded` rows are the ones `answer`
/// writes, at the one time of the run (aefa7f3c A).
fn take_written(
    root: &Path,
    rf: &RecordFile,
    work: RecordFile,
    all: &[RecordFile],
    led: &Ledger,
    time: &str,
) -> Result<Taken, Stops> {
    // (the new decision, the one it supersedes, the letter it keeps).
    let pairs: Vec<(String, String, String)> = rf
        .sections
        .iter()
        .filter_map(|sec| {
            let old = rf.sections[crate::status::written_by_tool(led, rf, sec)?]
                .id
                .clone()?;
            let letter = led
                .rows
                .iter()
                .rfind(|r| r.event == "answered" && r.id == old)?
                .detail
                .clone();
            Some((sec.id.clone()?, old, letter))
        })
        .collect();
    if pairs.is_empty() {
        return Ok(Taken {
            file: work,
            turned: Vec::new(),
            others: Vec::new(),
            rows: Vec::new(),
        });
    }
    let swaps: Vec<(&str, &str)> = pairs
        .iter()
        .map(|(new, old, _)| (old.as_str(), new.as_str()))
        .collect();
    let closed = |sec: &record::Section| {
        sec.id.as_deref().is_some_and(|id| {
            led.latest_state(id)
                .is_some_and(|r| r.event == "answered" || r.event == "refused")
        })
    };
    // The approved file turns open sections too: its approval asks them
    // again. Another file turns closed sections only: an open question there
    // is left as written.
    let (mut file, turned_at) = turn_entries(work, &swaps, |_| true);
    // The topic summary tells the written decision from the same approval, so
    // its lines need no approval of their own.
    turn_summary(&mut file, |entry| {
        swaps
            .iter()
            .find(|(old, _)| *old == entry)
            .map_or(entry, |(_, new)| *new)
            .to_string()
    });
    let turned: Vec<String> = turned_at
        .iter()
        .filter(|&&i| closed(&file.sections[i]))
        .filter_map(|&i| file.sections[i].id.clone())
        .collect();
    let mut others: Vec<RecordFile> = Vec::new();
    let mut rows: Vec<ledger::Row> = Vec::new();
    for other in all.iter().filter(|o| o.rel != rf.rel) {
        let copy = record::build(other.path.clone(), other.rel.clone(), other.lines.clone());
        let (turned_file, at) = turn_entries(copy, &swaps, closed);
        if at.is_empty() {
            continue;
        }
        // Each section turned is as it was approved or answered, or nothing
        // is written (a `depends` row takes the section as it stands).
        let turned_ids: Vec<&str> = at
            .iter()
            .filter_map(|&i| other.sections[i].id.as_deref())
            .collect();
        closed_sections_current(root, led, other, &turned_ids)?;
        for &i in &at {
            let sec = &turned_file.sections[i];
            let (Some(id), hash) = (&sec.id, record::section_hash(&turned_file.lines, sec)) else {
                continue;
            };
            rows.push(depends_row(&turned_file, i, id, &hash, time));
        }
        others.push(turned_file);
    }
    let old_ids: Vec<String> = pairs.iter().map(|(_, old, _)| old.clone()).collect();
    let file = record::without_sections(file, &old_ids);
    // The superseded rows first, then the new decisions' own.
    let mut taken_rows: Vec<ledger::Row> = pairs
        .iter()
        .map(|(new, old, _)| superseded_row(time, old, new))
        .collect();
    for (new, _, letter) in &pairs {
        let at = file
            .sections
            .iter()
            .position(|s| s.id.as_deref() == Some(new.as_str()))
            .expect("a written decision stays in its file");
        let hash = record::section_hash(&file.lines, &file.sections[at]);
        taken_rows.push(answered_row(time, new, &hash, letter));
        taken_rows.push(depends_row(&file, at, new, &hash, time));
    }
    taken_rows.extend(rows);
    Ok(Taken {
        file,
        turned,
        others,
        rows: taken_rows,
    })
}

/// `rf` with each depends entry that names the first of a pair of `swaps`
/// naming the second, its answer set kept, and the indexes of the sections
/// whose line changed; only the sections `turns` holds true of are looked at.
fn turn_entries(
    mut rf: RecordFile,
    swaps: &[(&str, &str)],
    turns: impl Fn(&record::Section) -> bool,
) -> (RecordFile, Vec<usize>) {
    let mut turned = Vec::new();
    for (i, sec) in rf.sections.clone().iter().enumerate() {
        if !turns(sec) {
            continue;
        }
        let Some(at) = record::depends_line_at(&rf.lines, sec) else {
            continue;
        };
        let line = rf.lines[at].clone();
        let mut changed = false;
        let entries: Vec<String> = line[crate::tells::DEPENDS_PREFIX.len()..]
            .split(',')
            .map(|entry| {
                let entry = entry.trim();
                let (name, set) = match entry.split_once('=') {
                    Some((name, set)) => (name, Some(set)),
                    None => (entry, None),
                };
                match swaps.iter().find(|(old, _)| *old == name) {
                    Some((_, new)) => {
                        changed = true;
                        match set {
                            Some(set) => format!("{}={}", new, set),
                            None => new.to_string(),
                        }
                    }
                    None => entry.to_string(),
                }
            })
            .collect();
        if changed {
            rf.lines[at] = format!("{}{}", crate::tells::DEPENDS_PREFIX, entries.join(", "));
            turned.push(i);
        }
    }
    let rebuilt = record::build(rf.path.clone(), rf.rel.clone(), rf.lines);
    (rebuilt, turned)
}

/// Each entry of the `decisions:` lines of `rf`'s topic summary written as
/// `turn` gives it; a line whose entries all stay is left as it was written.
fn turn_summary(rf: &mut RecordFile, turn: impl Fn(&str) -> String) {
    let lines: Vec<record::DecisionsLine> = record::topic_summary(rf)
        .sentences
        .into_iter()
        .filter_map(|s| s.decisions)
        .collect();
    for record::DecisionsLine { line, entries } in lines {
        let turned: Vec<String> = entries.iter().map(|e| turn(e)).collect();
        if turned != entries {
            rf.lines[line] = format!("{}{}", crate::tells::DECISIONS_PREFIX, turned.join(", "));
        }
    }
}
