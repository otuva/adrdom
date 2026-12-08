//! The rules on the depends and supersedes lines of a question.
use super::*;
use crate::depends::{self, DepTarget};
use crate::entry::{Book, Entry};
use crate::ledger::Ledger;
use crate::msg;
use crate::record::{self, RecordFile};
use crate::state;
use crate::terms;
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// The shapes of a `depends:` entry `approve` has stopped, for every
/// question of `rf` not yet asked and with a body, and every answered or
/// refused question whose depends line alone changed
/// (`state::depends_line_changed`, per "What does change the depends line of
/// an answered question?"; `root` is the repository whose HEAD holds the line
/// it changed from): a set on an entry that names a term, an entry on a
/// question of `rf` with no answer that carries no set, and a set on an
/// answered question that `approve` did not freeze (per "Does a depends entry
/// on a question in its file carry an answer set?"); and a changed line that
/// puts its closed question on a question of `rf` with no decision (per
/// "Does answer take a question standing on a question that has no
/// decision?"). The one function `check`, `approve` and `plan` read, found
/// before approval in text that can still change.
pub fn depends_shape_refusals(
    root: &Path,
    rf: &RecordFile,
    terms_list: &[terms::Term],
    phrase_lookup: &HashMap<String, String>,
    book: &Book,
    led: &Ledger,
) -> Vec<msg::Said> {
    let mut out = Vec::new();
    for sec in &rf.sections {
        let judged = state::depends_line_judged(root, led, rf, sec);
        if !judged || sec.is_skeleton {
            continue;
        }
        let changed = state::depends_line_changed(root, led, rf, sec);
        // Two entries that name one thing (a term and its alias, a name and
        // its id) would be written as one id twice by approve, a line parse
        // refuses: the second is a finding here, before approval.
        let mut seen: Vec<String> = Vec::new();
        for d in &sec.depends {
            let Ok(Some(target)) =
                depends::resolve_dep(d, sec, rf, terms_list, phrase_lookup, led, judged)
            else {
                continue;
            };
            let key = match &target {
                DepTarget::Heading(idx) => rf.sections[*idx]
                    .id
                    .clone()
                    .unwrap_or_else(|| format!("heading {}", idx)),
                DepTarget::Term(id) | DepTarget::Decision(id) | DepTarget::Struck(id) => id.clone(),
            };
            if seen.contains(&key) {
                let written = match d {
                    record::Dep::Id { id, .. } => id.as_str(),
                    record::Dep::Text { text, .. } => text.as_str(),
                };
                out.push(msg::depends_names_twice(
                    &Entry::of_section(led, rf, sec),
                    written,
                ));
                continue;
            }
            seen.push(key);
            let target_section = match &target {
                DepTarget::Heading(idx) => Some(&rf.sections[*idx]),
                DepTarget::Decision(_) | DepTarget::Term(_) | DepTarget::Struck(_) => None,
            };
            // An answer set names the letters of another question: a term has
            // no options (per "Does a depends entry on a question in its file
            // carry an answer set?").
            if matches!(target, DepTarget::Term(_)) && d.set().is_some() {
                out.push(msg::set_on_term(&Entry::of_section(led, rf, sec)));
                continue;
            }
            // A question struck from the file is answered and was a question of
            // the file: its entry is judged as before the strike (per "What
            // strikes the section of a superseded question from its topic
            // file?"): a set stays only when frozen at ask.
            if let (DepTarget::Struck(tid), Some(set)) = (&target, d.set()) {
                if !sec
                    .id
                    .as_deref()
                    .is_some_and(|sid| set_frozen_ids(led, sid, tid, set))
                {
                    out.push(msg::set_on_answered_question(
                        &Entry::of_section(led, rf, sec),
                        &book.entry(tid),
                    ));
                }
                continue;
            }
            let Some(ts) = target_section else { continue };
            // A closed question stands only on decisions: an answered one,
            // never a question open, asked or refused.
            if changed && ts.answer_letter().is_none() {
                out.push(msg::closed_on_undecided_question(
                    &Entry::of_section(led, rf, sec),
                    &Entry::of_section(led, rf, ts),
                ));
                continue;
            }
            match d.set() {
                None if ts.answer_letter().is_none() => out.push(msg::missing_answer_set(
                    &Entry::of_section(led, rf, sec),
                    &Entry::of_section(led, rf, ts),
                )),
                // A set approved before its target was answered stays (per
                // "Does a depends entry on a question in its file carry an
                // answer set?"): a set with no `assumes` row of the target
                // for this entry, written when the target was asked, is
                // refused.
                Some(_) if ts.answer_letter().is_some() && !set_frozen_at_ask(led, sec, d, ts) => {
                    out.push(msg::set_on_answered_question(
                        &Entry::of_section(led, rf, sec),
                        &Entry::of_section(led, rf, ts),
                    ))
                }
                _ => {}
            }
        }
    }
    out
}

