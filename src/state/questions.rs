//! What the ledger says about a question: current, frozen, dead, open again, the tier and cap walks, and what
//! holds an answer back.
use crate::ledger::Ledger;
use crate::record::{self, RecordFile, Section};
use std::path::Path;

/// True when `id`'s latest state row in the ledger is `answered`
/// (current). `superseded`/`withdrawn`/`asked`/never-asked are all false.
pub fn is_current(led: &Ledger, id: &str) -> bool {
    matches!(led.latest_state(id), Some(row) if row.event == "answered")
}

/// True when `sec`'s latest ledger state is `answered`, `refused`, or
/// `superseded`: its decision is closed, one way or another, so its text --
/// heading included -- is never edited again (per "Does a decision change
/// after it is answered?" and "Does the tool stop loaded phrases in a
/// question?"), but for the depends line of an answered or refused one,
/// which an approval changes (per "What does an answer leave free to change
/// in a question?", `depends_line_changed`). A
/// section with no id yet, or none of those three states, is unfrozen.
/// The one shared "is this section frozen" test `approve` and `check` both
/// use.
pub fn is_frozen(led: &Ledger, sec: &Section) -> bool {
    use crate::status::QuestionStatus;
    matches!(
        crate::status::question_status(led, sec),
        QuestionStatus::Answered | QuestionStatus::Refused | QuestionStatus::Superseded
    )
}

/// True when `sec`'s latest ledger state is `refused`, `superseded`, or
/// `withdrawn`: the question is closed and out of play -- a refused
/// question is done, a superseded decision has been replaced, a withdrawn
/// question no longer stands in the file -- so it is no member the cap counts
/// (per "What bounds the questions standing on one question?").
/// `answered` is still live for this purpose (only
/// `is_frozen`'s edit-lock treats it as closed); a section with no id yet
/// is live. A `dropped` question is out of play too
/// (`QuestionStatus::is_dead`).
pub fn is_dead(led: &Ledger, sec: &Section) -> bool {
    crate::status::question_status(led, sec).is_dead()
}

/// True when `sec` is named on the supersedes line of a question not
/// answered yet (`depends::replaced_ids`): it is left out of the cap's count
/// (per "Does the cap count a decision an open question supersedes?"), so
/// the cap holds by what stands once that question is answered.
fn is_replaced(sec: &Section, replaced: &std::collections::HashSet<String>) -> bool {
    sec.id.as_ref().is_some_and(|id| replaced.contains(id))
}

/// True when the latest ledger state of `id` is `asked` and that row holds
/// `cur_hash`, the hash of the section's text now: the text stands as it was
/// asked. `answer` takes a question only then, `show` prints its version
/// only then, and `next` names the owner's answer only then; an edited
/// question is the agent's to ask again (per "Does an answer carry the
/// version of the question the owner read?").
pub fn asked_text_stands(led: &Ledger, id: &str, cur_hash: &str) -> bool {
    matches!(led.latest_state(id), Some(row) if row.event == "asked" && row.hash == cur_hash)
}

/// True when the latest ledger state of `id` is `asked` although an earlier
/// row answered or refused it: the question was asked again (per "Does
/// check fail a question answered with two different options?") and waits
/// for the owner.
pub fn is_open_again(led: &Ledger, id: &str) -> bool {
    matches!(led.latest_state(id), Some(row) if row.event == "asked")
        && led
            .rows
            .iter()
            .any(|r| r.id == id && matches!(r.event.as_str(), "answered" | "refused"))
}

