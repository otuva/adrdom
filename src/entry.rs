//! The one form of a thing in the records, the one a command prints of a
//! thing it names (per "What does the tool print of a thing in the records
//! it names?", d9e7a3fc A): its identifier, its heading or name, its file,
//! then the option picked, the status or the definition. `Book` is the
//! lookup from an identifier, or the opening of one, to that form; a command
//! reads only what it prints (per "Does a command read the records for what
//! it does not print?", 39745cad A), so a `Book` holds the topic files, the
//! terms and the ledger and nothing else.
use crate::ledger::Ledger;
use crate::out::Status;
use crate::record::{self, RecordFile, Section};
use crate::repo;
use crate::status::{self, QuestionStatus};
use crate::terms::Term;
use std::collections::HashMap;

/// What follows a thing's file: the option picked of an answered question,
/// the status of any other question, the definition of a term.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tail {
    Option(String),
    Status(Status),
    Definition(String),
    /// A thing the records hold nothing of but its identifier (`Entry::unheld`).
    Unheld,
}

/// How much of a thing a line prints (per "What does the tool print of a
/// thing in the records it names?", d9e7a3fc A). The opening of an
/// identifier is the identifier as `adr show` takes it (`PREFIX_MIN`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    /// The thing asked for whole: its identifier in full, and its file.
    Whole,
    /// The thing in a listing: the opening of its identifier, and its file.
    Listed,
    /// The thing in the listing of its own file: the opening of its
    /// identifier; the line that heads the listing names the file.
    InFile,
}

/// A thing in the records as a command prints it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub id: Option<String>,
    /// A question's heading or a term's name.
    pub name: String,
    pub file: String,
    pub tail: Tail,
}

impl Entry {
    /// The question `sec` of `rf`.
    pub fn of_section(led: &Ledger, rf: &RecordFile, sec: &Section) -> Entry {
        let status = question_status_of(led, rf, sec);
        let tail = match (&status, chosen_sentence(led, sec)) {
            (
                Status::Question {
                    status: QuestionStatus::Answered,
                    ..
                },
                Some(sentence),
            ) => Tail::Option(sentence.to_string()),
            _ => Tail::Status(status),
        };
        Entry {
            id: sec.id.clone(),
            name: sec.heading_text.clone(),
            file: rf.rel.clone(),
            tail,
        }
    }

    /// The question of `rf` bearing `heading`; a bare heading when none does.
    pub fn of_heading(led: &Ledger, rf: &RecordFile, heading: &str) -> Entry {
        match rf.heading_section(heading) {
            Some(i) => Entry::of_section(led, rf, &rf.sections[i]),
            None => Entry::bare(heading, &rf.rel, QuestionStatus::NotAsked),
        }
    }

    /// The term `term`, in the terms file.
    pub fn of_term(term: &Term) -> Entry {
        Entry {
            id: term.id.clone(),
            name: term.name.clone(),
            file: repo::TERMS_PATH.to_string(),
            tail: Tail::Definition(term.definition.clone()),
        }
    }

    /// The tail as printed: the option's sentence, the status in brackets,
    /// the definition.
    pub fn tail_text(&self) -> String {
        match &self.tail {
            Tail::Option(s) | Tail::Definition(s) => s.clone(),
            Tail::Status(st) => format!("[{}]", st.name()),
            Tail::Unheld => String::new(),
        }
    }

    /// A thing the records name by its identifier alone, none of the topic
    /// files, the terms or the ledger's `asked` rows holding it: printed as
    /// the bare identifier, no name, no file, no tail.
    pub fn unheld(id: &str) -> Entry {
        Entry {
            id: Some(id.to_string()),
            name: String::new(),
            file: String::new(),
            tail: Tail::Unheld,
        }
    }

    /// Whether the records hold nothing of the thing but its identifier.
    pub fn is_unheld(&self) -> bool {
        self.tail == Tail::Unheld
    }

    /// The thing on one line, as a finding, a move or a piped listing names
    /// it: `<id> "<name>" <file> (<tail>)`, a status without its brackets,
    /// the id and its space left out when the thing has none. The tail sits
    /// in parentheses so the line reads on when the entry stands inside a
    /// sentence.
    pub fn inline(&self) -> String {
        let tail = match &self.tail {
            Tail::Option(s) | Tail::Definition(s) => s.clone(),
            Tail::Status(st) => st.name(),
            Tail::Unheld => return self.head(),
        };
        format!("{} ({})", self.head(), tail)
    }

    /// The identifier as `form` prints it: in full of a thing asked for whole
    /// and of one the records hold nothing else of, its opening in a listing.
    pub fn id_in(&self, form: Form) -> Option<&str> {
        let id = self.id.as_deref()?;
        Some(match form {
            Form::Whole => id,
            _ if self.is_unheld() => id,
            Form::Listed | Form::InFile => id.get(..PREFIX_MIN).unwrap_or(id),
        })
    }

