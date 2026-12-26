//! Words given to `show` that name no thing (per "What do words given to
//! show match?", 87e93b8e A): the ten questions that hold the most of them
//! best, each as its entry, the line that holds a word under an answered
//! entry that holds it in its body alone (per "What does show print of a
//! question that words match in its body alone?", 91c4dfbb A), the moves of
//! what is printed, and the count per file with the command for the rest
//! (per "What bounds the questions show prints?", 7ed5147d A). Words that
//! match nothing print one line saying so and the three decisions nearest by
//! embedding (per "What does show print when words match nothing in the
//! records?", ca2ec4d5 A).
use super::bare::{cut_line, CAP};
use super::concern::{of_printed, Printed};
use super::whole::section_lines;
use super::{Records, Views};
use crate::entry::{self, Entry};
use crate::msg::{self};
use crate::out::{self, Line};
use crate::rules::Command;
use crate::search::{self, Doc};
use crate::status;

/// The longest line of a question printed under its entry, cut with `…`.
const SNIPPET: usize = 160;

/// The lines `words` give: the matches of the questions not dead, or the
/// nearest decisions when none matches.
pub(super) fn words(r: &Records, args: &[String], all: bool, views: Views) -> Vec<Line> {
    let query = search::distinct_tokens(&args.join(" "));
    let pool: Vec<Printed> = r
        .topic_files
        .iter()
        .flat_map(|rf| (0..rf.sections.len()).map(move |i| (rf, i)))
        .filter(|(rf, i)| !status::question_status_in(&r.led, rf, &rf.sections[*i]).is_dead())
        .collect();
    let docs: Vec<Doc> = pool.iter().map(|(rf, i)| doc(r, rf, *i)).collect();
    let ranked = search::rank(&query, &docs);
    if ranked.is_empty() {
        return nothing_found(r, args, &query);
    }
    let shown = if all {
        ranked.len()
    } else {
        ranked.len().min(CAP)
    };
    let printed: Vec<Printed> = ranked[..shown].iter().map(|&i| pool[i]).collect();
    let mut lines = Vec::new();
    let mut explains = false;
    for (rf, i) in &printed {
        let sec = &rf.sections[*i];
        // Under `--tree` each match is the root of what stands on it, in
        // the place of the line that holds the word.
        if views.tree {
            lines.extend(super::tree::under(r, rf, *i));
            continue;
        }
        lines.push(Line::entry(0, Entry::of_section(&r.led, rf, sec)));
        let snippet = snippet(r, rf, *i, &query);
        explains |= snippet.is_some()
            && status::question_status_in(&r.led, rf, sec) == status::QuestionStatus::Answered;
        lines.extend(snippet);
    }
    // A line of a decision's body reads as a rule under its entry: what binds
    // is said once, above the matches.
    if explains {
        lines.insert(0, super::whole::binds());
    }
    lines.extend(of_printed(r, &printed, &[]));
    if shown < ranked.len() {
        let files: Vec<String> = ranked.iter().map(|&i| pool[i].0.rel.clone()).collect();
        lines.push(cut_line(shown, &files, args));
    }
    lines
}

/// The three fields of the question `i` of `rf`: its heading, the option
/// picked or every option, every line of the section beside the lines the
/// entry and the lists say.
fn doc(r: &Records, rf: &crate::record::RecordFile, i: usize) -> Doc {
    let sec = &rf.sections[i];
    let option = match entry::chosen_sentence(&r.led, sec) {
        Some(s) => s.to_string(),
        None => sec
            .options
            .iter()
            .filter_map(|o| o.sentence.as_deref())
            .collect::<Vec<_>>()
            .join(" "),
    };
    Doc {
        heading: sec.heading_text.clone(),
        option,
        body: body_lines(rf, sec).join("\n"),
    }
}

/// The body of a question: its lines but the ones the entry and the lists
/// say (`blame:` too).
fn body_lines(rf: &crate::record::RecordFile, sec: &crate::record::Section) -> Vec<String> {
    section_lines(rf, sec)
        .into_iter()
        .filter(|l| !l.starts_with("blame:"))
        .collect()
}

/// The first line of the question `i` of `rf` that holds a word, when no
/// word is in its heading or the option picked: the reason it matched (per
/// "What does show print of a question that words match in its body
/// alone?", 91c4dfbb A).
fn snippet(
    r: &Records,
    rf: &crate::record::RecordFile,
    i: usize,
    query: &[String],
) -> Option<Line> {
    let sec = &rf.sections[i];
    let sentence = entry::chosen_sentence(&r.led, sec).unwrap_or_default();
    if search::holds(&sec.heading_text, query) || search::holds(sentence, query) {
        return None;
    }
    let line = body_lines(rf, sec)
        .into_iter()
        .find(|l| search::holds(l, query))?;
    let line = line.trim();
    let text = if line.chars().count() > SNIPPET {
        let cut: String = line.chars().take(SNIPPET).collect();
        format!("{}…", cut)
    } else {
        line.to_string()
    };
    Some(Line::Record { depth: 1, text })
}

/// One line saying no question holds the words, then the three decisions
/// nearest by embedding under a line that marks them as near; when the model
/// cannot be loaded, the refusal that says so. Words with no alphanumeric
/// token (`query` empty) have nothing to be near: the one line alone.
fn nothing_found(r: &Records, args: &[String], query: &[String]) -> Vec<Line> {
    let said = if query.is_empty() { args } else { query };
    let mut lines = vec![Line::Record {
        depth: 0,
        text: msg::show_no_match(said),
    }];
    if query.is_empty() {
        return lines;
    }
    match crate::index::nearest_decisions(&r.root, &r.led, &args.join(" "), 3) {
        Ok(near) => {
            let entries: Vec<Entry> = near.iter().filter_map(|n| r.book().of_id(&n.id)).collect();
            if !entries.is_empty() {
                lines.push(Line::Record {
                    depth: 0,
                    text: msg::show_near(),
                });
                lines.extend(entries.into_iter().map(|e| Line::entry(1, e)));
            }
        }
        Err(e) => lines.push(out::refusal(Command::Show, &e)),
    }
    lines
}
