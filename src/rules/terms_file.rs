//! Rules on the terms file.
use super::*;
use crate::depends;
use crate::entry::Entry;
use crate::ledger::Ledger;
use crate::msg;
use crate::record::{RecordFile, Section};
use crate::repo;
use crate::state;
use crate::terms;
use std::collections::HashMap;
use std::path::Path;

/// A finding about the terms file from what a message function said.
fn terms_finding(said: msg::Said) -> Finding {
    Finding::said(Class::Terms, said).about(Subject::TermsFile)
}

/// Every refusal `adrdom/terms.md` earns under steps 1, 3, 4 and 5 of
/// `do_approve_terms` (shape errors, circular definitions, a dependent's
/// pairing that no longer holds, banned phrases in the file's own text),
/// plus a definition running past two sentences
/// (fcc1c1ec-d8e8-428e-9731-9817cdeb8e76, not one of the numbered steps
/// above), collected all at once rather than returned at the first --
/// `do_approve_terms` prints every one and writes nothing on any refusal;
/// `check` reports the same list, each line prefixed `terms: ` instead of
/// `approve: `, minus the approval-state lines that only make sense after a
/// real write (`already approved`/`approved`, the definition-changed
/// notes), which stay `check`'s own.
///
/// `tf` must already have every id minted in memory (step 2, see
/// `terms::mint_ids`/`terms::minted_copy`): `do_approve_terms` mints
/// straight into the file it is about to write before calling this; `check`
/// -- which never writes -- calls this on a `terms::minted_copy` instead.
/// Either way, a cycle or a moved/retired dependent's pairing in a terms
/// file that has never been approved, and so carries no ids on disk, is
/// caught the same way both callers look for it (`terms::cycles` and
/// `terms::phrase_lookup` only see a term that has an id).
///
/// Returns every refusal message (`adrdom/terms.md: ...`, no caller
/// prefix) plus each term's freshly resolved definition pairs
/// (`terms::definition_pairs`, in `tf.terms` order), computed once here
/// and reused by `do_approve_terms`'s write step so it is never resolved
/// twice.
///
/// `records` is every topic file in the repo, already parsed by the
/// caller: `do_approve_terms` parses them once itself and reuses
/// that same parse for its step-7 report; `check` passes the same
/// `RecordFile`s it built for its own record checks. Neither re-reads a
/// topic file from disk just to compute a dependent's terms line here.
///
/// `source` is who the ban list (step 5) is read through: `approve` passes
/// `Source::WorkingTree` (it always reads `adrdom/terms.md` straight off
/// disk), `check` passes whichever source it is judging (per "Does check at
/// a commit read the staged files?"), so a staged edit to the ban list is
/// judged, not whatever is left on disk. `scan_banned` is false only for
/// `check`'s own call: `check_banned` already scans `adrdom/terms.md` as a
/// tracked file, so step 5 would otherwise report the same hit twice, once
/// prefixed `banned:` and once prefixed `terms:`; `approve` (the one caller
/// that never runs `check_banned` itself) always passes `true`, since step 5
/// is its only banned-phrase gate on the file.
pub fn terms_refusals(
    root: &Path,
    records: &[RecordFile],
    tf: &terms::TermsFile,
    led: &Ledger,
    source: &repo::Source,
    scan_banned: bool,
    approved_plans: &std::collections::HashSet<String>,
) -> (Vec<Finding>, Vec<Vec<(String, String)>>) {
    let mut refusals: Vec<Finding> = Vec::new();

    // Step 1 (shape): "missing id" cannot appear here, since `tf` is
    // already minted.
    for e in &tf.errors {
        refusals.push(terms_finding(msg::terms_shape_error(e)));
    }

    // Step 3: definition pairings; a self-pairing or any cycle refuses.
    // Every cycle is reported, not just the first.
    for cycle in terms::cycles(tf) {
        refusals.push(terms_finding(msg::circular_definition(&cycle)));
    }

    // Fresh definition pairs for every term (never re-derived from a stale
    // terms line in the file). Computed once and reused for the dependents
    // check below and, by the caller, for the write step.
    let pairs_per_entry: Vec<Vec<(String, String)>> = (0..tf.terms.len())
        .map(|i| terms::definition_pairs(tf, i))
        .collect();

    // Every current decision's terms line, every current decision's
    // `depends:` line (once approved, an id -- possibly a term's), and
    // every non-retired term's recorded pairing, is a dependent -- the
    // widest reach of `state::dependent_entries`' three readers.
    // Asked questions and not-yet-asked headings of approved plans (in the
    // files of `approved_plans`, read as written on disk) name terms too.
    let mut dependents: Vec<state::DependentEntry> =
        state::dependent_entries(records, led, &tf.terms, true, true);
    dependents.extend(state::unsettled_entries(records, led, tf, approved_plans));

    // What the `replaced:` lines of every entry reach and write (per "What
    // does let a word leave a term while a decision pairs it?", a45bcd34
    // A): a decision pairing a word that no longer names its term stays held
    // unless the decision written in its place keeps no pair of the word.
    let reach = terms::reach(
        &tf.terms,
        records,
        &dependents,
        &depends::cross_file_heading_index(records, led),
        led,
    );
    refusals.extend(reach_faults(tf, &reach.entries, records, led));

    // Step 4: every pair on a dependent must still hold in the new file.
    // `lookup` answers "what does this exact word/phrase resolve to" for
    // every dependent pair, built once rather than once per pair.
    let lookup = terms::phrase_lookup(&tf.terms);
    for dep in &dependents {
        let source = dep.source.entry();
        let held = words_held(&tf.terms, dep);
        for (word, uuid) in &dep.pairs {
            let Some(target) = tf
                .terms
                .iter()
                .find(|t| t.id.as_deref() == Some(uuid.as_str()))
            else {
                let word = dep.from_word.then_some(word.as_str());
                refusals.push(terms_finding(msg::term_removed_but_carried(
                    uuid,
                    word,
                    source,
                    dep.source.is_decision(),
                )));
                continue;
            };
            // The definition was rewritten without the word: that is the
            // move of both findings below on a definition (per "Does a
            // refusal name the command that clears it?"), and approve writes
            // its `terms:` line anew.
            if held.as_ref().is_some_and(|held| !held.contains(word)) {
                continue;
            }
            if target.retired {
                // A decision dependent: the agent's move is to write a new
                // question that supersedes it, not the owner's to make on
                // the spot. A term dependent (its own definition still
                // carries the retired word) is never superseded (per "What
                // holds a retire of a term?"): the agent rewords the
                // definition and the owner re-approves.
                let user = match &dep.source {
                    state::DependentSource::Decision(_) if !dep.from_word => {
                        msg::RetiredUser::DecisionStandsOn
                    }
                    state::DependentSource::Decision(_) => msg::RetiredUser::Decision,
                    state::DependentSource::Asked(e) => msg::RetiredUser::Asked(&e.file),
                    state::DependentSource::PlanHeading(e) => {
                        msg::RetiredUser::PlanHeading(&e.file)
                    }
                    state::DependentSource::Term(_) => msg::RetiredUser::Definition,
                };
                refusals.push(terms_finding(msg::term_retired_but_carried(
                    &Entry::of_term(target),
                    source,
                    user,
                )));
                continue;
            }
            // A `depends:`-line dependent's pair is an id read straight off
            // the entry, never a resolved word -- there is no word to
            // drift, only the target's removal/retirement above, so this
            // check is skipped for it (`from_word` is false).
            let is_decision_or_term = matches!(
                dep.source,
                state::DependentSource::Decision(_) | state::DependentSource::Term(_)
            );
            if dep.from_word && is_decision_or_term {
                let still_resolves = lookup.get(word) == Some(uuid);
                // Covered when a line wrote in the decision and the text
                // written keeps no pair of the word with its term (a45bcd34
                // A: the line names another word for that word; 2aeb2a98
                // A), not merely when a line reached it.
                let covered = source
                    .id
                    .as_deref()
                    .is_some_and(|id| reach.writes_out(id, word, uuid));
                if !still_resolves && !covered {
                    // A decision dependent here is always current, since
                    // only `is_current` sections become one above -- so it
                    // can never be re-asked (per "Does a decision change
                    // after it is answered?"; "Does a refusal name the
                    // command that clears it?" means a refusal about an
                    // answered question never tells the agent to re-ask it,
                    // since that can't clear it). What moved is
                    // adrdom/terms.md, not the decision's own text, so the
                    // fix is there: a `replaced:` line of the entry naming
                    // another word for the decision (a45bcd34 A). A term
                    // dependent (its own definition still carries the
                    // drifted word) is reworded by the agent and the owner
                    // re-approves, same as the retired case above.
                    refusals.push(terms_finding(msg::word_moved_off_term(
                        word,
                        &Entry::of_term(target),
                        source,
                        dep.source.is_decision(),
                    )));
                }
            }
        }
    }

    // Step 5: banned hits in terms.md's own text, from the single ban list
    // (skipped for `check`'s call -- see `scan_banned` above -- since
    // `check_banned` already scans this same file as a tracked file).
    if scan_banned {
        refusals.extend(terms_banned_hits(root, tf, source));
    }

    // Every definition an agent wrote since its entry's last approval is one
    // or two sentences (fcc1c1ec-d8e8-428e-9731-9817cdeb8e76) and within the
    // word limit (da2947b8-7bd9-401f-94dc-81ebeff9e7f7), judged as a bound
    // on a count is (45dde93e-9b20-4c87-a111-f41ece03a44a): a definition
    // approved stands. Not one of the spec's numbered steps.
    for t in tf
        .terms
        .iter()
        .filter(|t| definition_written(root, led, tf, t))
    {
        let count = terms::sentence_count(&t.definition);
        if count > 2 {
            refusals.push(terms_finding(msg::definition_too_long(&t.name, count)));
        }
        let words = crate::text::word_count(&t.definition);
        if words > crate::tells::WORD_LIMIT {
            refusals.push(terms_finding(msg::definition_over_word_limit(
                &t.name,
                words,
                crate::tells::WORD_LIMIT,
            )));
        }
    }

    (refusals, pairs_per_entry)
}

