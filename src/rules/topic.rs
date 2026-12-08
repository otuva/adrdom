//! The rules on one topic file, section by section.
use super::*;
use crate::depends;
use crate::entry::Entry;
use crate::ledger::Ledger;
use crate::msg;
use crate::record::{self, RecordFile};
use crate::repo;
use crate::state;
use crate::status;
use crate::tells;
use crate::terms;
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// The finding for a closed (answered or refused) section whose text is not
/// the one its ruling closed (per "Does a decision change after it is
/// answered?"): `None` when it is (`Current`), or when its depends line alone
/// changed, which waits for an approval of its topic file. The one mapping
/// check and the commands that turn a closed section's line read.
pub fn closed_text_said(
    m: &state::ClosedMatch,
    sec: &record::Section,
    q: &Entry,
) -> Option<msg::Said> {
    match m {
        state::ClosedMatch::Current | state::ClosedMatch::DependsLineChanged => None,
        // A genuine row exists: the ruling is real and the question's text
        // moved since.
        state::ClosedMatch::Edited if sec.is_refused() => Some(msg::refused_text_changed(q)),
        state::ClosedMatch::Edited => Some(msg::answered_text_changed(q)),
        state::ClosedMatch::NotClosed if sec.is_refused() => Some(msg::refusal_without_row(q)),
        state::ClosedMatch::NotClosed => Some(msg::answer_without_row(q)),
    }
}

fn length_found(rel: &str, rf: &RecordFile, led: &Ledger) -> Vec<(usize, msg::Said)> {
    let mut out = Vec::new();
    for (i, sec) in rf.sections.iter().enumerate() {
        if !status::open_to_ask_text(led, rf, sec) {
            continue;
        }
        let (s, e) = record::hash_range(&rf.lines, sec);
        for (line, words, kind) in tells::length_tells(&rf.lines, s, e, &sec.heading_text) {
            out.push((
                i,
                msg::too_long(rel, line, &Entry::of_section(led, rf, sec), kind, words),
            ));
        }
    }
    out
}

/// `found` as findings of `class`, each about its question.
pub(super) fn in_sections(class: Class, found: Vec<(usize, msg::Said)>) -> Vec<Finding> {
    found
        .into_iter()
        .map(|(i, m)| Finding::said(class, m).in_section(i))
        .collect()
}

fn body_tell_found(rel: &str, rf: &RecordFile, led: &Ledger) -> Vec<(usize, msg::Said)> {
    let mut out = Vec::new();
    for (i, sec) in rf.sections.iter().enumerate() {
        if !status::open_to_ask_text(led, rf, sec) {
            continue;
        }
        let (s, e) = record::hash_range(&rf.lines, sec);
        for (line, phrase, what) in tells::prose_tells_in(&rf.lines, s + 1, e) {
            out.push((
                i,
                msg::tell(
                    rel,
                    line,
                    Some(&Entry::of_section(led, rf, sec)),
                    &phrase,
                    what,
                ),
            ));
        }
    }
    out
}

fn no_term_found(
    rf: &RecordFile,
    terms_list: &[terms::Term],
    led: &Ledger,
) -> Vec<(usize, msg::Said)> {
    let mut out = Vec::new();
    for (i, sec) in rf.sections.iter().enumerate() {
        if !status::open_to_ask(led, rf, sec) {
            continue;
        }
        let text = state::section_text_excluding_terms_line(&rf.lines, sec);
        if terms::resolve(&text, terms_list).is_empty() {
            out.push((
                i,
                msg::pairs_no_term(&crate::entry::Entry::of_section(led, rf, sec)),
            ));
        }
    }
    out
}