    /// The name and the file as `form` prints them: `"<name>" <file>`, the
    /// file left out in the listing of the thing's own file.
    pub fn quoted_in(&self, form: Form) -> String {
        match form {
            Form::InFile => format!("\"{}\"", self.name),
            Form::Whole | Form::Listed => self.quoted(),
        }
    }

    /// The thing on one line as `form` prints it: `inline` with the
    /// identifier and the file of that form.
    pub fn line(&self, form: Form) -> String {
        if form == Form::Whole || self.is_unheld() {
            return self.inline();
        }
        let tail = match &self.tail {
            Tail::Option(s) | Tail::Definition(s) => s.clone(),
            Tail::Status(st) => st.name(),
            Tail::Unheld => String::new(),
        };
        let quoted = self.quoted_in(form);
        match self.id_in(form) {
            Some(id) => format!("{} {} ({})", id, quoted, tail),
            None => format!("{} ({})", quoted, tail),
        }
    }

    /// The thing without its tail: `<id> "<name>" <file>`.
    pub fn head(&self) -> String {
        match &self.id {
            Some(id) if self.is_unheld() => id.clone(),
            Some(id) => format!("{} {}", id, self.quoted()),
            None => self.quoted(),
        }
    }

    /// The thing in `file` when the records name no file for it: a question
    /// struck from the plan of a file the ledger holds no approval of.
    pub fn in_file(mut self, file: &str) -> Entry {
        if self.file.is_empty() {
            self.file = file.to_string();
        }
        self
    }

    /// The thing without its identifier and its tail: `"<name>" <file>`.
    pub fn quoted(&self) -> String {
        if self.file.is_empty() {
            format!("\"{}\"", self.name)
        } else {
            format!("\"{}\" {}", self.name, self.file)
        }
    }

    /// A question of `file` the records hold no identifier for, a heading
    /// the agent wrote, with the status it stands at.
    pub fn bare(name: &str, file: &str, status: QuestionStatus) -> Entry {
        Entry {
            id: None,
            name: name.to_string(),
            file: file.to_string(),
            tail: Tail::Status(Status::Question {
                status,
                letter: None,
                version: None,
            }),
        }
    }
}

/// The status of the question `sec` of `rf`: its letter when answered, the
/// version when asked.
pub(crate) fn question_status_of(led: &Ledger, rf: &RecordFile, sec: &Section) -> Status {
    let st = status::question_status_in(led, rf, sec);
    let version = (st == QuestionStatus::Asked).then(|| record::version_of(&rf.lines, sec));
    Status::Question {
        status: st,
        letter: answer_letter(led, sec),
        version,
    }
}

/// The letter of a question's standing answer: its `**Answer:**` line, or
/// the ledger's latest `answered` row when the line is not written yet (an
/// answer not yet committed, read from a committed version).
pub(crate) fn answer_letter(led: &Ledger, sec: &Section) -> Option<char> {
    sec.answer_letter().or_else(|| {
        let id = sec.id.as_deref()?;
        (status::question_status(led, sec) == QuestionStatus::Answered)
            .then(|| {
                led.latest_for_id("answered", id)
                    .and_then(|r| r.detail.chars().next())
            })
            .flatten()
    })
}

/// The sentence of the option the standing answer of `sec` picked.
pub(crate) fn chosen_sentence<'a>(led: &Ledger, sec: &'a Section) -> Option<&'a str> {
    let letter = answer_letter(led, sec)?;
    sec.options
        .iter()
        .find(|o| o.letter == letter)
        .and_then(|o| o.sentence.as_deref())
}

/// Every thing of the records with an identifier, by identifier: the
/// questions of the topic files, the terms, and the questions no topic file
/// holds any more.
pub struct Book {
    /// Each thing with whether it is current or open: not a question in a
    /// dead status, not a retired term.
    things: Vec<(Entry, bool)>,
    by_id: HashMap<String, usize>,
}

/// The shortest opening of an identifier `of_prefix` takes.
const PREFIX_MIN: usize = 8;

