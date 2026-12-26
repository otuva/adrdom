// Every status a command prints is a name from the closed lists of
// src/status.rs, and no other source file words a status of its own (per
// "Does a command name a status of its own?", f53ac3b9 A).
mod common;

use adr::status::{FileStatus, QuestionStatus, TermStatus};
use common::*;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

const REL: &str = "adrdom/decisions/gate.md";

// adr: f53ac3b9-efde-427c-8027-19988aa8fda7
//
/// The variants of `enum <name>` as src/status.rs declares them.
fn declared_variants(name: &str) -> Vec<String> {
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/status.rs"))
        .unwrap();
    let start = text.find(&format!("pub enum {} {{", name)).unwrap();
    let body = &text[start..start + text[start..].find("\n}").unwrap()];
    body.lines()
        .skip(1)
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("//"))
        .map(|l| {
            l.trim_end_matches(',')
                .split(['(', ' ', '{'])
                .next()
                .unwrap()
                .to_string()
        })
        .collect()
}

// Each closed list names each of its statuses once, and its `ALL` holds
// every variant the enum declares: a status added to the enum and left out
// of `ALL` fails here, and a match with no wildcard arm fails to compile.
#[test]
fn every_closed_list_is_whole_and_names_each_status_once() {
    assert_eq!(
        QuestionStatus::ALL
            .iter()
            .map(|s| format!("{:?}", s))
            .collect::<Vec<_>>(),
        declared_variants("QuestionStatus"),
        "QuestionStatus::ALL is not every variant"
    );
    assert_eq!(
        FileStatus::ALL
            .iter()
            .map(|s| format!("{:?}", s))
            .collect::<Vec<_>>(),
        declared_variants("FileStatus"),
        "FileStatus::ALL is not every variant"
    );
    assert_eq!(
        TermStatus::ALL
            .iter()
            .map(|s| format!("{:?}", s))
            .collect::<Vec<_>>(),
        declared_variants("TermStatus"),
        "TermStatus::ALL is not every variant"
    );
    for s in QuestionStatus::ALL {
        match s {
            QuestionStatus::NoBody
            | QuestionStatus::NotAsked
            | QuestionStatus::Asked
            | QuestionStatus::ChangedSinceAsked
            | QuestionStatus::Answered
            | QuestionStatus::Refused
            | QuestionStatus::Superseded
            | QuestionStatus::Withdrawn
            | QuestionStatus::Dropped => {}
        }
    }
    for s in FileStatus::ALL {
        match s {
            FileStatus::New | FileStatus::Changed | FileStatus::Approved | FileStatus::Removed => {}
        }
    }
    for s in TermStatus::ALL {
        match s {
            TermStatus::New
            | TermStatus::Changed
            | TermStatus::Approved
            | TermStatus::Retired
            | TermStatus::Removed => {}
        }
    }
    let q: HashSet<&str> = QuestionStatus::ALL.iter().map(|s| s.name()).collect();
    let f: HashSet<&str> = FileStatus::ALL.iter().map(|s| s.name()).collect();
    let t: HashSet<&str> = TermStatus::ALL.iter().map(|s| s.name()).collect();
    assert_eq!(
        q.len(),
        QuestionStatus::ALL.len(),
        "two question statuses share a name"
    );
    assert_eq!(
        f.len(),
        FileStatus::ALL.len(),
        "two file statuses share a name"
    );
    assert_eq!(
        t.len(),
        TermStatus::ALL.len(),
        "two term statuses share a name"
    );
}

/// Every name a status may be printed by: the names of the closed lists.
fn names() -> HashSet<&'static str> {
    QuestionStatus::ALL
        .iter()
        .map(|s| s.name())
        .chain(FileStatus::ALL.iter().map(|s| s.name()))
        .chain(TermStatus::ALL.iter().map(|s| s.name()))
        .collect()
}

