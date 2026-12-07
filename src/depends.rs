//! One place to resolve a `depends:` entry (per "What does a depends entry
//! name?"): `approve`'s validation,
//! `approve`'s rewrite, and `check`'s `plan` check all read the same target
//! by the same rules and print the same refusal text, instead of each
//! carrying its own copy of "what does this entry point to". `record.rs`
//! deliberately has no ledger/terms access (see `Dep`'s own doc comment),
//! so this lives alongside `state.rs`'s other ledger-aware helpers rather
//! than there.
use crate::entry::Entry;
use crate::ledger::Ledger;
use crate::msg;
use crate::record::{Dep, RecordFile, Section};
use crate::state;
use crate::terms::Term;
use std::collections::HashMap;

/// What a `depends:` entry resolves to: a heading in the same file (its
/// index into `rf.sections`), a current (non-retired) term (its id), or a
/// current decision of another topic file (its id): the record of what a
/// closed question stood on, never a target a question being judged may name.
pub enum DepTarget {
    Heading(usize),
    Term(String),
    Decision(String),
    /// The identifier of a superseded question of this file whose section
    /// is struck (adr-code: eb8546f6-0653-4c69-a6b0-65cb7dd6b4e0): the
    /// ledger alone holds it, and the entry resolves as it did when the
    /// section stood in the file.
    Struck(String),
}

/// Why a `depends:` entry did not resolve, carrying just what
/// `dep_refusal_text` needs to fill in the message.
pub enum DepError {
    /// An `Id` entry naming nothing this file/terms/ledger knows as
    /// current: neither a heading id in this file, a non-retired term id,
    /// nor a current decision.
    NotCurrentDecision(String),
    /// An `Id` entry naming a retired term, on a live section.
    RetiredTermId(String),
    /// A term-shaped `Text` entry (not heading-shaped, i.e. not ending in
    /// `?`) that names no current term.
    NoTerm(String),
    /// A term-shaped `Text` entry naming a retired term's name or alias
    /// and no current term.
    RetiredTerm(String),
    /// An `Id` entry naming a current decision of another topic file, on a
    /// question being judged (`status::open_to_ask_text`): a question stands
    /// on terms and questions of its own file, so the entry resolves to
    /// nothing.
    OtherFile(String),
    /// An `Id` entry naming a current decision that left this topic file by
    /// a plan change (per "What does leave a topic file by a plan change?"):
    /// a per-question `approved` row names this file, and a section of
    /// another file holds it now. The question stands on it in a file it is
    /// no longer in, so it moves too or takes another depends line.
    MovedOut(String),
}

