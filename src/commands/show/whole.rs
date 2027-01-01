//! A thing in the records asked for whole (per "What does the tool print of
//! a thing in the records asked for whole?", 8de020ad A): its entry, its text
//! as the record holds it with the option picked marked, what it stands on,
//! what stands on it, and the findings and moves that concern it. A file or a
//! topic is printed in its file form.
use super::concern::of_printed;
use super::file::{file_form, neighbours_of};
use super::name::Target;
use super::topic::{is_answered, reader_lines};
use super::tree;
use super::{Records, Views};
use crate::approval;
use crate::entry::{self, Entry};
use crate::msg;
use crate::out::Line;
use crate::plan;
use crate::record::{self, Dep, RecordFile, Section};
use crate::status::{self, QuestionStatus};
use crate::terms::Term;
use crate::view::named;

/// The lines of the things `targets` name, each whole, in order.
pub(super) fn targets(r: &Records, targets: &[Target], views: Views) -> Result<Vec<Line>, String> {
    let mut lines = Vec::new();
    for t in targets {
        match t {
            Target::Question { rel, idx } => {
                let rf = r
                    .topic_files
                    .iter()
                    .find(|rf| &rf.rel == rel)
                    .expect("a target names a file the records hold");
                lines.extend(question(r, rf, *idx, views));
            }
            Target::Past { id } => lines.extend(past(r, id)),
            Target::Term { idx } => lines.extend(term(r, &r.terms_list[*idx], views)),
            Target::File { rel } => match r.topic_files.iter().find(|rf| &rf.rel == rel) {
                Some(rf) if views.tree => lines.extend(tree::file(r, rf)),
                _ => lines.extend(file_form(r, rel, views)?),
            },
        }
    }
    Ok(lines)
}

/// A question asked for whole, in the blocks it is printed in: the terminal
/// prints them one after another, the page lays them out.
pub(crate) struct Blocks {
    pub(crate) entry: Line,
    /// The line on what binds, of an answered question alone: nothing binds
    /// yet in an open one, nor any more in a superseded one.
    pub(crate) binds: Option<Line>,
    pub(crate) text: Vec<Line>,
    pub(crate) stands_on: Vec<Line>,
    pub(crate) supersedes: Vec<Line>,
    pub(crate) stands_on_it: Vec<Line>,
    pub(crate) replaced_by: Vec<Line>,
    /// The reader's words on the question.
    pub(crate) reader: Vec<Line>,
}

/// `Blocks` of the question `idx` of `rf`. Under `--tree` each block of what
/// it stands on, supersedes or holds up is the same block walked to the end.
pub(crate) fn blocks(r: &Records, rf: &RecordFile, idx: usize, views: Views) -> Blocks {
    let sec = &rf.sections[idx];
    let st = status::question_status_in(&r.led, rf, sec);
    Blocks {
        entry: Line::whole(Entry::of_section(&r.led, rf, sec)),
        binds: (st == QuestionStatus::Answered).then(binds),
        text: text_lines(r, rf, sec),
        stands_on: if views.tree {
            tree::stands_on(r, rf, idx)
        } else {
            stands_on(r, rf, sec)
        },
        supersedes: if views.tree {
            tree::superseded(r, sec)
        } else {
            supersedes(r, sec)
        },
        stands_on_it: if views.tree {
            tree::stands_on_it(r, rf, idx)
        } else {
            stands_on_it(r, rf, idx)
        },
        replaced_by: replaced_by(r, sec),
        reader: if views.reader || !is_answered(st) {
            reader_lines(r, rf, idx, views.reader, &plan::BodyIndex::of(rf))
        } else {
            Vec::new()
        },
    }
}

/// The question `idx` of `rf` whole.
fn question(r: &Records, rf: &RecordFile, idx: usize, views: Views) -> Vec<Line> {
    let sec = &rf.sections[idx];
    let b = blocks(r, rf, idx, views);
    let mut lines = vec![b.entry];
    lines.extend(b.binds);
    for block in [
        b.text,
        b.stands_on,
        b.supersedes,
        b.stands_on_it,
        b.replaced_by,
        b.reader,
    ] {
        lines.extend(block);
    }
    if views.neighbours
        && matches!(
            status::question_status_in(&r.led, rf, sec),
            QuestionStatus::NoBody | QuestionStatus::NotAsked | QuestionStatus::Asked
        )
    {
        lines.extend(
            neighbours_of(r, rf, &sec.heading_text)
                .into_iter()
                .map(|text| Line::Record { depth: 1, text }),
        );
    }
    lines.extend(of_printed(r, &[(rf, idx)], &[]));
    lines
}

