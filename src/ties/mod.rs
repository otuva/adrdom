//! The one reader of test ties: every id that follows `adr: ` in a tracked
//! file outside `adrdom/`, read with one `git grep` per repository (per
//! "What ties a test to a decision?": "every tracked file outside adrdom").
//! What a command does not print it does not read (per "Does a command read
//! the records for what it does not print?", 39745cad A): `of` greps for the
//! ids a command prints, `all` reads every tie for the command that judges
//! them (`check`, a move that needs to know which decisions are tested).
//! Between runs `cache` keeps what each file held, so a run reads the files
//! that changed since.
mod cache;

use crate::repo::{self, Source};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Every id that appears after `adr: ` in a tracked, non-`adrdom/` file, as
/// a full uuid token (`git grep` looks for the fixed text `adr: `, which it
/// scans far faster than a pattern for the identifier; the line is read for
/// the identifier here), mapped to every `path:line` location it was found at
/// (what `check`'s untested findings and the build moves read). In the
/// index (`Source::Index`) a staged edit to a tie is judged, not whatever is
/// left on disk (per "Does check at a commit read the staged files?"). Per
/// "Does check in the primary count a tie in a satellite?": the primary also
/// reads each satellite of its list that has a checkout, from its working
/// tree; one that is missing is not read, never cloned.
pub fn all(root: &Path, source: &Source) -> HashMap<String, Vec<String>> {
    read(root, source, &["-F", "-e", "adr: "], None)
}

/// The ties of `ids` alone, as `all` reads them: empty ids read nothing.
pub fn of(root: &Path, source: &Source, ids: &[&str]) -> HashMap<String, Vec<String>> {
    if ids.is_empty() {
        return HashMap::new();
    }
    let mut patterns: Vec<String> = vec!["-F".to_string()];
    for id in ids {
        patterns.push("-e".to_string());
        patterns.push(format!("adr: {}", id));
    }
    let patterns: Vec<&str> = patterns.iter().map(String::as_str).collect();
    read(root, source, &patterns, Some(ids))
}

/// One tie: the path of its file in its repository, its line and its id.
type Tie = (String, usize, String);

