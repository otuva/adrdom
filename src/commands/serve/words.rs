//! The words of a question that pair a term, and the words that pair none.
use crate::record::{self, RecordFile, Section};
use crate::state;
use crate::terms::{self, Term};
use std::collections::HashSet;
use std::sync::OnceLock;

/// The shipped list of common English words (`assets/common_words.txt`,
/// one word per line, lowercase): words that never need a term to explain
/// them, so the "No term" line under a question only names words that
/// might. Not governed data — it ships with the binary.
static COMMON_WORDS: &str = include_str!("../../../assets/common_words.txt");

fn common_words() -> &'static HashSet<&'static str> {
    static SET: OnceLock<HashSet<&'static str>> = OnceLock::new();
    SET.get_or_init(|| {
        COMMON_WORDS
            .lines()
            .map(|l| l.trim())
            .filter(|l| !l.is_empty())
            .collect()
    })
}

/// One word on a section's terms line (or its live resolution), paired
/// with the term it names.
pub(super) struct WordPair {
    pub word: String,
    pub term_name: String,
    pub definition: String,
}

/// Every word=term pairing for `sec` (from its terms line if it has one,
/// else computed live over its text) plus the distinct words in that text
/// that pair no term (7.9): not common English, not a uuid or number, not
/// shorter than three letters, and not covered by a pairing. A word pairs
/// to a term only by its name or an explicit alias
/// (521e6211-344a-4b56-a1aa-07be956b3b29, mirrored from `terms::resolve`):
/// an un-aliased plural of a term name is not covered, and still shows up
/// here as "no term".
pub(super) fn section_words(
    rf: &RecordFile,
    sec: &Section,
    terms_list: &[Term],
) -> (Vec<WordPair>, Vec<String>) {
    let text = state::section_text_excluding_terms_line(&rf.lines, sec);
    let pairs: Vec<(String, String)> = match sec.terms_line {
        Some(tl) => terms::parse_terms_line(rf.lines[tl].trim_end()).unwrap_or_default(),
        None => terms::resolve(&text, terms_list),
    };

    let mut words = Vec::new();
    for (w, tid) in &pairs {
        if let Some(t) = terms_list
            .iter()
            .find(|t| t.id.as_deref() == Some(tid.as_str()))
        {
            words.push(WordPair {
                word: w.clone(),
                term_name: t.name.clone(),
                definition: t.definition.clone(),
            });
        }
    }

    let no_entry = no_entry_words(&text, &pairs, terms_list);
    (words, no_entry)
}

/// Removes every dashed uuid (8-4-4-4-12 hex, case-insensitive, on a
/// non-alphanumeric boundary) from `text`, replacing each with a single
/// space. `text::word_runs` splits a dashed uuid into hex fragments at the
/// hyphens, so without this pass those fragments (not 32 characters long,
/// and not necessarily all-digit) would otherwise show up as "no term"
/// words.
fn strip_uuid_tokens(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let n = chars.len();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < n {
        if let Some(end) = match_uuid_at(&chars, i) {
            let before_ok = i == 0 || !chars[i - 1].is_alphanumeric();
            let after_ok = end == n || !chars[end].is_alphanumeric();
            if before_ok && after_ok {
                out.push(' ');
                i = end;
                continue;
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

/// If a uuid (8-4-4-4-12 hex groups separated by `-`) starts at `start`,
/// returns the index just past it (`record::is_uuid`, run on the
/// fixed-length candidate slice this shape always is).
fn match_uuid_at(chars: &[char], start: usize) -> Option<usize> {
    let end = start + 36;
    if end > chars.len() {
        return None;
    }
    let candidate: String = chars[start..end].iter().collect();
    record::is_uuid(&candidate).then_some(end)
}

/// A word counts as common (and so never shows up as "No term") when it
/// is in `common_words()` itself, or becomes a listed word once one of
/// these trailing suffixes is stripped: "s" (accepts -> accept, stays ->
/// stay, shapes -> shape, leaves -> leave), "es", "ed" (picked -> pick),
/// "d", or "ing" (staying -> stay, picking -> pick). For "ed" and "ing"
/// only, if stripping the suffix doesn't land on a listed word, trying
/// again with an "e" appended does (shaped/shaping -> "shap" + "e" ->
/// shape). This keeps the shipped word list to base forms instead of
/// spelling out every inflection.
fn is_common_word(w: &str) -> bool {
    let common = common_words();
    if common.contains(w) {
        return true;
    }
    for suf in ["s", "es", "ed", "d", "ing"] {
        if let Some(stripped) = w.strip_suffix(suf) {
            if common.contains(stripped) {
                return true;
            }
            if suf == "ed" || suf == "ing" {
                let with_e = format!("{}e", stripped);
                if common.contains(with_e.as_str()) {
                    return true;
                }
            }
        }
    }
    false
}

/// The words of `text` that pair no term and are not common. A word that is
/// a name or an alias form of a term is checked against the paired terms
/// before the common-word list: paired, it is left out; unpaired, it is
/// named, however common it is in English.
fn no_entry_words(text: &str, pairs: &[(String, String)], terms_list: &[Term]) -> Vec<String> {
    let term_forms: HashSet<String> = terms_list
        .iter()
        .filter(|t| !t.retired)
        .flat_map(|t| std::iter::once(&t.name).chain(t.aliases.iter()))
        .map(|f| f.to_lowercase())
        .collect();
    let mut pair_words: HashSet<String> = HashSet::new();
    for (w, _) in pairs {
        for part in w.to_lowercase().split_whitespace() {
            pair_words.insert(part.to_string());
        }
    }

    let stripped = strip_uuid_tokens(text);
    let mut found: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for line in stripped.split('\n') {
        if crate::tells::starts_with_any(
            line,
            &[
                crate::tells::ID_PREFIX,
                crate::tells::SUPERSEDES_PREFIX,
                crate::tells::UNRELATED_PREFIX,
                crate::tells::BLAME_PREFIX,
            ],
        ) {
            continue;
        }
        for tok in crate::text::word_runs(line) {
            let w = tok.to_lowercase();
            if w.chars().count() < 3 {
                continue;
            }
            if w.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            if term_forms.contains(&w) {
                if !pair_words.contains(&w) {
                    found.insert(w);
                }
                continue;
            }
            if is_common_word(&w) || pair_words.contains(&w) {
                continue;
            }
            found.insert(w);
        }
    }
    found.into_iter().collect()
}
