use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::ops::Range;
use std::path::Path;
use unicode_normalization::UnicodeNormalization;

/// Where the hashed ban list lives, relative to the repo root: the one
/// constant for this path (defined in `repo.rs` alongside every other
/// governed path), used by every site that reads or writes it (`ban`,
/// `unban`, `check --banned`, `terms_refusals`, `install`).
pub use crate::repo::BAN_LIST;

/// A word of a text as `ban`, `unban` and the scan all read it.
struct Word {
    /// The 1-based line it stands on.
    line: usize,
    /// The bytes of the text it spans.
    span: Range<usize>,
    /// The word with its case folded.
    folded: String,
}

/// Every word of `text` in order. A word is `text::word_spans`' (a maximal
/// run of alphanumerics), so whatever stands between two words, a space, a
/// mark or a line end, is part of neither.
fn words_of(text: &str) -> Vec<Word> {
    let (mut line, mut read) = (1, 0);
    crate::text::word_spans(text)
        .into_iter()
        .map(|span| {
            line += text[read..span.start].matches('\n').count();
            read = span.start;
            Word {
                line,
                folded: folded(&text[span.clone()]),
                span,
            }
        })
        .collect()
}

/// `word` with its case folded: each letter and its marks one character,
/// lowercased, and the four letters I, ı, İ and i one letter. Which of them is the capital of which depends on the
/// language, and a text does not say its own: lowercased alone, a phrase in
/// capitals is another phrase than the same one in small letters.
fn folded(word: &str) -> String {
    // Nearly every word of a repository, and the fold below changes no more
    // of it than this.
    if word.is_ascii() {
        return word.to_ascii_lowercase();
    }
    let composed: String = word.nfc().collect();
    composed
        .to_lowercase()
        .chars()
        // The mark the lowercase of İ holds beside its i.
        .filter(|c| *c != '\u{307}')
        .map(|c| if c == '\u{131}' { 'i' } else { c })
        .collect()
}

/// The hash of the phrase `words` make in a row: the words alone, one space
/// between each two, whatever stood between them in the text.
fn hash_of(words: &[Word]) -> String {
    let words: Vec<&str> = words.iter().map(|w| w.folded.as_str()).collect();
    crate::record::sha256_hex(&words.join(" "))
}

/// One banned phrase as the ban list and the ledger hold it.
///
/// The order is the ban list's own (per "Does the tool write the ban list in
/// one fixed order?"): by hash, and within a hash by what the entry carries.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Entry {
    pub hash: String,
    /// How many words the phrase holds. `None` for a line or a ledger row
    /// that holds no number: `check` reports it, and the scan, which hashes
    /// runs of the lengths the list holds, cannot look for its phrase.
    pub words: Option<usize>,
    /// The identifier of the term it was banned under with `--term`.
    pub term: Option<String>,
}

impl Entry {
    /// The entry of the phrase `line` holds, banned under `term`; `None`
    /// when the line holds no word, and so no phrase.
    pub fn of_phrase(line: &str, term: Option<String>) -> Option<Entry> {
        let words = words_of(line);
        (!words.is_empty()).then(|| Entry {
            hash: hash_of(&words),
            words: Some(words.len()),
            term,
        })
    }

    /// The entry of `hash` from what is written beside it, the form
    /// `carried` writes: the rest of a ban-list line, or the `detail` column
    /// of a `banned` row.
    pub fn read(hash: &str, carried: &str) -> Entry {
        let carried = carried.trim();
        let (first, rest) = carried.split_once(' ').unwrap_or((carried, ""));
        let (words, term) = match first.parse::<usize>() {
            Ok(n) => (Some(n), rest.trim()),
            Err(_) => (None, carried),
        };
        Entry {
            hash: hash.to_string(),
            words,
            term: (!term.is_empty()).then(|| term.to_string()),
        }
    }

    /// What is written beside the hash, on its line of the ban list and in
    /// the `detail` column of its `banned` row alike: the number of words,
    /// then the identifier of the term when there is one. The ledger holds
    /// all a line of the list does, so the list can be written from the
    /// ledger alone (per "Does the tool rewrite the ban list from the
    /// ledger?").
    pub fn carried(&self) -> String {
        let words = self.words.map(|n| n.to_string());
        let parts: Vec<&str> = words.iter().chain(&self.term).map(String::as_str).collect();
        parts.join(" ")
    }
}

/// The opening of `hash`, by which a line names a ban.
pub fn opening(hash: &str) -> &str {
    hash.get(..12).unwrap_or(hash)
}