/// The ties of the repository at `root` and of each satellite checkout, kept
/// to `only` when it is given. `patterns` are what `git grep` looks for where
/// nothing is kept between runs (`cache`).
fn read(
    root: &Path,
    source: &Source,
    patterns: &[&str],
    only: Option<&[&str]>,
) -> HashMap<String, Vec<String>> {
    let base = repo::main_root(root);
    let mut repos: Vec<(PathBuf, String, &Source)> =
        vec![(root.to_path_buf(), String::new(), source)];
    for row in crate::satellite::rows(root) {
        let dir = base.join(&row.path);
        if dir.join(".git").exists() {
            repos.push((dir, format!("{}/", row.path), &Source::WorkingTree));
        }
    }
    let kept = cache::load(root);
    // Every repository at once; what each holds is added in the order of the
    // list, so the locations of a tie keep their order.
    let got: Vec<(Vec<Tie>, Option<cache::Files>)> = std::thread::scope(|s| {
        let runs: Vec<_> = repos
            .iter()
            .map(|(dir, _, source)| {
                let kept = kept.as_ref();
                s.spawn(move || {
                    // The index is read from git alone: what is kept is the
                    // state of files in a working tree.
                    if **source == Source::WorkingTree {
                        if let Some((ties, files)) = kept.and_then(|k| k.ties(dir)) {
                            return (ties, Some(files));
                        }
                    }
                    let found = grep(dir, source, patterns, &[".", ":!adrdom"]);
                    (found.unwrap_or_default(), None)
                })
            })
            .collect();
        runs.into_iter()
            .map(|r| r.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
            .collect()
    });
    let mut found: HashMap<String, Vec<String>> = HashMap::new();
    let mut read = Vec::new();
    for ((dir, prefix, _), (ties, files)) in repos.iter().zip(got) {
        for (path, n, id) in ties {
            if only.is_some_and(|o| !o.contains(&id.as_str())) {
                continue;
            }
            found
                .entry(id)
                .or_default()
                .push(crate::msg::location(&format!("{}{}", prefix, path), n));
        }
        read.push((dir.as_path(), files));
    }
    if let Some(kept) = kept {
        kept.save(root, read);
    }
    found
}

/// The ties `git grep` finds with `patterns` in the tracked files `paths`
/// names of the repository at `root`, in git's order; `None` when git failed.
fn grep(root: &Path, source: &Source, patterns: &[&str], paths: &[&str]) -> Option<Vec<Tie>> {
    let mut args: Vec<&str> = vec!["--no-color", "-n", "-I", "-z"];
    if *source == Source::Index {
        args.push("--cached");
    }
    args.extend_from_slice(patterns);
    args.push("--");
    args.extend_from_slice(paths);
    let out = repo::git_grep(root, &args)?;
    // `path NUL line NUL content` per match: a path with a colon in it is
    // read whole.
    let tie = |record: &str| {
        let mut parts = record.splitn(3, '\0');
        let (path, n, content) = (parts.next()?, parts.next()?, parts.next()?);
        let pos = content.find("adr: ")?;
        let id: String = content[pos + 5..]
            .chars()
            .take_while(|c| !c.is_whitespace())
            .collect();
        crate::record::is_uuid(&id).then_some((path.to_string(), n.parse().ok()?, id))
    };
    Some(
        String::from_utf8_lossy(&out)
            .lines()
            .filter_map(tie)
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    const A: &str = "11111111-1111-4111-8111-111111111111";
    const B: &str = "22222222-2222-4222-8222-222222222222";
    const C: &str = "33333333-3333-4333-8333-333333333333";
    const D: &str = "44444444-4444-4444-8444-444444444444";

    fn git(dir: &Path, args: &[&str]) {
        let ok = Command::new("git")
            .current_dir(dir)
            .args(args)
            .status()
            .unwrap()
            .success();
        assert!(ok, "git {:?}", args);
    }

    use crate::test_support::TempDir as Dir;

    fn repo_with_ties() -> Dir {
        let dir = Dir::new("ties");
        let p = dir.path();
        git(p, &["init", "-q"]);
        std::fs::create_dir_all(p.join("adrdom")).unwrap();
        std::fs::write(p.join("a:b.rs"), format!("x\n// adr: {A}\n// adr: {B}\n")).unwrap();
        std::fs::write(p.join("adrdom/n.md"), format!("adr: {D}\n")).unwrap();
        git(p, &["add", "."]);
        std::fs::write(p.join("loose.rs"), format!("// adr: {C}\n")).unwrap();
        dir
    }

    // adr: 39745cad-29da-4e1a-8d45-88d41511f2e0
    #[test]
    fn all_reads_the_tracked_ties_outside_adrdom_with_their_lines() {
        let dir = repo_with_ties();
        let got = all(dir.path(), &Source::WorkingTree);
        assert_eq!(got.len(), 2, "{:?}", got);
        assert_eq!(got[A], vec!["a:b.rs:2".to_string()]);
        assert_eq!(got[B], vec!["a:b.rs:3".to_string()]);
    }

    // adr: 39745cad-29da-4e1a-8d45-88d41511f2e0
    #[test]
    fn a_repository_that_colours_grep_output_reads_the_same_ties() {
        let dir = repo_with_ties();
        git(dir.path(), &["config", "color.grep", "always"]);
        git(dir.path(), &["config", "color.ui", "always"]);
        let got = all(dir.path(), &Source::WorkingTree);
        assert_eq!(got[A], vec!["a:b.rs:2".to_string()]);
        assert_eq!(of(dir.path(), &Source::WorkingTree, &[B])[B].len(), 1);
    }

    // adr: 39745cad-29da-4e1a-8d45-88d41511f2e0
    #[test]
    fn a_staged_edit_is_seen_only_in_the_index() {
        let dir = repo_with_ties();
        let p = dir.path();
        git(
            p,
            &[
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "commit",
                "-qm",
                "x",
            ],
        );
        std::fs::write(p.join("a:b.rs"), format!("// adr: {C}\n")).unwrap();
        git(p, &["add", "a:b.rs"]);
        std::fs::write(p.join("a:b.rs"), format!("// adr: {A}\n")).unwrap();
        let index = all(p, &Source::Index);
        assert!(
            index.contains_key(C) && !index.contains_key(A),
            "{:?}",
            index
        );
        let tree = all(p, &Source::WorkingTree);
        assert!(tree.contains_key(A) && !tree.contains_key(C), "{:?}", tree);
    }

    // adr: 39745cad-29da-4e1a-8d45-88d41511f2e0
    #[test]
    fn of_reads_only_the_ids_asked_and_nothing_for_none() {
        let dir = repo_with_ties();
        let got = of(dir.path(), &Source::WorkingTree, &[B, D]);
        assert_eq!(got.keys().collect::<Vec<_>>(), vec![B]);
        assert!(of(dir.path(), &Source::WorkingTree, &[]).is_empty());
        assert!(of(dir.path(), &Source::WorkingTree, &[C]).is_empty());
    }

    // adr: 39745cad-29da-4e1a-8d45-88d41511f2e0
    #[test]
    fn a_repository_with_no_tie_is_an_empty_map() {
        let dir = Dir::new("ties");
        git(dir.path(), &["init", "-q"]);
        assert!(all(dir.path(), &Source::WorkingTree).is_empty());
    }
}
