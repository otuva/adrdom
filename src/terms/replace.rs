//! What the `replaced:` lines of a term's entry reach, and what is wrong
//! with a line. Pure: it reads the entry, the pairings of the current
//! decisions and the ledger's states, and writes nothing.

use super::{format_terms_line, parse_terms_line, phrase_lookup, spans, Replaced, Term, TermsFile};
use crate::depends::{resolve_supersedes, supersedes_entries, SupersedesError};
use crate::ledger::Ledger;
use crate::record::{self, Section};
use crate::state::{self, DependentEntry, DependentSource};
use std::collections::HashMap;

/// What is wrong with one `replaced:` line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
    /// The word put in is a word of no term that is not retired (per "What
    /// does a line of a term's entry put in the place of a word?", c0ad4052
    /// A: a word of the same term or of another term).
    PutInNoTerm,
    /// The word put in is the word it replaces, which is no other word (per
    /// "What does let a word leave a term while a decision pairs it?",
    /// a45bcd34 A).
    PutInIsWord,
    /// A decision the line names, as written, is no decision that stands
    /// and no decision that is superseded.
    NamedNotFound(String),
    /// The heading of a decision the line names, as written, is the heading
    /// of decisions in more than one topic file (the files, sorted).
    NamedAmbiguous(String, Vec<String>),
    /// A current decision the line names, as written, does not pair the
    /// word to the term.
    NamedNotPairing(String),
    /// The decision (its identifier) is reached by this line and by the
    /// earlier line at `first_line`, which replaces the same word (per
    /// "What does bound the decisions a line of a term's entry reaches?",
    /// 5742d0d1 A).
    ReachedTwice { decision: String, first_line: usize },
    /// The line names no decision and no current decision pairs its word to
    /// the term.
    ReachesNothing,
}

/// One `replaced:` line, what it reaches and what is wrong with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineReach {
    /// Index into the entry's `replaced`.
    pub index: usize,
    /// The identifiers of the current decisions the line reaches: those it
    /// names that pair its word to the term, or, with none named, every
    /// current decision that pairs the word to the term (per 5742d0d1 A).
    pub reached: Vec<String>,
    pub faults: Vec<Fault>,
}

/// The lines of one term's entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TermReach {
    /// Index into the terms.
    pub term: usize,
    pub lines: Vec<LineReach>,
}

/// The reach of every entry of `terms` that holds a `replaced:` line, in file
/// order. `dependents` is `state::dependent_entries`; only its decisions
/// are read. `cross_file_headings` is `depends::cross_file_heading_index`,
/// the one reading by which a name is a heading or an identifier. A named
/// decision that is superseded is done, no fault: the line stays until its
/// entry is rewritten.
pub fn reach(
    terms: &[Term],
    dependents: &[DependentEntry],
    cross_file_headings: &HashMap<String, Vec<(String, String)>>,
    led: &Ledger,
) -> Vec<TermReach> {
    let lookup = phrase_lookup(terms);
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

    terms
        .iter()
        .enumerate()
        .filter(|(_, t)| !t.replaced.is_empty())
        .map(|(term, t)| TermReach {
            term,
            lines: lines_of(t, &lookup, &pairings, cross_file_headings, led),
        })
        .collect()
}

/// A `replaced:` line that reaches a decision, with the term whose entry
/// holds it: what `rewrite` reads of `reach`.
pub type Reaching<'a> = (&'a Term, &'a Replaced);

