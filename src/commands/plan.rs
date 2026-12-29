//! `adr plan <file>`: the agent's one command for planning a topic file
//! ("What does the agent do to plan a topic file?",
//! 46fc51ff-66b9-4841-a953-ae0d4c2fc424 A). It takes no flag: the state of
//! the file picks what it does, heading by heading ("Does a planning step
//! run without the record of the step before?",
//! d3be71e4-ce7b-43b0-86a8-e86868521f99 A).
//!
//! 0. Before anything else, each current decision of the file that a
//!    `replaced:` line of an entry of the terms file writes in, with no
//!    section the tool wrote beside it, is written in the text the line
//!    names ("What does write the word a line of a term's entry names?",
//!    b23d52fe-5300-4097-a043-c8837cb32a0a A): the section follows its
//!    decision in the file, and the reader reads it against the ten
//!    nearest other current decisions first. A word of the entry's own term
//!    is written whatever the reader says; a word of another term only when
//!    every neighbour's word is consistent or unrelated ("What does pass a
//!    decision to a word of another term?",
//!    8f2855b6-a6f7-418c-9b7a-e6d7f2d299a3 A), and a decision it is not
//!    written for keeps its word and identifier. A word put in whose term
//!    has no identifier on disk is written for no decision: the owner
//!    approves that entry first, which the report of the file names. The
//!    section is never asked: `status::written_by_tool` knows it, and every
//!    later step leaves it out.
//! 1. Every heading not yet asked with no neighbours on record at its
//!    heading hash gets the ten nearest neighbours of the pool recorded in
//!    the neighbours file, whatever state the rest of the file is in. The
//!    heading step itself reads none of them: the body step does.
//! 2. While a heading has no body, no body is read.
//! 3. When every heading has a body and no finding the agent clears without
//!    the reader stands on the file (a word over the limit, a banned phrase, a
//!    depends line over its bounds, a tell), each question with no rows at
//!    its body hash, or lacking a row for a neighbour recorded for its
//!    heading, gets the ten nearest neighbours of the pool and then the
//!    neighbours recorded for its heading that are still in the pool, each
//!    once, read with the body prompt ("What word does the reader give a
//!    neighbour of a question with its body?",
//!    d10dab89-1d42-4764-9d72-22d6fd6a9260 A; "Does the body step read the
//!    neighbours brought for the heading?",
//!    e1cbe055-5638-41ea-853e-13991b945ae1 A: yes), and the ten nearest
//!    other questions of the file, read with the plan prompt ("Does the body
//!    step bring the plan's own questions as neighbours?",
//!    aae3f502-1395-4812-96ef-71510a1df4db A: yes). While such a finding
//!    stands, the run prints it and reads nothing: the agent clears it first.
//!    A pair the reader gives no word for, twice, is a finding whose move is
//!    plan again; that question's rows wait, the others are read.
//! 4. What it prints is the file's status, what it read, the findings on the
//!    file and the file's moves, the one computation `show` reads too.
//!
//! The model is loaded when a heading has no neighbours on record or a
//! decision is to be read in a new word, and the reader only when a body or
//! such a decision is to be read. Planning stops without them
//! ("Does planning stop without the embedding model?",
//! 21cdad59-4f0c-42a5-b4f3-6af946637df3; "Does planning stop when the
//! reader is missing?", 623bb06f-1762-4a25-9f1b-90cb0923dbc8 A: yes);
//! `adr read` loads them too.
use crate::entry::{Book, Entry};
use crate::index;
use crate::ledger::{self, Ledger};
use crate::msg;
use crate::out::{self, Line};
use crate::plan::{self, Planning, Step};
use crate::reader;
use crate::record::{self, RecordFile};
use crate::repo;
use crate::rules::{Class, Command, Finding, Subject};
use crate::state;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Per "What does a command print of what it reads in the records?"
/// (f699dd2d A): the
/// file's status, the neighbours it brought (with the reader's word for a
/// body) and whether a line carries each, the findings on the file, and its
/// moves, and nothing else.
pub fn run(file: PathBuf) -> i32 {
    let root = match repo::find_root() {
        Some(r) => r,
        None => {
            out::eprint(&[out::refusal(
                Command::Plan,
                &msg::not_a_repo("plan", &[&file.display().to_string()], msg::Actor::Agent),
            )]);
            return 1;
        }
    };
    if super::refused_in_satellite(
        &root,
        Command::Plan,
        &[&file.display().to_string()],
        msg::Actor::Agent,
    ) {
        return 1;
    }
    // Planning is the planning of a topic file ("What does the agent do to
    // plan a topic file?"): the terms file, a blame file or any other path
    // is refused with the move, never read as a topic file. The path is
    // read as the shell that ran plan reads it.
    let rel = match state::given_rel(&root, &file) {
        Some(rel) if crate::rules::is_topic_file_path(&rel) => rel,
        rel => {
            let rel = rel.unwrap_or_else(|| file.display().to_string());
            out::eprint(&[out::refusal(
                Command::Plan,
                &msg::plan_not_a_topic_file(&rel),
            )]);
            return 1;
        }
    };
    let mut rf = match record::load(&root.join(&rel)) {
        Ok(rf) => rf,
        Err(e) => {
            out::eprint(&[out::refusal(
                Command::Plan,
                &msg::read_failed(&rel, &e, msg::topic_file_unread("plan", &rel, &e)),
            )]);
            return 1;
        }
    };
    // Planning a topic file that loads makes the session a planner
    // (6c406624), whatever the run finds after.
    if let Err(e) = crate::session::mark_planner(&root) {
        out::eprint(&[out::refusal(
            Command::Plan,
            &msg::write_failed(
                repo::ROLES_PATH,
                &e,
                msg::Next::owner(msg::Act::Rewrites(msg::Part::File(
                    repo::ROLES_PATH.to_string(),
                ))),
            ),
        )]);
        return 1;
    }
    rf.rel = rel;
    match plan_file(&root, &rf) {
        Ok(lines) => {
            out::print(&lines);
            0
        }
        Err(lines) => {
            out::eprint(&lines);
            1
        }
    }
}