/// A pair is judged when the dependent's depends line is judged
/// (`state::depends_line_judged`), or when its target has no letter answer
/// yet: a target edited and asked again can lose the option an asked
/// dependent's set names, which `approve` refuses.
pub(super) fn letter_found(root: &Path, rf: &RecordFile, led: &Ledger) -> Vec<(usize, msg::Said)> {
    let mut out = Vec::new();
    for (i, sec) in rf.sections.iter().enumerate() {
        let open = state::depends_line_judged(root, led, rf, sec);
        for d in &sec.depends {
            let Some(record::AnswerSet::Letters(letters)) = d.set() else {
                continue;
            };
            let target = match d {
                record::Dep::Id { id, .. } => rf
                    .sections
                    .iter()
                    .find(|s| s.id.as_deref() == Some(id.as_str())),
                record::Dep::Text { text, .. } => {
                    let t = text.trim();
                    if t.ends_with('?') {
                        rf.heading_section(t).map(|i| &rf.sections[i])
                    } else {
                        None
                    }
                }
            };
            if let Some(ts) = target.filter(|ts| open || state::tier_unresolved(ts)) {
                out.extend(
                    depends::bad_letters(
                        &crate::entry::Entry::of_section(led, rf, sec),
                        ts,
                        &crate::entry::Entry::of_section(led, rf, ts),
                        letters,
                    )
                    .into_iter()
                    .map(|m| (i, m)),
                );
            }
        }
    }
    out
}

/// The rules on what the ledger holds of each question's answer or refusal
/// against what its topic file holds (per "Does check fail an answered
/// question whose text changed?", "Does the owner answer a question with a
/// refusal?" and "Does check fail a question answered with two different
/// options?"), one judgement `check` fails, `approve` refuses on,
/// and `show` and `plan` print: two standing answers; an answer or refusal
/// line with no row behind it; a closed question whose text moved since it
/// was answered or refused, past its depends line; a row whose line the file
/// no longer holds. A closed question whose depends line alone changed is
/// `depends_line_changes`' finding, which approve takes (per "What does
/// change the depends line of an answered question?"); `root` is the
/// repository whose HEAD holds the text it changed from.
pub fn closed_findings(root: &Path, rf: &RecordFile, led: &Ledger) -> Vec<Finding> {
    let mut out = Vec::new();
    for (si, sec) in rf.sections.iter().enumerate() {
        let Some(id) = &sec.id else { continue };
        // A section the tool wrote holds an answer line and no row until
        // the approval that supersedes its decision; it is held to what the
        // tool writes (`written_section_findings`), not to a ledger row.
        if status::written_by_tool(led, rf, sec).is_some() {
            continue;
        }
        let cur = record::section_hash(&rf.lines, sec);
        let question = crate::entry::Entry::of_section(led, rf, sec);
        let mut push = |m: msg::Said| out.push(Finding::said(Class::Answers, m).in_section(si));
        // The file's own `**Answer:**` line shows one side only: two
        // standing rulings for different options are read off the ledger.
        if let Some((a, b)) = state::conflicting_rulings(led, id) {
            push(msg::answer_conflict(&question, &a.label(), &b.label()));
        }
        let open_again = state::is_open_again(led, id);
        if sec.answer_line.is_some() && open_again {
            // Asked again and not ruled on since: no answer stands, so a
            // line in the file is hand-written.
            push(msg::answer_without_row(&question));
        } else if sec.answer_line.is_some() {
            // A depends line alone changed is judged by the depends rules.
            if let Some(said) = closed_text_said(
                &state::closed_match(root, led, rf, &cur, sec, id),
                sec,
                &question,
            ) {
                push(said);
            }
        } else if !open_again {
            if led
                .rows
                .iter()
                .any(|r| r.event == "answered" && &r.id == id)
            {
                push(msg::answered_row_without_line(&question));
            } else if led.rows.iter().any(|r| r.event == "refused" && &r.id == id) {
                push(msg::refused_row_without_line(&question));
            }
        }
    }
    out
}