impl Book {
    /// `removed` holds the latest approved version of each topic file gone
    /// from disk (see `rules::removed_versions`): its questions are read as
    /// those of a topic file, so an answered one prints its option.
    pub fn new(
        topic_files: &[RecordFile],
        removed: &[std::sync::Arc<RecordFile>],
        terms: &[Term],
        led: &Ledger,
    ) -> Book {
        let mut things: Vec<(Entry, bool)> = Vec::new();
        for rf in topic_files.iter().chain(removed.iter().map(|a| &**a)) {
            for sec in rf.sections.iter().filter(|s| s.id.is_some()) {
                let entry = Entry::of_section(led, rf, sec);
                let live = !status::question_status_in(led, rf, sec).is_dead();
                things.push((entry, live));
            }
        }
        for t in terms.iter().filter(|t| t.id.is_some()) {
            things.push((Entry::of_term(t), !t.retired));
        }
        let held: std::collections::HashSet<&str> =
            things.iter().filter_map(|(e, _)| e.id.as_deref()).collect();
        let mut struck: Vec<Entry> = Vec::new();
        let mut seen: std::collections::HashSet<&str> = std::collections::HashSet::new();
        for row in led.rows.iter().filter(|r| r.event == "asked") {
            let id = row.id.as_str();
            if held.contains(id) || !seen.insert(id) {
                continue;
            }
            if let Some(entry) = struck_entry(led, id) {
                struck.push(entry);
            }
        }
        things.extend(struck.into_iter().map(|e| {
            let live = !matches!(
                &e.tail,
                Tail::Status(Status::Question { status, .. }) if status.is_dead()
            );
            (e, live)
        }));
        let by_id = things
            .iter()
            .enumerate()
            .filter_map(|(i, (e, _))| Some((e.id.clone()?, i)))
            .collect();
        Book { things, by_id }
    }

    /// The thing `id` names, whole identifier, or the bare identifier
    /// (`Entry::unheld`) when the book holds nothing of it: a ledger row
    /// whose question no topic file and no `asked` row holds.
    pub fn entry(&self, id: &str) -> Entry {
        self.of_id(id).unwrap_or_else(|| Entry::unheld(id))
    }

    /// The thing `id` names, whole identifier.
    pub fn of_id(&self, id: &str) -> Option<Entry> {
        let i = self.by_id.get(&id.to_ascii_lowercase())?;
        Some(self.things[*i].0.clone())
    }

    /// The current and open things whose identifier opens with `prefix`, at
    /// least eight hexadecimal characters; none for a shorter one.
    pub fn of_prefix(&self, prefix: &str) -> Vec<Entry> {
        let p = prefix.to_ascii_lowercase();
        if p.len() < PREFIX_MIN || !p.chars().all(|c| c.is_ascii_hexdigit() || c == '-') {
            return Vec::new();
        }
        self.things
            .iter()
            .filter(|(e, live)| *live && e.id.as_deref().is_some_and(|id| id.starts_with(&p)))
            .map(|(e, _)| e.clone())
            .collect()
    }
}