/// Every refusal the `supersedes:` lines of `rf` earn, the one place for the
/// supersede rules, read by `record_refusals` (so `approve`, `check` and
/// `show`), by `approve` for one candidate (`only`) and by `answer` for its own
/// question. Category `plan`. Judged: each live section with a `supersedes:`
/// line that is not frozen (an answered, refused or superseded section is
/// history); an asked section whose text still stands is judged too, since
/// `approve` froze its line and `answer` reads it. `only` narrows the judged
/// sections to that index. The rules, in this order: every entry names a
/// current decision (an asked section also accepts a target superseded after
/// the section's latest `asked` row, a sibling replacer of the same decision
/// answered first; compared by ledger position, never by time); the line
/// leaves out no decision standing on a target; the section does not stand on
/// a target; no other live, unanswered section of the file stands on a target.
pub fn supersedes_refusals(
    rf: &RecordFile,
    cross_file_headings: &HashMap<String, Vec<(String, String)>>,
    all: &[RecordFile],
    book: &Book,
    led: &Ledger,
    only: Option<usize>,
) -> Vec<Finding> {
    let question = |i: usize| Entry::of_section(led, rf, &rf.sections[i]);
    let refuse = |index: usize, said: msg::Said| Finding::said(Class::Plan, said).in_section(index);
    let mut out: Vec<Finding> = Vec::new();
    // (section index, asked, target ids) of each judged section.
    let mut judged: Vec<(usize, bool, Vec<String>)> = Vec::new();
    // The decisions each judged section carries under an answer set.
    let mut carried: Vec<(usize, Vec<(String, record::AnswerSet)>)> = Vec::new();
    for (i, sec) in rf.sections.iter().enumerate() {
        if sec.supersedes.is_empty()
            || only.is_some_and(|o| o != i)
            || state::is_frozen(led, sec)
            || state::is_dead(led, sec)
            || crate::status::written_by_tool(led, rf, sec).is_some()
        {
            continue;
        }
        let asked = crate::view::asked_text_stands(led, rf, sec);
        let mut ids = Vec::new();
        for entry in &depends::supersedes_entries(&sec.supersedes, cross_file_headings, led) {
            let old = record::supersedes_name(entry);
            match depends::resolve_supersedes(old, cross_file_headings, led) {
                // One decision named twice (by heading and by identifier, or
                // twice alike): found before approval, never written twice.
                Ok(id) if ids.contains(&id) => {
                    out.push(refuse(i, msg::supersedes_names_twice(&question(i), old)));
                }
                Ok(id) => ids.push(id),
                Err(depends::SupersedesError::Ambiguous(files)) => {
                    out.push(refuse(
                        i,
                        msg::ask_supersedes_ambiguous(&question(i), old, &files),
                    ));
                }
                Err(depends::SupersedesError::NotCurrent) => {
                    let split_sibling = asked
                        && sec.id.as_deref().is_some_and(|id| {
                            matches!(led.latest_state(old), Some(r) if r.event == "superseded")
                                && matches!(
                                    (led.latest_asked_pos(id), led.latest_superseded_pos(old)),
                                    (Some(a), Some(s)) if s > a
                                )
                        });
                    if split_sibling {
                        ids.push(old.trim().to_string());
                    } else {
                        out.push(refuse(
                            i,
                            msg::ask_supersedes_not_current(
                                &question(i),
                                old,
                                book.of_id(old)
                                    .or_else(|| heading_entry(all, led, old))
                                    .as_ref(),
                            ),
                        ));
                    }
                }
            }
        }
        judged.push((i, asked, ids));
        carried.push((
            i,
            depends::supersedes_carries(&sec.supersedes, cross_file_headings, led),
        ));
    }

    // Only sections of this file: an open question of another file that
    // stands on a replaced decision is left to check's not-current refusal.
    let stands_on = |d: &record::Dep, target: &str| -> bool {
        depends::entry_names_target(d, rf, target, rf.place_of_id(target))
    };
    for ((i, asked, ids), (_, carries)) in judged.iter().zip(&carried) {
        let sec = &rf.sections[*i];
        let q_letters: Vec<char> = sec.options.iter().map(|o| o.letter).collect();
        let missing: Vec<Entry> = depends::left_out_of_supersedes(all, led, ids)
            .into_iter()
            .map(|(_, _, id)| book.entry(&id))
            .collect();
        if !missing.is_empty() {
            let moment = if *asked {
                msg::SupersedesMoment::Asked
            } else {
                msg::SupersedesMoment::Approve
            };
            out.push(refuse(
                *i,
                msg::supersedes_leaves_out(&question(*i), &missing, moment),
            ));
        }
        for target in ids {
            let target_entry = book.entry(target);
            if sec.depends.iter().any(|d| stands_on(d, target)) {
                out.push(refuse(
                    *i,
                    msg::stands_on_what_it_supersedes(&question(*i), &target_entry),
                ));
            }
            // A decision carried under a set holding every letter of the
            // question is current after any answer (76d61368 A): what stands
            // on it keeps its ground.
            let set = carries.iter().find(|(c, _)| c == target).map(|(_, s)| s);
            if set.is_some_and(|s| q_letters.iter().all(|l| s.holds(*l))) {
                continue;
            }
            // The move names what it reads (91c63162 A): the question to
            // stand on, under the letters the entry carries.
            for (j, other) in rf.sections.iter().enumerate() {
                let open = other
                    .id
                    .as_deref()
                    .is_none_or(|id| !state::is_current(led, id))
                    && !state::is_dead(led, other)
                    && crate::status::written_by_tool(led, rf, other).is_none();
                if j != *i && open && other.depends.iter().any(|d| stands_on(d, target)) {
                    out.push(refuse(
                        j,
                        msg::stands_on_what_the_plan_supersedes(
                            &question(j),
                            &target_entry,
                            &question(*i),
                            set.cloned(),
                        ),
                    ));
                }
            }
        }
    }
    for ((i, _, ids), (_, carries)) in judged.iter().zip(&carried) {
        out.extend(carry_refusals(rf, *i, ids, carries, book, led));
    }
    out
}