/// The sections of `rf` the tool wrote in another word of a decision
/// (`status::written_by_tool`) that are not what `terms::rewrite` gives now
/// from the lines of the entries of `terms_list` that write in their decision
/// (per "What does write the word a line of a term's entry names?",
/// b23d52fe A, and "What does the decision written in another word keep of
/// the one it supersedes?", e4a046f8 A): one finding each, lines compared
/// trimmed. A section whose decision no line writes in any more differs from
/// anything the tool writes. The one judgement of these sections, since no
/// other rule reads them (45dde93e A). The rule of an answered question's
/// text, so `check` fails it on a draft too (`closed_findings`).
pub fn written_section_findings(
    rf: &RecordFile,
    all: &[RecordFile],
    terms_list: &[terms::Term],
    led: &Ledger,
) -> Vec<Finding> {
    let written: Vec<(usize, usize)> = rf
        .sections
        .iter()
        .enumerate()
        .filter_map(|(i, sec)| Some((i, status::written_by_tool(led, rf, sec)?)))
        .collect();
    if written.is_empty() {
        return Vec::new();
    }
    let written_in = terms::written_in(all, terms_list, led);
    let phrases = terms::phrases_of(terms_list);
    written
        .into_iter()
        .filter(|&(i, o)| {
            let (sec, old) = (&rf.sections[i], &rf.sections[o]);
            written_in
                .iter()
                .find(|r| Some(r.id.as_str()) == old.id.as_deref())
                .is_none_or(|r| {
                    !terms::written_is_what_the_tool_writes(
                        &rf.lines, old, sec, &r.writing, &phrases,
                    )
                })
        })
        .map(|(i, _)| {
            Finding::said(
                Class::Answers,
                msg::written_section_differs(&Entry::of_section(led, rf, &rf.sections[i])),
            )
            .in_section(i)
        })
        .collect()
}

/// Each answered or refused question of `rf` whose depends line alone
/// changed since a text the ledger holds (`state::depends_line_changed`),
/// one finding each, whose move is the owner's approve of `rel` (per "What
/// does change the depends line of an answered question?"). Not part of
/// `judge_topic_file`: approve takes the change rather than refusing on it,
/// and writes its `depends` row; `check` fails it until then, and `show` and
/// `plan` print it beside the moves, as `struck_asked` is.
pub fn depends_line_changes(root: &Path, rel: &str, rf: &RecordFile, led: &Ledger) -> Vec<Finding> {
    rf.sections
        .iter()
        .enumerate()
        .filter(|(_, sec)| state::depends_line_changed(root, led, rf, sec))
        .map(|(i, sec)| {
            Finding::said(
                Class::Answers,
                msg::depends_line_changed(&crate::entry::Entry::of_section(led, rf, sec)),
            )
            .about(Subject::TopicFile(rel.to_string()))
            .in_section(i)
        })
        .collect()
}

/// Every refusal one topic file (`rf`, at `rel`) earns on its own: shape
/// errors and parse errors -- an option with no decision sentence or more
/// than one, a duplicate id line, an answer naming a missing option --
/// (both `parse`), a heading/context-prose tell on text not yet frozen
/// (`tells`), a missing `depends:` line, an entry that fails to resolve, a
/// frozen section's edited depends entry, the derive error, and the tier
/// cap (all `plan`) -- every category `do_approve_record` refuses on
/// except the cross-file "answered id missing from every topic file"
/// check, which needs every topic file, not just this one
/// (`missing_answered_refusals`, below). Shared with `check` and `approve`
/// (178a232e A point 1, one function for all three, mirroring
/// `terms_refusals`): `approve` prefixes each message `approve: `,
/// `check` prefixes it `<category>: `, `approve` prefixes the "parse" slice
/// `ask: `, so the same line reads identically wherever it is printed.
///
/// `terms_list`/`phrase_lookup` are supplied by the caller rather than
/// loaded here: `approve` passes its own already-approved terms (gated by
/// `require_terms` before this is ever called), `check` a copy with every
/// id minted in memory so a real term in a terms.md that has never been
/// approved still resolves instead of drowning this in "which is no
/// term" refusals. `cross_file_headings` (`depends::cross_file_heading_index`,
/// built once per command run) is read only by the `supersedes:` rules; a
/// `depends:` entry is resolved against the file and the terms alone.
///
/// `all` is every topic file loaded: a heading-shaped entry that is the
/// heading of a current decision of another topic file is refused as naming
/// a decision of another file (`derive_finding`).
///
/// The `parse` findings of a topic file: its shape, a `###` line that is no
/// question, a section's shape, and what its parse found (178a232e A point
/// 1: an option with no decision sentence or more than one, a duplicate id
/// line, an answer naming a missing option). The one list every reader of
/// the `parse` rule prints, in this order.
pub fn parse_findings(rel: &str, rf: &RecordFile, led: &Ledger) -> Vec<Finding> {
    let mut out: Vec<Finding> = rf
        .shape_errors
        .iter()
        .map(|e| Finding::said(Class::Parse, msg::shape_error(rel, e)))
        .collect();
    for i in record::non_question_heading_lines(&rf.lines) {
        out.push(Finding::said(
            Class::Parse,
            msg::heading_not_a_question(rel, i + 1),
        ));
    }
    for (si, sec) in rf.sections.iter().enumerate() {
        for e in &sec.shape_errors {
            out.push(
                Finding::said(
                    Class::Parse,
                    msg::section_shape_error(&crate::entry::Entry::of_section(led, rf, sec), e),
                )
                .in_section(si),
            );
        }
    }
    for (si, sec) in rf.sections.iter().enumerate() {
        for e in &sec.parse_errors {
            out.push(
                Finding::said(
                    Class::Parse,
                    msg::check_parse_error(&crate::entry::Entry::of_section(led, rf, sec), e),
                )
                .in_section(si),
            );
        }
    }
    out
}