/// Resolves one `depends:` entry, written by `sec`, against `rf` (for
/// same-file heading lookup), `terms_list`, `phrase_lookup`
/// (`terms::phrase_lookup(terms_list)`, built once per command run by the
/// caller and reused across every `depends:` entry in every file --
/// rebuilding it per entry was the expensive path) and `led` (per "What does
/// a depends entry name?": a term, or a question of the same topic file).
///
/// `judged`: whether `sec`'s line is judged as a line that can still change
/// is (`status::open_to_ask_text`, or an answered or refused question whose
/// depends line alone changed, `state::depends_line_changed`, per "What does
/// change the depends line of an answered question?").
///
/// `Id` entries: a heading id in `rf` first, else a non-retired term id in
/// `terms_list`, else a current decision by the ledger; anything else
/// refuses as `NotCurrentDecision`. A current decision found only in another
/// topic file is `OtherFile` on a line being judged, and `Decision` on any
/// other: an answered, asked-and-unchanged, refused, superseded or withdrawn
/// question whose line stands keeps the record of what it stood on. An
/// `Id` that names a *retired* term is allowed instead of refused when `sec`
/// itself is no longer open (`state::is_dead`: refused, superseded, or
/// withdrawn) and its line is not judged -- that question is closed one way
/// or another, so a depends line frozen back when the term was still current
/// is a record of what it stood on then, not a dangling reference to
/// re-plan. An open (unasked or
/// asked-unanswered) or answered-current `sec` still refuses on it: an open
/// question must be re-planned onto a live term, and an answered-current one
/// naming a retired term should never happen at all (retiring a term a
/// current decision depends on is refused up front, at `approve
/// adrdom/terms.md`).
///
/// `Text` entries: heading-shaped (trimmed text ends in `?`) look up a
/// same-file heading by its exact text: `Ok(Some(Heading(_)))` when found,
/// `Ok(None)` when not (never a refusal here: a dangling/cycle/self-dep
/// heading reference is `derive_tiers`'s single error, reported once from
/// `RecordFile::derive_error` rather than per entry). Anything not
/// heading-shaped must resolve to exactly one current term via a lookup in
/// `phrase_lookup` -- the whole trimmed entry, case-insensitive -- which skips
/// retired terms, not the scanning `terms::resolve`, so a phrase that only
/// contains a term's name (rather than naming it outright) does not resolve
/// here.
pub fn resolve_dep(
    d: &Dep,
    sec: &Section,
    rf: &RecordFile,
    terms_list: &[Term],
    phrase_lookup: &HashMap<String, String>,
    led: &Ledger,
    judged: bool,
) -> Result<Option<DepTarget>, DepError> {
    match d {
        Dep::Id { id, .. } => {
            if let Some(idx) = rf
                .sections
                .iter()
                .position(|s| s.id.as_deref() == Some(id.as_str()))
            {
                return Ok(Some(DepTarget::Heading(idx)));
            }
            if let Some(term) = terms_list
                .iter()
                .find(|t| t.id.as_deref() == Some(id.as_str()))
            {
                if !term.retired || (!judged && state::is_dead(led, sec)) {
                    return Ok(Some(DepTarget::Term(id.clone())));
                }
                return Err(DepError::RetiredTermId(id.clone()));
            }
            if state::is_struck_from(led, id, &rf.rel) {
                return Ok(Some(DepTarget::Struck(id.clone())));
            }
            if state::is_current(led, id) {
                if judged {
                    return Err(DepError::OtherFile(id.clone()));
                }
                if led
                    .rows
                    .iter()
                    .any(|r| r.event == "approved" && r.id == *id && r.detail == rf.rel)
                {
                    return Err(DepError::MovedOut(id.clone()));
                }
                return Ok(Some(DepTarget::Decision(id.clone())));
            }
            Err(DepError::NotCurrentDecision(id.clone()))
        }
        Dep::Text { text, .. } => {
            let t = text.trim();
            if t.ends_with('?') {
                return Ok(rf
                    .sections
                    .iter()
                    .position(|s| s.heading_text.trim() == t)
                    .map(DepTarget::Heading));
            }
            match phrase_lookup.get(&t.to_lowercase()) {
                Some(id) => Ok(Some(DepTarget::Term(id.clone()))),
                None => {
                    let retired = crate::terms::is_retired_phrase(terms_list, t);
                    if retired {
                        Err(DepError::RetiredTerm(t.to_string()))
                    } else {
                        Err(DepError::NoTerm(t.to_string()))
                    }
                }
            }
        }
    }
}

/// The refusal text for a `resolve_dep` failure of the entry of question
/// `q`, the same wording `approve` and `check` already used (callers add
/// their own prefix, e.g. `approve: `).
///
/// `named` is what the identifier of a `NotCurrentDecision`, `OtherFile` or
/// `RetiredTermId` names, when the caller can tell: a term, or a question in
/// any state.
pub fn dep_refusal_text(q: &Entry, err: &DepError, named: Option<&Entry>) -> msg::Said {
    match err {
        DepError::NotCurrentDecision(id) => msg::dep_not_current_decision(q, id, named),
        DepError::OtherFile(id) => msg::dep_names_decision_of_other_file(q, id, named),
        DepError::MovedOut(id) => msg::dep_names_decision_moved_out(q, id, named),
        DepError::RetiredTermId(id) => msg::dep_retired_term_id(q, id, named),
        DepError::NoTerm(text) => msg::dep_no_term(q, text),
        DepError::RetiredTerm(text) => msg::dep_retired_term(q, text),
    }
}

