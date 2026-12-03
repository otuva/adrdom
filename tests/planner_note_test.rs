// The planner notes beside the record: where they lie, what show prints of
// them, and what no command reads.

mod common;

use common::*;
use std::path::Path;

/// Writes the planner note `rel` under the planner notes of `dir`.
fn put_note(dir: &Path, rel: &str, text: &str) -> std::path::PathBuf {
    let path = dir.join("adrdom/notes").join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, text).unwrap();
    path
}

/// The move lines `adr show` prints in `dir`.
fn show_moves(dir: &Path) -> Vec<String> {
    let out = adr(dir, &["show"], &[], "");
    assert!(out.status.success(), "{}", stderr(&out));
    stdout(&out)
        .lines()
        .filter(|l| l.starts_with("agent ") || l.starts_with("owner ") || l.starts_with("not yet"))
        .map(str::to_string)
        .collect()
}

/// The build line of the decision `id` of "Is A do a thing?" or "Is B do a
/// thing?" of `two_answered_decisions`: the move names it by its entry.
fn build_line(id: &str, heading: &str) -> String {
    format!(
        "agent builds {} \"{}\" {} (x, a decision.)",
        id, heading, STAYS_REL
    )
}

// adr: 640f10f8-6c4e-43a1-b4fe-8eacaad3ab50
// adr: c95e9dbe-ffc9-4bd5-ab0a-09dd9196a5a9
#[test]
fn install_makes_the_planner_notes_directories_and_keeps_them_out_of_git() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    let ignore = std::fs::read_to_string(dir.join("adrdom/.gitignore")).unwrap();
    assert!(ignore.lines().any(|l| l == "/notes/"), "{}", ignore);
    assert!(dir.join("adrdom/notes/handoff").is_dir());
    assert!(dir.join("adrdom/notes/research").is_dir());
    assert!(dir.join("adrdom/blame").is_dir());

    put_note(&dir, "handoff/build.md", "decisions: \n");
    put_note(&dir, "research/topic/survey.md", "seen\n");
    let status = stdout(&run_git(
        &dir,
        &["status", "--porcelain", "--untracked-files=all"],
    ));
    assert!(!status.contains("adrdom/notes"), "{}", status);
    assert!(status.contains("adrdom/.gitignore"), "{}", status);
}

// adr: 123402f4-314a-4b16-9cb9-47444db8f4b2
// adr: 524f844e-2209-4574-8fd8-388a35df30e2
#[test]
fn show_prints_a_handoffs_path_on_the_build_move_of_each_decision_it_names_until_it_is_built() {
    let (dir, _, ids) = two_answered_decisions();
    put_note(
        &dir,
        "handoff/build-a.md",
        &format!("# Handoff\n\ndecisions: {}\n\nWhat was seen.\n", ids[0]),
    );
    let moves = show_moves(&dir);
    let a = build_line(&ids[0], "Is A do a thing?");
    let b = build_line(&ids[1], "Is B do a thing?");
    assert!(
        moves.contains(&format!("{}, with adrdom/notes/handoff/build-a.md", a)),
        "{:#?}",
        moves
    );
    assert!(moves.contains(&b), "{:#?}", moves);
    assert_eq!(
        moves.iter().filter(|l| l.contains("build-a.md")).count(),
        1,
        "{:#?}",
        moves
    );
    // A file under the topic's file shows the same move.
    let file = stdout(&adr(&dir, &["show", STAYS_REL], &[], ""));
    assert!(
        file.contains(&format!("{}, with adrdom/notes/handoff/build-a.md", a)),
        "{}",
        file
    );

    // A handoff naming both, on one line, is on both build moves.
    put_note(
        &dir,
        "handoff/build-ab.md",
        &format!("decisions: {}, {}\n", ids[0], ids[1]),
    );
    let moves = show_moves(&dir);
    assert!(
        moves.contains(&format!(
            "{}, with adrdom/notes/handoff/build-a.md, with adrdom/notes/handoff/build-ab.md",
            a
        )),
        "{:#?}",
        moves
    );
    assert!(
        moves.contains(&format!("{}, with adrdom/notes/handoff/build-ab.md", b)),
        "{:#?}",
        moves
    );

    // Built: the move is made, and the path leaves with it.
    write_test_comment(&dir, &ids[0]);
    let moves = show_moves(&dir);
    assert!(
        !moves.iter().any(|l| l.contains("build-a.md")),
        "{:#?}",
        moves
    );
    assert!(!moves.iter().any(|l| l.starts_with(&a)), "{:#?}", moves);
    assert!(
        moves.contains(&format!("{}, with adrdom/notes/handoff/build-ab.md", b)),
        "{:#?}",
        moves
    );
}

