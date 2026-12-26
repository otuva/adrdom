//! `show --tree`: what each thing named stands on and what stands on it,
//! level after level to the end, as a tree (per "Does a command keep a
//! computed view under a flag?", 297c6a8f A). Each node is an entry (per
//! "What does the tool print of a thing in the records it names?", d9e7a3fc
//! A), and each level is the level the whole form prints (per "What does the
//! tool print of a thing in the records asked for whole?", 8de020ad A): the
//! entries of a depends line upward, `depends::directly_on` downward, the
//! same reading the supersedes rule takes (per "Does a supersedes line name
//! every current decision standing on its target?", 796a2544 A). Under a
//! question not yet answered, its supersedes line is the tree of what
//! leaves force with it: each decision the line names that stands on no
//! other it names, and under it every current decision standing on it.
//!
//! A question that stands on two questions is a node under each. A walk
//! never enters a question already on its own path, so a draft whose lines
//! turn back on themselves ends. The flag deepens the blocks of the whole
//! form and changes nothing else it prints.
use super::file::topic_file_status_line;
use super::whole;
use super::Records;
use crate::depends::{self, Standing};
use crate::entry::Entry;
use crate::msg;
use crate::out::{self, Line};
use crate::record::{Dep, RecordFile, Section};
use crate::state;
use crate::status;
use crate::terms::Term;

/// A question on the path of a walk: its file and its place there.
type Path<'a> = Vec<(&'a str, usize)>;

/// The questions a walk printed, each as its file and its place there.
type Walked = Vec<(String, usize)>;

/// What the question `idx` of `rf` stands on, to the end, and the tree of
/// what its supersedes line takes out of force: the blocks `whole` prints
/// one level of.
pub(super) fn references(r: &Records, rf: &RecordFile, idx: usize) -> Vec<Line> {
    let sec = &rf.sections[idx];
    let mut lines = Vec::new();
    let path: Path = vec![(&rf.rel, idx)];
    if !sec.depends.is_empty() {
        lines.push(label(msg::show_stands_on()));
        for d in &sec.depends {
            lines.extend(above(r, rf, d, 1, &path));
        }
    }
    lines.extend(superseded(r, sec));
    lines
}

/// What stands on the question `idx` of `rf`, to the end.
pub(super) fn stands_on_it(r: &Records, rf: &RecordFile, idx: usize) -> Vec<Line> {
    let path: Path = vec![(&rf.rel, idx)];
    whole::labelled(
        msg::show_stands_on_it(),
        below(r, rf, idx, 1, Standing::Live, &path, &mut Vec::new()),
    )
}

/// The question `idx` of `rf` as the root of what stands on it: a match of
/// words under `--tree`, a root of a file's tree. `walked` takes every
/// question printed.
fn root(r: &Records, rf: &RecordFile, idx: usize, walked: &mut Walked) -> Vec<Line> {
    let sec = &rf.sections[idx];
    let mut lines = vec![Line::node(0, Entry::of_section(&r.led, rf, sec))];
    walked.push((rf.rel.clone(), idx));
    let path: Path = vec![(&rf.rel, idx)];
    lines.extend(below(r, rf, idx, 1, Standing::Live, &path, walked));
    lines
}

/// `root` for a caller that keeps no count of what was printed.
pub(super) fn under(r: &Records, rf: &RecordFile, idx: usize) -> Vec<Line> {
    root(r, rf, idx, &mut Vec::new())
}

/// The questions whose depends line names the term `t`, each with what
/// stands on it.
pub(super) fn on_term(r: &Records, t: &Term) -> Vec<Line> {
    let mut on_it = Vec::new();
    for (rf, i) in depends::directly_on_term(&r.topic_files, &r.led, t, Standing::Live) {
        on_it.push(Line::node(
            1,
            Entry::of_section(&r.led, rf, &rf.sections[i]),
        ));
        let path: Path = vec![(&rf.rel, i)];
        on_it.extend(below(r, rf, i, 2, Standing::Live, &path, &mut Vec::new()));
    }
    whole::labelled(msg::show_stands_on_it(), on_it)
}

/// A topic file under `--tree`: its tree, then its findings and moves.
pub(super) fn file(r: &Records, rf: &RecordFile) -> Vec<Line> {
    let mut lines = file_lines(r, rf);
    lines.extend(out::report(&super::findings::topic_file_report(r, rf)));
    lines
}

/// The tree of a topic file, without its findings and moves: its status
/// line, its topic summary, then each question of it not refused, superseded
/// or withdrawn that stands on no such question of the file, with what stands
/// on it in this file and every other. A question no root reaches (its lines turn back on
/// themselves) follows as a root of its own, so every question of the file
/// is in the tree.
pub(crate) fn file_lines(r: &Records, rf: &RecordFile) -> Vec<Line> {
    let live = |i: usize| !state::is_dead(&r.led, &rf.sections[i]);
    let is_root = |i: usize| {
        !rf.sections[i]
            .depends
            .iter()
            .any(|d| rf.dep_target(d).is_some_and(|j| j != i && live(j)))
    };
    let mut lines = vec![topic_file_status_line(&r.led, rf)];
    lines.extend(super::topic::summary_lines(rf));
    let mut walked: Walked = Vec::new();
    for i in (0..rf.sections.len()).filter(|&i| live(i) && is_root(i)) {
        lines.extend(root(r, rf, i, &mut walked));
    }
    for i in 0..rf.sections.len() {
        if live(i) && !walked.iter().any(|(rel, j)| rel == &rf.rel && *j == i) {
            lines.extend(root(r, rf, i, &mut walked));
        }
    }
    // A question of this file leaves its file out: the status line names it.
    lines.into_iter().map(|l| l.listed_in(&rf.rel)).collect()
}