/// Every current decision's heading text, across every topic file in
/// `records`, paired with the file (`rf.rel`) and id it belongs to
/// (several entries share a heading text only when two current decisions
/// happen to carry the exact same one, in different files -- `check`'s
/// cross-file duplicate-heading check flags that separately). Built once
/// per command run and passed to its callers, rather than rebuilt per
/// entry or per file. It serves the `supersedes:` line (an entry may name a
/// current decision of another file by its heading)
/// and the depends finding in `rules::derive_finding`, which uses it to
/// tell a heading entry that names a decision of another file from one
/// that names nothing. A `depends:` entry is resolved against the file and
/// the terms alone. Takes already-loaded records rather than a repo root,
/// so a caller that has every topic file in memory does not read them again.
pub fn cross_file_heading_index(
    records: &[RecordFile],
    led: &Ledger,
) -> HashMap<String, Vec<(String, String)>> {
    let mut out: HashMap<String, Vec<(String, String)>> = HashMap::new();
    for rf in records {
        for sec in &rf.sections {
            let Some(id) = &sec.id else { continue };
            if !state::is_current(led, id) {
                continue;
            }
            out.entry(sec.heading_text.trim().to_string())
                .or_default()
                .push((rf.rel.clone(), id.clone()));
        }
    }
    out
}

/// Why a `supersedes:` entry names no decision to replace.
pub enum SupersedesError {
    /// It names no current decision, by identifier or by heading.
    NotCurrent,
    /// Its heading is the heading of more than one current decision; the
    /// (sorted) topic files they are in.
    Ambiguous(Vec<String>),
}

/// The identifier of the current decision a `supersedes:` entry names (per
/// "What does a reference in a topic file carry?": the agent writes the name, the tool turns it
/// into the identifier). An entry is the identifier of a current decision, or the heading of
/// exactly one, in this topic file or another; `cross_file_headings` is `cross_file_heading_index`,
/// every current decision by its heading.
pub fn resolve_supersedes(
    entry: &str,
    cross_file_headings: &HashMap<String, Vec<(String, String)>>,
    led: &Ledger,
) -> Result<String, SupersedesError> {
    let entry = supersedes_name(entry);
    if state::is_current(led, entry) {
        return Ok(entry.to_string());
    }
    let matches: &[(String, String)] = cross_file_headings
        .get(entry)
        .map(|v| v.as_slice())
        .unwrap_or(&[]);
    match matches {
        [] => Err(SupersedesError::NotCurrent),
        [(_, id)] => Ok(id.clone()),
        many => {
            let mut files: Vec<String> = many.iter().map(|(rel, _)| rel.clone()).collect();
            files.sort();
            files.dedup();
            Err(SupersedesError::Ambiguous(files))
        }
    }
}

/// The name an entry of a `supersedes:` line gives a decision, its answer set
/// (`=A`, per "What does keep current a decision a supersedes line names for
/// standing on its target?", 76d61368 A) left off.
pub fn supersedes_name(entry: &str) -> &str {
    crate::record::split_set(entry)
        .map_or(entry, |(name, _)| name)
        .trim()
}

/// The answer set an entry of a `supersedes:` line carries, `None` with none
/// written (a set that is no set is the parser's finding).
pub fn supersedes_set(entry: &str) -> Option<crate::record::AnswerSet> {
    crate::record::split_set(entry)
        .ok()
        .and_then(|(_, set)| set)
}

/// The entries of a `supersedes:` line, from the pieces a split at every
/// comma gave. A heading may hold a comma itself: pieces are joined again,
/// the longest run first, while the joined text names a current decision
/// (one or several), the same way a `depends:` line's pieces are joined
/// against the headings of its file. A run that names none stays one entry
/// for each piece.
pub fn supersedes_entries(
    pieces: &[String],
    cross_file_headings: &HashMap<String, Vec<(String, String)>>,
    led: &Ledger,
) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < pieces.len() {
        let mut chosen = i + 1;
        for j in (i + 2..=pieces.len()).rev() {
            let joined = pieces[i..j].join(", ");
            if !matches!(
                resolve_supersedes(&joined, cross_file_headings, led),
                Err(SupersedesError::NotCurrent)
            ) {
                chosen = j;
                break;
            }
        }
        out.push(pieces[i..chosen].join(", "));
        i = chosen;
    }
    out
}

/// The decisions an entry of a `supersedes:` line keeps current under an
/// answer set, each with its set (per "What does keep current a decision a
/// supersedes line names for standing on its target?", 76d61368 A): the
/// entries of `pieces` (see `supersedes_entries`) that carry one and name a
/// current decision.
pub fn supersedes_carries(
    pieces: &[String],
    cross_file_headings: &HashMap<String, Vec<(String, String)>>,
    led: &Ledger,
) -> Vec<(String, crate::record::AnswerSet)> {
    supersedes_entries(pieces, cross_file_headings, led)
        .iter()
        .filter_map(|e| {
            let set = supersedes_set(e)?;
            let id = resolve_supersedes(e, cross_file_headings, led).ok()?;
            Some((id, set))
        })
        .collect()
}