/// The question `id` that no topic file holds any more: the heading of its
/// latest `asked` row, the file its latest `approved` row names (per "What does strike a superseded question's section from its topic file?"), its
/// status. adr-code: eb8546f6-0653-4c69-a6b0-65cb7dd6b4e0
fn struck_entry(led: &Ledger, id: &str) -> Option<Entry> {
    let status = status::question_status_of_id(led, id)?;
    let letter = (status == QuestionStatus::Answered)
        .then(|| {
            led.latest_for_id("answered", id)
                .and_then(|r| r.detail.chars().next())
        })
        .flatten();
    Some(Entry {
        id: Some(id.to_string()),
        name: led.latest_asked(id)?.detail.clone(),
        file: led
            .latest_for_id("approved", id)
            .map(|r| r.detail.clone())
            .unwrap_or_default(),
        tail: Tail::Status(Status::Question {
            status,
            letter,
            version: None,
        }),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terms::Term;

    const Q1: &str = "11111111-1111-4111-8111-111111111111";
    const Q2: &str = "22222222-2222-4222-8222-222222222222";
    const Q3: &str = "33333333-3333-4333-8333-333333333333";
    const T1: &str = "44444444-4444-4444-8444-444444444444";
    const GONE: &str = "55555555-5555-4555-8555-555555555555";

    fn question(id: &str, heading: &str, answer: Option<char>) -> String {
        let answer = answer.map_or(String::new(), |c| format!("\n**Answer:** {}\n", c));
        format!(
            "### {heading}\nid: {id}\n\nProblem: p.\nStandard: s.\n\n- A) Yes.\n  Why: w.\n  Costs: c.\n- B) No.\n  Why: w.\n  Costs: c.\n{answer}\n"
        )
    }

    fn term() -> Term {
        Term {
            name: "owner".to_string(),
            id: Some(T1.to_string()),
            definition: "The person the repository belongs to.".to_string(),
            aliases: Vec::new(),
            retired: false,
            start_line: 1,
            id_line: None,
            terms_line: None,
            terms_line_idx: None,
            replaced: Vec::new(),
        }
    }

    fn book() -> (Book, Vec<RecordFile>) {
        let text = format!(
            "# Topic\n\nprose\n\n{}{}{}",
            question(Q1, "Does a hold?", Some('A')),
            question(Q2, "Does b hold?", None),
            question(Q3, "Does c hold?", None),
        );
        let rf = record::build(
            "adrdom/decisions/topic.md".into(),
            "adrdom/decisions/topic.md".to_string(),
            record::split_lines(&text),
        );
        let h2 = record::section_hash(&rf.lines, &rf.sections[1]);
        let ledger = format!(
            "2026-01-01T00:00:00Z\tasked\t{Q1}\th\tDoes a hold?\n\
             2026-01-01T00:00:01Z\tanswered\t{Q1}\th\tA\n\
             2026-01-01T00:00:02Z\tasked\t{Q2}\t{h2}\tDoes b hold?\n\
             2026-01-01T00:00:03Z\tasked\t{Q3}\th\tDoes c hold?\n\
             2026-01-01T00:00:04Z\tsuperseded\t{Q3}\th\t\n\
             2026-01-01T00:00:05Z\tasked\t{GONE}\th\tDoes gone hold?\n\
             2026-01-01T00:00:06Z\tapproved\t{GONE}\th\tadrdom/decisions/old.md\n\
             2026-01-01T00:00:07Z\tsuperseded\t{GONE}\th\t\n"
        );
        let led = crate::ledger::parse(&ledger);
        let files = vec![rf];
        (Book::new(&files, &[], &[term()], &led), files)
    }

    // adr: d9e7a3fc-1539-4aeb-a83a-d2332e3cedee
    #[test]
    fn an_entry_reads_its_id_name_file_then_the_option_status_or_definition() {
        let (book, _) = book();
        assert_eq!(
            book.of_id(Q1).unwrap().inline(),
            format!("{Q1} \"Does a hold?\" adrdom/decisions/topic.md (Yes.)")
        );
        let asked = book.of_id(Q2).unwrap().inline();
        assert!(
            asked.starts_with(&format!(
                "{Q2} \"Does b hold?\" adrdom/decisions/topic.md (asked @"
            )) && asked.ends_with(')'),
            "{asked}"
        );
        assert_eq!(
            book.of_id(T1).unwrap().inline(),
            format!("{T1} \"owner\" adrdom/terms.md (The person the repository belongs to.)")
        );
        let bare = Entry {
            id: None,
            name: "x".to_string(),
            file: "f.md".to_string(),
            tail: Tail::Definition("d".to_string()),
        };
        assert_eq!(bare.inline(), "\"x\" f.md (d)");
    }

    // adr: d9e7a3fc-1539-4aeb-a83a-d2332e3cedee
    #[test]
    fn an_entry_with_no_known_file_leaves_the_file_and_its_space_out() {
        let e = Entry::bare("Does x hold?", "", QuestionStatus::NotAsked);
        assert_eq!(e.inline(), "\"Does x hold?\" (not asked)");
        assert_eq!(e.quoted(), "\"Does x hold?\"");
    }

    // adr: d9e7a3fc-1539-4aeb-a83a-d2332e3cedee
    #[test]
    fn a_prefix_names_current_and_open_things_only() {
        let (book, _) = book();
        assert_eq!(book.of_prefix("11111111").len(), 1);
        assert_eq!(book.of_prefix("22222222-2222").len(), 1);
        assert!(book.of_prefix("33333333").is_empty(), "superseded");
        assert!(
            book.of_prefix("55555555").is_empty(),
            "struck and superseded"
        );
        assert!(book.of_prefix("1111111").is_empty(), "under eight");
        assert_eq!(book.of_prefix("44444444").len(), 1);
    }

    // adr: d9e7a3fc-1539-4aeb-a83a-d2332e3cedee
    #[test]
    fn a_question_no_file_holds_is_found_with_its_file_and_status() {
        let (book, _) = book();
        assert_eq!(
            book.of_id(GONE).unwrap().inline(),
            format!("{GONE} \"Does gone hold?\" adrdom/decisions/old.md (superseded)")
        );
        assert_eq!(
            book.of_id(Q3).unwrap().tail,
            Tail::Status(Status::Question {
                status: QuestionStatus::Superseded,
                letter: None,
                version: None
            })
        );
        assert!(book.of_id("66666666-6666-4666-8666-666666666666").is_none());
    }

    // adr: d9e7a3fc-1539-4aeb-a83a-d2332e3cedee
    #[test]
    fn a_thing_the_book_holds_nothing_of_is_its_bare_identifier() {
        let (book, _) = book();
        let nothing = "66666666-6666-4666-8666-666666666666";
        let e = book.entry(nothing);
        assert_eq!(e.head(), nothing);
        assert_eq!(e.inline(), nothing);
        assert!(e.is_unheld());
        assert_eq!(book.entry(Q1), book.of_id(Q1).unwrap());
    }
}