/// The `parse` findings of the file (`rules::parse_findings`, the list
/// `show` and `check` print) and a heading used twice, filed under `plan`:
/// the planning keys its rows by heading text.
fn shape_refusals(rf: &RecordFile, led: &Ledger) -> Vec<crate::rules::Finding> {
    let mut out = crate::rules::parse_findings(&rf.rel, rf, led);
    out.extend(crate::rules::duplicate_heading_refusals(
        rf,
        &(0..rf.sections.len()).collect::<Vec<_>>(),
        led,
    ));
    out
}

struct Env {
    all: Vec<RecordFile>,
    /// The terms as every judgement reads them: an identifier on every
    /// entry (`rules::judged_terms`).
    terms: Vec<crate::terms::Term>,
    /// The terms file as it is on disk, entries with no identifier among
    /// them: an entry the owner has not approved has none.
    on_disk: Option<crate::terms::TermsFile>,
}

fn env(root: &Path) -> Env {
    let on_disk = state::load_terms(root);
    Env {
        all: record::load_all(root),
        terms: crate::rules::judged_terms(on_disk.as_ref()),
        on_disk,
    }
}

/// The planning records of `rf` as they stand, against the records `e`
/// and the ledger `led` loaded once for the run: `adr plan` writes
/// neighbours and reader rows, and the decisions a line of the terms file
/// writes in (`write_words`), never the terms or the ledger.
fn planning(root: &Path, rf: &RecordFile, e: &Env, led: &ledger::Ledger) -> Planning {
    plan::load(root, rf, &e.all, &e.terms, led)
}

/// What the questions in `idxs` brought at the heading step: each question,
/// then each of its neighbours, ten at most, in the one form of a neighbour.
fn did_heading(pl: &Planning, idxs: &[usize], out: &mut Vec<Line>) {
    for q in pl.questions.iter().filter(|q| idxs.contains(&q.idx)) {
        out.push(Line::Record {
            depth: 0,
            text: msg::plan_question_read(&q.entry, "heading"),
        });
        out.extend(
            plan::neighbour_lines_at(q, Step::Heading)
                .into_iter()
                .map(|text| Line::Record { depth: 1, text }),
        );
    }
}