/// What the answer sets on the entries of one `supersedes:` line earn (per
/// "What does keep current a decision a supersedes line names for standing
/// on its target?", 76d61368 A: the entry is judged at the approval as the
/// depends entry it becomes): the decision carried stands on another entry of
/// the line, is a question of the file of the superseding question `q`
/// (9afe335c), holds letters of `q`'s options only, and has a depends line,
/// once its entries on what the line supersedes are one entry on `q`, of
/// `DEPENDS_LINE_CAP` questions at most (010901e0); the questions `q` bears
/// with the carried ones counted are held to `STAND_CAP` by `cap_finding`
/// (b30c29aa), the one count.
///
/// The entries the carry turns are those naming a decision the answer
/// supersedes (`depends::carried_line`), judged at the worst letter of the
/// set (`depends::carried_line_worst`).
fn carry_refusals(
    rf: &RecordFile,
    q: usize,
    ids: &[String],
    carries: &[(String, record::AnswerSet)],
    book: &Book,
    led: &Ledger,
) -> Vec<Finding> {
    let question = Entry::of_section(led, rf, &rf.sections[q]);
    let refuse = |said: msg::Said| Finding::said(Class::Plan, said).in_section(q);
    let mut out = Vec::new();
    for (cid, set) in carries {
        let carried = book.entry(cid);
        let Some(c) = rf
            .sections
            .iter()
            .position(|s| s.id.as_deref() == Some(cid))
        else {
            out.push(refuse(msg::carry_in_another_file(&question, &carried)));
            continue;
        };
        // What C's entries name: the decisions of the line, other than C
        // itself, and the questions of the file.
        let names =
            |d: &record::Dep, id: &str| depends::entry_names_target(d, rf, id, rf.place_of_id(id));
        let on_line = |d: &record::Dep| ids.iter().any(|t| t != cid && names(d, t));
        if !rf.sections[c].depends.iter().any(on_line) {
            out.push(refuse(msg::carry_stands_on_nothing_of_the_line(
                &question, &carried,
            )));
        }
        if let record::AnswerSet::Letters(letters) = set {
            let options = &rf.sections[q].options;
            for l in letters
                .iter()
                .filter(|l| !options.is_empty() && !options.iter().any(|o| o.letter == **l))
            {
                out.push(refuse(msg::carry_names_a_missing_option(
                    &question, &carried, *l,
                )));
            }
        }
        // The line once turned, at the worst letter of the set.
        let q_letters: Vec<char> = rf.sections[q].options.iter().map(|o| o.letter).collect();
        if let Some(slots) = depends::carried_line_worst(rf, c, ids, carries, set, &q_letters) {
            let width = depends::slots_width(rf, &slots);
            if width > record::DEPENDS_LINE_CAP {
                out.push(refuse(msg::carry_line_over_limit(
                    &question,
                    &carried,
                    width,
                    record::DEPENDS_LINE_CAP,
                )));
            }
        }
    }
    out
}