#[allow(clippy::too_many_arguments)]
pub fn record_refusals(
    root: &Path,
    rel: &str,
    rf: &RecordFile,
    terms_list: &[terms::Term],
    phrase_lookup: &HashMap<String, String>,
    cross_file_headings: &HashMap<String, Vec<(String, String)>>,
    all: &[RecordFile],
    replaced: &std::collections::HashSet<String>,
    blame: &crate::blame::Index,
    book: &crate::entry::Book,
    led: &Ledger,
) -> Vec<Finding> {
    let mut out: Vec<Finding> = parse_findings(rel, rf, led);

    // Per "Does the tool stop loaded phrases in a question?": a loaded
    // phrase refuses before any write -- a heading with any
    // tell (loaded opening, "and"/"or", provenance, code state, or a date),
    // or a context prose line with a provenance, code-state, or date tell.
    // A heading with any ledger state is skipped (asked text is held by
    // hash, answered text is frozen): it can never be edited, so refusing
    // on it would block this file forever once the list grows to include a
    // word it already carried.
    for (si, sec) in rf.sections.iter().enumerate() {
        if !status::open_to_ask_text(led, rf, sec) {
            continue;
        }
        for (line, phrase, what) in tells::heading_tells(sec.start, &sec.heading_text) {
            out.push(
                Finding::said(
                    Class::Tells,
                    msg::tell(
                        rel,
                        line,
                        Some(&Entry::of_section(led, rf, sec)),
                        &phrase,
                        what,
                    ),
                )
                .in_section(si),
            );
        }
    }
    // Per "Does ask refuse an option over a word limit?" and "Does an option
    // under a heading that opens with Does hold one word?": the same length
    // rules `approve` enforces, found before approval in a question not yet asked.
    out.extend(in_sections(Class::Tells, length_found(rel, rf, led)));
    // The other two body rules `approve` enforces, found the same way: a loaded
    // phrase in a body, and a question that pairs no term.
    out.extend(in_sections(Class::Tells, body_tell_found(rel, rf, led)));
    out.extend(in_sections(
        Class::Tells,
        no_term_found(rf, terms_list, led),
    ));
    // The three shapes of a depends entry approve stops, found the same way.
    for said in depends_shape_refusals(root, rf, terms_list, phrase_lookup, book, led) {
        out.push(Finding::said(Class::Plan, said));
    }
    {
        let (cs, ce) = rf.context_range;
        for (line, phrase, what) in tells::prose_tells_in(&rf.lines, cs, ce) {
            out.push(Finding::said(
                Class::Tells,
                msg::tell(rel, line, None, &phrase, what),
            ));
        }
    }

    // Per "What stops a question that has no depends line?": every section, skeleton or
    // not, needs at least one `depends:` line naming what the question
    // stands on, before anything about it is resolved or written.
    for (si, sec) in rf.sections.iter().enumerate() {
        if sec.depends.is_empty() {
            out.push(
                Finding::said(
                    Class::Plan,
                    msg::no_depends_line(&crate::entry::Entry::of_section(led, rf, sec)),
                )
                .in_section(si),
            );
        }
    }

    // Resolve every entry (per "What stops a depends entry that resolves to nothing?" and "What
    // does a reference in a topic file carry?"). An `Id` entry is kept as written and must already
    // be a heading id in this file, a non-retired term id, or, on a closed question whose line
    // stands, a current decision. A `Text` entry ending in `?` is a heading reference, whose
    // dangling/cycle/ self-dep is `derive_tiers`'s single error (computed at parse time into
    // `rf.derive_error`); any other `Text` entry must resolve to exactly one non-retired term. An
    // answered or refused question whose depends line alone changed is judged as an open one is
    // (per "What does change the depends line of an answered question?"), and approve turns its
    // `Text` entries into ids. Any other closed question's line is held by its text
    // (`closed_findings`).
    for (si, sec) in rf.sections.iter().enumerate() {
        let judged = state::depends_line_judged(root, led, rf, sec);
        for d in &sec.depends {
            if let record::Dep::Text { text, .. } = d {
                if text.trim().ends_with('?') {
                    // Dangling/cycle/self-dep is reported once, below, via
                    // `rf.derive_error`.
                    continue;
                }
            }
            // A dead section (refused, superseded, withdrawn) is history:
            // what its line stood on when it was live is not resolved
            // against the current decisions again, the same exemption
            // `resolve_dep` gives a retired term; a refused one whose line
            // changed is judged.
            if state::is_dead(led, sec) && !judged {
                continue;
            }
            if let Err(e) = depends::resolve_dep(d, sec, rf, terms_list, phrase_lookup, led, judged)
            {
                // What the identifier names, for the refusal only: a term
                // (a retired one too), else the heading of a question in
                // any state.
                let named = match &e {
                    depends::DepError::NotCurrentDecision(id)
                    | depends::DepError::OtherFile(id)
                    | depends::DepError::MovedOut(id)
                    | depends::DepError::RetiredTermId(id) => book.of_id(id),
                    _ => None,
                };
                out.push(
                    Finding::said(
                        Class::Plan,
                        depends::dep_refusal_text(
                            &crate::entry::Entry::of_section(led, rf, sec),
                            &e,
                            named.as_ref(),
                        ),
                    )
                    .in_section(si),
                );
            }
        }
    }
    // The rules on a question's answer or refusal (`closed_findings`):
    // category "answers", which `check` prints from `check_answers` and
    // forwards no line of from here, so it prints once.
    out.extend(closed_findings(root, rf, led));
    out.extend(derive_finding(root, rel, rf, cross_file_headings, led));
    out.extend(cap_finding(
        root,
        rel,
        rf,
        cross_file_headings,
        replaced,
        led,
    ));
    out.extend(depends_line_cap_findings(root, rel, rf, book, led));
    out.extend(depends_line_kind_findings(
        root,
        rf,
        terms_list,
        phrase_lookup,
        led,
    ));

    out.extend(supersedes_refusals(
        rf,
        cross_file_headings,
        all,
        book,
        led,
        None,
    ));

    out.extend(blame_line_refusals(rf, blame, led));

    out
}

