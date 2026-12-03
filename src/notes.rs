//! The planner notes beside the record, read for what each names and
//! nothing else (per "What does a planner note name?", 524f844e A, and
//! "What does hold a planner note to its form?", f839c27f A: no command
//! reads what a planner note holds). A handoff names the decisions of its
//! build on its `decisions:` line; every other planner note names its topic
//! by the directory it lies in ("What does name the directory that keeps
//! planner notes?", c95e9dbe A). `show` prints each one's path with the move
//! it is for ("What does show print of a planner note?", 123402f4 A).
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// The directory under `repo::NOTES_DIR` that holds the handoffs.
pub const HANDOFF_DIR: &str = "handoff";
/// The directory under `repo::NOTES_DIR` that holds a directory for each
/// topic, named by its topic file's stem.
pub const RESEARCH_DIR: &str = "research";
/// The line of a handoff that names its decisions, in the shape of the
/// record's reference lines: full identifiers, comma separated.
pub const DECISIONS_LINE: &str = "decisions: ";

/// The path of each planner note, as printed, by what it names: a handoff's
/// by each decision its `decisions:` line names, any other planner note's by
/// its topic.
#[derive(Debug, Clone, Default)]
pub struct Notes {
    by_decision: HashMap<String, Vec<String>>,
    by_topic: HashMap<String, Vec<String>>,
}

impl Notes {
    /// The planner notes of the record at `record_root` (`repo::notes_dir`),
    /// each path relative to `here`, the checkout the command runs in, when
    /// it lies under it, and absolute otherwise (a linked worktree or a
    /// satellite reads the main working tree's). A directory that is not
    /// there holds none.
    pub fn load(record_root: &Path, here: &Path) -> Notes {
        let dir = crate::repo::notes_dir(record_root);
        let base = std::fs::canonicalize(here).unwrap_or_else(|_| here.to_path_buf());
        let shown = |p: &Path| match p.strip_prefix(&base) {
            Ok(rel) => rel.to_string_lossy().into_owned(),
            Err(_) => p.display().to_string(),
        };
        let mut notes = Notes::default();
        for path in files(&dir.join(HANDOFF_DIR)) {
            if path.extension().is_none_or(|e| e != "md") {
                continue;
            }
            for id in named(&path) {
                notes.by_decision.entry(id).or_default().push(shown(&path));
            }
        }
        let Ok(topics) = std::fs::read_dir(dir.join(RESEARCH_DIR)) else {
            return notes;
        };
        for topic in topics.flatten().filter(|e| e.path().is_dir()) {
            let paths: Vec<String> = files(&topic.path()).iter().map(|p| shown(p)).collect();
            if !paths.is_empty() {
                notes
                    .by_topic
                    .insert(topic.file_name().to_string_lossy().into_owned(), paths);
            }
        }
        notes
    }

    /// The handoffs that name the decision `id`.
    pub fn of_decision(&self, id: &str) -> &[String] {
        self.by_decision.get(id).map_or(&[], Vec::as_slice)
    }

    /// The planner notes of the topic whose topic file has the stem `topic`.
    pub fn of_topic(&self, topic: &str) -> &[String] {
        self.by_topic.get(topic).map_or(&[], Vec::as_slice)
    }
}

/// The files directly in `dir`, sorted; a hidden file (an editor's swap
/// file) or a directory in it is no planner note, and nothing under a
/// directory is read.
fn files(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut out: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && !p
                    .file_name()
                    .is_some_and(|n| n.to_string_lossy().starts_with('.'))
        })
        .collect();
    out.sort();
    out
}

/// The decisions the handoff at `path` names: the identifiers of its first
/// `decisions:` line, each once, and nothing else of the file.
fn named(path: &Path) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    let Some(line) = text.lines().find_map(|l| l.strip_prefix(DECISIONS_LINE)) else {
        return Vec::new();
    };
    let mut ids: Vec<String> = Vec::new();
    for id in line.split(',').map(str::trim) {
        if crate::record::is_uuid(id) && !ids.iter().any(|seen| seen == id) {
            ids.push(id.to_string());
        }
    }
    ids
}