/// The status of each line `show` prints with one: `[<status>]` opening a
/// line (after the `+ ` or `- ` of a thing new or struck as a whole), or the
/// tail of an entry, `<id> "<name>" <file> (<status>)`. The name is taken
/// with an asked question's version taken off; the tail of an entry that
/// ends in a full stop is an option or a definition, not a status.
fn bracketed(text: &str) -> Vec<String> {
    text.lines()
        .map(|l| {
            l.strip_prefix("+ ")
                .or_else(|| l.strip_prefix("- "))
                .unwrap_or(l)
        })
        .filter_map(|l| {
            // A retired term prints its status on a line of its own.
            if l == "  retired: yes" {
                return Some("retired".to_string());
            }
            if let Some(rest) = l.strip_prefix('[') {
                return rest.split_once(']').map(|(s, _)| s.to_string());
            }
            let rest = match l.split_once(' ') {
                Some((id, rest)) if id.len() == 36 && rest.starts_with('"') => rest,
                _ => l,
            };
            if !rest.starts_with('"') || l.contains("; ") || !l.ends_with(')') {
                return None;
            }
            let tail = &l[l.rfind(" (")? + 2..l.len() - 1];
            (!tail.ends_with('.')).then(|| tail.to_string())
        })
        .map(|s| match s.split_once(" @") {
            Some((name, _)) => name.to_string(),
            None => s,
        })
        .map(|s| match s.strip_prefix("answered ") {
            Some(letter) if letter.len() == 1 => "answered".to_string(),
            _ => s,
        })
        .collect()
}

fn show(dir: &Path, args: &[&str]) -> String {
    let mut all = vec!["show"];
    all.extend_from_slice(args);
    let out = adr(dir, &all, &[], "");
    stdout(&out) + &stderr(&out)
}

fn id_of(path: &Path, heading: &str) -> String {
    let text = std::fs::read_to_string(path).unwrap();
    let at = text.find(&format!("### {}\n", heading)).unwrap();
    extract_ids(&text[at..])[0].clone()
}

fn commit_all(dir: &Path) {
    run_git(dir, &["add", "-A"]);
    assert!(run_git(dir, &["commit", "-q", "-m", "step"])
        .status
        .success());
}