/// Every refusal the `blame:` lines of `rf` earn (per "What does a question
/// carry of the blame file it came from?", 672201dd A), category `plan`,
/// judged for each question whose text can still change
/// (`status::open_to_ask_text`): an asked question that stands as asked, an
/// answered one and the rest are not judged again when their blame file
/// changes. For each entry, in line order: it names a blame file and row
/// ranges; the name or identifier is a blame file of `blame`; that file is
/// approved; each range is the range of a row of it, a `decision` row or a
/// `detail` row alike. A fault of the first two stops the judgement of its
/// entry, and the ranges of a file not yet approved wait for it. A repeated
/// entry or range earns its finding once, and is no fault of its own. A
/// question with a `supersedes:` line earns one finding for its blame line
/// and none of these.
pub fn blame_line_refusals(
    rf: &RecordFile,
    blame: &crate::blame::Index,
    led: &Ledger,
) -> Vec<Finding> {
    let mut out = Vec::new();
    for (i, sec) in rf.sections.iter().enumerate() {
        if sec.blame.is_empty() || !status::open_to_ask_text(led, rf, sec) {
            continue;
        }
        let question = crate::entry::Entry::of_section(led, rf, sec);
        // A question that supersedes a decision holds no blame line (per
        // "What does a question that supersedes a decision carry of a blame
        // file?"): one finding, and its entries are not judged.
        if !sec.supersedes.is_empty() {
            out.push(
                Finding::said(
                    Class::Plan,
                    msg::blame_line_on_superseding_question(&question),
                )
                .in_section(i),
            );
            continue;
        }
        let mut found: Vec<msg::Said> = Vec::new();
        for entry in &sec.blame {
            let written = entry.written();
            let faults: Vec<msg::Said> = if entry.ranges.is_empty() {
                vec![msg::blame_entry_without_range(&question, &written)]
            } else {
                match blame.named(&entry.file) {
                    None => vec![msg::blame_names_no_file(&question, &entry.file)],
                    Some(file) if file.status != status::FileStatus::Approved => {
                        vec![msg::blame_file_awaits_approval(
                            &question,
                            file.rel(),
                            file.status,
                        )]
                    }
                    Some(file) => entry
                        .ranges
                        .iter()
                        .filter(|&&(from, to)| {
                            !file.rows().iter().any(|r| r.start == from && r.end == to)
                        })
                        .map(|&(from, to)| {
                            msg::blame_range_of_no_row(&question, file.rel(), from, to)
                        })
                        .collect(),
                }
            };
            for fault in faults {
                if !found.iter().any(|f| f.found == fault.found) {
                    found.push(fault);
                }
            }
        }
        out.extend(
            found
                .into_iter()
                .map(|said| Finding::said(Class::Plan, said).in_section(i)),
        );
    }
    out
}

