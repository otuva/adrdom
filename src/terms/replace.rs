//! What the `replaced:` lines of a term's entry reach, what each writes in a
//! decision, and what is wrong with a line. Pure: it reads the entry, the
//! pairings of the current decisions, the records and the ledger's states,
//! and writes nothing.

use super::{
    format_terms_line, parse_terms_line, phrases_of, spans, Replaced, Span, Term, TermsFile,
};
use crate::depends::{resolve_supersedes, supersedes_entries, SupersedesError};
use crate::ledger::Ledger;
use crate::record::{self, RecordFile, Section};
use crate::state::{self, DependentEntry, DependentSource};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// What is wrong with one `replaced:` line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
    /// The text on the left holds no word of the term: no name or alias of
    /// the entry, and no word a current decision pairs to the term (per
    /// "What does a line of a term's entry hold?", 2aeb2a98 A).
    LeftHoldsNoWord,
    /// The text put in holds no word of a term that is not retired (per
    /// 2aeb2a98 A: a text holding a word of a term).
    PutInNoTerm,
    /// The text put in is the text it replaces, which is no other text (per
    /// "What does let a word leave a term while a decision pairs it?",
    /// a45bcd34 A).
    PutInIsWord,
    /// A decision the line names, as written, is no decision that stands
    /// and no decision that is superseded.
    NamedNotFound(String),
    /// The heading of a decision the line names, as written, is the heading
    /// of decisions in more than one topic file (the files, sorted).
    NamedAmbiguous(String, Vec<String>),
    /// A current decision the line names, as written, holds no place the
    /// line writes in (per "Does a line of a term's entry reach a decision
    /// it names that holds its word unpaired?", 8fe9ed40 A: one whose text
    /// does not hold the text is refused).
    NamedNotHolding(String),
    /// The decision (its identifier) is reached by this line and by the
    /// earlier line at `first_line`, which holds the same text (per "What
    /// does bound the decisions a line of a term's entry reaches?",
    /// 5742d0d1 A).
    ReachedTwice { decision: String, first_line: usize },
    /// The line names no decision and no current decision pairs the word
    /// its text holds to the term.
    ReachesNothing,
}

/// One `replaced:` line, what it reaches and what is wrong with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineReach {
    /// Index into the entry's `replaced`.
    pub index: usize,
    /// The identifiers of the current decisions the line reaches: those it
    /// names, paired or not (per 8fe9ed40 A), or, with none named, every
    /// current decision that pairs the word its text holds to the term (per
    /// 5742d0d1 A).
    pub reached: Vec<String>,
    /// The identifiers of the decisions among `reached` in which the line
    /// writes a place (per "What does write the word a line of a term's
    /// entry names?", b23d52fe A): its text stands there as a place no
    /// longer text takes.
    pub wrote: Vec<String>,
    pub faults: Vec<Fault>,
}

/// The lines of one term's entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TermReach {
    /// Index into the terms.
    pub term: usize,
    pub lines: Vec<LineReach>,
}

/// What the lines of the entries of a terms file reach and write.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Reach {
    /// Every entry that holds a `replaced:` line, in file order.
    pub entries: Vec<TermReach>,
    /// For each decision some line writes in, the pairs `(word lowercased,
    /// term identifier)` of its `terms:` line that the text written there
    /// keeps (`rewrite` keeps the same).
    kept: HashMap<String, BTreeSet<(String, String)>>,
}

impl Reach {
    /// True when the decision `decision` is written by a line and the text
    /// written keeps no pair of `word` with the term `term`: the pair is
    /// left behind with the text that held it (per "What does let a word
    /// leave a term while a decision pairs it?", a45bcd34 A). False for a
    /// decision no line writes in.
    pub fn writes_out(&self, decision: &str, word: &str, term: &str) -> bool {
        self.kept
            .get(decision)
            .is_some_and(|kept| !kept.contains(&(word.to_lowercase(), term.to_string())))
    }
}

