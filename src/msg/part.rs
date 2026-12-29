//! What a move acts on: a closed set of the parts of the records and of the
//! repository the tool reads (per "What does a finding line hold?", 50b31713
//! A). Every act of a move names one `Part`, and `Part::render` is the one
//! place its words are written; a message holds no words of its own for it.
//! A part that names a thing of the records carries its `Entry` and renders
//! it in the one form (per "What does the tool print of a thing in the
//! records it names?", d9e7a3fc A).

use crate::entry::Entry;

/// A line of a question's section, or of the records, by what it holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineKind {
    Id,
    Depends,
    Supersedes,
    Blame,
    Terms,
    Replaced,
    Answer,
    Topic,
    Origin,
    FromComment,
    TieComment,
}

impl LineKind {
    fn name(self) -> &'static str {
        match self {
            LineKind::Id => "id line",
            LineKind::Depends => "depends line",
            LineKind::Supersedes => "supersedes line",
            LineKind::Blame => "blame line",
            LineKind::Terms => "terms line",
            LineKind::Replaced => "replaced line",
            LineKind::Answer => "answer line",
            LineKind::Topic => "topic line",
            LineKind::Origin => "origin line",
            LineKind::FromComment => "from-comment",
            LineKind::TieComment => "tie comment",
        }
    }
}

/// Several parts of one kind, one of which the move acts on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Many {
    IdLines,
    Sections,
    Headings,
    Definitions,
}

impl Many {
    fn name(self) -> &'static str {
        match self {
            Many::IdLines => "id lines",
            Many::Sections => "sections",
            Many::Headings => "headings",
            Many::Definitions => "definitions",
        }
    }
}

/// One thing a move acts on. A variant that carries data carries what the
/// records or the repository hold (a path, a heading, a name, a line
/// number), never words of a message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part {
    /// A git repository.
    Repository,
    /// A file or directory, by its path.
    File(String),
    /// The path a command was given.
    Path,
    /// The ledger.
    Ledger,
    /// The rows of a file that HEAD or another commit holds and this one
    /// does not.
    MissingRows,
    /// A row of a file.
    Row,
    /// The row at this line of its file.
    RowAt(usize),
    /// The line a finding names.
    Line,
    /// A line by its kind.
    LineOf(LineKind),
    /// A line by its kind, under this question.
    LineUnder(LineKind, Entry),
    /// One of several parts of a kind.
    OneOf(Many),
    /// A line by its kind, in the entry of this term of the terms file.
    LineOfEntry(LineKind, String),
    /// A line by its kind, with these decisions in it.
    Retie(LineKind, Vec<Entry>),
    /// The entry a finding names, of a depends, supersedes or terms line.
    Entry,
    /// The entry of this term in the terms file.
    EntryOf(String),
    /// The entry of a depends line that stands on this question, under the
    /// answer set written after it, when it holds one.
    EntryOn(Entry, Option<crate::record::AnswerSet>),
    /// An answer set on a depends entry.
    AnswerSet,
    /// A term's definition.
    Definition,
    /// A term in the terms file.
    Term,
    /// A word of a term.
    Word,
    /// A phrase given to ban.
    Phrase,
    /// The question a finding names.
    Question,
    /// The section of the question a finding names.
    Section,
    /// The heading a finding names.
    Heading,
    /// The option a finding names.
    Option,
    /// The bodies of these questions.
    Body(Vec<Entry>),
    /// The plan of a topic file.
    Plan,
    /// A decision.
    Decision(Entry),
    /// The topic summary of a topic file.
    TopicSummary,
    /// The topic summary, with the form it is written in: what a finding on a
    /// file that has none names.
    TopicSummaryForm,
    /// The text a finding names.
    Text,
    /// A sentence of a topic summary and the line under it, in their form.
    SentenceFromDecisions,
    /// A sentence of a topic summary and the line under it, from these
    /// decisions.
    SentenceFrom(Vec<Entry>),
    /// A program the tool calls and does not ship.
    Program(String),
    /// What was piped to the command.
    Input,
    /// The part a failure names, filled in by `Next::on`.
    Pending,
}

/// The line under a sentence of a topic summary, as the agent writes it.
const DECISIONS_FORM: &str = "`decisions: <heading>, <heading>`";

/// The entries one after another, each in the one form.
fn joined(entries: &[Entry], sep: &str) -> String {
    entries
        .iter()
        .map(Entry::inline)
        .collect::<Vec<_>>()
        .join(sep)
}