/// One slot of a carried decision's depends line once turned onto the
/// answered question: an entry kept as written, or the one entry on the
/// question.
pub enum Slot<'a> {
    Kept(&'a Dep),
    Question,
}

/// The depends line of the carried decision `c` of `rf` once an answer
/// supersedes `superseded` (per "What does keep current a decision a
/// supersedes line names for standing on its target?", 76d61368 A): each
/// entry naming a decision superseded is replaced by one entry on the
/// answered question, at the place of the first; every other entry stays,
/// a carried decision standing on a carried one included. `None` when no
/// entry names one superseded and the line is not turned. The one reading of
/// the turn: `answer` writes it, the refusals and the cap predict it.
pub fn carried_line<'a>(
    rf: &'a RecordFile,
    c: usize,
    superseded: &[String],
) -> Option<Vec<Slot<'a>>> {
    let names = |d: &Dep, id: &str| {
        let at = rf
            .sections
            .iter()
            .find(|s| s.id.as_deref() == Some(id))
            .map(|s| (rf.rel.as_str(), s.heading_text.trim()));
        entry_names_target(d, &rf.rel, id, at)
    };
    let mut slots: Vec<Slot> = Vec::new();
    let mut replaced = false;
    for d in &rf.sections[c].depends {
        if superseded.iter().any(|old| names(d, old)) {
            if !replaced {
                slots.push(Slot::Question);
            }
            replaced = true;
        } else {
            slots.push(Slot::Kept(d));
        }
    }
    replaced.then_some(slots)
}

/// The questions of `rf` a turned line names, once each, the answered
/// question counted as one.
pub fn slots_width(rf: &RecordFile, slots: &[Slot]) -> usize {
    let mut kept: Vec<usize> = Vec::new();
    for slot in slots {
        if let Slot::Kept(d) = slot {
            if let Some(t) = rf.dep_target(d) {
                if !kept.contains(&t) {
                    kept.push(t);
                }
            }
        }
    }
    kept.len() + 1
}

/// The decisions of a `supersedes:` line (`ids`) that an answer at `letter`
/// supersedes: those not carried under a set holding the letter.
pub fn superseded_at(
    ids: &[String],
    carries: &[(String, crate::record::AnswerSet)],
    letter: char,
) -> Vec<String> {
    ids.iter()
        .filter(|t| {
            !carries
                .iter()
                .any(|(cid, set)| cid == *t && set.holds(letter))
        })
        .cloned()
        .collect()
}

/// The worst case of `carried_line` for the carried decision `c` under
/// `set`, over the letters of `set` (an `Any` set holds the letters of the
/// options `q_letters`): the turned line of the most questions, `None` when
/// at no letter of the set it is turned. The refusals and the cap judge
/// this one, as one question holds four at most standing on it (b30c29aa):
/// the decision counts on the answered question when at some letter it comes
/// to stand on it.
pub fn carried_line_worst<'a>(
    rf: &'a RecordFile,
    c: usize,
    ids: &[String],
    carries: &[(String, crate::record::AnswerSet)],
    set: &crate::record::AnswerSet,
    q_letters: &[char],
) -> Option<Vec<Slot<'a>>> {
    let letters: Vec<char> = match set {
        crate::record::AnswerSet::Letters(l) => l.clone(),
        crate::record::AnswerSet::Any => q_letters.to_vec(),
    };
    letters
        .into_iter()
        .filter_map(|l| carried_line(rf, c, &superseded_at(ids, carries, l)))
        .max_by_key(|slots| slots_width(rf, slots))
}

/// One `bad_option_letter` message per letter in `letters` that isn't
/// one of `target`'s options (per "Does a depends entry carry the answers
/// it holds under?"); empty when `target` has no options
/// yet (an unopened tier's letters go unchecked). The one place a heading
/// dep's answer-set letters are checked against its target, used by
/// `check`'s `plan` check for both an `Id` entry and a heading-shaped
/// `Text` entry.
pub fn bad_letters(
    dependent: &Entry,
    target: &Section,
    target_entry: &Entry,
    letters: &[char],
) -> Vec<msg::Said> {
    if target.options.is_empty() {
        return Vec::new();
    }
    letters
        .iter()
        .filter(|l| !target.options.iter().any(|o| o.letter == **l))
        .map(|l| msg::bad_option_letter(dependent, target_entry, *l))
        .collect()
}