/// A question no topic file holds any more whole: its entry, its text from
/// the newest committed version of the file that held it, and what replaced
/// it.
fn past(r: &Records, id: &str) -> Vec<Line> {
    let mut lines = Vec::new();
    if let Some(entry) = r.book().of_id(id) {
        lines.push(Line::whole(entry.clone()));
        let old = approval::committed_topics(&r.root, &entry.file)
            .find(|v| v.sections.iter().any(|s| s.id.as_deref() == Some(id)));
        if let Some(old) = &old {
            if let Some(sec) = old.sections.iter().find(|s| s.id.as_deref() == Some(id)) {
                lines.extend(text_lines(r, old, sec));
                lines.extend(stands_on(r, old, sec));
                lines.extend(supersedes(r, sec));
            }
        }
    }
    lines.extend(replaced_by_of(r, id));
    lines
}

/// The term `t` whole: its entry, its aliases, the current decisions that
/// stand on it, and its move.
fn term(r: &Records, t: &Term, views: Views) -> Vec<Line> {
    let mut lines = vec![Line::whole(Entry::of_term(t))];
    if !t.aliases.is_empty() {
        lines.push(Line::Record {
            depth: 1,
            text: msg::show_aliases(&t.aliases),
        });
    }
    // Under `--tree` the questions whose depends line names the term, each
    // with what stands on it; a decision that only pairs a word to the term
    // stands on it by no depends line and is in no tree.
    if views.tree {
        lines.extend(tree::on_term(r, t));
    } else {
        let on_it = super::term_dependents(r, t);
        lines.extend(labelled(
            msg::show_stands_on_it(),
            on_it.into_iter().map(|e| Line::entry(1, e)).collect(),
        ));
    }
    lines.extend(of_printed(r, &[], &[t]));
    lines
}

/// The lines of the section `sec` of `rf` as the file holds them, less its
/// heading and the lines the entry and the lists after it say again (`id:`,
/// `terms:`, `depends:`, `supersedes:`, an `unrelated:` line, the answer): the
/// line of the option the owner picked marked with a leading `*`. Its Why and
/// Costs lines carry no mark: they explain the option and do not bind (per
/// "What binds in an answered question?", 28b5837d A).
fn text_lines(r: &Records, rf: &RecordFile, sec: &Section) -> Vec<Line> {
    let picked = entry::answer_letter(&r.led, sec);
    let mut lines = Vec::new();
    for line in section_lines(rf, sec) {
        let is_picked = picked.is_some() && option_letter(&line) == picked;
        // A `blame:` line names its file as the file form does, not by its
        // identifier.
        let line = if line.starts_with("blame:") {
            named(&line, r.names())
        } else {
            line
        };
        lines.push(Line::Record {
            depth: 1,
            text: format!("{}{}", if is_picked { "* " } else { "  " }, line),
        });
    }
    lines
}

/// The line on what binds in the text printed with it (`msg::show_binds`).
pub(crate) fn binds() -> Line {
    Line::Record {
        depth: 0,
        text: msg::show_binds(),
    }
}

/// `lines` with the line on what binds kept where it first stands: one says it
/// for the whole print, however many decisions it holds.
pub(super) fn binds_once(lines: Vec<Line>) -> Vec<Line> {
    let mut said = false;
    lines
        .into_iter()
        .filter(|l| {
            let binds = matches!(l, Line::Record { depth: 0, text } if *text == msg::show_binds());
            let again = binds && said;
            said |= binds;
            !again
        })
        .collect()
}

/// The letter of an option line, `- A) ...`.
fn option_letter(line: &str) -> Option<char> {
    let rest = line.strip_prefix("- ")?;
    let mut chars = rest.chars();
    let letter = chars.next()?;
    (chars.next() == Some(')')).then_some(letter)
}

/// The lines of `sec` the whole form prints as text, no blank line among
/// them.
pub(super) fn section_lines(rf: &RecordFile, sec: &Section) -> Vec<String> {
    rf.lines[sec.start + 1..sec.end]
        .iter()
        .map(|l| l.trim_end())
        .filter(|l| !l.trim().is_empty() && !is_listed(l))
        .map(str::to_string)
        .collect()
}

/// A line of a section the entry or a list says in its place.
fn is_listed(line: &str) -> bool {
    ["id: ", "terms: ", "depends:", "supersedes:", "**Answer:**"]
        .iter()
        .any(|p| line.starts_with(p))
        || line.starts_with(crate::tells::UNRELATED_PREFIX)
}

