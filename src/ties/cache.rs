//! What each file of a working tree held at the last read of the test ties,
//! kept in `adrdom/cache/ties.tsv`, out of git and made again from the files
//! whenever it is gone ("Does git track a file the tool can get again without
//! the owner?"). A file whose size, times and inode are those of the last read
//! is not read again; every other file is given to `git grep`, so what counts
//! as a tie is decided there alone. Which files git takes for binary is read
//! again when a tracked `.gitattributes` changes; attributes set outside the
//! tracked files (`.git/info/attributes`, `core.attributesFile`) count for a
//! file from its next change on.
//!
//! The first line is `HEADER`. Then, for each repository, `repo<TAB>path` and
//! a line `file<TAB>path<TAB>stamp<TAB>line:id line:id ...` per file. A file
//! that does not read whole is not used.
use super::{grep, Tie};
use crate::repo::{self, Source};
use std::collections::HashMap;
use std::fs::{self, Metadata};
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const TIES_PATH: &str = "adrdom/cache/ties.tsv";
const HEADER: &str = "# ties 1";

/// More files than this to read, and the whole repository is searched in one
/// `git grep`: the command line stays short.
const NAMED_FILES: usize = 100;

/// A file touched this shortly before a read is not kept: a second write
/// within one tick of the file system's clock leaves the stamp as it was.
const SETTLED: Duration = Duration::from_secs(2);

/// What one file held: its stamp at the read, and each tie's line and id.
type Held = (String, Vec<(usize, String)>);

/// The files of one repository by path.
pub(super) type Files = HashMap<String, Held>;

pub(super) struct Cache {
    text: String,
    repos: HashMap<String, Files>,
}

/// What the last read kept for the checkout at `root`, empty when there is
/// none to use. `None` where git would see the file: the ignore file install
/// writes does not name the directory.
pub(super) fn load(root: &Path) -> Option<Cache> {
    let ignore = fs::read_to_string(root.join("adrdom/.gitignore")).ok()?;
    if !ignore.lines().any(|l| l.trim() == "cache/") {
        return None;
    }
    let text = fs::read_to_string(root.join(TIES_PATH)).unwrap_or_default();
    let repos = parse(&text).unwrap_or_default();
    Some(Cache { text, repos })
}

fn parse(text: &str) -> Option<HashMap<String, Files>> {
    let mut lines = text.strip_suffix('\n')?.split('\n');
    if lines.next() != Some(HEADER) {
        return None;
    }
    let mut repos: HashMap<String, Files> = HashMap::new();
    let mut at: Option<&mut Files> = None;
    for line in lines {
        let parts: Vec<&str> = line.split('\t').collect();
        match parts[..] {
            ["repo", path] => at = Some(repos.entry(path.to_string()).or_default()),
            ["file", path, stamp, ties] => {
                let ties = ties
                    .split(' ')
                    .filter(|t| !t.is_empty())
                    .map(|t| {
                        let (n, id) = t.split_once(':')?;
                        Some((n.parse().ok()?, id.to_string()))
                    })
                    .collect::<Option<Vec<_>>>()?;
                at.as_mut()?
                    .insert(path.to_string(), (stamp.to_string(), ties));
            }
            _ => return None,
        }
    }
    Some(repos)
}

/// What a line of the file can hold: text with no tab and no line end.
fn writable(s: &str) -> bool {
    !s.contains(['\t', '\n'])
}

impl Cache {
    /// The ties of the tracked files of the working tree at `dir` outside
    /// `adrdom/`, in git's order, and what to keep of each file. `None` when
    /// git failed.
    pub(super) fn ties(&self, dir: &Path) -> Option<(Vec<Tie>, Files)> {
        let none = Files::new();
        let old = dir
            .to_str()
            .and_then(|d| self.repos.get(d))
            .unwrap_or(&none);
        ties_since(dir, old, SystemTime::now() - SETTLED)
    }

    /// Writes what was read of each repository in the place of what was kept
    /// of it; one read past the cache (`None`) keeps what it had, and one no
    /// longer read leaves. A file that cannot be written costs the next run
    /// its time and nothing else, so no failure is reported.
    pub(super) fn save(mut self, root: &Path, read: Vec<(&Path, Option<Files>)>) {
        let mut text = format!("{}\n", HEADER);
        for (dir, files) in read {
            let Some(dir) = dir.to_str().filter(|d| writable(d)) else {
                continue;
            };
            let Some(files) = files.or_else(|| self.repos.remove(dir)) else {
                continue;
            };
            text.push_str(&format!("repo\t{}\n", dir));
            let mut files: Vec<(String, Held)> = files.into_iter().collect();
            files.sort();
            for (path, (stamp, ties)) in files {
                let ties: Vec<String> =
                    ties.iter().map(|(n, id)| format!("{}:{}", n, id)).collect();
                text.push_str(&format!("file\t{}\t{}\t{}\n", path, stamp, ties.join(" ")));
            }
        }
        if text == self.text {
            return;
        }
        // Written aside and moved into place: a command running beside this
        // one reads the old file or the new one, never half of one.
        let aside = root.join(format!("{}.{}", TIES_PATH, std::process::id()));
        let written = fs::create_dir_all(root.join(repo::CACHE_DIR))
            .and_then(|()| fs::write(&aside, text))
            .and_then(|()| fs::rename(&aside, root.join(TIES_PATH)));
        if written.is_err() {
            let _ = fs::remove_file(&aside);
        }
    }
}

