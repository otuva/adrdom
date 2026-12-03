//! The words `adr show` matches against the questions of the records (per
//! "What do words given to show match?", 87e93b8e A): a question holds a
//! word when the word is one of the tokens of its heading, its option or its
//! body, whole. Tokens are the Unicode alphanumeric runs of a text, lowercased;
//! no stemming and no list of words left out. The matches are ranked by how
//! many of the distinct words the question holds, then by how many of them its
//! heading holds, then by BM25 over the fields with the heading weighted
//! above the option and the option above the body, then by the order the
//! questions were given in. The tool keeps no word index: the tokens are read
//! from the texts each time, from the pool the caller gives.
use std::collections::{HashMap, HashSet};

/// The weights of the three fields in the BM25 score.
const HEADING_WEIGHT: f64 = 4.0;
const OPTION_WEIGHT: f64 = 2.0;
const BODY_WEIGHT: f64 = 1.0;
/// The BM25 constants.
const K1: f64 = 1.2;
const B: f64 = 0.75;

/// The text of one question in its three fields.
#[derive(Debug, Clone, Default)]
pub struct Doc {
    pub heading: String,
    pub option: String,
    pub body: String,
}

/// The tokens of `text`: its Unicode alphanumeric runs, lowercased.
pub fn tokens(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// The distinct tokens of `text`, in the order they first appear.
pub fn distinct_tokens(text: &str) -> Vec<String> {
    let mut seen = HashSet::new();
    tokens(text)
        .into_iter()
        .filter(|t| seen.insert(t.clone()))
        .collect()
}

/// Whether some token of `text` is one of `words`.
pub fn holds(text: &str, words: &[String]) -> bool {
    tokens(text).iter().any(|t| words.contains(t))
}

/// The tokens of the fields of one doc and the counts the score reads.
struct Counted {
    heading: HashMap<String, f64>,
    option: HashMap<String, f64>,
    body: HashMap<String, f64>,
    lens: [f64; 3],
}

fn counts(text: &str) -> (HashMap<String, f64>, f64) {
    let mut m: HashMap<String, f64> = HashMap::new();
    let toks = tokens(text);
    for t in &toks {
        *m.entry(t.clone()).or_insert(0.0) += 1.0;
    }
    (m, toks.len() as f64)
}

impl Counted {
    fn of(d: &Doc) -> Counted {
        let (heading, h) = counts(&d.heading);
        let (option, o) = counts(&d.option);
        let (body, b) = counts(&d.body);
        Counted {
            heading,
            option,
            body,
            lens: [h, o, b],
        }
    }

    fn in_any(&self, w: &str) -> bool {
        self.heading.contains_key(w) || self.option.contains_key(w) || self.body.contains_key(w)
    }

    /// The weighted term frequency of `w` over the three fields.
    fn weighted_tf(&self, w: &str) -> f64 {
        HEADING_WEIGHT * self.heading.get(w).copied().unwrap_or(0.0)
            + OPTION_WEIGHT * self.option.get(w).copied().unwrap_or(0.0)
            + BODY_WEIGHT * self.body.get(w).copied().unwrap_or(0.0)
    }

    fn weighted_len(&self) -> f64 {
        HEADING_WEIGHT * self.lens[0] + OPTION_WEIGHT * self.lens[1] + BODY_WEIGHT * self.lens[2]
    }
}

/// The indexes into `docs` of the questions that hold any of `words` (each
/// one a token, distinct), best first. The pool the inverse document
/// frequency reads is `docs` as a whole.
pub fn rank(words: &[String], docs: &[Doc]) -> Vec<usize> {
    let counted: Vec<Counted> = docs.iter().map(Counted::of).collect();
    let n = docs.len() as f64;
    let avg_len = if docs.is_empty() {
        1.0
    } else {
        (counted.iter().map(Counted::weighted_len).sum::<f64>() / n).max(1.0)
    };
    let idf: Vec<f64> = words
        .iter()
        .map(|w| {
            let df = counted.iter().filter(|c| c.in_any(w)).count() as f64;
            (1.0 + (n - df + 0.5) / (df + 0.5)).ln()
        })
        .collect();
    let mut scored: Vec<(usize, usize, usize, f64)> = Vec::new();
    for (i, c) in counted.iter().enumerate() {
        let held = words.iter().filter(|w| c.in_any(w)).count();
        if held == 0 {
            continue;
        }
        let in_heading = words.iter().filter(|w| c.heading.contains_key(*w)).count();
        let norm = K1 * (1.0 - B + B * c.weighted_len() / avg_len);
        let bm25: f64 = words
            .iter()
            .zip(&idf)
            .map(|(w, idf)| {
                let tf = c.weighted_tf(w);
                idf * tf * (K1 + 1.0) / (tf + norm)
            })
            .sum();
        scored.push((i, held, in_heading, bm25));
    }
    scored.sort_by(|a, b| {
        b.1.cmp(&a.1)
            .then(b.2.cmp(&a.2))
            .then(b.3.partial_cmp(&a.3).unwrap_or(std::cmp::Ordering::Equal))
            .then(a.0.cmp(&b.0))
    });
    scored.into_iter().map(|(i, ..)| i).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(heading: &str, option: &str, body: &str) -> Doc {
        Doc {
            heading: heading.to_string(),
            option: option.to_string(),
            body: body.to_string(),
        }
    }

    fn words(text: &str) -> Vec<String> {
        distinct_tokens(text)
    }

    // adr: 87e93b8e-885a-4ab0-ad9d-62aa658fdbc6
    #[test]
    fn tokens_are_lowercased_alphanumeric_runs_matched_whole() {
        assert_eq!(
            tokens("Does X-ray, ÇAĞ 42?"),
            ["does", "x", "ray", "çağ", "42"]
        );
        assert_eq!(distinct_tokens("a b A b c"), ["a", "b", "c"]);
        assert!(holds("The gates open", &words("gates")));
        assert!(!holds("The gates open", &words("gate")), "no stemming");
        assert!(holds("The gate", &words("the")), "no stop list");
    }

    // adr: 87e93b8e-885a-4ab0-ad9d-62aa658fdbc6
    #[test]
    fn a_question_holding_no_word_is_not_a_match() {
        let docs = [doc("Does a hold?", "Yes.", "plain")];
        assert!(rank(&words("zebra"), &docs).is_empty());
        assert!(rank(&words("plain"), &docs) == [0]);
    }

    // adr: 87e93b8e-885a-4ab0-ad9d-62aa658fdbc6
    #[test]
    fn more_distinct_words_held_rank_first_then_the_heading() {
        let docs = [
            doc("Does the gate hold?", "Yes.", ""),
            doc("Does the gate door hold?", "Yes.", ""),
            doc("Does y hold?", "Yes.", "gate door"),
            doc("Does x hold?", "Yes.", "gate"),
        ];
        // Two words held beat one; of the two holding one, the heading's
        // comes first.
        assert_eq!(rank(&words("gate door"), &docs), [1, 2, 0, 3]);
    }

    // adr: 87e93b8e-885a-4ab0-ad9d-62aa658fdbc6
    #[test]
    fn bm25_breaks_a_tie_and_file_order_breaks_the_rest() {
        let docs = [
            doc("Does a hold?", "Yes.", "gate"),
            doc("Does b hold?", "Yes gate.", "x"),
            doc("Does c hold?", "Yes.", "gate"),
        ];
        // The option weighs above the body: one first; the two equal ones
        // keep their order.
        assert_eq!(rank(&words("gate"), &docs), [1, 0, 2]);
    }
}