/// The reach of every entry of `terms` that holds a `replaced:` line, in file
/// order. `records` hold the text of each decision a line reaches (what it
/// writes there is read of it, `SectionPass`); `dependents` is
/// `state::dependent_entries`, only its decisions are read. `cross_file_headings` is
/// `depends::cross_file_heading_index`, the one reading by which a name is
/// a heading or an identifier. A named decision that is superseded is
/// skipped, no fault: the command that superseded it took the line out
/// once it reached nothing current (`actions::spent`).
pub fn reach(
    terms: &[Term],
    records: &[RecordFile],
    dependents: &[DependentEntry],
    cross_file_headings: &HashMap<String, Vec<(String, String)>>,
    led: &Ledger,
) -> Reach {
    let phrases = phrases_of(terms);
    // The pairs `(word lowercased, term id)` of each current decision, in
    // the order `dependents` lists the decisions.
    let pairings: Vec<(&str, Vec<(String, &str)>)> = dependents
        .iter()
        .filter_map(|d| match &d.source {
            DependentSource::Decision(e) => Some((
                e.id.as_deref()?,
                d.pairs
                    .iter()
                    .map(|(w, u)| (w.to_lowercase(), u.as_str()))
                    .collect(),
            )),
            _ => None,
        })
        .collect();

    let mut entries: Vec<(TermReach, Vec<Named>)> = terms
        .iter()
        .enumerate()
        .filter(|(_, t)| !t.replaced.is_empty())
        .map(|(term, t)| {
            let (lines, named) = lines_of(t, &phrases, &pairings, cross_file_headings, led);
            (TermReach { term, lines }, named)
        })
        .collect();

    // What each line writes in each decision it reaches: one pass over the
    // text of the decision for every line that reaches it.
    let sections: HashMap<&str, (&RecordFile, &Section)> = records
        .iter()
        .flat_map(|rf| {
            rf.sections
                .iter()
                .filter_map(move |s| Some((s.id.as_deref()?, (rf, s))))
        })
        .collect();
    let mut kept: HashMap<String, BTreeSet<(String, String)>> = HashMap::new();
    let mut reaching: BTreeMap<String, Vec<(usize, usize)>> = BTreeMap::new();
    for (e, (tr, _)) in entries.iter().enumerate() {
        for (l, lr) in tr.lines.iter().enumerate() {
            for id in &lr.reached {
                reaching.entry(id.clone()).or_default().push((e, l));
            }
        }
    }
    for (id, who) in reaching {
        let Some((rf, sec)) = sections.get(id.as_str()) else {
            continue;
        };
        let texts: Vec<String> = who
            .iter()
            .map(|&(e, l)| {
                let (tr, _) = &entries[e];
                text_of(&terms[tr.term].replaced[tr.lines[l].index])
            })
            .collect();
        let pass = SectionPass::of(&rf.lines, sec, &texts);
        let mut firsts: HashMap<&str, usize> = HashMap::new();
        let mut any_wrote = false;
        for (k, &(e, l)) in who.iter().enumerate() {
            // A line of a text an earlier line holds too is the earlier
            // line's place (`ReachedTwice`).
            let first = *firsts.entry(texts[k].as_str()).or_insert(k);
            let (tr, named) = &mut entries[e];
            if pass.written.contains(&first) {
                any_wrote = true;
                tr.lines[l].wrote.push(id.clone());
            } else if let Some((_, text)) = named[l].iter().find(|(n, _)| *n == id) {
                tr.lines[l]
                    .faults
                    .push(Fault::NamedNotHolding(text.clone()));
            }
        }
        if any_wrote {
            kept.insert(id, pass.kept());
        }
    }
    Reach {
        entries: entries.into_iter().map(|(tr, _)| tr).collect(),
        kept,
    }
}

/// A decision a line names: its identifier and the name as written.
type Named = Vec<(String, String)>;

/// A `replaced:` line that writes in a decision, with the term whose entry
/// holds it: what `rewrite` reads of `reach`.
pub type Writing<'a> = (&'a Term, &'a Replaced);

/// The text of a line, trimmed and lowercased: the phrase it stands for.
fn text_of(r: &Replaced) -> String {
    r.word.trim().to_lowercase()
}