/// True when the set on `d` is the one `approve` froze on `target` for `sec`:
/// an `assumes` row of the target for this dependent carries the hash of
/// exactly this entry. A set written after the target was answered has no
/// such row, so it is a shape error.
pub(crate) fn set_frozen_at_ask(
    led: &Ledger,
    sec: &record::Section,
    d: &record::Dep,
    target: &record::Section,
) -> bool {
    let (Some(id), Some(tid), Some(set)) = (&sec.id, &target.id, d.set()) else {
        return false;
    };
    set_frozen_ids(led, id, tid, set)
}

fn set_frozen_ids(led: &Ledger, id: &str, tid: &str, set: &record::AnswerSet) -> bool {
    let hash = record::assumes_hash(id, set);
    led.assumes_for(tid)
        .iter()
        .any(|r| r.detail == id && r.hash == hash)
}

/// The rule on the tiers of `rf` (per "What are the tiers derived from?"):
/// the one finding its derive error earns. A heading-shaped entry that names
/// no heading of the file but a current decision of another topic file, on a
/// question whose depends line is judged (`state::depends_line_judged`),
/// earns the finding on what a depends entry names instead (per "What does a
/// depends entry name?"). About the questions the error names.
pub fn derive_finding(
    root: &Path,
    rel: &str,
    rf: &RecordFile,
    cross_file_headings: &HashMap<String, Vec<(String, String)>>,
    led: &Ledger,
) -> Option<Finding> {
    let err = rf.derive_error.as_ref()?;
    let other_file = match err {
        record::DeriveError::Dangling { section, entry } => Some(&rf.sections[*section])
            .filter(|s| state::depends_line_judged(root, led, rf, s))
            .filter(|_| names_decision_of_other_file(rel, entry, cross_file_headings))
            .map(|s| {
                Finding::said(
                    Class::Plan,
                    msg::dep_names_heading_of_other_file(
                        &Entry::of_section(led, rf, s),
                        entry.trim(),
                    ),
                )
            }),
        _ => None,
    };
    // The sections the error is about (`check` reads them to tell a
    // question that can still change from one that cannot): the one
    // holding the entry, the self-dependent one, or every one in the cycle.
    let at: Vec<usize> = match err {
        record::DeriveError::Dangling { section, .. } => vec![*section],
        record::DeriveError::SelfDep(h) => sections_headed(rf, &[h.as_str()]),
        record::DeriveError::Cycle(hs) => {
            sections_headed(rf, &hs.iter().map(String::as_str).collect::<Vec<_>>())
        }
    };
    let f =
        other_file.unwrap_or_else(|| Finding::said(Class::Plan, msg::derive_error(rf, led, err)));
    Some(f.in_sections(at))
}