/// Refusals about a topic file's own name and its own headings, one
/// function for `approve` and `check` so the two print the same lines
/// (per "What names a topic file?"): a name
/// that is not lowercase words joined by hyphens, a
/// topic no name can carry, a name that is not the topic, and a heading
/// text used twice in the file. `topic` is the file's `# ` title when it
/// has one.
pub fn own_name_and_heading_refusals(rf: &RecordFile, led: &Ledger) -> Vec<Finding> {
    let mut out = own_name_refusals(&rf.rel, rf.topic.as_deref());
    out.extend(duplicate_heading_refusals(
        rf,
        &(0..rf.sections.len()).collect::<Vec<_>>(),
        led,
    ));
    out
}

/// The naming half of `own_name_and_heading_refusals`.
pub fn own_name_refusals(rel: &str, topic: Option<&str>) -> Vec<Finding> {
    let mut out = Vec::new();
    let name = rel.rsplit('/').next().unwrap_or(rel);
    let here = |said: msg::Said| {
        Finding::said(Class::Plan, said).about(Subject::Directory(rel.to_string()))
    };
    if !repo::valid_topic_file_name(name) {
        // The approve the move names is of the file under the name its topic
        // gives, when the topic gives one.
        let dir = rel
            .rsplit_once('/')
            .map(|(d, _)| format!("{}/", d))
            .unwrap_or_default();
        let named = topic
            .map(|t| format!("{}{}.md", dir, repo::expected_topic_file_stem(t)))
            .filter(|p| repo::valid_topic_file_name(p.rsplit('/').next().unwrap_or(p)))
            .unwrap_or_else(|| rel.to_string());
        out.push(here(msg::bad_topic_file_name(rel, &named)));
    } else if let Some(topic) = topic {
        let expected = repo::expected_topic_file_stem(topic);
        if !repo::valid_topic_file_name(&format!("{}.md", expected)) {
            out.push(here(msg::topic_unnameable(rel, topic)));
        } else if name.strip_suffix(".md") != Some(expected.as_str()) {
            out.push(here(msg::topic_file_name_mismatch(rel, topic)));
        }
    }
    out
}