/// What `ban` or `unban` was given on its input: one phrase a line, each with
/// the 1-based line it stands on. A blank line gives nothing.
pub struct Given {
    pub phrases: Vec<(usize, Entry)>,
    /// What is wrong with the input, by the line it is said of: a line that
    /// holds text and no word, or an input that holds no phrase at all.
    pub faults: BTreeMap<usize, String>,
}

impl Given {
    /// Reads `input`, each phrase under `term`; `next` is the move that
    /// clears a fault.
    pub fn read(input: &str, term: Option<&str>, next: &crate::msg::Next) -> Given {
        let mut given = Given {
            phrases: Vec::new(),
            faults: BTreeMap::new(),
        };
        for (n, line) in (1..).zip(input.lines()) {
            match Entry::of_phrase(line, term.map(str::to_string)) {
                Some(phrase) => given.phrases.push((n, phrase)),
                None if line.trim().is_empty() => {}
                None => {
                    let fault = crate::msg::input_line_without_word(n, next.clone());
                    given.faults.insert(n, fault);
                }
            }
        }
        if given.phrases.is_empty() && given.faults.is_empty() {
            let fault = crate::msg::no_phrase_given(next.clone());
            given.faults.insert(1, fault);
        }
        given
    }
}

/// Every line of the ban list at `path`, in file order.
pub fn read_entries(path: &Path) -> Vec<Entry> {
    parse_entries(&fs::read_to_string(path).unwrap_or_default())
}

/// Parses ban-list entries straight from `content`, without touching the
/// filesystem: what `read_entries` does after its own
/// `fs::read_to_string`, split out so a caller reading through
/// `repo::Source` (`check`, so a staged edit to the ban list is judged
/// too) doesn't have to write the bytes to a temp file first.
pub fn parse_entries(content: &str) -> Vec<Entry> {
    content
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| {
            let (hash, carried) = l.split_once(' ').unwrap_or((l, ""));
            Entry::read(hash, carried)
        })
        .collect()
}

/// Like `read_entries`, but through `source` (per "Does check at a commit
/// read the staged files?"): a staged edit to the ban list is judged, not
/// whatever is left on disk. Every caller that scans on `check`'s behalf
/// (directly or through `terms_refusals`) reads the list this way; every
/// other caller (`approve`) keeps calling `read_entries`, which always wants
/// the working tree.
pub fn read_entries_via(root: &Path, source: &crate::repo::Source) -> Vec<Entry> {
    parse_entries(&source.read(root, BAN_LIST).unwrap_or_default())
}

/// One place a banned phrase stands: the 1-based line of the scanned text
/// its first word is on, and the name of the term it was banned under, when
/// its entry carries an identifier that still names a term.
pub struct Hit {
    pub line: usize,
    pub term: Option<String>,
}

/// Banned phrases as the scan looks them up.
pub struct Scan {
    /// The term identifier of each hash, if any.
    terms: HashMap<String, Option<String>>,
    /// The numbers of words the phrases hold, each once: the scan hashes
    /// runs of these lengths and no other (per "Does a line of the ban list
    /// hold the number of words of its phrase?").
    lengths: BTreeSet<usize>,
}

impl Scan {
    pub fn of(entries: Vec<Entry>) -> Scan {
        Scan {
            lengths: entries.iter().filter_map(|e| e.words).collect(),
            terms: entries.into_iter().map(|e| (e.hash, e.term)).collect(),
        }
    }