/// Which questions count among those standing on a thing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    /// The current decisions: what leaves force with the thing (per "Does a
    /// supersedes line name every current decision standing on its
    /// target?").
    Current,
    /// Every question not refused, superseded or withdrawn: what a view of
    /// the thing prints.
    Live,
}

impl Standing {
    fn counts(self, led: &Ledger, sec: &Section) -> bool {
        match self {
            Standing::Current => sec
                .id
                .as_deref()
                .is_some_and(|id| state::is_current(led, id)),
            Standing::Live => !state::is_dead(led, sec),
        }
    }
}

/// The questions whose `depends:` line names the question `target_id`,
/// which is `target_at` (its file's `rel` and trimmed heading) when a topic
/// file holds it: each as its file and its place there, in the order of the
/// files. One level, in every topic file; an entry written as a heading
/// names the target in its own file only (`entry_names_target`). The one
/// reading of "what stands on this" that the supersedes rule, the whole form
/// of `show` and its tree all take. A question with no identifier yet is
/// named by its heading alone (`target_id` `None`).
pub fn directly_on<'a>(
    records: &'a [RecordFile],
    led: &Ledger,
    target_id: Option<&str>,
    target_at: Option<(&str, &str)>,
    which: Standing,
) -> Vec<(&'a RecordFile, usize)> {
    let mut found = Vec::new();
    for rf in records {
        for (i, sec) in rf.sections.iter().enumerate() {
            // The target itself: by its identifier, or by its heading in
            // its file while it has none.
            let itself = match target_id {
                Some(id) => sec.id.as_deref() == Some(id),
                None => {
                    target_at.is_some_and(|(rel, h)| rel == rf.rel && sec.heading_text.trim() == h)
                }
            };
            if itself || !which.counts(led, sec) {
                continue;
            }
            if sec
                .depends
                .iter()
                .any(|d| entry_names_target(d, &rf.rel, target_id.unwrap_or(""), target_at))
            {
                found.push((rf, i));
            }
        }
    }
    found
}

/// True when the `depends:` entry `d` names the term `t`: by its
/// identifier, or by its name or an alias, any case.
pub fn entry_names_term(d: &Dep, t: &Term) -> bool {
    match d {
        Dep::Id { id, .. } => t.id.as_deref() == Some(id.as_str()),
        Dep::Text { text, .. } => {
            let text = text.trim().to_lowercase();
            std::iter::once(&t.name)
                .chain(&t.aliases)
                .any(|n| n.trim().to_lowercase() == text)
        }
    }
}

/// The questions whose `depends:` line names the term `t`, as `directly_on`
/// gives those of a question.
pub fn directly_on_term<'a>(
    records: &'a [RecordFile],
    led: &Ledger,
    t: &Term,
    which: Standing,
) -> Vec<(&'a RecordFile, usize)> {
    let mut found = Vec::new();
    for rf in records {
        for (i, sec) in rf.sections.iter().enumerate() {
            if which.counts(led, sec) && sec.depends.iter().any(|d| entry_names_term(d, t)) {
                found.push((rf, i));
            }
        }
    }
    found
}

/// Where the question `id` stands: its file's `rel` and its trimmed heading.
pub fn place_of<'a>(records: &'a [RecordFile], id: &str) -> Option<(&'a str, &'a str)> {
    records
        .iter()
        .flat_map(|rf| rf.sections.iter().map(move |s| (rf.rel.as_str(), s)))
        .find(|(_, s)| s.id.as_deref() == Some(id))
        .map(|(rel, s)| (rel, s.heading_text.trim()))
}

/// The current decisions standing on `target` (an id), through the current
/// decisions standing on those: `(rel, heading, id)`, sorted. Each level is
/// `directly_on`. Questions not answered, refused, superseded or withdrawn,
/// and headings with no body, are not part of it.
pub fn standing_on(
    records: &[RecordFile],
    led: &Ledger,
    target: &str,
) -> Vec<(String, String, String)> {
    let mut found: Vec<(String, String, String)> = Vec::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    seen.insert(target.to_string());
    let mut queue: Vec<String> = vec![target.to_string()];
    while let Some(cur) = queue.pop() {
        let at = place_of(records, &cur);
        for (rf, i) in directly_on(records, led, Some(&cur), at, Standing::Current) {
            let sec = &rf.sections[i];
            let Some(id) = &sec.id else { continue };
            if seen.insert(id.clone()) {
                queue.push(id.clone());
                found.push((
                    rf.rel.clone(),
                    sec.heading_text.trim().to_string(),
                    id.clone(),
                ));
            }
        }
    }
    found.sort();
    found
}