/// The lines of the section that holds the decision `o` in another word
/// (per "What does write the word a line of a term's entry names?",
/// b23d52fe A, and "What does the decision written in another word keep of
/// the one it supersedes?", e4a046f8 A): the heading and the body of `o`
/// with each place its own pairing reads as the word of a line of
/// `replacing` put in that line's word (the case of the first letter kept),
/// the depends line as it is, a `supersedes:` line naming `o`, the
/// identifier `new_id`, a `terms:` line with each pair of such a word
/// turned to the word put in and the term it names in `terms`, and the
/// answer line of `o`. No `blame:` line (per "What does a question that
/// supersedes a decision carry of a blame file?", 27ce61b1 A), no reader
/// line and no `supersedes:` line of `o`. The places are those
/// `terms::spans` finds in the text ask resolves (`o`'s text without its
/// `terms:` line), over the pairs of `o`'s own `terms:` line alone, so a
/// word inside a longer phrase `o` pairs is left as it is. A line whose
/// word put in names no term of `terms` changes nothing. `lines` are the
/// lines of the file holding `o` at `sec`.
pub fn rewrite(
    lines: &[String],
    sec: &Section,
    replacing: &[Reaching],
    terms: &[Term],
    new_id: &str,
) -> Vec<String> {
    let lookup = phrase_lookup(terms);
    // (word lowercased, term id) -> (word put in as the line writes it, its
    // term id).
    let swaps: HashMap<(String, String), (String, String)> = replacing
        .iter()
        .filter_map(|(t, r)| {
            let put = r.put.trim();
            let to = lookup.get(&put.to_lowercase())?;
            Some((
                (r.word.to_lowercase(), t.id.clone()?),
                (put.to_string(), to.clone()),
            ))
        })
        .collect();
    let swap_of = |word: &str, term: &str| swaps.get(&(word.to_string(), term.to_string()));

    let pairs: Vec<(String, String)> = sec
        .terms_line
        .and_then(|tl| parse_terms_line(lines[tl].trim_end()))
        .unwrap_or_default();
    let phrases: Vec<(String, String)> = pairs
        .iter()
        .map(|(w, t)| (w.to_lowercase(), t.clone()))
        .collect();
    let text = state::section_text_excluding_terms_line(lines, sec);
    let chars: Vec<char> = text.chars().collect();
    let mut written = String::new();
    let mut at = 0;
    for span in spans(&text, &phrases) {
        let Some((put, _)) = swap_of(&span.phrase, &span.id) else {
            continue;
        };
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
    }
    written.extend(&chars[at..]);

    let new_pairs: std::collections::BTreeSet<(String, String)> = pairs
        .into_iter()
        .map(|(w, t)| match swap_of(&w.to_lowercase(), &t) {
            Some((put, to)) => (put.to_lowercase(), to.clone()),
            None => (w, t),
        })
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

fn lines_of(
    t: &Term,
    lookup: &HashMap<String, String>,
    pairings: &[(&str, Vec<(String, &str)>)],
    cross: &HashMap<String, Vec<(String, String)>>,
    led: &Ledger,
) -> Vec<LineReach> {
    let tid = t.id.as_deref().unwrap_or_default();
    let pairing = |word: &str| -> Vec<&str> {
        pairings
            .iter()
            .filter(|(_, pairs)| pairs.iter().any(|(w, u)| w == word && *u == tid))
            .map(|(id, _)| *id)
            .collect()
    };
    // (word lowercased, decision) -> the line that reached it first.
    let mut first: HashMap<(String, String), usize> = HashMap::new();
    let mut out = Vec::new();
    for (index, r) in t.replaced.iter().enumerate() {
        let word = r.word.to_lowercase();
        let pairing = pairing(&word);
        let mut faults = Vec::new();
        if r.put.to_lowercase() == word {
            faults.push(Fault::PutInIsWord);
        } else if !lookup.contains_key(&r.put.to_lowercase()) {
            faults.push(Fault::PutInNoTerm);
        }
        let mut reached: Vec<String> = Vec::new();
        if r.named.is_empty() {
            reached.extend(pairing.iter().map(|id| id.to_string()));
            if reached.is_empty() {
                faults.push(Fault::ReachesNothing);
            }
        }
        for text in supersedes_entries(&r.named, cross, led) {
            match resolve_supersedes(&text, cross, led) {
                Ok(id) if pairing.contains(&id.as_str()) => {
                    if !reached.contains(&id) {
                        reached.push(id);
                    }
                }
                Ok(_) => faults.push(Fault::NamedNotPairing(text)),
                Err(SupersedesError::Ambiguous(files)) => {
                    faults.push(Fault::NamedAmbiguous(text, files))
                }
                Err(SupersedesError::NotCurrent) if state::is_superseded(led, &text) => {}
                Err(SupersedesError::NotCurrent) => faults.push(Fault::NamedNotFound(text)),
            }
        }
        for id in &reached {
            match first.get(&(word.clone(), id.clone())) {
                Some(&first_line) => faults.push(Fault::ReachedTwice {
                    decision: id.clone(),
                    first_line,
                }),
                None => {
                    first.insert((word.clone(), id.clone()), r.line);
                }
            }
        }
        out.push(LineReach {
            index,
            reached,
            faults,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terms::parse;

    fn file(text: &str) -> TermsFile {
        parse(&crate::record::split_lines(text))
    }

    fn reach_of(text: &str) -> Vec<TermReach> {
        reach(&file(text).terms, &[], &HashMap::new(), &Ledger::default())
    }

    const TWO: &str = "# Terms\n\n\
## apple\nid: 11111111-1111-1111-1111-111111111111\ndefinition: A fruit.\naliases: \n\
replaced: pome = fruit\nreplaced: pome = fruit\nreplaced: x = x\n\n\
## fruit\nid: 22222222-2222-2222-2222-222222222222\ndefinition: A thing.\naliases: \n";

    #[test]
    fn a_line_putting_in_no_word_of_a_term_or_its_own_word_is_faulty() {
        let r = reach_of(TWO);
        assert_eq!(r.len(), 1);
        let lines = &r[0].lines;
        assert_eq!(lines.len(), 3);
        assert!(!lines[0].faults.contains(&Fault::PutInNoTerm));
        assert_eq!(lines[0].faults, vec![Fault::ReachesNothing]);
        assert_eq!(
            lines[2].faults,
            vec![Fault::PutInIsWord, Fault::ReachesNothing]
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
        rewrite(&lines, &sec, &[(&tf.terms[0], replaced)], &tf.terms, S_ID)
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
            &tf.terms,
            S_ID,
        );
        assert!(s.contains(&"  Costs: a sonde.".to_string()));
        assert!(s.contains(&"  Why: a probe runs.".to_string()));
        assert_eq!(s[4], format!("terms: probe={T_SCAN}, sonde={T_PROBE}"));
    }
}