/// The indexes of the sections of `rf` whose heading text is one of `named`.
fn sections_headed(rf: &RecordFile, named: &[&str]) -> Vec<usize> {
    rf.sections
        .iter()
        .enumerate()
        .filter(|(_, s)| named.contains(&s.heading_text.as_str()))
        .map(|(i, _)| i)
        .collect()
}

/// Whether `entry` is the heading of a current decision of a topic file other
/// than `rel` (`depends::cross_file_heading_index`).
fn names_decision_of_other_file(
    rel: &str,
    entry: &str,
    cross_file_headings: &HashMap<String, Vec<(String, String)>>,
) -> bool {
    cross_file_headings
        .get(entry.trim())
        .is_some_and(|at| at.iter().any(|(file, _)| file != rel))
}

/// The cap on a depends line (per "What bounds the questions a depends line
/// names?"): a question whose depends line is judged
/// (`state::depends_line_judged`) and names more than `DEPENDS_LINE_CAP`
/// questions of its file, once each, by heading or by identifier. A term does
/// not count.
pub fn depends_line_cap_findings(
    root: &Path,
    rel: &str,
    rf: &RecordFile,
    book: &Book,
    led: &Ledger,
) -> Vec<Finding> {
    let mut out = Vec::new();
    for (si, sec) in rf.sections.iter().enumerate() {
        if !state::depends_line_judged(root, led, rf, sec) {
            continue;
        }
        // A question struck from the file still counts as one it names.
        let mut targets: Vec<(String, Entry)> = Vec::new();
        for d in &sec.depends {
            let named = match (rf.dep_target(d), d) {
                (Some(idx), _) => Some((
                    format!("#{}", idx),
                    Entry::of_section(led, rf, &rf.sections[idx]),
                )),
                (None, record::Dep::Id { id, .. }) if state::is_struck_from(led, id, rel) => {
                    Some((id.clone(), book.entry(id)))
                }
                _ => None,
            };
            if let Some(n) = named {
                if !targets.iter().any(|t| t.0 == n.0) {
                    targets.push(n);
                }
            }
        }
        if targets.len() > record::DEPENDS_LINE_CAP {
            let names: Vec<Entry> = targets.into_iter().map(|t| t.1).collect();
            out.push(
                Finding::said(
                    Class::Plan,
                    msg::depends_line_over_limit(
                        &Entry::of_section(led, rf, sec),
                        &names,
                        record::DEPENDS_LINE_CAP,
                    ),
                )
                .in_section(si),
            );
        }
    }
    out
}