/// True when the `depends:` entry `d`, of a section in the file `holder_rel`,
/// names the decision `target_id`: an id entry that is that id, or a
/// heading written as text that is the heading of the target, which is
/// `target_at` (its file's `rel` and trimmed heading) and must sit in the
/// same file as the entry.
pub fn entry_names_target(
    d: &Dep,
    holder_rel: &str,
    target_id: &str,
    target_at: Option<(&str, &str)>,
) -> bool {
    match d {
        Dep::Id { id, .. } => id == target_id,
        Dep::Text { text, .. } => {
            target_at.is_some_and(|(rel, heading)| rel == holder_rel && text.trim() == heading)
        }
    }
}

/// What a `supersedes:` line over `ids` leaves out: every decision standing
/// on one of them (`standing_on`) that is not itself on the line.
pub fn left_out_of_supersedes(
    records: &[RecordFile],
    led: &Ledger,
    ids: &[String],
) -> Vec<(String, String, String)> {
    let mut out: Vec<(String, String, String)> = Vec::new();
    for id in ids {
        for t in standing_on(records, led, id) {
            if !ids.contains(&t.2) && !out.iter().any(|o| o.2 == t.2) {
                out.push(t);
            }
        }
    }
    out.sort();
    out
}

/// A decision of a topic file that stays current through a changed depends
/// line, or carried by a `supersedes:` entry under an answer set: its
/// heading, the identifier of each question the plan supersedes that its
/// line named at HEAD and names no more (for a carried decision, each
/// decision of the line that its own line names), and the carry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StaysCurrent {
    pub heading: String,
    pub off: Vec<String>,
    /// The question whose `supersedes:` line carries the decision, and the
    /// answers it stays current under; `None` for a changed depends line.
    pub carried: Option<Carried>,
}

/// A decision's carry at a supersede: the heading of the question
/// superseding, and the answer set on the entry (per "What does keep current
/// a decision a supersedes line names for standing on its target?", 76d61368 A).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Carried {
    pub by: String,
    pub set: crate::record::AnswerSet,
}

/// What the plan of `rf` leaves current (per "What does the owner see of a
/// decision that stays current through a changed depends line?", and for the
/// decisions a `supersedes:` entry carries under an answer set, 76d61368 A
/// read with it): each current decision of `rf` whose depends line alone
/// changed (`state::depends_line_changed`) off a question that a live,
/// unanswered question of `rf` supersedes (`replaced_ids`), in file order,
/// then each decision such a question carries under an answer set. The line
/// it left is HEAD's copy of the section, the copy
/// `state::depends_line_changed` compares against. A decision the plan
/// supersedes itself does not stay current and is left out. `all` is every
/// loaded topic file, what a `supersedes:` entry written as a heading
/// resolves against. A view: it judges nothing.
pub fn stays_current_off_supersedes(
    root: &std::path::Path,
    rf: &RecordFile,
    all: &[RecordFile],
    led: &Ledger,
) -> Vec<StaysCurrent> {
    let cross = cross_file_heading_index(all, led);
    let names = |f: &RecordFile, sec: &Section, target: &str| {
        let at = f
            .sections
            .iter()
            .find(|s| s.id.as_deref() == Some(target))
            .map(|s| (f.rel.as_str(), s.heading_text.trim()));
        sec.depends
            .iter()
            .any(|d| entry_names_target(d, &f.rel, target, at))
    };
    let mut out = Vec::new();
    let changed: Vec<&Section> = rf
        .sections
        .iter()
        .filter(|s| {
            s.id.as_deref().is_some_and(|id| state::is_current(led, id))
                && state::depends_line_changed(root, led, rf, s)
        })
        .collect();
    if let Some(head) = crate::approval::head_topic(root, &rf.rel).filter(|_| !changed.is_empty()) {
        let replaced = replaced_ids(&std::collections::HashSet::new(), rf, &cross, led);
        for sec in changed {
            let Some(id) = sec.id.as_deref() else {
                continue;
            };
            if replaced.contains(id) {
                continue;
            }
            let Some(old) = head.sections.iter().find(|s| s.id.as_deref() == Some(id)) else {
                continue;
            };
            let off: Vec<String> = rf
                .sections
                .iter()
                .filter_map(|t| t.id.as_deref())
                .filter(|t| replaced.contains(*t) && names(&head, old, t) && !names(rf, sec, t))
                .map(str::to_string)
                .collect();
            if !off.is_empty() {
                out.push(StaysCurrent {
                    heading: sec.heading_text.clone(),
                    off,
                    carried: None,
                });
            }
        }
    }
    // The decisions carried by a live, unanswered question's line.
    for q in &rf.sections {
        if state::is_dead(led, q)
            || q.id.as_deref().is_some_and(|id| state::is_current(led, id))
            || crate::status::written_by_tool(led, rf, q).is_some()
        {
            continue;
        }
        let line: Vec<String> = supersedes_entries(&q.supersedes, &cross, led)
            .iter()
            .filter_map(|e| resolve_supersedes(e, &cross, led).ok())
            .collect();
        for (cid, set) in supersedes_carries(&q.supersedes, &cross, led) {
            let Some(c) = rf.sections.iter().find(|s| s.id.as_deref() == Some(&cid)) else {
                continue;
            };
            out.push(StaysCurrent {
                heading: c.heading_text.clone(),
                off: line
                    .iter()
                    .filter(|t| **t != cid && names(rf, c, t))
                    .cloned()
                    .collect(),
                carried: Some(Carried {
                    by: q.heading_text.clone(),
                    set,
                }),
            });
        }
    }
    out
}