/// What the questions in `idxs` brought at the body step: each question,
/// then the rows of the reader's words `show` prints under it, in its row
/// form (per "What does plan print of a neighbour at the body step?",
/// 9984884d A). Every other row stays under `adr show --reader`; when the
/// run left rows out, one line says how many it printed of how many and
/// where the rest are (per f699dd2d).
fn did_body(pl: &Planning, idxs: &[usize], rf: &RecordFile, out: &mut Vec<Line>) {
    let (mut printed, mut total) = (0, 0);
    for q in pl.questions.iter().filter(|q| idxs.contains(&q.idx)) {
        out.push(Line::Record {
            depth: 0,
            text: msg::plan_question_read(&q.entry, "heading with its body"),
        });
        total += q.body_neighbours.len();
        for row in q.body_neighbours.iter().filter_map(|n| n.shown_row()) {
            printed += 1;
            out.push(row);
        }
    }
    if printed < total {
        let rest = crate::moves::command(&["show", "--reader", &rf.rel]).to_string();
        out.push(Line::Record {
            depth: 0,
            text: msg::show_cut(printed, total, None, &rest),
        });
    }
}

/// What the run prints, or the refusal that stopped it. The run reads what
/// the step the file is at needs, then prints the file's status, what it
/// read, the findings on the file and the file's moves: the one computation
/// `show` reads too (per "Does a command
/// compute a move of its own?", aac5c313 A).
fn plan_file(root: &Path, rf: &RecordFile) -> Result<Vec<Line>, Vec<Line>> {
    let led = ledger::read(&root.join(repo::LEDGER_PATH));
    let shape = shape_refusals(rf, &led);
    if !shape.is_empty() {
        return Err(shape.into_iter().map(Line::Finding).collect());
    }
    let mut e = env(root);

    // The decisions a line of the terms file writes in, written in the text
    // it names before any heading is read; the file is read again after.
    let words = write_words(root, rf, &e, &led)?;
    let reloaded;
    let rf = if words.wrote {
        reloaded = reload(root, rf)?;
        e = env(root);
        &reloaded
    } else {
        rf
    };
    let mut read = Vec::new();
    // Read once for the run, from the file as the step above left it.
    let live = reader::Live::of(root);

    // The neighbours of each heading with no rows.
    let mut pl = planning(root, rf, &e, &led);
    let todo: Vec<usize> = pl.missing_heading().iter().map(|q| q.idx).collect();
    if !todo.is_empty() {
        let queries: Vec<String> = todo
            .iter()
            .map(|&i| plan::heading_text(&rf.sections[i]))
            .collect();
        let near = index::nearest(root, &led, &queries, index::NEIGHBOURS).map_err(stop)?;
        let entries: Vec<(String, Vec<String>)> = todo
            .iter()
            .zip(&near)
            .map(|(&i, n)| {
                (
                    record::heading_hash(&rf.sections[i]),
                    n.iter().map(|x| x.id.clone()).collect(),
                )
            })
            .collect();
        crate::neighbours::record(root, &entries, &live).map_err(stop)?;
        pl = planning(root, rf, &e, &led);
        did_heading(&pl, &todo, &mut read);
    }

    // Once every heading has its neighbours on record and its body, the
    // neighbours of each question with its body. The reader reads only when
    // no finding the agent clears without it stands on the file (a word over
    // the limit, a banned phrase, a depends line over its bounds, a tell): the
    // run prints those at once, and the rows wait on them. The finding of
    // the planning itself (a step without its record) is what the step
    // clears, never what stops it.
    let tests = crate::ties::all(root, &repo::Source::WorkingTree);
    let index = crate::rules::RepoIndex::new(root, &e.all, &e.terms, &led);
    let todo: Vec<usize> = pl.missing_body().iter().map(|q| q.idx).collect();
    let mut no_word: Vec<Finding> = words.findings;
    let read_bodies = pl.without_body().is_empty()
        && !todo.is_empty()
        // The one judgement `check` and `approve` read (`judge_topic_file_in`),
        // so the three agree on whether the rows wait.
        && !crate::rules::judge_topic_file_in(root, rf, &e.all, &e.terms, &led, &index)
            .iter()
            .any(Finding::blocks_the_reader);
    if read_bodies {
        // The other questions not yet asked are ranked by their own text. One
        // call embeds the texts of the questions to read and of every
        // planned question.
        let planned: Vec<usize> = pl
            .questions
            .iter()
            .filter(|q| q.has_body)
            .map(|q| q.idx)
            .collect();
        let mut queries: Vec<String> = todo
            .iter()
            .map(|&i| record::body_text(rf, &rf.sections[i]))
            .collect();
        queries.extend(
            planned
                .iter()
                .map(|&i| record::body_text(rf, &rf.sections[i])),
        );
        let (near, qv) =
            index::nearest_with_vectors(root, &led, &queries, index::NEIGHBOURS).map_err(stop)?;
        let vecs = &qv[todo.len()..];
        // The text of each record of the pool, by identifier, for the
        // neighbours recorded for a heading: the pool the planning waits on
        // (`plan::Shared`), the texts `nearest` embeds.
        let pool_text: HashMap<String, String> = index::pool(&e.all, &led, &e.terms)
            .into_iter()
            .map(|r| (r.id, r.text))
            .collect();
        for (&i, n) in todo.iter().zip(&near) {
            let own: Vec<usize> = match planned.iter().position(|&p| p == i) {
                Some(me) if planned.len() > 1 => {
                    index::rank(&vecs[me], vecs, |k| k != me, index::NEIGHBOURS)
                        .into_iter()
                        .map(|(k, _)| planned[k])
                        .collect()
                }
                _ => Vec::new(),
            };
            // The body's ten nearest, then each neighbour recorded for the
            // heading that is in the pool and not among them.
            let mut pool: Vec<(String, String)> =
                n.iter().map(|x| (x.id.clone(), x.text.clone())).collect();
            for h in pl
                .questions
                .iter()
                .find(|q| q.idx == i)
                .map_or(&[][..], |q| &q.heading_neighbours[..])
            {
                if let Some(text) = pool_text.get(&h.key) {
                    if !pool.iter().any(|(id, _)| *id == h.key) {
                        pool.push((h.key.clone(), text.clone()));
                    }
                }
            }
            // A pair the reader gave no word for, twice, is a finding whose
            // move is this command again; the question's rows wait, the
            // other questions are read on.
            let got = reader::read_live(root, &plan::body_pairs(rf, i, &pool, &own), &live)
                .map_err(stop)?;
            for f in got.failed {
                let said = msg::reader_no_word(
                    &Entry::of_section(&led, rf, &rf.sections[i]),
                    &neighbour_entry(&f.neighbour, rf, &e, &index.planning.book, &led),
                    &f.error,
                    crate::moves::clause(crate::moves::MoveKind::Plan {
                        rel: rf.rel.clone(),
                    }),
                );
                no_word.push(
                    Finding::said(Class::Reader, said)
                        .about(Subject::TopicFile(rf.rel.clone()))
                        .in_section(i),
                );
            }
        }
        pl = planning(root, rf, &e, &led);
        // What it read: the questions whose rows the run made; one with a
        // pair the reader gave no word for has none.
        let made: Vec<usize> = pl
            .questions
            .iter()
            .filter(|q| todo.contains(&q.idx) && q.body_done)
            .map(|q| q.idx)
            .collect();
        did_body(&pl, &made, rf, &mut read);
    }
    // What the run prints is read after the rows it wrote: the status, the
    // findings and the moves of the file as it stands now. A question with
    // a pair the reader gave no word for has its rows missing for that one
    // reason, so that finding stands in for the rows-missing one.
    let mut report = if read_bodies {
        crate::moves::of_topic_file_in(root, rf, &e.all, &e.terms, &led, &tests)
    } else {
        crate::moves::of_topic_file_with(root, rf, &e.all, &e.terms, &led, &tests, &index)
    };
    let waiting: Vec<String> = no_word
        .iter()
        .flat_map(|f| f.sections.iter())
        .map(|&i| msg::plan_rows_missing(&Entry::of_section(&led, rf, &rf.sections[i])).found)
        .collect();
    report.findings.retain(|f| !waiting.contains(&f.found));
    report.findings.splice(0..0, no_word);

    let mut lines = words.events;
    lines.push(crate::commands::show::topic_file_status_line(&led, rf));
    lines.extend(read);
    lines.extend(out::report(&report));
    Ok(lines)
}