/// True when an agent wrote the definition of `t` since its entry's last
/// approval (per "What does a bound on a count judge in the record?",
/// 45dde93e A): the entry is new, or its definition differs from the one at
/// its latest `term` row. Changing only the aliases leaves it approved; a
/// definition whose approved text no commit holds is judged.
fn definition_written(root: &Path, led: &Ledger, tf: &terms::TermsFile, t: &terms::Term) -> bool {
    use crate::status::TermStatus;
    match crate::status::term_status(led, tf, t) {
        TermStatus::New => true,
        TermStatus::Changed => {
            let approved =
                t.id.as_deref()
                    .and_then(|id| crate::approval::approved_definition(root, led, id));
            approved.is_none_or(|d| d.trim() != t.definition.trim())
        }
        TermStatus::Approved | TermStatus::Retired | TermStatus::Removed => false,
    }
}

/// One finding for each entry of `terms_list` (minted, so every entry has
/// an identifier) whose lines write in a decision the tool has not written
/// (`terms::waiting_files`), by the entry's name: what keeps the owner's
/// approval of that entry, and of no other, while the agent runs `adr plan`
/// on the topic files it names (per "What does write the word a line of a
/// term's entry names?", b23d52fe A, and "What does a topic file wait for
/// once the tool writes a word of a term into it?", e109f056 A). Not a
/// refusal of the terms file: `terms_refusals` stops every entry, and this
/// stops one. The reader's rows are read through `source`.
pub fn entry_gates(
    root: &Path,
    source: &repo::Source,
    records: &[RecordFile],
    on_disk: &terms::TermsFile,
    terms_list: &[terms::Term],
    led: &Ledger,
) -> Vec<(String, Finding)> {
    let written = terms::written_in(records, terms_list, led);
    if written.is_empty() {
        return Vec::new();
    }
    let rows = crate::reader::rows_via(root, source);
    terms::waiting_files(
        &written,
        records,
        terms_list,
        &rows,
        crate::reader::model_of(root),
        led,
        &terms::unapproved_ids(on_disk, terms_list),
    )
    .into_iter()
    .map(|(name, waits)| {
        let said = msg::entry_waits_for_its_written_decisions(&name, &waits);
        (name, terms_finding(said))
    })
    .collect()
}