// adr: f53ac3b9-efde-427c-8027-19988aa8fda7
//
// A topic file walked through every status a question takes, and the terms
// file and the topic file through theirs: every bracketed status `show`
// prints is a name of a closed list, and every name of the question list
// is printed at some step, but the answered one, which prints the option
// picked.
#[test]
fn show_prints_every_status_by_its_name() {
    let dir = widget_repo();
    let heads = [
        "Does the widget hold?",
        "Does the widget bend?",
        "Does the widget fold?",
        "Does the widget turn?",
        "Does the widget spin?",
    ];
    // The fifth stands on the first, so no tier holds more than the cap.
    let questions: String = heads
        .iter()
        .map(|h| gate_question(h, "the widget breaks."))
        .map(|q| {
            q.replacen(
                "depends: widget\n",
                &format!("depends: {}=*\n", heads[0]),
                usize::from(q.starts_with(&format!("### {}", heads[4]))),
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let mut seen: Vec<String> = Vec::new();

    // New, with a heading that has no body yet.
    let path: PathBuf = write_record(
        &dir,
        REL,
        &format!(
            "# Gate\n\n{}\n### Does the widget stay?\ndepends: widget\n",
            questions
        ),
    );
    seen.extend(bracketed(&show(&dir, &[REL])));
    seen.extend(bracketed(&show(&dir, &["adrdom/terms.md"])));

    // Approved, which asks every question of the file.
    write_record(&dir, REL, &format!("# Gate\n\n{}", questions));
    approve_record(&dir, REL);
    commit_all(&dir);
    seen.extend(bracketed(&show(&dir, &[REL])));

    // A heading added after the approval is not asked; the text goes back.
    let approved = std::fs::read_to_string(&path).unwrap();
    std::fs::write(
        &path,
        format!(
            "{}\n{}",
            approved,
            gate_question("Does the widget glow?", "the widget dims.")
        ),
    )
    .unwrap();
    let shown = show(&dir, &[REL]);
    assert!(
        shown.contains("\n+ \"Does the widget glow?\" adrdom/decisions/gate.md (not asked)\n"),
        "{}",
        shown
    );
    seen.extend(bracketed(&shown));
    std::fs::write(&path, &approved).unwrap();

    // Asked, then its text edited: changed since asked; put back as asked.
    let asked = std::fs::read_to_string(&path).unwrap();
    let at = asked.find(&format!("### {}\n", heads[0])).unwrap();
    let edited = format!(
        "{}{}",
        &asked[..at],
        asked[at..].replacen("Problem: ", "Problem: now ", 1)
    );
    std::fs::write(&path, &edited).unwrap();
    let shown = show(&dir, &[REL]);
    assert!(
        shown.contains(&format!(
            " \"{}\" {} (changed since asked)\n",
            heads[0], REL
        )),
        "{}",
        shown
    );
    seen.extend(bracketed(&shown));
    std::fs::write(&path, &asked).unwrap();

    // Answered and refused by the owner; superseded, withdrawn and dropped
    // as the ledger records them.
    assert!(adr_answer(&dir, &id_of(&path, heads[0]), "A")
        .status
        .success());
    assert!(adr_answer(&dir, &id_of(&path, heads[1]), "refuse")
        .status
        .success());
    for (event, head) in [
        ("superseded", heads[2]),
        ("withdrawn", heads[3]),
        ("dropped", heads[4]),
    ] {
        append_ledger_row_at(
            &dir,
            event,
            &id_of(&path, head),
            "h",
            REL,
            "2999-01-01T00:00:00Z",
        );
    }
    // A superseded question prints by its full id alone.
    seen.extend(bracketed(&show(&dir, &[&id_of(&path, heads[2])])));

    // Changed: text written above the questions after the approval.
    let text = std::fs::read_to_string(&path).unwrap().replacen(
        "# Gate\n",
        "# Gate\n\nThe widget gate.\n",
        1,
    );
    std::fs::write(&path, text).unwrap();
    seen.extend(bracketed(&show(&dir, &[REL])));
    seen.extend(bracketed(&show(&dir, &["--all"])));

    // A term retired, a term removed: the terms file after its approval.
    let terms_path = dir.join("adrdom/terms.md");
    let terms = std::fs::read_to_string(&terms_path).unwrap();
    std::fs::write(
        &terms_path,
        format!(
            "{}\n## lever\ndefinition: A bar that turns.\naliases:\n",
            terms.trim_end()
        ),
    )
    .unwrap();
    assert!(adr_owner(&dir, &["approve", "adrdom/terms.md"], "")
        .status
        .success());
    let terms = std::fs::read_to_string(&terms_path).unwrap();
    let lever = terms.find("## lever").unwrap();
    std::fs::write(&terms_path, format!("{}retired: yes\n", terms)).unwrap();
    let out = adr_owner(&dir, &["approve", "adrdom/terms.md"], "");
    assert!(out.status.success(), "{}", stderr(&out));
    let shown = show(&dir, &["adrdom/terms.md"]);
    assert!(shown.contains("\n  retired: yes\n"), "{}", shown);
    seen.extend(bracketed(&shown));
    std::fs::write(&terms_path, &terms[..lever]).unwrap();
    seen.extend(bracketed(&show(&dir, &["adrdom/terms.md"])));
    std::fs::write(&terms_path, &terms).unwrap();

    // The topic file removed, its removal not approved.
    std::fs::remove_file(&path).unwrap();
    seen.extend(bracketed(&show(&dir, &[])));

    let names = names();
    for s in &seen {
        assert!(
            names.contains(s.as_str()),
            "a status printed by no name of status.rs: [{}]",
            s
        );
    }
    // An answered question prints the option picked in the place of its
    // status (per "What does the tool print of a thing in the records it
    // names?", d9e7a3fc A).
    for q in QuestionStatus::ALL
        .iter()
        .filter(|q| **q != QuestionStatus::Answered)
    {
        assert!(
            seen.iter().any(|s| s == q.name()),
            "[{}] was never printed: {:?}",
            q.name(),
            seen
        );
    }
    for f in FileStatus::ALL {
        assert!(
            seen.iter().any(|s| s == f.name()),
            "[{}] was never printed: {:?}",
            f.name(),
            seen
        );
    }
    for t in TermStatus::ALL {
        assert!(
            seen.iter().any(|s| s == t.name()),
            "[{}] was never printed: {:?}",
            t.name(),
            seen
        );
    }
}

// adr: f53ac3b9-efde-427c-8027-19988aa8fda7
//
// No source file but status.rs words a status itself: the words a status
// was once spelled with in the messages (a file "awaiting approval", "not
// approved", "new or changed"; a question with "no body" or "not asked")
// appear in a string of no other file.
#[test]
fn no_source_file_but_status_words_a_status() {
    let phrases = [
        "awaiting approval",
        "not approved",
        "new or changed",
        "waits for approval",
        "waiting for approval",
        "not yet approved",
        "no body",
        "not asked",
    ];
    let mut found = Vec::new();
    for (rel, text) in source_files() {
        if rel == "src/status.rs" {
            continue;
        }
        for (n, line) in code_lines(&text) {
            for lit in string_literals(line) {
                let lower = lit.to_lowercase();
                if phrases.iter().any(|ph| lower.contains(ph)) {
                    found.push(format!("{}:{}: \"{}\"", rel, n, lit));
                }
            }
        }
    }
    found.sort();
    assert!(
        found.is_empty(),
        "status words outside src/status.rs:\n{}",
        found.join("\n")
    );
}