    /// The one banned-phrase scan: every place in `text` a banned phrase
    /// stands, its words in a row, whatever stands between them and
    /// whichever lines they are on. In the order of the text, each phrase
    /// once for a line it begins on. `terms` names a hit's term by its
    /// identifier; pass `&[]` when no terms file applies (a hit then never
    /// carries a name).
    ///
    /// Lazy: a caller that only acts on whether a phrase is there at all
    /// takes the first hit, and the rest of the text is never hashed.
    pub fn hits<'a>(
        &'a self,
        text: &str,
        terms: &'a [crate::terms::Term],
    ) -> impl Iterator<Item = Hit> + 'a {
        let words = self.words_of(text);
        let mut seen: HashSet<(usize, String)> = HashSet::new();
        self.runs(words.len()).filter_map(move |run| {
            let run = &words[run];
            let hash = hash_of(run);
            let term = self.terms.get(&hash)?;
            let line = run.first()?.line;
            if !seen.insert((line, hash)) {
                return None;
            }
            let term = term.as_deref().and_then(|id| {
                terms
                    .iter()
                    .find(|t| t.id.as_deref() == Some(id))
                    .map(|t| t.name.clone())
            });
            Some(Hit { line, term })
        })
    }

    /// `text` with every word of a banned phrase in it put out of sight: what
    /// a line that names a path or a heading prints of it, since a hit never
    /// prints the matched text (per "What does the ban scan read?").
    pub fn masked(&self, text: &str) -> String {
        let words = self.words_of(text);
        let hidden: BTreeSet<usize> = self
            .runs(words.len())
            .filter(|run| self.terms.contains_key(&hash_of(&words[run.clone()])))
            .flatten()
            .collect();
        let mut out = String::with_capacity(text.len());
        let mut read = 0;
        for span in hidden.into_iter().map(|i| &words[i].span) {
            out.push_str(&text[read..span.start]);
            out.push_str("***");
            read = span.end;
        }
        out.push_str(&text[read..]);
        out
    }

    /// The words of `text`; none are read when nothing is looked for.
    fn words_of(&self, text: &str) -> Vec<Word> {
        if self.lengths.is_empty() {
            Vec::new()
        } else {
            words_of(text)
        }
    }

    /// Every run of a text of `words` words that is as long as a phrase
    /// looked for, in the order of the text.
    fn runs(&self, words: usize) -> impl Iterator<Item = Range<usize>> + '_ {
        (0..words)
            .flat_map(|start| self.lengths.iter().map(move |n| start..start + n))
            .filter(move |run| run.end <= words)
    }
}

/// The `banned` row of every phrase the ledger says is banned now (per "Does
/// the tool rewrite the ban list from the ledger?" and "Does check hold the
/// ban list equal to the ledger?"), the oldest first: for each hash that ever
/// carries a `banned` or `unbanned` row, its latest such row -- by the
/// ledger's own order (`ledger::parse` already sorts `rows` by time, never by
/// file position) -- kept only when that latest row is `banned`. The one
/// reading of "banned now": `check`, `ban`, `unban`, `ban --rebuild` and
/// `show --bans` can never disagree about it.
pub fn rows(led: &crate::ledger::Ledger) -> Vec<&crate::ledger::Row> {
    let mut latest: HashMap<&str, &crate::ledger::Row> = HashMap::new();
    for row in &led.rows {
        if row.event == "banned" || row.event == "unbanned" {
            latest.insert(&row.hash, row);
        }
    }
    let mut rows: Vec<&crate::ledger::Row> = latest
        .into_values()
        .filter(|row| row.event == "banned")
        .collect();
    rows.sort_by(|a, b| (&a.time, &a.hash).cmp(&(&b.time, &b.hash)));
    rows
}

/// `rows`, each as the entry of the ban list its `detail` column carries.
pub fn currently_banned(led: &crate::ledger::Ledger) -> Vec<Entry> {
    rows(led)
        .into_iter()
        .map(|row| Entry::read(&row.hash, &row.detail))
        .collect()
}

/// The exact bytes `write_sorted` writes for `entries` -- in `Entry`'s own
/// order, then deduplicated to one line per hash -- without touching the
/// filesystem: `write_list` compares it with the file first.
///
/// When two entries share one hash under different term uuids -- two
/// branches banning the same phrase under two different `--term` calls, then
/// merging -- which one survives can't depend on the order `entries` arrives
/// in, or the file a merge produces would depend on which side's row a
/// text merge happened to keep first. So entries are sorted by hash and
/// then, within a hash, by what they carry (no uuid first), before
/// `dedup_by` keeps the first of each hash: the same input, in any order,
/// always keeps the same uuid.
pub fn sorted_content(entries: &[Entry]) -> String {
    let mut entries = entries.to_vec();
    entries.sort();
    entries.dedup_by(|a, b| a.hash == b.hash);
    entries
        .iter()
        .map(|e| format!("{}\n", format!("{} {}", e.hash, e.carried()).trim_end()))
        .collect()
}

/// Rewrites the whole ban list at `path` to `sorted_content(&entries)` (per
/// "Does the tool write the ban list in one fixed order?"): one line per
/// entry, no duplicate hashes.
pub fn write_sorted(path: &Path, entries: Vec<Entry>) -> std::io::Result<()> {
    fs::write(path, sorted_content(&entries))
}