/// `Cache::ties` against what `old` holds of the repository; a file touched
/// at `settled` or later is read and not kept.
fn ties_since(dir: &Path, old: &Files, settled: SystemTime) -> Option<(Vec<Tie>, Files)> {
    let listing = repo::git_bytes(dir, &["ls-files", "-z", "-v", "--", ".", ":!adrdom"])?;
    // Each tracked file with its stamp, and whether it is to be read. A file
    // that git reads from its index whatever the disk holds (any tag but
    // `H`) has no stamp.
    let mut files: Vec<(String, Option<String>, bool)> = Vec::new();
    let mut whole = false;
    for entry in listing.split(|b| *b == 0).filter(|e| e.len() > 2) {
        let path = String::from_utf8_lossy(&entry[2..]).to_string();
        // A conflicted path is listed once for each side.
        if files.last().is_some_and(|(last, ..)| *last == path) {
            continue;
        }
        if std::str::from_utf8(&entry[2..]).is_err() {
            // No argument can name it here.
            whole = true;
            files.push((path, None, true));
            continue;
        }
        if entry[0] != b'H' {
            files.push((path, None, true));
            continue;
        }
        // Git searches no link and no missing file.
        let Some(meta) = fs::symlink_metadata(dir.join(&path))
            .ok()
            .filter(Metadata::is_file)
        else {
            continue;
        };
        let stamp = stamp(&meta, settled).filter(|_| writable(&path));
        let same = stamp
            .as_ref()
            .is_some_and(|s| old.get(&path).is_some_and(|(o, _)| o == s));
        files.push((path, stamp, !same));
    }
    // The attributes say which files git takes for binary, and reads no tie
    // of: when they change, every file is read again.
    let attributes = |p: &str| p.rsplit('/').next() == Some(".gitattributes");
    whole |= files.iter().any(|(p, _, read)| *read && attributes(p))
        || old
            .keys()
            .any(|k| attributes(k) && !files.iter().any(|(p, ..)| p == k));

    let named: Vec<String> = files
        .iter()
        .filter(|(_, _, read)| *read)
        .map(|(p, ..)| format!(":(literal){}", p))
        .collect();
    whole |= named.len() > NAMED_FILES;
    let paths: Vec<&str> = if whole {
        vec![".", ":!adrdom"]
    } else {
        named.iter().map(String::as_str).collect()
    };
    let mut fresh: HashMap<String, Vec<(usize, String)>> = HashMap::new();
    if !paths.is_empty() {
        for (path, n, id) in grep(dir, &Source::WorkingTree, &["-F", "-e", "adr: "], &paths)? {
            fresh.entry(path).or_default().push((n, id));
        }
    }

    let mut ties = Vec::new();
    let mut kept = Files::new();
    for (path, stamp, read) in files {
        let held = if whole || read {
            fresh.remove(&path).unwrap_or_default()
        } else {
            old.get(&path).map(|(_, t)| t.clone()).unwrap_or_default()
        };
        ties.extend(held.iter().map(|(n, id)| (path.clone(), *n, id.clone())));
        if let Some(stamp) = stamp {
            kept.insert(path, (stamp, held));
        }
    }
    Some((ties, kept))
}