/// The groups the stand cap counts (per "What bounds the questions standing
/// on one question?"): `groups[0]` the live questions standing on terms
/// alone, `groups[p + 1]` those standing on section `p`, a question naming
/// two in-file questions in the group of each. Only live questions count: a
/// refused, superseded or withdrawn one does not, nor a decision an open
/// question supersedes (`replaced`; per "Does the cap count a decision an
/// open question supersedes?"), nor a section the tool wrote. What a
/// question stands on is its depends line, whatever state the question it
/// names is in. `carried` holds `(q, c)`: the decision `c` a `supersedes:`
/// line of `q` keeps current under an answer set, which will stand on `q`;
/// it counts in the group of `q` as well. The one count the cap refusal and
/// the carry read.
pub fn stand_groups(
    led: &Ledger,
    rf: &RecordFile,
    replaced: &std::collections::HashSet<String>,
    carried: &[(usize, usize)],
) -> Vec<Vec<usize>> {
    let live: Vec<bool> = rf
        .sections
        .iter()
        .map(|sec| {
            !is_dead(led, sec)
                && !is_replaced(sec, replaced)
                && crate::status::written_by_tool(led, rf, sec).is_none()
        })
        .collect();
    let parents = crate::record::in_file_parents(rf);
    let n = rf.sections.len();
    let mut groups: Vec<Vec<usize>> = vec![Vec::new(); n + 1];
    for c in (0..n).filter(|&c| live[c]) {
        if parents[c].is_empty() {
            groups[0].push(c);
        } else {
            for &p in &parents[c] {
                groups[p + 1].push(c);
            }
        }
    }
    // A carried decision is named on the `supersedes:` line that carries it,
    // so `replaced` holds it; it stays current and stands on `q`.
    for &(q, c) in carried {
        let sec = &rf.sections[c];
        let stays = !is_dead(led, sec) && crate::status::written_by_tool(led, rf, sec).is_none();
        if stays && !groups[q + 1].contains(&c) {
            groups[q + 1].push(c);
        }
    }
    groups
}

/// The first group of live questions over the cap that an agent wrote into
/// (per "What bounds the questions standing on one question?" and "What does
/// a bound on a count judge in the record?", 45dde93e A), `None` when none
/// is. The groups are `stand_groups`. A group is judged when one of its
/// members was written by an agent since its last approval
/// (`depends_line_judged`: a question open to ask, one whose depends line
/// changed, one moved here, or a carried decision); a group none of whose
/// members an agent wrote is left alone, however many stand in it. The
/// refusal names the group's parent heading (`None` for terms alone), the
/// headings of the written members in file order, and the count of the others,
/// which hold their place. Read by `approve` and `check` through
/// `record_refusals`.
pub fn over_cap_headings(
    root: &Path,
    led: &Ledger,
    rf: &RecordFile,
    replaced: &std::collections::HashSet<String>,
    carried: &[(usize, usize)],
) -> Option<(Option<String>, Vec<String>, usize)> {
    // Depends lines that do not resolve are a derive error, reported on its
    // own; the groups are read only off lines that resolve.
    rf.tiers.as_ref()?;
    let written = |c: &usize| {
        carried.iter().any(|&(_, k)| k == *c)
            || depends_line_judged(root, led, rf, &rf.sections[*c])
    };
    let (g, kids) = stand_groups(led, rf, replaced, carried)
        .into_iter()
        .enumerate()
        .find(|(_, kids)| kids.len() > crate::record::STAND_CAP && kids.iter().any(written))?;
    let (written, others): (Vec<usize>, Vec<usize>) = kids.into_iter().partition(written);
    Some((
        g.checked_sub(1)
            .map(|p| rf.sections[p].heading_text.clone()),
        written
            .into_iter()
            .map(|c| rf.sections[c].heading_text.clone())
            .collect(),
        others.len(),
    ))
}

/// True when `sec` has no letter answer yet: no `**Answer:** <letter>`
/// line at all (per "Does a topic file close?" and "Does the owner answer
/// a question with a refusal?") -- a skeleton with nothing written, an
/// unasked or asked-but-open question, and a refused question (whose
/// `**Answer:** refused` line never parses as a letter) are all
/// unresolved; only a genuine letter answer, or a superseded section's old
/// letter still sitting in the file, resolves it. Read straight off the
/// file text, no ledger needed: the one "is this section unresolved" test
/// the tier rule reads.
pub fn tier_unresolved(sec: &Section) -> bool {
    sec.answer_letter().is_none()
}