/// A finding for each fault of each `replaced:` line (per "What does a
/// line of a term's entry hold?", 2aeb2a98 A, "Does a line of a term's
/// entry reach a decision it names that holds its word unpaired?",
/// 8fe9ed40 A, and "What does bound the decisions a line of a term's entry
/// reaches?", 5742d0d1 A).
fn reach_faults(
    tf: &terms::TermsFile,
    reaches: &[terms::TermReach],
    records: &[RecordFile],
    led: &Ledger,
) -> Vec<Finding> {
    let sections: HashMap<&str, (&RecordFile, &Section)> = records
        .iter()
        .flat_map(|rf| {
            rf.sections
                .iter()
                .filter_map(move |s| Some((s.id.as_deref()?, (rf, s))))
        })
        .collect();
    let mut out = Vec::new();
    for tr in reaches {
        let t = &tf.terms[tr.term];
        let term = Entry::of_term(t);
        for lr in &tr.lines {
            let r = &t.replaced[lr.index];
            let (line, raw) = (r.line, r.raw.as_str());
            for fault in &lr.faults {
                out.push(terms_finding(match fault {
                    terms::Fault::LeftHoldsNoWord => {
                        msg::replaced_holds_no_word_of_the_term(&term, line, raw, &r.word)
                    }
                    terms::Fault::PutInNoTerm => {
                        msg::replaced_puts_in_no_term(&term, line, raw, &r.put)
                    }
                    terms::Fault::PutInIsWord => {
                        msg::replaced_puts_in_its_own_word(&term, line, raw)
                    }
                    terms::Fault::NamedNotFound(named) => {
                        msg::replaced_names_no_decision(&term, line, raw, named)
                    }
                    terms::Fault::NamedAmbiguous(named, files) => {
                        msg::replaced_names_a_heading_of_several_files(
                            &term, line, raw, named, files,
                        )
                    }
                    terms::Fault::NamedNotHolding(named) => {
                        msg::replaced_names_a_decision_not_holding(&term, line, raw, named, &r.word)
                    }
                    terms::Fault::ReachedTwice {
                        decision,
                        first_line,
                    } => {
                        // A named decision is current in the ledger; a
                        // file that no longer holds it prints it bare.
                        let entry = sections
                            .get(decision.as_str())
                            .map(|(rf, sec)| Entry::of_section(led, rf, sec))
                            .unwrap_or_else(|| Entry::unheld(decision));
                        msg::replaced_reaches_a_decision_twice(
                            &term,
                            line,
                            raw,
                            &entry,
                            *first_line,
                        )
                    }
                    terms::Fault::ReachesNothing => msg::replaced_reaches_nothing(&term, line, raw),
                }));
            }
        }
    }
    out
}