/// What a phrase of a pass stands for.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Tag {
    /// The text of the line at this index.
    Line(usize),
    /// A word the decision pairs, to the term with this identifier.
    Word(String),
}

/// The text of a decision (its section without the `terms:` line) read over
/// two kinds of phrase at once (per "What does write the word a line of a
/// term's entry names?", b23d52fe A, and "What does a line take where two
/// texts of one entry meet in a decision?", d6a58d0f A): the text of each
/// line that reaches it and the words its own `terms:` line pairs. The
/// longer phrase takes a place (`terms::spans`), and a line's text takes it
/// from a paired word of the same text. A span of a line is written, a span
/// of a paired word is left.
struct SectionPass {
    /// The decision's pairs as its `terms:` line holds them.
    pairs: Vec<(String, String)>,
    chars: Vec<char>,
    spans: Vec<Span<Tag>>,
    /// The indices of the texts that stand as a place of the text.
    written: HashSet<usize>,
}

impl SectionPass {
    /// The pass over `sec` of `lines`, for the lowercased `texts` of the
    /// lines that reach it.
    fn of(lines: &[String], sec: &Section, texts: &[String]) -> SectionPass {
        let pairs: Vec<(String, String)> = sec
            .terms_line
            .and_then(|tl| parse_terms_line(lines[tl].trim_end()))
            .unwrap_or_default();
        let mut phrases: Vec<(String, Tag)> = texts
            .iter()
            .enumerate()
            .map(|(i, t)| (t.clone(), Tag::Line(i)))
            .collect();
        phrases.extend(
            pairs
                .iter()
                .map(|(w, t)| (w.to_lowercase(), Tag::Word(t.clone()))),
        );
        let text = state::section_text_excluding_terms_line(lines, sec);
        let spans = spans(&text, &phrases);
        let written = spans
            .iter()
            .filter_map(|s| match s.id {
                Tag::Line(k) => Some(k),
                Tag::Word(_) => None,
            })
            .collect();
        SectionPass {
            spans,
            chars: text.chars().collect(),
            pairs,
            written,
        }
    }

    /// The pairs of the decision's `terms:` line whose word still stands as
    /// a place of the text written, `(word lowercased, term identifier)`:
    /// the one reading of which pairs the written decision keeps.
    fn kept(&self) -> BTreeSet<(String, String)> {
        self.spans
            .iter()
            .filter_map(|s| match &s.id {
                Tag::Word(term) => Some((s.phrase.clone(), term.clone())),
                Tag::Line(_) => None,
            })
            .collect()
    }
}