/// The section beside section `i` in its tier that is not answered: the
/// first one still waiting for an answer, else the first refused one (a
/// refused question counts as not answered until a plan change). What
/// "Does the agent build on a decision before its tier is fully answered?"
/// waits on; `None` when the tier is fully answered or has no derived tier.
pub fn unresolved_sibling(rf: &RecordFile, i: usize) -> Option<&Section> {
    let tiers = rf.tiers.as_ref()?;
    let find = |refused: bool| {
        rf.sections
            .iter()
            .enumerate()
            .find(|(j, s)| {
                *j != i && tiers[*j] == tiers[i] && tier_unresolved(s) && s.is_refused() == refused
            })
            .map(|(_, s)| s)
    };
    find(false).or_else(|| find(true))
}

/// What holds question `i` of a file back from `answer` (per "Does answer take a question standing
/// on a question that has no decision?" and "Does a refused question hold the tiers above it?"):
/// the questions of the same file it names on its depends line that have no letter answer, split
/// into those still waiting for one (`unanswered`) and refused ones (`refused_target`), and the
/// refused questions of a lower tier it does not stand on (`refused_tier`). Read off the file text
/// alone, like `tier_unresolved`. An unanswered question that is not a target holds nothing back. A
/// question open to ask names no decision of another file, and an old entry that does, on a closed
/// question, never waits.
#[derive(Debug, Default, PartialEq)]
pub struct AnswerWaits {
    pub unanswered: Vec<usize>,
    pub refused_target: Vec<usize>,
    pub refused_tier: Vec<usize>,
}

impl AnswerWaits {
    pub fn is_empty(&self) -> bool {
        self.unanswered.is_empty() && self.refused_target.is_empty() && self.refused_tier.is_empty()
    }
}

/// The one test `answer`, `next` and the page read to tell whether `answer`
/// takes question `i` now: it is empty exactly when it does.
pub fn answer_waits(rf: &RecordFile, i: usize) -> AnswerWaits {
    let mut w = AnswerWaits::default();
    for d in &rf.sections[i].depends {
        let Some(t) = rf.dep_target(d) else { continue };
        if t == i || !tier_unresolved(&rf.sections[t]) {
            continue;
        }
        let list = if rf.sections[t].is_refused() {
            &mut w.refused_target
        } else {
            &mut w.unanswered
        };
        if !list.contains(&t) {
            list.push(t);
        }
    }
    if let Some(mine) = rf.tier_of(i) {
        for (j, s) in rf.sections.iter().enumerate() {
            if s.is_refused()
                && rf.tier_of(j).is_some_and(|t| t < mine)
                && !w.refused_target.contains(&j)
            {
                w.refused_tier.push(j);
            }
        }
    }
    w
}

/// The events whose rows hold the text of a closed question: its answer or
/// refusal, and each depends line it had since (per "What does the ledger
/// hold of the depends lines of an answered question?").
const CLOSED_TEXT_EVENTS: [&str; 3] = ["answered", "refused", "depends"];

/// The in-force hash of the closed question `id` (per "What does an answer
/// leave free to change in a question?" and "What does change the depends
/// line of an answered question?"): the hash of its latest `answered`,
/// `refused` or `depends` row. The rows are in time order, so a question
/// asked again and answered since is held to its new answer.
pub fn in_force_hash<'a>(led: &'a Ledger, id: &str) -> Option<&'a str> {
    led.rows
        .iter()
        .rfind(|r| r.id == id && CLOSED_TEXT_EVENTS.contains(&r.event.as_str()))
        .map(|r| r.hash.as_str())
}