/// The words of `dep`'s recorded pairs its text holds now, for the
/// definition of a term; `None` for any other dependent, whose text and
/// `terms:` line change together. A definition's `terms:` line is the one
/// its last approve wrote, so a word on it may have left the definition
/// since. Read as `resolve` reads a text, longest phrase first: a recorded
/// "terms" is not held by a definition that now says "terms file".
fn words_held(
    terms_list: &[terms::Term],
    dep: &state::DependentEntry,
) -> Option<std::collections::HashSet<String>> {
    let state::DependentSource::Term(entry) = &dep.source else {
        return None;
    };
    let term = terms_list.iter().find(|t| t.id == entry.id)?;
    let mut phrases = terms::phrases_of(terms_list);
    phrases.extend(dep.pairs.iter().cloned());
    Some(
        terms::spans(&term.definition, &phrases)
            .into_iter()
            .map(|s| s.phrase)
            .collect(),
    )
}

/// The banned phrases `adrdom/terms.md` holds, each by the line the file as
/// written holds it on: what `approve` refuses the terms file on, and what
/// `check` reads to know whether `approve` would take it (`check_banned`
/// names the hit itself, as it does in every tracked file).
pub fn terms_banned_hits(
    root: &Path,
    tf: &terms::TermsFile,
    source: &repo::Source,
) -> Vec<Finding> {
    let banned_entries = crate::banned::read_entries_via(root, source);
    if banned_entries.is_empty() {
        return Vec::new();
    }
    // The file as written, not the minted copy: an entry minted an id gains
    // a line, and a hit names the line the file holds.
    let text = source
        .read(root, crate::repo::TERMS_PATH)
        .unwrap_or_else(|| tf.lines.join("\n"));
    crate::banned::Scan::of(banned_entries)
        .hits(&text, &tf.terms)
        .map(|hit| {
            terms_finding(msg::terms_banned_phrase(
                hit.line,
                &msg::term_suffix(hit.term.as_deref()),
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // adr: b0e865b4-9204-4c55-9f5b-dcb755b3a03b
    //
    // The pairs a definition's `terms:` line recorded, against the words the
    // definition holds now: a word it no longer holds, and one that stands
    // in it only inside a longer phrase of another term, are not held.
    #[test]
    fn a_definition_holds_the_recorded_words_it_would_pair_now() {
        let text = "# Terms\n\n## terms file\nid: a\ndefinition: One file.\naliases: \n\n## note\nid: b\nterms: list=c, terms=c, verdict=d\ndefinition: A list beside the terms file.\naliases: notes\n";
        let lines: Vec<String> = text.lines().map(str::to_string).collect();
        let tf = terms::parse(&lines);
        let note = &tf.terms[1];
        let dep = |source| state::DependentEntry {
            source,
            pairs: ["list", "terms", "verdict"]
                .iter()
                .map(|w| (w.to_string(), "c".to_string()))
                .collect(),
            from_word: true,
        };
        let entry = Entry::of_term(note);
        let held =
            words_held(&tf.terms, &dep(state::DependentSource::Term(entry.clone()))).unwrap();
        assert!(held.contains("list"));
        assert!(!held.contains("terms"));
        assert!(!held.contains("verdict"));
        // Any other dependent is judged on every pair it recorded.
        assert!(words_held(&tf.terms, &dep(state::DependentSource::Decision(entry))).is_none());
    }
}