impl Part {
    /// The words of the part, as a move prints them after its act.
    pub fn render(&self) -> String {
        match self {
            Part::File(p) => p.clone(),
            Part::Repository => "a git repository".into(),
            Part::Path => "the path".into(),
            Part::Ledger => "the ledger".into(),
            Part::MissingRows => "the missing rows".into(),
            Part::Row => "the row".into(),
            Part::RowAt(n) => format!("the row at line {}", n),
            Part::Line => "the line".into(),
            Part::LineOf(k) => format!("the {}", k.name()),
            Part::LineUnder(k, q) => format!("the {} of {}", k.name(), q.inline()),
            Part::LineOfEntry(k, name) => format!("the {} of the entry of \"{}\"", k.name(), name),
            Part::OneOf(m) => format!("one of the {}", m.name()),
            Part::Retie(k, to) => format!("the {} to {}", k.name(), joined(to, " and ")),
            Part::Entry => "the entry".into(),
            Part::EntryOf(name) => format!("the entry of \"{}\"", name),
            Part::EntryOn(q, None) => format!("the entry to stand on {}", q.inline()),
            Part::EntryOn(q, set) => format!(
                "the entry to stand on {} {}",
                q.inline(),
                crate::record::set_suffix(set)
            ),
            Part::AnswerSet => "the answer set".into(),
            Part::Definition => "the definition".into(),
            Part::Term => "the term".into(),
            Part::Word => "the word".into(),
            Part::Phrase => "the phrase".into(),
            Part::Question => "the question".into(),
            Part::Section => "the section".into(),
            Part::Heading => "the heading".into(),
            Part::Option => "the option".into(),
            Part::Body(qs) => format!("the body of {}", joined(qs, ", ")),
            Part::Plan => "the plan".into(),
            Part::Decision(entry) => entry.inline(),
            Part::TopicSummary => "the topic summary".into(),
            Part::TopicSummaryForm => format!(
                "the topic summary, what its decisions say together, one sentence a line and under each {}",
                DECISIONS_FORM
            ),
            Part::Text => "the text".into(),
            Part::SentenceFromDecisions => format!(
                "the sentence to say what decisions of this file say, with their names under it: {}",
                DECISIONS_FORM
            ),
            Part::SentenceFrom(now) => format!(
                "the sentence to say what {} says, and the decisions line under it",
                joined(now, " and ")
            ),
            Part::Program(name) => format!("the {} program", name),
            Part::Input => "the input".into(),
            Part::Pending => "it".into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every part a move can name, one of each, with its words: a new part
    /// does not compile until it is added here, so the set changes in one
    /// place a review reads whole.
    fn every_part() -> Vec<(Part, &'static str)> {
        let h = || "h".to_string();
        let entry = |id: &str| Entry {
            id: Some(id.to_string()),
            name: "H?".to_string(),
            file: "x.md".to_string(),
            tail: crate::entry::Tail::Option("Yes.".to_string()),
        };
        let all = vec![
            (Part::Repository, "a git repository"),
            (Part::File("x.md".into()), "x.md"),
            (Part::Path, "the path"),
            (Part::Ledger, "the ledger"),
            (Part::MissingRows, "the missing rows"),
            (Part::Row, "the row"),
            (Part::RowAt(3), "the row at line 3"),
            (Part::Line, "the line"),
            (Part::LineOf(LineKind::Depends), "the depends line"),
            (
                Part::LineUnder(LineKind::Id, entry("a")),
                "the id line of a \"H?\" x.md (Yes.)",
            ),
            (
                Part::LineOfEntry(LineKind::Replaced, h()),
                "the replaced line of the entry of \"h\"",
            ),
            (Part::OneOf(Many::IdLines), "one of the id lines"),
            (
                Part::Retie(LineKind::TieComment, vec![entry("a"), entry("b")]),
                "the tie comment to a \"H?\" x.md (Yes.) and b \"H?\" x.md (Yes.)",
            ),
            (Part::Entry, "the entry"),
            (Part::EntryOf(h()), "the entry of \"h\""),
            (
                Part::EntryOn(entry("a"), None),
                "the entry to stand on a \"H?\" x.md (Yes.)",
            ),
            (
                Part::EntryOn(
                    entry("a"),
                    Some(crate::record::AnswerSet::Letters(vec!['A'])),
                ),
                "the entry to stand on a \"H?\" x.md (Yes.) =A",
            ),
            (Part::AnswerSet, "the answer set"),
            (Part::Definition, "the definition"),
            (Part::Term, "the term"),
            (Part::Word, "the word"),
            (Part::Phrase, "the phrase"),
            (Part::Question, "the question"),
            (Part::Section, "the section"),
            (Part::Heading, "the heading"),
            (Part::Option, "the option"),
            (
                Part::Body(vec![entry("a")]),
                "the body of a \"H?\" x.md (Yes.)",
            ),
            (Part::Plan, "the plan"),
            (Part::Decision(entry("a")), "a \"H?\" x.md (Yes.)"),
            (Part::TopicSummary, "the topic summary"),
            (
                Part::TopicSummaryForm,
                "the topic summary, what its decisions say together, one sentence a line and under each `decisions: <heading>, <heading>`",
            ),
            (Part::Text, "the text"),
            (
                Part::SentenceFromDecisions,
                "the sentence to say what decisions of this file say, with their names under it: `decisions: <heading>, <heading>`",
            ),
            (
                Part::SentenceFrom(vec![entry("a")]),
                "the sentence to say what a \"H?\" x.md (Yes.) says, and the decisions line under it",
            ),
            (Part::Program("codex".into()), "the codex program"),
            (Part::Input, "the input"),
            (Part::Pending, "it"),
        ];
        for (p, _) in &all {
            // No arm may be `_`: a new variant fails here first.
            match p {
                Part::Repository
                | Part::File(_)
                | Part::Path
                | Part::Ledger
                | Part::MissingRows
                | Part::Row
                | Part::RowAt(_)
                | Part::Line
                | Part::LineOf(_)
                | Part::LineUnder(..)
                | Part::LineOfEntry(..)
                | Part::OneOf(_)
                | Part::Retie(..)
                | Part::Entry
                | Part::EntryOf(_)
                | Part::EntryOn(..)
                | Part::AnswerSet
                | Part::Definition
                | Part::Term
                | Part::Word
                | Part::Phrase
                | Part::Question
                | Part::Section
                | Part::Heading
                | Part::Option
                | Part::Body(_)
                | Part::Plan
                | Part::Decision(_)
                | Part::TopicSummary
                | Part::TopicSummaryForm
                | Part::Text
                | Part::SentenceFromDecisions
                | Part::SentenceFrom(_)
                | Part::Program(_)
                | Part::Input
                | Part::Pending => {}
            }
        }
        all
    }

    #[test]
    fn every_part_renders_as_pinned() {
        for (p, words) in every_part() {
            assert_eq!(p.render(), words, "{:?}", p);
        }
    }
}