/// The in-file duplicate heading half of `own_name_and_heading_refusals`.
pub fn duplicate_heading_refusals(
    rf: &RecordFile,
    indices: &[usize],
    led: &Ledger,
) -> Vec<Finding> {
    let mut out = Vec::new();
    // A question that supersedes the decision of its file bearing its own
    // heading is no second copy of it (98eb92d7 A): the pair counts once.
    let restated = restated_decisions(rf, led);
    let kept: Vec<usize> = indices
        .iter()
        .copied()
        .filter(|i| !restated.contains(i))
        .collect();
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for &i in &kept {
        *counts
            .entry(rf.sections[i].heading_text.as_str())
            .or_insert(0) += 1;
    }
    let mut dups: Vec<&str> = counts
        .into_iter()
        .filter(|(_, c)| *c > 1)
        .map(|(h, _)| h)
        .collect();
    dups.sort();
    for h in dups {
        let same: Vec<Entry> = kept
            .iter()
            .map(|&i| &rf.sections[i])
            .filter(|s| s.heading_text == h)
            .map(|s| Entry::of_section(led, rf, s))
            .collect();
        let bearers: Vec<(&RecordFile, &record::Section)> = kept
            .iter()
            .map(|&i| (rf, &rf.sections[i]))
            .filter(|(_, s)| s.heading_text == h)
            .collect();
        let written = written_beside_decision(&bearers, led);
        out.push(
            Finding::said(Class::Plan, msg::duplicate_heading_in_file(&same, written))
                .about(Subject::Directory(rf.rel.clone())),
        );
    }
    out
}

/// The current decisions of `rf` that a question of `rf` bearing the same
/// heading supersedes (98eb92d7 A): a decision and the question that asks it
/// again stand under one heading until the answer strikes the older.
fn restated_decisions(rf: &RecordFile, led: &Ledger) -> Vec<usize> {
    (0..rf.sections.len())
        .flat_map(|q| restated_by(rf, q, led))
        .collect()
}

/// The current decisions of `rf` that the question `q` supersedes under its
/// own heading.
fn restated_by(rf: &RecordFile, q: usize, led: &Ledger) -> Vec<usize> {
    let heading = rf.sections[q].heading_text.as_str();
    if rf.sections[q].supersedes.is_empty() || rf.bearers_of(heading).len() < 2 {
        return Vec::new();
    }
    rf.supersedes_named(q)
        .into_iter()
        .filter(|&d| {
            let decision = &rf.sections[d];
            decision.heading_text == heading
                && decision
                    .id
                    .as_deref()
                    .is_some_and(|id| state::is_current(led, id))
        })
        .collect()
}

/// Whether a question has force: its text can no longer change because it
/// is answered, refused, superseded, or asked and unedited since.
pub fn has_force(rf: &RecordFile, s: &record::Section, led: &Ledger) -> bool {
    state::is_frozen(led, s) || crate::view::asked_text_stands(led, rf, s)
}

/// The questions of `rf` bearing `heading` that are the copy (05141f49 A):
/// the ones with no force that `approve` would newly approve (no id, or no
/// `approved` row for the file holding the id with the question's current
/// hash). A fault of a duplicate heading belongs to them, for `check` in a
/// file and across files and for `approve` alike; an unchanged question is
/// not the copy.
pub fn copying_sections<'a>(
    rf: &'a RecordFile,
    heading: &str,
    led: &Ledger,
) -> Vec<&'a record::Section> {
    rf.sections
        .iter()
        .enumerate()
        .filter(|(i, s)| {
            s.heading_text == heading
                && !has_force(rf, s, led)
                && restated_by(rf, *i, led).is_empty()
        })
        .map(|(_, s)| s)
        .filter(|s| {
            let hash = record::question_hash(rf, s);
            !s.id.as_ref().is_some_and(|id| {
                led.rows
                    .iter()
                    .rfind(|r| r.event == "approved" && &r.id == id)
                    .is_some_and(|r| r.hash == hash && r.detail == rf.rel)
            })
        })
        .collect()
}