/// The size, times and inode of a file, which no write leaves all as they
/// were; `None` for a file touched at `settled` or later.
fn stamp(meta: &Metadata, settled: SystemTime) -> Option<String> {
    let modified = meta.modified().ok()?;
    let nanos = |t: SystemTime| t.duration_since(UNIX_EPOCH).ok().map(|d| d.as_nanos());
    let stamp = format!("{} {}", meta.len(), nanos(modified)?);
    if modified >= settled {
        return None;
    }
    #[cfg(unix)]
    let stamp = {
        use std::os::unix::fs::MetadataExt;
        let changed = Duration::new(
            u64::try_from(meta.ctime()).ok()?,
            u32::try_from(meta.ctime_nsec()).ok()?,
        );
        if UNIX_EPOCH + changed >= settled {
            return None;
        }
        format!("{} {} {}", stamp, changed.as_nanos(), meta.ino())
    };
    Some(stamp)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TempDir;

    const A: &str = "11111111-1111-4111-8111-111111111111";
    const B: &str = "22222222-2222-4222-8222-222222222222";

    fn git(dir: &Path, args: &[&str]) {
        assert!(repo::git_bytes(dir, args).is_some(), "git {:?}", args);
    }

    fn repo_with(files: &[(&str, String)]) -> TempDir {
        let dir = TempDir::new("ties-cache");
        git(dir.path(), &["init", "-q"]);
        for (path, text) in files {
            fs::write(dir.join(path), text).unwrap();
        }
        git(dir.path(), &["add", "."]);
        dir
    }

    /// A read that keeps a file however lately it was touched.
    fn read(dir: &Path, old: &Files) -> (Vec<Tie>, Files) {
        ties_since(dir, old, SystemTime::now() + Duration::from_secs(3600)).unwrap()
    }

    fn tie(path: &str, n: usize, id: &str) -> Tie {
        (path.to_string(), n, id.to_string())
    }

    #[test]
    fn a_file_that_did_not_change_is_not_read_again() {
        let dir = repo_with(&[
            ("a.rs", format!("// adr: {A}\n")),
            ("b.rs", format!("x\n// adr: {A}\n")),
        ]);
        let (ties, mut kept) = read(dir.path(), &Files::new());
        assert_eq!(ties, vec![tie("a.rs", 1, A), tie("b.rs", 2, A)]);
        // What is kept of a.rs is made wrong: the next read gives it back,
        // and reads b.rs, which changed.
        kept.get_mut("a.rs").unwrap().1 = vec![(9, B.to_string())];
        fs::write(dir.join("b.rs"), format!("// adr: {B}\n")).unwrap();
        let (ties, _) = read(dir.path(), &kept);
        assert_eq!(ties, vec![tie("a.rs", 9, B), tie("b.rs", 1, B)]);
    }

    #[cfg(unix)]
    #[test]
    fn an_edit_of_the_same_size_under_the_old_time_is_read() {
        let dir = repo_with(&[("a.rs", format!("// adr: {A}\n"))]);
        let (_, kept) = read(dir.path(), &Files::new());
        let was = fs::metadata(dir.join("a.rs")).unwrap().modified().unwrap();
        std::thread::sleep(Duration::from_millis(20));
        fs::write(dir.join("a.rs"), format!("// adr: {B}\n")).unwrap();
        fs::File::options()
            .write(true)
            .open(dir.join("a.rs"))
            .unwrap()
            .set_modified(was)
            .unwrap();
        assert_eq!(read(dir.path(), &kept).0, vec![tie("a.rs", 1, B)]);
    }

    #[test]
    fn a_file_touched_just_now_is_read_and_not_kept() {
        let dir = repo_with(&[("a.rs", format!("// adr: {A}\n"))]);
        let before = SystemTime::now() - Duration::from_secs(3600);
        let (ties, kept) = ties_since(dir.path(), &Files::new(), before).unwrap();
        assert_eq!(ties, vec![tie("a.rs", 1, A)]);
        assert!(kept.is_empty());
    }

    #[test]
    fn a_file_gone_from_the_disk_or_from_git_holds_no_tie() {
        let dir = repo_with(&[
            ("a.rs", format!("// adr: {A}\n")),
            ("b.rs", format!("// adr: {A}\n")),
            ("c.rs", format!("// adr: {B}\n")),
        ]);
        let (_, kept) = read(dir.path(), &Files::new());
        fs::remove_file(dir.join("a.rs")).unwrap();
        git(dir.path(), &["rm", "-q", "--cached", "b.rs"]);
        let (ties, kept) = read(dir.path(), &kept);
        assert_eq!(ties, vec![tie("c.rs", 1, B)]);
        assert_eq!(kept.len(), 1);
    }

    #[test]
    fn a_change_of_the_attributes_reads_every_file_again() {
        let dir = repo_with(&[("a.rs", format!("// adr: {A}\n"))]);
        let (_, kept) = read(dir.path(), &Files::new());
        fs::write(dir.join(".gitattributes"), "a.rs binary\n").unwrap();
        git(dir.path(), &["add", "."]);
        let (ties, kept) = read(dir.path(), &kept);
        assert!(ties.is_empty(), "git takes the file for binary: {:?}", ties);
        git(dir.path(), &["rm", "-q", "-f", ".gitattributes"]);
        assert_eq!(read(dir.path(), &kept).0, vec![tie("a.rs", 1, A)]);
    }

    // adr: 0d977e39-a657-4596-8eca-8ceb335f3081
    #[test]
    fn the_file_is_written_where_git_ignores_it_and_read_back() {
        let dir = repo_with(&[("a.rs", format!("// adr: {A}\n"))]);
        fs::create_dir_all(dir.join("adrdom")).unwrap();
        assert!(load(dir.path()).is_none(), "no ignore file");
        fs::write(dir.join("adrdom/.gitignore"), "cache/\n").unwrap();
        let (_, kept) = read(dir.path(), &Files::new());
        let cache = load(dir.path()).unwrap();
        assert!(cache.repos.is_empty());
        cache.save(dir.path(), vec![(dir.path(), Some(kept.clone()))]);
        let back = load(dir.path()).unwrap();
        assert_eq!(back.repos[dir.path().to_str().unwrap()], kept);
        // A run that read past it keeps what it had; a file cut short is not
        // used.
        back.save(dir.path(), vec![(dir.path(), None)]);
        let text = fs::read_to_string(dir.join(TIES_PATH)).unwrap();
        assert_eq!(parse(&text).unwrap().len(), 1);
        fs::write(dir.join(TIES_PATH), &text[..text.len() - 5]).unwrap();
        assert!(load(dir.path()).unwrap().repos.is_empty());
    }
}
