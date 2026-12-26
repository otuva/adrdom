//! Reading the topic summary: the text between the h1 of a topic file and its
//! first question, one sentence a line, each with the line under it that
//! names the decisions it tells (per "What is the shape of a topic file?",
//! 58483c6b A, and "Does every sentence of a topic summary come from a
//! decision?", 11e89c94 A).

use super::*;
use crate::tells::DECISIONS_PREFIX;

/// One sentence of a topic summary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SummarySentence {
    /// Its 0-based line in the file.
    pub line: usize,
    pub text: String,
    /// The `decisions:` line under it, `None` when it has none.
    pub decisions: Option<DecisionsLine>,
}

/// A `decisions:` line: its 0-based line in the file and its entries, each a
/// heading as the agent wrote it or an identifier once approve has turned it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecisionsLine {
    pub line: usize,
    pub entries: Vec<String>,
}

/// The topic summary of a file as it is written.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TopicSummary {
    pub sentences: Vec<SummarySentence>,
    /// The 0-based lines of the `decisions:` lines that stand under no
    /// sentence, or second under one.
    pub loose: Vec<usize>,
}

impl TopicSummary {
    /// Whether a sentence of it names a decision: text that names none is no
    /// topic summary.
    pub fn is_written(&self) -> bool {
        self.sentences.iter().any(|s| s.decisions.is_some())
    }

    /// The words of its sentences; the names on its `decisions:` lines are
    /// not counted.
    pub fn words(&self) -> usize {
        self.sentences
            .iter()
            .map(|s| crate::text::word_count(&s.text))
            .sum()
    }
}

/// The topic summary of `rf`. A `## ` or `### ` line above the first
/// question ends it: the shape rules name that line and what follows it.
pub fn topic_summary(rf: &RecordFile) -> TopicSummary {
    let mut out = TopicSummary::default();
    let (start, end) = rf.context_range;
    let bears = |text: &str| !rf.bearers_of(text).is_empty();
    for (line, text) in rf.lines.iter().enumerate().take(end).skip(start) {
        if text.starts_with("## ") || text.starts_with("### ") {
            break;
        }
        let text = text.trim();
        if text.is_empty() {
            continue;
        }
        let Some(list) = text.strip_prefix(DECISIONS_PREFIX.trim_end()) else {
            out.sentences.push(SummarySentence {
                line,
                text: text.to_string(),
                decisions: None,
            });
            continue;
        };
        let pieces: Vec<String> = list.split(',').map(|p| p.trim().to_string()).collect();
        let entries = rejoin(&pieces, bears)
            .into_iter()
            .filter(|e| !e.is_empty())
            .collect();
        match out.sentences.last_mut().filter(|s| s.decisions.is_none()) {
            Some(sentence) => sentence.decisions = Some(DecisionsLine { line, entries }),
            None => out.loose.push(line),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::tests::rf_from;

    const BODY: &str = "\n\nProblem: p.\n\nStandard: s.\n\n- A) x.\n  Why: w.\n  Costs: c.\n- B) y.\n  Why: w.\n  Costs: c.\n";

    // adr: 11e89c94-826e-4820-883b-b49f1d0bccc2
    // adr: b0554224-15e4-4e91-a2bb-9ae5667803f4
    //
    // Each sentence is read with the decisions on the line under it; a
    // heading that holds a comma is one entry.
    #[test]
    fn a_sentence_is_read_with_the_decisions_under_it() {
        let rf = rf_from(&format!(
            "# T\n\nThe kitchen cuts.\ndecisions: First, then second?, R?\n\nA slice is thin.\n\n### First, then second?{BODY}\n### R?{BODY}"
        ));
        let summary = topic_summary(&rf);
        assert_eq!(
            summary.sentences,
            vec![
                SummarySentence {
                    line: 2,
                    text: "The kitchen cuts.".to_string(),
                    decisions: Some(DecisionsLine {
                        line: 3,
                        entries: vec!["First, then second?".to_string(), "R?".to_string()],
                    }),
                },
                SummarySentence {
                    line: 5,
                    text: "A slice is thin.".to_string(),
                    decisions: None,
                },
            ]
        );
        assert!(summary.loose.is_empty());
        assert!(summary.is_written());
    }

    // adr: dbed7677-d319-4b6a-926f-7a3b9dd4033e
    //
    // The words are those of the sentences, not of the decisions named.
    #[test]
    fn the_words_of_a_summary_are_those_of_its_sentences() {
        let rf = rf_from(&format!(
            "# T\n\nThe kitchen cuts.\ndecisions: R?\n\n### R?{BODY}"
        ));
        assert_eq!(topic_summary(&rf).words(), 3);
    }

    #[test]
    fn a_decisions_line_under_no_sentence_is_loose() {
        let rf = rf_from(&format!(
            "# T\n\ndecisions: R?\nOne.\ndecisions: R?\ndecisions: R?\n\n### R?{BODY}"
        ));
        let summary = topic_summary(&rf);
        assert_eq!(summary.loose, vec![2, 5]);
        assert_eq!(summary.sentences.len(), 1);
    }

    #[test]
    fn a_file_with_no_text_above_its_questions_has_no_summary() {
        let rf = rf_from(&format!("# T\n\n### R?{BODY}"));
        assert_eq!(topic_summary(&rf), TopicSummary::default());
        assert!(!topic_summary(&rf).is_written());
    }
}