/// Writes the ban list of `root` as what its ledger says is banned now,
/// unless it already holds exactly that: whether it wrote. A list missing or
/// unreadable is written, conflict markers from a merge are written over. The
/// one way the list is ever changed: `ban` and `unban` write their rows first
/// and call this, and `ban --rebuild` calls it alone (per "Does the tool
/// rewrite the ban list from the ledger?").
pub fn write_list(root: &Path) -> std::io::Result<bool> {
    let led = crate::ledger::read(&root.join(crate::repo::LEDGER_PATH));
    let entries = currently_banned(&led);
    let path = root.join(BAN_LIST);
    if fs::read_to_string(&path).ok() == Some(sorted_content(&entries)) {
        return Ok(false);
    }
    write_sorted(&path, entries)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scan(phrases: &[&str]) -> Scan {
        Scan::of(
            phrases
                .iter()
                .filter_map(|p| Entry::of_phrase(p, None))
                .collect(),
        )
    }

    fn lines(phrases: &[&str], text: &str) -> Vec<usize> {
        scan(phrases).hits(text, &[]).map(|h| h.line).collect()
    }

    // adr: b2015069-81b4-4439-b139-cfb96b82d053
    #[test]
    fn a_phrase_is_found_whatever_stands_between_its_words() {
        for text in [
            "an alpha beta here",
            "Alpha, BETA",
            "alpha-beta",
            "\"alpha beta\"",
            "`alpha` beta",
            "alpha  \t beta",
        ] {
            assert_eq!(lines(&["alpha beta"], text), vec![1], "{:?}", text);
        }
        for text in ["alpha", "beta alpha", "alpha or beta", "alphabeta"] {
            assert!(lines(&["alpha beta"], text).is_empty(), "{:?}", text);
        }
    }

    #[test]
    fn a_phrase_over_a_line_end_is_named_by_the_line_it_begins_on() {
        assert_eq!(
            lines(&["alpha beta"], "one\n// see alpha\n// beta\n"),
            vec![2]
        );
    }

    #[test]
    fn a_phrase_is_one_hit_for_a_line_and_each_phrase_has_its_own() {
        assert_eq!(lines(&["alpha"], "alpha alpha\nalpha"), vec![1, 2]);
        assert_eq!(lines(&["alpha beta", "beta"], "alpha beta"), vec![1, 1]);
    }

    #[test]
    fn a_line_with_no_word_holds_no_phrase() {
        assert_eq!(Entry::of_phrase("", None), None);
        assert_eq!(Entry::of_phrase(" *** ", None), None);
    }

    #[test]
    fn case_and_marks_are_no_part_of_a_phrase() {
        let one = Entry::of_phrase("alpha beta", None).unwrap();
        assert_eq!(one.words, Some(2));
        assert_eq!(Entry::of_phrase("  Alpha:  Beta. ", None).unwrap(), one);
        // One word, though its lowercase holds a mark that is no letter.
        assert_eq!(
            Entry::of_phrase("\u{130}stanbul", None).unwrap().words,
            Some(1)
        );
    }

    // adr: b2015069-81b4-4439-b139-cfb96b82d053
    #[test]
    fn a_phrase_is_found_in_capitals_whichever_i_its_language_writes() {
        let (small, title, capital) = ("iş bankası", "İş Bankası", "İŞ BANKASI");
        // What a program that knows no Turkish makes of the title in small
        // letters: an i and its dot, two characters.
        let lowered = title.to_lowercase();
        // And each letter written apart from its marks.
        let apart: String = title.nfd().collect();
        assert_ne!(apart, title);
        for phrase in [small, title, capital, &lowered, &apart] {
            for text in [small, title, capital, &lowered, &apart, "IŞ BANKASI"] {
                assert_eq!(lines(&[phrase], text), vec![1], "{} in {}", phrase, text);
            }
        }
    }

    // adr: d8a9dfff-de89-442c-a08c-8276efab3f36
    #[test]
    fn a_masked_text_holds_no_word_of_a_phrase_found_in_it() {
        let scan = scan(&["alpha beta", "beta gamma", "İş"]);
        for (text, masked) in [
            ("docs/alpha-beta.md", "docs/***-***.md"),
            ("alpha beta gamma", "*** *** ***"),
            ("alpha/gamma.md", "alpha/gamma.md"),
            ("iş ALPHA_Beta x", "*** ***_*** x"),
            ("", ""),
        ] {
            assert_eq!(scan.masked(text), masked);
        }
    }

    #[test]
    fn what_an_entry_carries_reads_back_as_it_was_written() {
        for carried in ["", "2", "2 some-uuid", "some-uuid"] {
            assert_eq!(Entry::read("h", carried).carried(), carried);
        }
        let e = Entry::read("h", "2 some-uuid");
        assert_eq!((e.words, e.term.as_deref()), (Some(2), Some("some-uuid")));
        assert_eq!(Entry::read("h", "some-uuid").words, None);
    }
}