/// What the step that writes the decisions a line writes in did.
struct Words {
    /// The write, as a command prints a file it wrote
    /// ("What does a writing command print?", 8846f6d1 A).
    events: Vec<Line>,
    /// A pair the reader gave no word for, twice.
    findings: Vec<Finding>,
    wrote: bool,
}

/// The file `rf` as the step left it on disk, its path as the run read it.
fn reload(root: &Path, rf: &RecordFile) -> Result<RecordFile, Vec<Line>> {
    let mut written = record::load(&root.join(&rf.rel)).map_err(|e| {
        out::stop(
            Command::Plan,
            &msg::read_failed(&rf.rel, &e, msg::topic_file_unread("plan", &rf.rel, &e)),
        )
    })?;
    written.rel = rf.rel.clone();
    Ok(written)
}

/// Writes, in `rf`, the section that holds each current decision of it a
/// `replaced:` line writes in, in the text the line puts in, right after the
/// decision (per "What does write the word a line of a term's entry
/// names?", b23d52fe A, and "What does the decision written in another
/// word keep of the one it supersedes?", e4a046f8 A: its section, its letter
/// and its place). The reader reads each against the `index::NEIGHBOURS`
/// nearest other current decisions of the pool; a word of the entry's own
/// term is written whatever the words are, a word of another term when every
/// word is consistent or unrelated (8f2855b6 A). A decision that stands
/// already (written, read and not passed, or superseded by a question not
/// answered yet), has a line with a fault, or whose word put in names a term
/// the owner has not approved is left as it is.
fn write_words(root: &Path, rf: &RecordFile, e: &Env, led: &Ledger) -> Result<Words, Vec<Line>> {
    let mut words = Words {
        events: Vec::new(),
        findings: Vec::new(),
        wrote: false,
    };
    let Some(file) = e.all.iter().position(|f| f.rel == rf.rel) else {
        return Ok(words);
    };
    let written_in = crate::terms::written_in(&e.all, &e.terms, led);
    let rows = reader::rows_via(root, &repo::Source::WorkingTree);
    let model = reader::model_of(root);
    // What the one standing of a decision (`terms::Standing`) leaves for the
    // tool to write: nothing is read or written for a word of an entry the
    // owner has not approved, or for a decision read and not passed.
    let unapproved = e
        .on_disk
        .as_ref()
        .map(|tf| crate::terms::unapproved_ids(tf, &e.terms))
        .unwrap_or_default();
    let ready: Vec<&crate::terms::WrittenIn> = written_in
        .iter()
        .filter(|r| r.file == file && !r.faulty)
        .filter(|r| r.standing(&rows, model, led, &unapproved) == crate::terms::Standing::Waiting)
        .collect();
    if ready.is_empty() {
        return Ok(words);
    }

    let queries: Vec<(String, String)> = ready
        .iter()
        .map(|r| (r.text.clone(), r.id.clone()))
        .collect();
    let near =
        index::nearest_decisions_but(root, led, &queries, index::NEIGHBOURS).map_err(stop)?;
    let book = Book::new(&e.all, &[], &e.terms, led);
    let phrases = crate::terms::phrases_of(&e.terms);
    let live = reader::Live::of(root);
    let mut written: Vec<(usize, Vec<String>)> = Vec::new();
    for (r, near) in ready.iter().zip(&near) {
        let pairs: Vec<reader::Pair> = near
            .iter()
            .map(|n| reader::Pair {
                kind: reader::Kind::Set,
                new_text: r.text.clone(),
                neighbour: n.id.clone(),
                neighbour_text: n.text.clone(),
                letters: Vec::new(),
            })
            .collect();
        let got = reader::read_live(root, &pairs, &live).map_err(stop)?;
        // A pair the reader gave no word for, twice, is a finding whose
        // move is this command again; the decision is not written.
        if !got.failed.is_empty() {
            for f in got.failed {
                let said = msg::reader_no_word(
                    &Entry::of_section(led, rf, &rf.sections[r.section]),
                    &book.entry(&f.neighbour),
                    &f.error,
                    crate::moves::clause(crate::moves::MoveKind::Plan {
                        rel: rf.rel.clone(),
                    }),
                );
                words.findings.push(
                    Finding::said(Class::Reader, said).about(Subject::TopicFile(rf.rel.clone())),
                );
            }
            continue;
        }
        let passed = got
            .rows
            .iter()
            .flatten()
            .all(|row| crate::terms::PASSING.contains(&row.word.as_str()));
        if r.other_term && !passed {
            continue;
        }
        let new_id = uuid::Uuid::new_v4().to_string();
        let section = crate::terms::rewrite(
            &rf.lines,
            &rf.sections[r.section],
            &r.writing,
            &phrases,
            &new_id,
        );
        written.push((rf.sections[r.section].end, section));
    }
    if written.is_empty() {
        return Ok(words);
    }
    // Each section goes in after its decision, the last first, so the
    // places of the others stand.
    written.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
    let mut lines = rf.lines.clone();
    for (mut at, mut section) in written {
        // One blank line between the decision and the section and between the
        // section and what follows, whatever the lines at the place hold.
        let blank = |l: Option<&String>| l.is_none_or(|l| l.trim().is_empty());
        // A file that ends with a newline holds it as a last empty line: the
        // section goes in before it, and the file keeps exactly that one.
        let ends_with_newline = at == lines.len() && at > 0 && blank(lines.get(at - 1));
        if ends_with_newline {
            while lines.len() > 1 && blank(lines.last()) {
                lines.pop();
            }
            at = lines.len();
            section.push(String::new());
        }
        if at > 0 && !blank(lines.get(at - 1)) {
            section.insert(0, String::new());
        }
        if at < lines.len() && !blank(lines.get(at)) {
            section.push(String::new());
        }
        lines.splice(at..at, section);
    }
    let mut file = rf.clone();
    file.lines = lines;
    record::save(&file).map_err(|err| {
        out::stop(
            Command::Plan,
            &msg::write_failed(&rf.rel, err, msg::Next::agent(msg::Act::RunsAgain)),
        )
    })?;
    words.events.push(Line::Event(out::Event::FileWritten {
        path: rf.rel.clone(),
    }));
    words.wrote = true;
    Ok(words)
}

/// The neighbour a reader row names by `key`: a question of the file by the
/// key of its body, a decision or a term of the pool by its identifier (a
/// term with no identifier by its name).
fn neighbour_entry(
    key: &str,
    rf: &RecordFile,
    e: &Env,
    book: &Book,
    led: &ledger::Ledger,
) -> Entry {
    if key.starts_with("text:") {
        if let Some(sec) = rf.sections.iter().find(|s| {
            !s.is_skeleton && reader::neighbour_key_of_text(&record::body_text(rf, s)) == key
        }) {
            return Entry::of_section(led, rf, sec);
        }
    }
    book.of_id(key)
        .or_else(|| e.terms.iter().find(|t| t.name == key).map(Entry::of_term))
        .unwrap_or_else(|| Entry::bare(key, &rf.rel, crate::status::QuestionStatus::NotAsked))
}

/// A stop of the model or the reader: the error, which names its move.
/// What stopped `plan`, every line of it led by the command's name once
/// (`out::stop`).
fn stop(e: String) -> Vec<Line> {
    out::stop(Command::Plan, &e)
}