/// A heading of `rf` that also stands in another topic file of `all`
/// (23f21671 A), one line per heading with the message `check` prints. Every
/// section of every other file counts, answered and superseded ones too,
/// the same set `check` compares. Only a copying question (`copying_sections`)
/// is refused for it; an unchanged one is not.
pub fn cross_file_heading_refusals(
    rel: &str,
    rf: &RecordFile,
    all: &[RecordFile],
    led: &Ledger,
) -> Vec<Finding> {
    let mut heads: Vec<&str> = rf
        .sections
        .iter()
        .map(|s| s.heading_text.as_str())
        .collect();
    heads.sort();
    heads.dedup();
    let mut out = Vec::new();
    for h in heads {
        let mut paths: Vec<&str> = all
            .iter()
            .filter(|o| o.rel != rel && o.sections.iter().any(|s| s.heading_text == h))
            .map(|o| o.rel.as_str())
            .collect();
        if paths.is_empty() || copying_sections(rf, h, led).is_empty() {
            continue;
        }
        paths.push(rel);
        paths.sort();
        paths.dedup();
        let bearer_in = |path: &str| {
            let of = all.iter().find(|o| o.rel == path).unwrap_or(rf);
            let sec = of
                .sections
                .iter()
                .find(|s| s.heading_text == h)
                .expect("the file bears the heading");
            (of, sec)
        };
        let entry_in = |path: &str| {
            let (of, sec) = bearer_in(path);
            Entry::of_section(led, of, sec)
        };
        out.push(
            Finding::said(
                Class::Plan,
                msg::duplicate_heading_across_files(
                    &entry_in(paths[0]),
                    &entry_in(paths[1]),
                    written_beside_decision(&[bearer_in(paths[0]), bearer_in(paths[1])], led),
                ),
            )
            .about(Subject::Directory(rel.to_string())),
        );
    }
    out
}

/// True when, among the sections that bear one heading, one is a section the
/// tool wrote from a line of the terms file (`status::written_by_tool`) and
/// another is a current decision: no hand rewrites either, so the line that
/// wrote the copy is what changes. Beside a heading an agent wrote, the agent
/// rewrites its own.
pub fn written_beside_decision(bearers: &[(&RecordFile, &record::Section)], led: &Ledger) -> bool {
    let wrote =
        |(of, s): &(&RecordFile, &record::Section)| status::written_by_tool(led, of, s).is_some();
    bearers.iter().any(wrote)
        && bearers.iter().any(|b| {
            !wrote(b)
                && b.1
                    .id
                    .as_deref()
                    .is_some_and(|id| state::is_current(led, id))
        })
}

/// A current (answered, not superseded) decision id now named by no topic
/// file's heading at all, across every topic file in the repo (`records`):
/// `approve` refuses on it rather than silently withdrawing it the way an
/// asked/refused id missing from every file is (that withdrawal stays
/// `do_approve_record`'s own bookkeeping, not a refusal, since striking a
/// question that was never answered loses nothing). Global, so computed
/// once per run rather than once per file -- `do_approve_record` calls it
/// once regardless of which file was named; `check` likewise once for the
/// whole repo. Shared with `check`'s `ids` category.
pub fn missing_answered_refusals(records: &[RecordFile], led: &Ledger) -> Vec<Finding> {
    missing_answered_refusals_except(records, led, &HashSet::new())
}

/// `missing_answered_refusals` leaving out the ids in `skip`: `check` skips
/// the ids of a removed file awaiting removal, which its `ids` category
/// names with the file's removal move instead. `approve` skips none.
pub fn missing_answered_refusals_except(
    records: &[RecordFile],
    led: &Ledger,
    skip: &HashSet<String>,
) -> Vec<Finding> {
    let mut present_ids: HashSet<String> = HashSet::new();
    for rf in records {
        for sec in &rf.sections {
            if let Some(id) = &sec.id {
                present_ids.insert(id.clone());
            }
        }
    }

    let state_ids = led.state_ids();
    let book = crate::entry::Book::new(records, &[], &[], led);

    let mut out = Vec::new();
    for id in &state_ids {
        if present_ids.contains(id) || skip.contains(id) {
            continue;
        }
        if let Some(r) = led.latest_state(id) {
            if r.event == "answered" {
                let question = book.entry(id);
                out.push(Finding::said(
                    Class::Ids,
                    msg::answered_id_missing(&question),
                ));
            }
        }
    }
    out
}