/// True when `sec` is a closed (answered or refused) section that stands in
/// `rf` although its latest per-question `approved` row names another topic
/// file: it moved here by a plan change (per "What does leave a topic file by
/// a plan change?", 6a85588b A), and the approval of `rf` takes it. Keeps its
/// identifier, text and tests (per "Does a question keep its identifier when
/// its heading is reworded?").
pub fn moved(led: &Ledger, rf: &RecordFile, sec: &Section) -> bool {
    let Some(id) = sec.id.as_deref() else {
        return false;
    };
    matches!(led.latest_state(id), Some(r) if r.event == "answered" || r.event == "refused")
        && led
            .latest_for_id("approved", id)
            .is_some_and(|r| r.detail != rf.rel)
}

/// True when the closed section `sec` of `rf` differs from HEAD's copy of
/// it in its depends line alone, and HEAD's copy is a text the ledger holds
/// for it (the hash of an `answered`, `refused` or `depends` row of its
/// id): the change an approval of its topic file takes (per "What does an
/// answer leave free to change in a question?" and "What does change the
/// depends line of an answered question?"). Any text the ledger held, not
/// only the latest, so two approvals with no commit between them both
/// take their change. HEAD's copy is read in the file the section's latest
/// per-question `approved` row names, the file it moved from (`moved`), else
/// in `rf`'s own. `false` when HEAD holds no copy of the section.
pub fn only_depends_line_changed(
    root: &Path,
    led: &Ledger,
    rf: &RecordFile,
    sec: &Section,
) -> bool {
    let Some(id) = sec.id.as_deref() else {
        return false;
    };
    let approved_in = led.latest_for_id("approved", id).map(|r| r.detail.as_str());
    let Some((head, old)) = approved_in
        .into_iter()
        .chain([rf.rel.as_str()])
        .filter_map(|rel| crate::approval::head_topic(root, rel))
        .find_map(|head| {
            let old = head
                .sections
                .iter()
                .find(|s| s.id.as_deref() == Some(id))?
                .clone();
            Some((head, old))
        })
    else {
        return false;
    };
    let old = &old;
    let old_hash = record::section_hash(&head.lines, old);
    let held = led.rows.iter().any(|r| {
        r.id == id && CLOSED_TEXT_EVENTS.contains(&r.event.as_str()) && r.hash == old_hash
    });
    held && record::lines_but_depends(&head.lines, old) == record::lines_but_depends(&rf.lines, sec)
}

/// What comparing a closed (answered or refused) section's current text
/// against the ledger rows that back it finds (per "Does check fail an
/// answered question whose text changed?", "Does the owner answer a
/// question with a refusal?" and "What does change the depends line of an
/// answered question?"). `check`'s per-section answered/refused comparison
/// and `approve`'s "edited after it closed" gate share this instead of each
/// keeping its own copy.
#[derive(Debug, PartialEq, Eq)]
pub enum ClosedMatch {
    /// No `**Answer:**` line at all, or one with nothing behind it in the
    /// ledger, ever, at this event.
    NotClosed,
    /// The text is the in-force text (`in_force_hash`).
    Current,
    /// The question is answered or refused, and its depends line alone
    /// changed since a text the ledger holds (`only_depends_line_changed`):
    /// the change waits for an approval of its topic file.
    DependsLineChanged,
    /// The section was genuinely closed at some point (a real row for this
    /// id at this event), but its text is not the in-force text and moved
    /// in more than its depends line, or its letter is none the ledger holds.
    Edited,
}