/// The lines of the section that holds the decision `o` in another word
/// (per "What does write the word a line of a term's entry names?",
/// b23d52fe A, "What does a line of a term's entry hold?", 2aeb2a98 A, and
/// "What does the decision written in another word keep of the one it
/// supersedes?", e4a046f8 A): the heading and the body of `o` with each
/// place the text of a line of `replacing` stands in put that line's text
/// (the case of the first letter kept), the depends line as it is, a
/// `supersedes:` line naming `o`, the identifier `new_id`, a `terms:` line,
/// and the answer line of `o`. No `blame:` line (per "What does a question
/// that supersedes a decision carry of a blame file?", 27ce61b1 A), no
/// reader line and no `supersedes:` line of `o`.
///
/// The places are those of one `SectionPass`: the longer text takes a place
/// (d6a58d0f A), a word of a term `o` pairs that is no line's text stays,
/// and text that stands as no place of a line, as the verb in "to run" for
/// a line of "a run", is never touched. The `terms:` line holds the old
/// pairs whose word still stands as a place of the written text, and a pair
/// for each word of a term that a text put in holds (per 6108b8b2 A, an
/// answered decision keeps its pairing, and 0bf93fd0 A, a pair of a word no
/// longer there would hold back a retire). `lines` are the lines of the
/// file holding `o` at `sec`.
pub fn rewrite(
    lines: &[String],
    sec: &Section,
    replacing: &[Writing],
    phrases: &[(String, String)],
    new_id: &str,
) -> Vec<String> {
    let texts: Vec<String> = replacing.iter().map(|(_, r)| text_of(r)).collect();
    let pass = SectionPass::of(lines, sec, &texts);
    let chars = &pass.chars;
    let mut written = String::new();
    let mut at = 0;
    let mut added: BTreeSet<(String, String)> = BTreeSet::new();
    for span in &pass.spans {
        let k = match &span.id {
            Tag::Line(k) => *k,
            Tag::Word(_) => continue,
        };
        let put = replacing[k].1.put.trim();
        written.extend(&chars[at..span.start]);
        let mut put_chars = put.chars();
        match put_chars.next() {
            Some(first) if chars[span.start].is_uppercase() => {
                written.extend(first.to_uppercase());
                written.extend(put_chars);
            }
            _ => written.push_str(put),
        }
        at = span.end;
        added.extend(spans(put, phrases).into_iter().map(|s| (s.phrase, s.id)));
    }
    written.extend(&chars[at..]);

    let kept = pass.kept();
    let new_pairs: BTreeSet<(String, String)> = pass
        .pairs
        .iter()
        .filter(|(w, t)| kept.contains(&(w.to_lowercase(), t.clone())))
        .cloned()
        .chain(added)
        .collect();
    let mut body = written.split('\n').map(str::to_string);
    let mut out: Vec<String> = body.next().into_iter().collect();
    out.extend(record::depends_line_at(lines, sec).map(|j| lines[j].trim_end().to_string()));
    out.push(format!(
        "supersedes: {}",
        sec.id.as_deref().unwrap_or_default()
    ));
    out.push(format!("id: {}", new_id));
    out.extend(format_terms_line(
        &new_pairs.into_iter().collect::<Vec<_>>(),
    ));
    out.extend(body);
    out.push(String::new());
    out.extend(
        sec.answer_value
            .as_deref()
            .map(|a| format!("**Answer:** {}", a.trim())),
    );
    out
}

/// Turns each decision a `replaced:` line names by its heading into its
/// identifier, in the lines of the entry named `only` (every entry with
/// `None`), the way approve turns the headings of a `depends:` line; the
/// file is parsed again from the lines it now holds. A name that resolves
/// to no current decision (an identifier of a superseded decision, or a
/// fault `reach` reports) stays as written.
pub fn name_decisions_by_id(
    tf: &mut TermsFile,
    only: Option<&str>,
    cross_file_headings: &HashMap<String, Vec<(String, String)>>,
    led: &Ledger,
) {
    let mut changed = false;
    for t in tf.terms.iter().filter(|t| only.is_none_or(|n| n == t.name)) {
        for r in t.replaced.iter().filter(|r| !r.named.is_empty()) {
            let ids: Vec<String> = supersedes_entries(&r.named, cross_file_headings, led)
                .into_iter()
                .map(|text| resolve_supersedes(&text, cross_file_headings, led).unwrap_or(text))
                .collect();
            if ids.join(", ") != r.named.join(", ") {
                tf.lines[r.line - 1] =
                    format!("replaced: {} = {}; {}", r.word, r.put, ids.join(", "));
                changed = true;
            }
        }
    }
    if changed {
        let reparsed = super::parse(&tf.lines);
        tf.terms = reparsed.terms;
        tf.errors = reparsed.errors;
    }
}