// adr: 123402f4-314a-4b16-9cb9-47444db8f4b2
// adr: 524f844e-2209-4574-8fd8-388a35df30e2
// adr: c95e9dbe-ffc9-4bd5-ab0a-09dd9196a5a9
//
// The planning step of a topic is the agent's move at each step of its
// planning, whether a move of its own or the move of a finding; the owner's
// approve at the end is not, and no command but show prints the path.
#[test]
fn show_prints_a_research_notes_path_on_each_planning_step_of_its_topic_only() {
    let (dir, _, _) = two_answered_decisions();
    let rel = "adrdom/decisions/draft.md";
    let with = ", with adrdom/notes/research/draft/survey.md";
    put_note(&dir, "research/draft/survey.md", "seen\n");
    put_note(&dir, "research/draft/poc/main.rs", "fn main() {}\n");
    put_note(&dir, "research/topic-a/survey.md", "seen\n");
    // Every line show prints that names a planner note.
    let noted = |dir: &Path| -> Vec<String> {
        let out = adr(dir, &["show"], &[], "");
        stdout(&out)
            .lines()
            .filter(|l| l.contains("adrdom/notes"))
            .map(str::to_string)
            .collect()
    };
    let step = |status: &str, found: &str, next: &str| {
        // The entry of the question alone is the finding of a heading with
        // no body: its status is in the entry.
        let found = if found.is_empty() {
            String::new()
        } else {
            format!(" {}", found)
        };
        vec![format!(
            "\"Is C do a thing?\" {} ({}){}; {}{}",
            rel, status, found, next, with
        )]
    };
    let plan_run = format!("agent runs: adr plan {}", rel);

    write_record(
        &dir,
        rel,
        "# Draft\n\n### Is C do a thing?\ndepends: decision\n",
    );
    assert_eq!(
        noted(&dir),
        step(
            "no body",
            "has no neighbours on record for its heading",
            &plan_run
        )
    );
    let plan = adr(&dir, &["plan", rel], &[], "");
    assert!(!stdout(&plan).contains("adrdom/notes"), "{}", stdout(&plan));
    assert_eq!(
        noted(&dir),
        step(
            "no body",
            "",
            &format!(
                "agent writes the body of \"Is C do a thing?\" {} (no body)",
                rel
            )
        )
    );
    write_record(
        &dir,
        rel,
        &format!(
            "# Draft\n\n### Is C do a thing?\ndepends: decision\n\n{}",
            numbered_body("3")
        ),
    );
    assert_eq!(
        noted(&dir),
        step(
            "not asked",
            "has no reader rows for its heading with its body",
            &plan_run
        )
    );
    let check = adr(&dir, &["check"], &[], "");
    assert!(
        !stdout(&check).contains("adrdom/notes"),
        "{}",
        stdout(&check)
    );
    let plan = adr(&dir, &["plan", rel], &[], "");
    assert!(!stdout(&plan).contains("adrdom/notes"), "{}", stdout(&plan));
    let shown = stdout(&adr(&dir, &["show"], &[], ""));
    assert!(
        shown
            .lines()
            .any(|l| l == format!("owner runs: adr approve {}", rel)),
        "{}",
        shown
    );
    assert!(noted(&dir).is_empty(), "{}", shown);

    // A planning move of its own: an approved plan holding a heading with no
    // body, its neighbours on record.
    approve_via_ledger(
        &dir,
        rel,
        "# Draft\n\n### Is C do a thing?\ndepends: decision\n",
    );
    assert_eq!(
        noted(&dir),
        vec![format!(
            "agent writes the body of \"Is C do a thing?\" {} (no body){}",
            rel, with
        )]
    );
}

// adr: f839c27f-822b-4ed4-8f88-92e05a691bf4
#[test]
fn no_command_reads_what_a_planner_note_holds() {
    let (dir, _, ids) = two_answered_decisions();
    let before = adr(&dir, &["check"], &[], "");
    // The decision named in prose, on a line that is no decisions line, and
    // a decisions line naming no decision at all.
    put_note(
        &dir,
        "handoff/prose.md",
        &format!("Build {} next.\n Decisions: {}\n", ids[0], ids[0]),
    );
    put_note(
        &dir,
        "handoff/ghost.md",
        "decisions: 00000000-0000-0000-0000-000000000000, not an id\n",
    );
    put_note(&dir, "research/nowhere/x.md", "the code must do X\n");
    let moves = show_moves(&dir);
    assert!(
        !moves.iter().any(|l| l.contains("adrdom/notes")),
        "{:#?}",
        moves
    );
    let after = adr(&dir, &["check"], &[], "");
    assert_eq!(after.status.code(), before.status.code());
    assert_eq!(stdout(&after), stdout(&before));
    assert_eq!(stderr(&after), stderr(&before));
}

// adr: 640f10f8-6c4e-43a1-b4fe-8eacaad3ab50
#[test]
fn a_linked_worktree_reads_the_main_working_trees_planner_notes() {
    let (dir, _, ids) = two_answered_decisions();
    let note = put_note(
        &dir,
        "handoff/build-a.md",
        &format!("decisions: {}\n", ids[0]),
    );
    let wt = std::path::PathBuf::from(format!("{}-wt", dir.display()));
    let out = run_git(
        &dir,
        &["worktree", "add", "-q", wt.to_str().unwrap(), "-b", "wt"],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(!wt.join("adrdom/notes").exists());
    let moves = show_moves(&wt);
    let shown = std::fs::canonicalize(&note).unwrap();
    assert!(
        moves.contains(&format!(
            "{}, with {}",
            build_line(&ids[0], "Is A do a thing?"),
            shown.display()
        )),
        "{:#?}",
        moves
    );
    let _ = run_git(
        &dir,
        &["worktree", "remove", "--force", wt.to_str().unwrap()],
    );
}

// adr: 4ba98e6d-0dd7-47fd-9c8e-185517e7d4c0
// adr: f839c27f-822b-4ed4-8f88-92e05a691bf4
#[test]
fn the_brief_says_what_a_planner_note_holds() {
    // The brief alone holds a planner note to its form, so the option
    // sentence is in the brief every repository installs.
    let brief = include_str!("../assets/brief.md");
    assert!(brief.contains("what its planner saw, with the path, and what it measured"));
    assert!(brief.contains("each against a decision or a question, and the decisions beside those"));
    assert!(brief.contains("nothing of what no decision covers"));
}