/// The `rel` of every topic file in `all` whose plan is approved, judged on
/// the file exactly as loaded.
pub fn approved_plan_rels(all: &[RecordFile], led: &Ledger) -> std::collections::HashSet<String> {
    all.iter()
        .filter(|f| state::plan_approved(led, f, &f.rel))
        .map(|f| f.rel.clone())
        .collect()
}

/// The ids named on the `supersedes:` lines of the live, unanswered
/// questions of the files in `all` whose `rel` is in `approved`. Built once
/// per command run; `replaced_ids` adds the file under judgment.
pub fn replaced_base(
    all: &[RecordFile],
    approved: &std::collections::HashSet<String>,
    cross_file_headings: &HashMap<String, Vec<(String, String)>>,
    led: &Ledger,
) -> std::collections::HashSet<String> {
    let mut out = std::collections::HashSet::new();
    for file in all.iter().filter(|f| approved.contains(&f.rel)) {
        collect_replaced(file, cross_file_headings, led, &mut out);
    }
    out
}

/// The ids of the decisions named on the `supersedes:` line of a question
/// that is live and not answered (no body, not asked, or asked), in every
/// topic file whose plan is approved (`base`, from `replaced_base`) and in
/// `rf`, the file under judgment. An entry is an id, or a heading of a
/// current decision (an entry that resolves to none is left out: the
/// not-current refusal reports it).
pub fn replaced_ids(
    base: &std::collections::HashSet<String>,
    rf: &RecordFile,
    cross_file_headings: &HashMap<String, Vec<(String, String)>>,
    led: &Ledger,
) -> std::collections::HashSet<String> {
    let mut out = base.clone();
    collect_replaced(rf, cross_file_headings, led, &mut out);
    out
}

fn collect_replaced(
    file: &RecordFile,
    cross_file_headings: &HashMap<String, Vec<(String, String)>>,
    led: &Ledger,
    out: &mut std::collections::HashSet<String>,
) {
    for sec in &file.sections {
        // The section the tool wrote supersedes its decision at the approval
        // and counts for nothing before it (45dde93e A).
        if sec.supersedes.is_empty()
            || state::is_dead(led, sec)
            || crate::status::written_by_tool(led, file, sec).is_some()
        {
            continue;
        }
        if sec
            .id
            .as_deref()
            .is_some_and(|id| state::is_current(led, id))
        {
            continue;
        }
        for entry in supersedes_entries(&sec.supersedes, cross_file_headings, led) {
            if let Ok(id) = resolve_supersedes(&entry, cross_file_headings, led) {
                out.insert(id);
            }
        }
    }
}