/// `sec`'s `ClosedMatch`, from `id`'s ledger rows and `cur_hash` (the
/// caller's already-computed `record::section_hash(&rf.lines, sec)`). The
/// answer line names the ruling in force, the latest `answered` or
/// `refused` row of its id (its letter, for an answer); its text is held to the in-force hash (`in_force_hash`). HEAD's copy of
/// the file under `root` is read only when the text is not the in-force
/// one.
pub fn closed_match(
    root: &Path,
    led: &Ledger,
    rf: &RecordFile,
    cur_hash: &str,
    sec: &Section,
    id: &str,
) -> ClosedMatch {
    let event = if sec.is_refused() {
        "refused"
    } else if sec.answer_line.is_some() {
        "answered"
    } else {
        return ClosedMatch::NotClosed;
    };
    if !led.rows.iter().any(|r| r.event == event && r.id == id) {
        return ClosedMatch::NotClosed;
    }
    // The ruling in force is the latest `answered` or `refused` row of the
    // id: the file's answer line names that ruling, or the text it closed is
    // not the one in force.
    let ruling = led
        .rows
        .iter()
        .rfind(|r| r.id == id && (r.event == "answered" || r.event == "refused"));
    let ruled = ruling.is_some_and(|r| {
        r.event == event
            && (sec.is_refused()
                || sec
                    .answer_letter()
                    .is_some_and(|l| r.detail == l.to_string()))
    });
    if !ruled {
        return ClosedMatch::Edited;
    }
    if in_force_hash(led, id) == Some(cur_hash) {
        return ClosedMatch::Current;
    }
    let closed = matches!(
        crate::status::question_status(led, sec),
        crate::status::QuestionStatus::Answered | crate::status::QuestionStatus::Refused
    );
    if closed && only_depends_line_changed(root, led, rf, sec) {
        ClosedMatch::DependsLineChanged
    } else {
        ClosedMatch::Edited
    }
}

/// True when an agent wrote `sec`'s place or text since its last approval (per
/// "What does a bound on a count judge in the record?", 45dde93e A): the one
/// predicate the stand cap, the depends line cap and every rule on a depends
/// line read. Its depends line is judged as a line that can still change
/// is: the question is open to ask (`status::open_to_ask_text`), or it is
/// answered or refused and its depends line alone changed
/// (`depends_line_changed`, per "What does change the depends line of an
/// answered question?"), or it moved here from another topic file (`moved`):
/// an agent wrote its place (per "What does a bound on a count judge in the
/// record?"), so its line is judged in its new file, which names questions of
/// that file or terms (per "What does a depends entry name?"). The one test
/// every rule on a depends line reads.
pub fn depends_line_judged(root: &Path, led: &Ledger, rf: &RecordFile, sec: &Section) -> bool {
    crate::status::open_to_ask_text(led, rf, sec)
        || depends_line_changed(root, led, rf, sec)
        || moved(led, rf, sec)
}

/// True when `sec` of `rf` is answered or refused and its depends line
/// alone changed since a text the ledger holds (`ClosedMatch::DependsLineChanged`):
/// its line is judged as an open question's line is, and the change waits
/// for an approval of its topic file (per "What does change the depends
/// line of an answered question?").
pub fn depends_line_changed(root: &Path, led: &Ledger, rf: &RecordFile, sec: &Section) -> bool {
    let Some(id) = sec.id.as_deref() else {
        return false;
    };
    sec.answer_line.is_some()
        && !is_open_again(led, id)
        && closed_match(
            root,
            led,
            rf,
            &record::section_hash(&rf.lines, sec),
            sec,
            id,
        ) == ClosedMatch::DependsLineChanged
}