/// A depends line of one kind (per "What does a depends line hold?"): a
/// line judged by `state::depends_line_judged` names terms alone or questions
/// alone. One finding for a section that names both; an entry that resolves
/// to nothing has its own finding and counts for neither kind. Skeleton
/// sections are judged too.
pub fn depends_line_kind_findings(
    root: &Path,
    rf: &RecordFile,
    terms_list: &[terms::Term],
    phrase_lookup: &HashMap<String, String>,
    led: &Ledger,
) -> Vec<Finding> {
    let mut out = Vec::new();
    for (si, sec) in rf.sections.iter().enumerate() {
        let judged = state::depends_line_judged(root, led, rf, sec);
        if !judged {
            continue;
        }
        let (mut terms_named, mut questions_named) = (false, false);
        for d in &sec.depends {
            match depends::resolve_dep(d, sec, rf, terms_list, phrase_lookup, led, judged) {
                Ok(Some(DepTarget::Term(_))) => terms_named = true,
                Ok(Some(_)) => questions_named = true,
                _ => {}
            }
        }
        if terms_named && questions_named {
            out.push(
                Finding::said(
                    Class::Plan,
                    msg::depends_line_two_kinds(&Entry::of_section(led, rf, sec)),
                )
                .in_section(si),
            );
        }
    }
    out
}

/// The `(q, c)` pairs of the carries `rf` writes: each judged section `q`
/// with a `supersedes:` line (not frozen, not dead, not written by the tool)
/// and the decision `c` of `rf` its entries keep current under an answer set
/// and that comes to stand on `q` at some letter of the set.
fn carried_pairs(
    rf: &RecordFile,
    cross_file_headings: &HashMap<String, Vec<(String, String)>>,
    led: &Ledger,
) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for (q, sec) in rf.sections.iter().enumerate() {
        if sec.supersedes.is_empty()
            || state::is_frozen(led, sec)
            || state::is_dead(led, sec)
            || crate::status::written_by_tool(led, rf, sec).is_some()
        {
            continue;
        }
        let ids: Vec<String> =
            depends::supersedes_entries(&sec.supersedes, cross_file_headings, led)
                .iter()
                .filter_map(|e| depends::resolve_supersedes(e, cross_file_headings, led).ok())
                .collect();
        let carries = depends::supersedes_carries(&sec.supersedes, cross_file_headings, led);
        let q_letters: Vec<char> = sec.options.iter().map(|o| o.letter).collect();
        for (cid, set) in &carries {
            if let Some(c) = rf
                .sections
                .iter()
                .position(|s| s.id.as_deref() == Some(cid))
            {
                if depends::carried_line_worst(rf, c, &ids, &carries, set, &q_letters).is_some() {
                    out.push((q, c));
                }
            }
        }
    }
    out
}

/// The cap (per "What bounds the questions standing on one question?"): no
/// more than `STAND_CAP` live questions stand on one question, and no more
/// than `STAND_CAP` stand on terms alone. Only judged when tiers were derived
/// (a derive error is reported first); a refused, superseded or withdrawn
/// question does not count, nor a decision an open question supersedes
/// (`replaced`).
pub fn cap_finding(
    root: &Path,
    rel: &str,
    rf: &RecordFile,
    cross_file_headings: &HashMap<String, Vec<(String, String)>>,
    replaced: &HashSet<String>,
    led: &Ledger,
) -> Option<Finding> {
    let carried = carried_pairs(rf, cross_file_headings, led);
    let (parent, open, answered) = state::over_cap_headings(root, led, rf, replaced, &carried)?;
    Some(Finding::said(
        Class::Plan,
        msg::stand_cap_exceeded(
            rel,
            parent
                .as_deref()
                .map(|h| Entry::of_heading(led, rf, h))
                .as_ref(),
            &open
                .iter()
                .map(|h| Entry::of_heading(led, rf, h))
                .collect::<Vec<_>>(),
            answered,
            record::STAND_CAP,
        ),
    ))
}

/// The question of `all` that bears `heading`, in the one form: what a line
/// that names a question by its heading names.
fn heading_entry(all: &[RecordFile], led: &Ledger, heading: &str) -> Option<Entry> {
    all.iter().find_map(|rf| {
        rf.heading_section(heading)
            .map(|i| Entry::of_section(led, rf, &rf.sections[i]))
    })
}