fn label(text: String) -> Line {
    Line::Record { depth: 0, text }
}

/// What the depends entry `d` of a question of `rf` names, as a node at
/// `depth` with the answer set the entry carries, and above it what that
/// thing stands on. A term is a leaf. An entry that names nothing the
/// records hold is printed as it is written.
fn above<'a>(
    r: &'a Records,
    rf: &'a RecordFile,
    d: &Dep,
    depth: usize,
    path: &Path<'a>,
) -> Vec<Line> {
    let named: Option<(&RecordFile, usize)> = match d {
        Dep::Id { id, .. } => section_of(r, id),
        Dep::Text { .. } => rf.dep_target(d).map(|i| (rf, i)),
    };
    let Some((other, i)) = named else {
        let line = match d {
            Dep::Id { id, .. } => match r.book().of_id(id) {
                Some(e) => Line::node(depth, e),
                None => Line::Record {
                    depth,
                    text: id.clone(),
                },
            },
            Dep::Text { text, .. } => match whole::stood_on_by_name(r, rf, text) {
                Line::Entry { entry, .. } => Line::node(depth, entry),
                other => other,
            },
        };
        return vec![whole::with_set(line, d.set())];
    };
    let sec = &other.sections[i];
    let mut lines = vec![whole::with_set(
        Line::node(depth, Entry::of_section(&r.led, other, sec)),
        d.set(),
    )];
    if path.contains(&(other.rel.as_str(), i)) {
        return lines;
    }
    let mut path = path.clone();
    path.push((&other.rel, i));
    for d in &sec.depends {
        lines.extend(above(r, other, d, depth + 1, &path));
    }
    lines
}

/// The questions standing on the question `idx` of `rf`
/// (`depends::directly_on`), each a node at `depth` with those standing on
/// it under it; `walked` takes each question printed.
fn below<'a>(
    r: &'a Records,
    rf: &'a RecordFile,
    idx: usize,
    depth: usize,
    which: Standing,
    path: &Path<'a>,
    walked: &mut Walked,
) -> Vec<Line> {
    let sec = &rf.sections[idx];
    let mut lines = Vec::new();
    for (other, i) in depends::directly_on(
        &r.topic_files,
        &r.led,
        sec.id.as_deref(),
        Some((&rf.rel, idx)),
        which,
    ) {
        lines.push(Line::node(
            depth,
            Entry::of_section(&r.led, other, &other.sections[i]),
        ));
        walked.push((other.rel.clone(), i));
        if path.contains(&(other.rel.as_str(), i)) {
            continue;
        }
        let mut path = path.clone();
        path.push((&other.rel, i));
        lines.extend(below(r, other, i, depth + 1, which, &path, walked));
    }
    lines
}

/// The question bearing the identifier `id`, in the topic files.
fn section_of<'a>(r: &'a Records, id: &str) -> Option<(&'a RecordFile, usize)> {
    r.topic_files.iter().find_map(|rf| {
        rf.sections
            .iter()
            .position(|s| s.id.as_deref() == Some(id))
            .map(|i| (rf, i))
    })
}

/// The supersedes line of `sec`. Under a question that is not answered,
/// refused, superseded or withdrawn, the decisions the line names are
/// current and leave force with its answer: each that stands on no other
/// the line names is a root, and under it stands every current decision
/// standing on it, named on the line or not (`Standing::Current`, what
/// `depends::left_out_of_supersedes` reads). Under any other question the
/// line is the record of what was replaced, printed as the whole form
/// prints it.
pub(crate) fn superseded(r: &Records, sec: &Section) -> Vec<Line> {
    if sec.supersedes.is_empty() {
        return Vec::new();
    }
    let mut lines = vec![label(msg::show_supersedes())];
    let st = status::question_status(&r.led, sec);
    let open = !st.is_dead() && !super::topic::is_answered(st);
    if !open {
        lines.extend(sec.supersedes.iter().map(|entry| {
            let id = crate::record::supersedes_name(entry);
            match r.book().of_id(id) {
                Some(e) => Line::node(1, e),
                None => Line::Record {
                    depth: 1,
                    text: id.to_string(),
                },
            }
        }));
        return lines;
    }
    let headings = depends::cross_file_heading_index(&r.topic_files, &r.led);
    let mut ids: Vec<String> = Vec::new();
    let mut unnamed: Vec<String> = Vec::new();
    for entry in depends::supersedes_entries(&sec.supersedes, &headings, &r.led) {
        match depends::resolve_supersedes(&entry, &headings, &r.led) {
            Ok(id) if !ids.contains(&id) => ids.push(id),
            Ok(_) => {}
            Err(_) => unnamed.push(entry),
        }
    }
    let falls_with = |root: &str| -> Vec<String> {
        depends::standing_on(&r.topic_files, &r.led, root)
            .into_iter()
            .map(|(_, _, id)| id)
            .collect()
    };
    let roots: Vec<&String> = ids
        .iter()
        .filter(|id| !ids.iter().any(|o| o != *id && falls_with(o).contains(id)))
        .collect();
    for id in roots {
        let Some((rf, i)) = section_of(r, id) else {
            lines.push(match r.book().of_id(id) {
                Some(e) => Line::node(1, e),
                None => Line::Record {
                    depth: 1,
                    text: id.clone(),
                },
            });
            continue;
        };
        lines.push(Line::node(
            1,
            Entry::of_section(&r.led, rf, &rf.sections[i]),
        ));
        let path: Path = vec![(&rf.rel, i)];
        lines.extend(below(
            r,
            rf,
            i,
            2,
            Standing::Current,
            &path,
            &mut Vec::new(),
        ));
    }
    lines.extend(
        unnamed
            .into_iter()
            .map(|text| Line::Record { depth: 1, text }),
    );
    lines
}