/// The text a section's `terms:` line is (re)computed from, and what the
/// banned-word scan reads (per "What does a reference in a topic file carry?"): the section's
/// hashed range (heading through the hash end, see `record::hash_range`) with the `terms:` line
/// itself left out (so re-resolving never matches against a term's own previous resolution rather
/// than the prose that produced it), and with `id:`, `depends:`, `supersedes:`, `blame:` and
/// `unrelated:` (of an earlier form) lines left out too, since those hold ids and references, not
/// prose, once a plan is
/// approved.
pub fn section_text_excluding_terms_line(lines: &[String], sec: &Section) -> String {
    let (s, e) = record::hash_range(lines, sec);
    lines[s..e]
        .iter()
        .enumerate()
        .filter(|&(j, l)| {
            let idx = s + j;
            if Some(idx) == sec.terms_line {
                return false;
            }
            !crate::tells::starts_with_any(
                l,
                &[
                    crate::tells::ID_PREFIX,
                    crate::tells::DEPENDS_PREFIX,
                    crate::tells::SUPERSEDES_PREFIX,
                    crate::tells::UNRELATED_PREFIX,
                    crate::tells::BLAME_PREFIX,
                ],
            )
        })
        .map(|(_, l)| l.as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    // adr: cd83e277-ebf0-4458-a77a-c526ab4cfeca
    //
    // The answer line names the ruling in force: a letter an earlier answer
    // held does not stand once a later answer of the same text ruled
    // otherwise.
    #[test]
    fn an_answer_line_naming_an_earlier_ruling_is_edited() {
        let content = "# T\n\n### Does the widget hold?\ndepends: widget\nid: 11111111-1111-4111-8111-111111111111\n\nProblem: p.\n\nStandard: s.\n\n- A) Yes.\n  Why: w.\n  Costs: c.\n- B) No.\n  Why: w.\n  Costs: c.\n\n**Answer:** A\n";
        let rf = record::build(
            PathBuf::from("t.md"),
            "t.md".to_string(),
            record::split_lines(content),
        );
        let sec = &rf.sections[0];
        let id = sec.id.clone().unwrap();
        let cur = record::section_hash(&rf.lines, sec);
        let row = |t: &str, event: &str, hash: &str, detail: &str| {
            format!(
                "2026-01-01T00:00:0{}Z\t{}\t{}\t{}\t{}\t0.0.0\n",
                t, event, id, hash, detail
            )
        };
        let root = std::env::temp_dir();
        let answered_a_then_b = crate::ledger::parse(&format!(
            "{}{}{}",
            row("1", "answered", "old", "A"),
            row("2", "asked", &cur, "Does the widget hold?"),
            row("3", "answered", &cur, "B"),
        ));
        assert_eq!(
            closed_match(&root, &answered_a_then_b, &rf, &cur, sec, &id),
            ClosedMatch::Edited
        );
        let answered_a = crate::ledger::parse(&format!(
            "{}{}",
            row("2", "asked", &cur, "Does the widget hold?"),
            row("3", "answered", &cur, "A"),
        ));
        assert_eq!(
            closed_match(&root, &answered_a, &rf, &cur, sec, &id),
            ClosedMatch::Current
        );
    }

    // adr: 69708a07-469c-406b-9e25-63da1605b432
    //
    // The text a question is paired to terms from, and the banned-word scan
    // reads, holds the question's words: the reference lines (a blame file's
    // name among them) and the `terms:` line are left out.
    #[test]
    fn the_text_read_for_terms_leaves_out_every_reference_line() {
        let content = "# T\n\n### Does the widget hold?\ndepends: widget\nunrelated: a, b\nblame: widgetnotes 1-2\nid: 11111111-1111-4111-8111-111111111111\nterms: widget=22222222-2222-4222-8222-222222222222\n\nProblem: p.\n\nStandard: s.\n\n- A) Yes.\n  Why: w.\n  Costs: c.\n- B) No.\n  Why: w.\n  Costs: c.\n";
        let rf = record::build(
            PathBuf::from("t.md"),
            "t.md".to_string(),
            record::split_lines(content),
        );
        let text = section_text_excluding_terms_line(&rf.lines, &rf.sections[0]);
        assert!(
            text.starts_with("### Does the widget hold?\n\nProblem: p."),
            "{}",
            text
        );
        for left_out in [
            "depends:",
            "unrelated:",
            "blame:",
            "widgetnotes",
            "id:",
            "terms:",
        ] {
            assert!(!text.contains(left_out), "{} in {}", left_out, text);
        }
    }
}
