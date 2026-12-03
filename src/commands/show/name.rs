//! What an argument of `show` names (per "What names a thing in the records
//! to show?", d6281523 A): the identifier of a thing or the opening of one,
//! the heading of a question, the name of a term, the topic or the file of a
//! topic file, a file approve takes. A superseded, withdrawn or refused
//! question is named by its identifier alone (per "What names a superseded
//! question to show?", 414b7128 A). When every argument names something each
//! is printed; otherwise the arguments together are words.
use super::file::names_file;
use super::Records;
use crate::state;
use crate::status;
use std::path::Path;

/// A thing an argument names.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Target {
    /// A question a topic file holds: the file and its place in it.
    Question { rel: String, idx: usize },
    /// A question no topic file holds any more, by its identifier.
    Past { id: String },
    /// A term, by its place in the terms list.
    Term { idx: usize },
    /// A file `file_form` prints.
    File { rel: String },
}

/// What each of `args` names, in order, each thing once, or `None` when some
/// argument names nothing and the arguments are words.
pub(super) fn resolve(r: &Records, args: &[String]) -> Option<Vec<Target>> {
    let mut out: Vec<Target> = Vec::new();
    for arg in args {
        let named = one(r, arg.trim());
        if named.is_empty() {
            return None;
        }
        for t in named {
            if !out.contains(&t) {
                out.push(t);
            }
        }
    }
    Some(out)
}

/// What `arg` names: by identifier, else by the opening of one, else by
/// everything else it names at once, in this order: the questions bearing it
/// as heading, the terms bearing it as name or alias, the topic file or the
/// file approve takes it names, so nothing it names is hidden.
fn one(r: &Records, arg: &str) -> Vec<Target> {
    if crate::record::is_uuid(arg) {
        if let Some(t) = of_id(r, &arg.to_ascii_lowercase()) {
            return vec![t];
        }
    }
    let opened: Vec<Target> = r
        .book()
        .of_prefix(arg)
        .iter()
        .filter_map(|e| of_id(r, e.id.as_deref()?))
        .collect();
    if !opened.is_empty() {
        return opened;
    }
    let mut named = by_heading(r, arg);
    named.extend(by_term(r, arg));
    named.extend(by_topic_or_file(r, arg));
    named
}

/// The terms, not retired, whose name or alias is `arg`, any case.
fn by_term(r: &Records, arg: &str) -> Vec<Target> {
    r.terms_list
        .iter()
        .enumerate()
        .filter(|(_, t)| {
            !t.retired
                && std::iter::once(&t.name)
                    .chain(&t.aliases)
                    .any(|n| n.trim().eq_ignore_ascii_case(arg))
        })
        .map(|(idx, _)| Target::Term { idx })
        .collect()
}

/// The thing whose whole identifier is `id`, whatever its status.
fn of_id(r: &Records, id: &str) -> Option<Target> {
    for rf in &r.topic_files {
        if let Some(idx) = rf.sections.iter().position(|s| s.id.as_deref() == Some(id)) {
            return Some(Target::Question {
                rel: rf.rel.clone(),
                idx,
            });
        }
    }
    if let Some(idx) = r
        .terms_list
        .iter()
        .position(|t| t.id.as_deref() == Some(id))
    {
        return Some(Target::Term { idx });
    }
    r.book()
        .of_id(id)
        .map(|_| Target::Past { id: id.to_string() })
}

/// The current and open questions whose heading is `arg`, any case.
fn by_heading(r: &Records, arg: &str) -> Vec<Target> {
    let mut out = Vec::new();
    for rf in &r.topic_files {
        for (idx, sec) in rf.sections.iter().enumerate() {
            if sec.heading_text.trim().eq_ignore_ascii_case(arg)
                && !status::question_status_in(&r.led, rf, sec).is_dead()
            {
                out.push(Target::Question {
                    rel: rf.rel.clone(),
                    idx,
                });
            }
        }
    }
    out
}

/// The topic file whose file name is `arg` without its extension, or the
/// file approve takes that `arg` is the path of.
fn by_topic_or_file(r: &Records, arg: &str) -> Vec<Target> {
    let by_topic: Vec<Target> = r
        .topic_files
        .iter()
        .filter(|rf| {
            Path::new(&rf.rel)
                .file_stem()
                .is_some_and(|s| s.to_string_lossy().eq_ignore_ascii_case(arg))
        })
        .map(|rf| Target::File {
            rel: rf.rel.clone(),
        })
        .collect();
    if !by_topic.is_empty() {
        return by_topic;
    }
    if !arg.ends_with(".md") {
        return Vec::new();
    }
    let rel = state::given_rel(&r.root, Path::new(arg)).unwrap_or_else(|| arg.to_string());
    if names_file(r, &rel) {
        vec![Target::File { rel }]
    } else {
        Vec::new()
    }
}