/// What `sec` stands on, each as an entry.
fn stands_on(r: &Records, rf: &RecordFile, sec: &Section) -> Vec<Line> {
    let mut lines = Vec::new();
    if !sec.depends.is_empty() {
        lines.push(Line::Record {
            depth: 0,
            text: msg::show_stands_on(),
        });
        for d in &sec.depends {
            let line = match d {
                Dep::Id { id, .. } => match r.book().of_id(id) {
                    Some(e) => Line::entry(1, e),
                    None => Line::Record {
                        depth: 1,
                        text: id.clone(),
                    },
                },
                Dep::Text { text, .. } => stood_on_by_name(r, rf, text),
            };
            lines.push(with_set(line, d.set()));
        }
    }
    lines
}

/// What `sec` supersedes, each as an entry.
fn supersedes(r: &Records, sec: &Section) -> Vec<Line> {
    let mut lines = Vec::new();
    if !sec.supersedes.is_empty() {
        lines.push(Line::Record {
            depth: 0,
            text: msg::show_supersedes(),
        });
        for entry in &sec.supersedes {
            let id = crate::record::supersedes_name(entry);
            let line = match r.book().of_id(id) {
                Some(e) => Line::entry(1, e),
                None => Line::Record {
                    depth: 1,
                    text: id.to_string(),
                },
            };
            lines.push(with_set(
                line,
                crate::record::supersedes_set(entry).as_ref(),
            ));
        }
    }
    lines
}

/// `line` with the answer set its depends entry carries after it on the same
/// line (`=A`, `=A|B`, `=*`), spelled as the depends line spells it.
pub(super) fn with_set(line: Line, set: Option<&record::AnswerSet>) -> Line {
    let suffix = record::set_suffix(&set.cloned());
    if suffix.is_empty() {
        return line;
    }
    match line {
        entry @ Line::Entry { .. } => entry.with_set(suffix),
        Line::Record { depth, text } => Line::Record {
            depth,
            text: format!("{} {}", text, suffix),
        },
        other => other,
    }
}

/// A depends entry written as a name: the term of that name or alias, or the
/// question of that heading in the same file.
pub(super) fn stood_on_by_name(r: &Records, rf: &RecordFile, text: &str) -> Line {
    let text = text.trim();
    let term = r.terms_list.iter().find(|t| {
        std::iter::once(&t.name)
            .chain(&t.aliases)
            .any(|n| n.trim().eq_ignore_ascii_case(text))
    });
    if let Some(t) = term {
        return Line::entry(1, Entry::of_term(t));
    }
    match rf.heading_section(text) {
        Some(i) => Line::entry(1, Entry::of_section(&r.led, rf, &rf.sections[i])),
        None => Line::Record {
            depth: 1,
            text: text.to_string(),
        },
    }
}

/// The current and open questions whose depends line names the question
/// `idx` of `rf`, in the
/// order of the topic files, as entries. A refused, superseded or withdrawn
/// question is left out: its depends line is a record of what it stood on,
/// nothing rests on it through it any more. An entry written as a heading
/// text names it in its own file only; an identifier names it wherever the
/// line stands (per "What does a depends entry name?").
fn stands_on_it(r: &Records, rf: &RecordFile, idx: usize) -> Vec<Line> {
    let sec = &rf.sections[idx];
    let found = crate::depends::directly_on(
        &r.topic_files,
        &r.led,
        sec.id.as_deref(),
        Some((&rf.rel, idx)),
        crate::depends::Standing::Live,
    )
    .into_iter()
    .map(|(other, i)| Line::entry(1, Entry::of_section(&r.led, other, &other.sections[i])))
    .collect();
    labelled(msg::show_stands_on_it(), found)
}

/// What replaced a superseded question, as entries.
fn replaced_by(r: &Records, sec: &Section) -> Vec<Line> {
    sec.id
        .as_deref()
        .map(|id| replaced_by_of(r, id))
        .unwrap_or_default()
}

/// What replaced the question `id`: each `superseded` row holds the id of a
/// question that replaced it; a decision several questions supersede has one
/// row for each (per "Does one decision supersede several?"), named in
/// ledger order.
fn replaced_by_of(r: &Records, id: &str) -> Vec<Line> {
    let mut by: Vec<&str> = Vec::new();
    for row in r
        .led
        .rows
        .iter()
        .filter(|row| row.id == id && row.event == "superseded")
    {
        let b = row.detail.trim();
        if !b.is_empty() && !by.contains(&b) {
            by.push(b);
        }
    }
    let found = by
        .into_iter()
        .map(|b| match r.book().of_id(b) {
            Some(e) => Line::entry(1, e),
            None => Line::Record {
                depth: 1,
                text: b.to_string(),
            },
        })
        .collect();
    labelled(msg::show_replaced_by(), found)
}

/// `found` under `label`; nothing when there is none.
pub(super) fn labelled(label: String, found: Vec<Line>) -> Vec<Line> {
    if found.is_empty() {
        return found;
    }
    let mut lines = vec![Line::Record {
        depth: 0,
        text: label,
    }];
    lines.extend(found);
    lines
}