/// The lines of the entry `t`, each with the decisions it names (identifier
/// and name as written), before what each writes is read.
fn lines_of(
    t: &Term,
    phrases: &[(String, String)],
    pairings: &[(&str, Vec<(String, &str)>)],
    cross: &HashMap<String, Vec<(String, String)>>,
    led: &Ledger,
) -> (Vec<LineReach>, Vec<Named>) {
    let tid = t.id.as_deref().unwrap_or_default();
    // The words of the term: its name and aliases as the file holds them,
    // and each word a current decision pairs to it (the pairings are the
    // record of the words the term had).
    let mut words: Vec<(String, String)> = std::iter::once(&t.name)
        .chain(t.aliases.iter())
        .map(|n| n.trim().to_lowercase())
        .filter(|n| !n.is_empty())
        .map(|n| (n, tid.to_string()))
        .collect();
    words.extend(
        pairings
            .iter()
            .flat_map(|(_, pairs)| pairs.iter())
            .filter(|(_, u)| *u == tid)
            .map(|(w, _)| (w.clone(), tid.to_string())),
    );
    let pairing = |word: &str| -> Vec<&str> {
        pairings
            .iter()
            .filter(|(_, pairs)| pairs.iter().any(|(w, u)| w == word && *u == tid))
            .map(|(id, _)| *id)
            .collect()
    };
    // (text lowercased, decision) -> the line that reached it first.
    let mut first: HashMap<(String, String), usize> = HashMap::new();
    let mut out = Vec::new();
    let mut named_out = Vec::new();
    for (index, r) in t.replaced.iter().enumerate() {
        let text = text_of(r);
        // The word the text holds: the longest of its places over the words
        // of the term, the first of equal length.
        let held = spans(&text, &words).into_iter().reduce(|a, b| {
            if b.end - b.start > a.end - a.start {
                b
            } else {
                a
            }
        });
        let mut faults = Vec::new();
        if held.is_none() {
            faults.push(Fault::LeftHoldsNoWord);
        }
        if r.put.trim().to_lowercase() == text {
            faults.push(Fault::PutInIsWord);
        } else if spans(&r.put.trim().to_lowercase(), phrases).is_empty() {
            faults.push(Fault::PutInNoTerm);
        }
        let mut reached: Vec<String> = Vec::new();
        let mut named: Named = Vec::new();
        if r.named.is_empty() {
            let pairing = held
                .as_ref()
                .map(|h| pairing(&h.phrase))
                .unwrap_or_default();
            reached.extend(pairing.iter().map(|id| id.to_string()));
            if reached.is_empty() {
                faults.push(Fault::ReachesNothing);
            }
        }
        for name in supersedes_entries(&r.named, cross, led) {
            match resolve_supersedes(&name, cross, led) {
                Ok(id) => {
                    if !reached.contains(&id) {
                        named.push((id.clone(), name));
                        reached.push(id);
                    }
                }
                Err(SupersedesError::Ambiguous(files)) => {
                    faults.push(Fault::NamedAmbiguous(name, files))
                }
                Err(SupersedesError::NotCurrent) if state::is_superseded(led, &name) => {}
                Err(SupersedesError::NotCurrent) => faults.push(Fault::NamedNotFound(name)),
            }
        }
        for id in &reached {
            match first.get(&(text.clone(), id.clone())) {
                Some(&first_line) => faults.push(Fault::ReachedTwice {
                    decision: id.clone(),
                    first_line,
                }),
                None => {
                    first.insert((text.clone(), id.clone()), r.line);
                }
            }
        }
        out.push(LineReach {
            index,
            reached,
            wrote: Vec::new(),
            faults,
        });
        named_out.push(named);
    }
    (out, named_out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terms::parse;

    fn file(text: &str) -> TermsFile {
        parse(&crate::record::split_lines(text))
    }

    fn reach_of(text: &str) -> Vec<TermReach> {
        reach(
            &file(text).terms,
            &[],
            &[],
            &HashMap::new(),
            &Ledger::default(),
        )
        .entries
    }

    const TWO: &str = "# Terms\n\n\
## apple\nid: 11111111-1111-1111-1111-111111111111\ndefinition: A fruit.\naliases: pome\n\
replaced: pome = fruit\nreplaced: a pome = a fruit\nreplaced: x = x\nreplaced: pome = nothing\n\n\
## fruit\nid: 22222222-2222-2222-2222-222222222222\ndefinition: A thing.\naliases: \n";

    // adr: 2aeb2a98-90d9-4c53-a6c4-7c0ad45cdf84
    // adr: a45bcd34-1d7e-45c9-8a2e-ac9a3f4ca9cc
    #[test]
    fn a_line_holding_no_word_of_its_term_or_putting_in_no_word_of_a_term_is_faulty() {
        let r = reach_of(TWO);
        assert_eq!(r.len(), 1);
        let lines = &r[0].lines;
        assert_eq!(lines.len(), 4);
        // A text of several words holds the word `pome`, and `a fruit`
        // holds the word `fruit`.
        assert_eq!(lines[0].faults, vec![Fault::ReachesNothing]);
        assert_eq!(lines[1].faults, vec![Fault::ReachesNothing]);
        assert_eq!(
            lines[2].faults,
            vec![
                Fault::LeftHoldsNoWord,
                Fault::PutInIsWord,
                Fault::ReachesNothing
            ]
        );
        assert_eq!(
            lines[3].faults,
            vec![Fault::PutInNoTerm, Fault::ReachesNothing]
        );
    }

    const T_SCAN: &str = "11111111-1111-4111-8111-111111111111";
    const T_OTHER: &str = "22222222-2222-4222-8222-222222222222";
    const T_FINDING: &str = "33333333-3333-4333-8333-333333333333";
    const T_PROBE: &str = "44444444-4444-4444-8444-444444444444";
    const T_SCAN_FINDING: &str = "55555555-5555-4555-8555-555555555555";
    const O_ID: &str = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa";
    const S_ID: &str = "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb";

    /// The terms file after the entry of `scanner` was renamed `probe`
    /// (and `scanner finding` kept), with the lines the test gives the
    /// entries.
    fn renamed(extra: &str) -> TermsFile {
        file(&format!(
            "# Terms\n\n\
## probe\nid: {T_SCAN}\ndefinition: A program.\naliases: \nreplaced: scanner = probe\n{extra}\n\
## sensor\nid: {T_OTHER}\ndefinition: A part.\naliases: \n\n\
## finding\nid: {T_FINDING}\ndefinition: A result.\naliases: \n\n\
## scanner finding\nid: {T_SCAN_FINDING}\ndefinition: A result of a probe.\naliases: \n\n\
## sonde\nid: {T_PROBE}\ndefinition: A program.\naliases: \n"
        ))
    }

    /// An answered decision holding the text `body` (after its heading).
    fn answered(heading: &str, terms: &str, body: &str) -> (Vec<String>, Section) {
        let text = format!(
            "# T\n\n### {heading}\ndepends: {T_OTHER}\nsupersedes: 99999999-9999-4999-8999-999999999999\nblame: file 1-2\nid: {O_ID}\nterms: {terms}\nunrelated: x, y\n\n{body}\n\n**Answer:** B\n"
        );
        let lines = crate::record::split_lines(&text);
        let rf = crate::record::build("t.md".into(), "t.md".to_string(), lines.clone());
        (lines, rf.sections[0].clone())
    }

    const BODY: &str = "Problem: the Scanner misses a scanner finding.\nStandard: a scanner is read.\n\n- A) The scanner runs.\n  Why: a scanner runs.\n  Costs: a sensor.\n- B) Not.\n  Why: w.\n  Costs: c.";

    fn rewritten(tf: &TermsFile, heading: &str, terms: &str, body: &str) -> Vec<String> {
        let (lines, sec) = answered(heading, terms, body);
        let replaced = &tf.terms[0].replaced[0];
        rewrite(
            &lines,
            &sec,
            &[(&tf.terms[0], replaced)],
            &phrases_of(&tf.terms),
            S_ID,
        )
    }

    // adr: b23d52fe-5300-4097-a043-c8837cb32a0a
    #[test]
    fn a_word_is_replaced_in_the_heading_and_the_body_with_the_case_of_its_first_letter() {
        let tf = renamed("");
        let terms = format!("scanner={T_SCAN}, scanner finding={T_SCAN_FINDING}, sensor={T_OTHER}");
        let s = rewritten(&tf, "Does a scanner run?", &terms, BODY);
        assert_eq!(s[0], "### Does a probe run?");
        assert!(s.contains(&"Problem: the Probe misses a scanner finding.".to_string()));
        assert!(s.contains(&"Standard: a probe is read.".to_string()));
        assert!(s.contains(&"- A) The probe runs.".to_string()));
        assert!(s.contains(&"  Why: a probe runs.".to_string()));
    }

    // adr: b23d52fe-5300-4097-a043-c8837cb32a0a
    #[test]
    fn a_word_put_in_keeps_the_capitals_the_line_writes() {
        let tf = file(&format!(
            "# Terms\n\n\
## API\nid: {T_SCAN}\ndefinition: A program.\naliases: \nreplaced: scanner = API\n\n\
## sensor\nid: {T_OTHER}\ndefinition: A part.\naliases: \n"
        ));
        let terms = format!("scanner={T_SCAN}, sensor={T_OTHER}");
        let s = rewritten(&tf, "Does a scanner run?", &terms, BODY);
        assert_eq!(s[0], "### Does a API run?");
        assert!(
            s.contains(&"Problem: the API misses a API finding.".to_string()),
            "{s:?}"
        );
        assert_eq!(s[4], format!("terms: api={T_SCAN}, sensor={T_OTHER}"));
    }

    // adr: b23d52fe-5300-4097-a043-c8837cb32a0a
    #[test]
    fn a_word_inside_a_longer_phrase_another_term_holds_is_left() {
        let tf = renamed("");
        let terms = format!("scanner={T_SCAN}, scanner finding={T_SCAN_FINDING}");
        let s = rewritten(&tf, "Does a scanner finding run?", &terms, BODY);
        assert_eq!(s[0], "### Does a scanner finding run?");
        assert!(s.contains(&"Problem: the Probe misses a scanner finding.".to_string()));
    }

    // adr: b23d52fe-5300-4097-a043-c8837cb32a0a
    // adr: e4a046f8-7dbd-4595-8dea-0b69706c0e91
    // adr: 27ce61b1-dc7a-4cc7-b767-26a1a3628510
    #[test]
    fn the_lines_are_those_of_the_decision_in_the_order_a_section_is_written() {
        let tf = renamed("");
        let terms = format!("scanner={T_SCAN}, sensor={T_OTHER}");
        let s = rewritten(&tf, "Does a scanner run?", &terms, BODY);
        assert_eq!(s[1], format!("depends: {T_OTHER}"));
        assert_eq!(s[2], format!("supersedes: {O_ID}"));
        assert_eq!(s[3], format!("id: {S_ID}"));
        assert_eq!(s[4], format!("terms: probe={T_SCAN}, sensor={T_OTHER}"));
        assert_eq!(s[5], "");
        assert_eq!(
            s[s.len() - 2..],
            ["".to_string(), "**Answer:** B".to_string()]
        );
        // No blame line, no reader line, no supersedes line of the old one.
        assert!(!s
            .iter()
            .any(|l| l.starts_with("blame:") || l.starts_with("unrelated:")));
        assert_eq!(s.iter().filter(|l| l.starts_with("supersedes:")).count(), 1);
        // It parses back into a section holding those fields.
        let mut text = vec!["# T".to_string(), String::new()];
        text.extend(s);
        let rf = crate::record::build("t.md".into(), "t.md".to_string(), text);
        let sec = &rf.sections[0];
        assert_eq!(sec.id.as_deref(), Some(S_ID));
        assert_eq!(sec.supersedes, vec![O_ID.to_string()]);
        assert_eq!(sec.answer_letter(), Some('B'));
        assert!(sec.blame.is_empty() && sec.terms_line.is_some());
        assert!(sec.shape_errors.is_empty(), "{:?}", sec.shape_errors);
    }

    // adr: b23d52fe-5300-4097-a043-c8837cb32a0a
    #[test]
    fn a_word_put_in_another_term_moves_the_pair_to_that_term() {
        let mut tf = renamed("");
        tf.terms[0].replaced[0].put = "sonde".to_string();
        let terms = format!("scanner={T_SCAN}, scanner finding={T_SCAN_FINDING}");
        let s = rewritten(&tf, "Does a scanner run?", &terms, BODY);
        assert_eq!(s[0], "### Does a sonde run?");
        assert_eq!(
            s[4],
            format!("terms: scanner finding={T_SCAN_FINDING}, sonde={T_PROBE}")
        );
    }

    // adr: b23d52fe-5300-4097-a043-c8837cb32a0a
    #[test]
    fn lines_of_two_words_are_applied_in_one_pass() {
        let mut tf = renamed("");
        tf.terms[1].replaced.push(Replaced {
            word: "sensor".to_string(),
            put: "sonde".to_string(),
            named: Vec::new(),
            line: 0,
            raw: String::new(),
        });
        let (lines, sec) = answered(
            "Does a scanner run?",
            &format!("scanner={T_SCAN}, sensor={T_OTHER}"),
            BODY,
        );
        let s = rewrite(
            &lines,
            &sec,
            &[
                (&tf.terms[0], &tf.terms[0].replaced[0]),
                (&tf.terms[1], &tf.terms[1].replaced[0]),
            ],
            &phrases_of(&tf.terms),
            S_ID,
        );
        assert!(s.contains(&"  Costs: a sonde.".to_string()));
        assert!(s.contains(&"  Why: a probe runs.".to_string()));
        assert_eq!(s[4], format!("terms: probe={T_SCAN}, sonde={T_PROBE}"));
    }

    /// The entry `scanner mode` with the lines `lines`, beside the term
    /// `integration action`.
    fn merged(lines: &str) -> TermsFile {
        file(&format!(
            "# Terms\n\n\
## scanner mode\nid: {T_SCAN}\ndefinition: A way a scanner works.\naliases: scanner modes, mode\n{lines}\n\
## integration action\nid: {T_OTHER}\ndefinition: A step of an integration.\naliases: integration actions\n"
        ))
    }

    fn written_in(tf: &TermsFile, which: &[usize], terms: &str, body: &str) -> Vec<String> {
        let (lines, sec) = answered("Does a scanner mode run?", terms, body);
        let replacing: Vec<Writing> = which
            .iter()
            .map(|&i| (&tf.terms[0], &tf.terms[0].replaced[i]))
            .collect();
        rewrite(&lines, &sec, &replacing, &phrases_of(&tf.terms), S_ID)
    }

    const MODE_BODY: &str = "Problem: a mode runs.\nStandard: the scanner mode is read.\n\n- A) A scanner mode is chosen to run a mode.\n  Why: Scanner mode wins.\n  Costs: the mode.\n- B) Not.\n  Why: w.\n  Costs: c.";

    // adr: 2aeb2a98-90d9-4c53-a6c4-7c0ad45cdf84
    // adr: d6a58d0f-ed15-4faa-9300-038d149e9203
    // adr: 8fe9ed40-551a-4ccb-b0d9-3f9e7b7b9a0f
    #[test]
    fn a_text_is_written_where_it_stands_the_longer_text_wins_and_an_unpaired_place_is_written() {
        let tf = merged(
            "replaced: a scanner mode = an integration action\nreplaced: scanner mode = integration action\nreplaced: a mode = an integration action\nreplaced: mode = integration action\n",
        );
        let terms = format!("scanner mode={T_SCAN}");
        let s = written_in(&tf, &[0, 1, 2, 3], &terms, MODE_BODY);
        // The unpaired "a mode" and "mode" are written too; "to run" is no
        // place of any line.
        assert!(
            s.contains(&"Problem: an integration action runs.".to_string()),
            "{s:?}"
        );
        assert!(s.contains(&"Standard: the integration action is read.".to_string()));
        assert!(s.contains(
            &"- A) An integration action is chosen to run an integration action.".to_string()
        ));
        assert!(s.contains(&"  Why: Integration action wins.".to_string()));
        assert!(s.contains(&"  Costs: the integration action.".to_string()));
        // The pair of the word is gone with its places; the new word is paired.
        assert_eq!(s[4], format!("terms: integration action={T_OTHER}"));
    }

    // adr: b23d52fe-5300-4097-a043-c8837cb32a0a
    // adr: 6108b8b2-911e-443b-abe0-4c6f8b407384
    #[test]
    fn a_pair_whose_word_still_stands_in_the_text_is_kept() {
        let tf = merged("replaced: a scanner mode = an integration action\n");
        let terms = format!("scanner mode={T_SCAN}");
        let s = written_in(&tf, &[0], &terms, MODE_BODY);
        assert!(s.contains(&"Standard: the scanner mode is read.".to_string()));
        assert_eq!(
            s[4],
            format!("terms: integration action={T_OTHER}, scanner mode={T_SCAN}")
        );
    }
}
