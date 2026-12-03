mod common;

use common::*;

const RECORD: &str = r#"# Example

### 1.1 Is this current?
depends: reasons

Problem: whether it is current.

Standard: clear yes or no.

- A) Yes it is current.
  Why: reasons.
  Costs: costs.
- B) No it is not.
  Why: other reasons.
  Costs: other costs.

### 1.2 Is this only asked?
depends: reasons

Problem: whether it is only asked.

Standard: clear yes or no.

- A) Yes only asked.
  Why: reasons.
  Costs: costs.
- B) No.
  Why: other reasons.
  Costs: other costs.
"#;

/// The file form of a topic file lists every question as its entry with its
/// state, not only the current, answered ones. Both headings here are root
/// (no `depends:` heading entry, only the fixture term `reasons`).
// adr: a99d89df-824d-46aa-8966-63301dfc429f
#[test]
fn show_lists_every_question_with_its_state_and_tier() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "reasons");
    let record = write_record(&dir, "adrdom/decisions/example.md", RECORD);
    approve_record(&dir, "adrdom/decisions/example.md");

    let content = std::fs::read_to_string(&record).unwrap();
    let ids = extract_ids(&content);
    assert_eq!(ids.len(), 2);
    let answered_id = &ids[0];

    let answer_out = adr_answer(&dir, answered_id, "A");
    assert!(
        answer_out.status.success(),
        "answer failed: {}",
        stderr(&answer_out)
    );

    let out = adr(&dir, &["show", "adrdom/decisions/example.md"], &[], "");
    assert!(out.status.success(), "stderr: {}", stderr(&out));
    let shown = stdout(&out);

    assert!(
        shown.starts_with("[approved] Example (adrdom/decisions/example.md)\n"),
        "{}",
        shown
    );
    assert!(!shown.contains("tier 1"), "{}", shown);
    // An answered question is its entry with the option picked in the tail;
    // its body is not printed.
    assert!(
        shown.contains(&format!(
            "\n{} \"1.1 Is this current?\" adrdom/decisions/example.md (Yes it is current.)\n",
            answered_id
        )),
        "{}",
        shown
    );
    assert!(!shown.contains("- A) Yes it is current."), "{}", shown);
    // The second question is still open (asked, not answered): it is listed
    // too, with its state.
    //
    // adr: 11be073c-ce91-44d8-833a-ef0b5e0b1672
    //
    // It also carries its version ("show ... print[s] a short version of
    // each asked question"), so an answer to it can be checked against the
    // text the owner is reading right now.
    let version = current_version(&dir, &ids[1]);
    assert!(
        shown.contains(&format!(
            "\n{} \"1.2 Is this only asked?\" adrdom/decisions/example.md (asked @{})\n",
            ids[1], version
        )),
        "{}",
        shown
    );
    // The body of the asked question, options and all, for the owner who
    // answers it.
    assert!(shown.contains("  - A) Yes only asked."), "{}", shown);
}

const TIERED_RECORD: &str = "# Tiered Topic\n\n\
### 1.1 Root?\n\n\
id: aaaaaaaa-0000-4000-8000-000000000001\n\n\
Problem: p.\n\n\
Standard: s.\n\n\
- A) First choice.\n  Why: w.\n  Costs: c.\n\
- B) Second choice.\n  Why: w.\n  Costs: c.\n\n\
**Answer:** A\n\n\
### 1.2 Unasked root?\n\n\
Problem: p2.\n\n\
Standard: s2.\n\n\
- A) x.\n  Why: w.\n  Costs: c.\n\
- B) y.\n  Why: w.\n  Costs: c.\n\n\
### 1.3 Skeleton?\n\n\
### 2.1 Depends on root?\n\
depends: 1.1 Root?=A\n\n\
id: aaaaaaaa-0000-4000-8000-000000000002\n\n\
Problem: p3.\n\n\
Standard: s3.\n\n\
- A) x.\n  Why: w.\n  Costs: c.\n\
- B) y.\n  Why: w.\n  Costs: c.\n\n\
### 2.2 Also depends?\n\
depends: 1.1 Root?=A\n\n\
id: aaaaaaaa-0000-4000-8000-000000000003\n\n\
Problem: p4.\n\n\
Standard: s4.\n\n\
- A) x.\n  Why: w.\n  Costs: c.\n\
- B) y.\n  Why: w.\n  Costs: c.\n\n\
**Answer:** refused\n";

/// Exercises every status `show` prints and the lines a question carries,
/// all via hand-crafted ledger rows and `**Answer:**` lines, on a file whose
/// plan and prose equal their latest approval: nothing is beyond it, so no
/// line is marked.
//
// "show prints no decision" for a refused question: the refused one carries
// `**Answer:** refused`, and the expected output below lists it as
// the entry of 2.2 with `(refused)` and nothing else: the reference lines of an answered question are hidden.
//
// adr: b782664f-7465-4e1e-99e0-13f6dd2de774
// adr: 852f2fcc-e9d5-422c-aa2c-b962f926281d
#[test]
fn show_prints_each_status_and_the_lines_each_question_carries() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    // "root" is a word the unasked questions already carry in their
    // headings, so they pair a term without a change of text.
    approve_terms_with(&dir, &["root"]);
    let record = write_record(&dir, "adrdom/decisions/tiered-topic.md", TIERED_RECORD);
    approve_via_ledger(&dir, "adrdom/decisions/tiered-topic.md", TIERED_RECORD);
    // Every row carries the hash of its section's text as it stands: a
    // stand-in hash reads as "edited since", for the answered root as for
    // the open question (show prints no version and no owner command then).
    let rf = adr::record::load(&record).unwrap();
    let root = rf
        .sections
        .iter()
        .find(|s| s.id.as_deref() == Some("aaaaaaaa-0000-4000-8000-000000000001"))
        .unwrap();
    let root_hash = adr::record::section_hash(&rf.lines, root);
    append_ledger_row_at(
        &dir,
        "asked",
        "aaaaaaaa-0000-4000-8000-000000000001",
        &root_hash,
        "1.1 Root?",
        "2024-01-01T00:00:00Z",
    );
    append_ledger_row_at(
        &dir,
        "answered",
        "aaaaaaaa-0000-4000-8000-000000000001",
        &root_hash,
        "A",
        "2024-01-01T00:00:01Z",
    );
    let open = rf
        .sections
        .iter()
        .find(|s| s.id.as_deref() == Some("aaaaaaaa-0000-4000-8000-000000000002"))
        .unwrap();
    let open_hash = adr::record::section_hash(&rf.lines, open);
    append_ledger_row(
        &dir,
        "asked",
        "aaaaaaaa-0000-4000-8000-000000000002",
        &open_hash,
        "2.1 Depends on root?",
    );
    // The refused rows carry the section's real hash, as answer writes it.
    let refused = rf
        .sections
        .iter()
        .find(|s| s.id.as_deref() == Some("aaaaaaaa-0000-4000-8000-000000000003"))
        .unwrap();
    let refused_hash = adr::record::section_hash(&rf.lines, refused);
    append_ledger_row_at(
        &dir,
        "asked",
        "aaaaaaaa-0000-4000-8000-000000000003",
        &refused_hash,
        "2.2 Also depends?",
        "2024-01-01T00:00:02Z",
    );
    append_ledger_row_at(
        &dir,
        "refused",
        "aaaaaaaa-0000-4000-8000-000000000003",
        &refused_hash,
        "2.2 Also depends?",
        "2024-01-01T00:00:03Z",
    );
    let version = adr::record::version_of(&rf.lines, open);

    let out = adr(&dir, &["show", record.to_str().unwrap()], &[], "");
    assert!(out.status.success(), "stderr: {}", stderr(&out));
    let shown = stdout(&out);

    // The asked question's version is the current section hash's own prefix (per
    // "Does an answer carry the version of the question the owner read?").
    // No tier heading and no "dependents:" line: what is computed from the
    // records comes under a flag. The body is printed for the asked
    // question alone.
    let expected = "\
[approved] Tiered Topic (adrdom/decisions/tiered-topic.md)
aaaaaaaa-0000-4000-8000-000000000001 \"1.1 Root?\" adrdom/decisions/tiered-topic.md (First choice.)
\"1.2 Unasked root?\" adrdom/decisions/tiered-topic.md (not asked)
\"1.3 Skeleton?\" adrdom/decisions/tiered-topic.md (no body)
aaaaaaaa-0000-4000-8000-000000000002 \"2.1 Depends on root?\" adrdom/decisions/tiered-topic.md (asked @{V})
  depends: 1.1 Root?=A
  Problem: p3.
  Standard: s3.
  - A) x.
    Why: w.
    Costs: c.
  - B) y.
    Why: w.
    Costs: c.
aaaaaaaa-0000-4000-8000-000000000003 \"2.2 Also depends?\" adrdom/decisions/tiered-topic.md (refused)
aaaaaaaa-0000-4000-8000-000000000001 \"1.1 Root?\" adrdom/decisions/tiered-topic.md (First choice.) has no depends line; agent writes the depends line of aaaaaaaa-0000-4000-8000-000000000001 \"1.1 Root?\" adrdom/decisions/tiered-topic.md (First choice.)
\"1.2 Unasked root?\" adrdom/decisions/tiered-topic.md (not asked) has no depends line; agent writes the depends line of \"1.2 Unasked root?\" adrdom/decisions/tiered-topic.md (not asked)
\"1.3 Skeleton?\" adrdom/decisions/tiered-topic.md (no body) has no depends line; agent writes the depends line of \"1.3 Skeleton?\" adrdom/decisions/tiered-topic.md (no body)
agent runs: adr plan adrdom/decisions/tiered-topic.md
owner runs: adr answer aaaaaaaa-0000-4000-8000-000000000002@{V} <letter>  # \"2.1 Depends on root?\" adrdom/decisions/tiered-topic.md
agent rewrites the plan
not yet: aaaaaaaa-0000-4000-8000-000000000001 \"1.1 Root?\" adrdom/decisions/tiered-topic.md (First choice.) is built once \"1.2 Unasked root?\" adrdom/decisions/tiered-topic.md (not asked) is answered
";
    let expected = expected.replace("{V}", &version);
    assert_eq!(shown, expected, "full output: {}", shown);
}

/// A single-file argument shows only that file, as before.
#[test]
fn show_with_a_file_argument_shows_only_that_file() {
    let dir = init_repo();
    let one = write_record(&dir, "adrdom/decisions/one.md", TIERED_RECORD);
    let two_content = TIERED_RECORD.replace("Tiered Topic", "Second Topic");
    write_record(&dir, "adrdom/decisions/two.md", &two_content);

    let out = adr(&dir, &["show", one.to_str().unwrap()], &[], "");
    assert!(out.status.success(), "stderr: {}", stderr(&out));
    let shown = stdout(&out);
    assert!(
        shown.contains("Tiered Topic (adrdom/decisions/one.md)"),
        "{}",
        shown
    );
    assert!(!shown.contains("Second Topic"), "{}", shown);
}

// adr: 48f4647d-8c81-4e8a-a936-6b32f5fb0699
//
// "there is no override": `override` names no subcommand the CLI
// recognizes, so clap itself refuses it (a non-zero exit, no file or
// ledger touched) rather than the tool running some bypass action. The
// other half of this decision -- every stop names the move that clears
// it -- is tied in src/msg's `every_refusal_names_its_next_move`.
#[test]
fn override_is_not_a_recognized_command() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());

    let out = adr(
        &dir,
        &["override", "some-stop", "because I said so"],
        &[],
        "",
    );
    assert!(
        !out.status.success(),
        "an `override` subcommand must not exist: {}",
        stdout(&out)
    );
    let err = stderr(&out);
    assert!(
        err.contains("unrecognized subcommand") || err.contains("override"),
        "expected clap to name the unknown subcommand: {}",
        err
    );

    // Nothing was written: no override event of any kind lands in the
    // ledger.
    let ledger = std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv")).unwrap();
    assert!(
        !ledger.to_lowercase().contains("override"),
        "no override event should ever reach the ledger: {}",
        ledger
    );
}

// adr: 9afe335c-2a7a-4625-b115-f74d3f091cac
//
// "What does a depends entry name?": a term, or a question of the same topic
// file. File B here is never approved -- its depends line is still the
// written heading text of a current decision of another file -- and `show`
// prints the one finding that names the entry, not a dangling reference.
#[test]
fn show_names_a_heading_of_another_file_in_the_depends_line_of_an_unapproved_file() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "decision");

    // A: an already-answered, current decision living in a topic file of
    // its own.
    let a_id = "77777777-7777-7777-7777-777777777777";
    append_ledger_row_at(
        &dir,
        "asked",
        a_id,
        "h1",
        "1.1 Is A do a thing?",
        "2024-01-01T00:00:00Z",
    );
    append_ledger_row_at(&dir, "answered", a_id, "h1", "A", "2024-01-01T00:00:01Z");
    let a_content = format!(
        "# Topic A\n\n### 1.1 Is A do a thing?\ndepends: decision\n\nid: {}\n\nProblem: p.\n\nStandard: s.\n\n- A) x.\n  Why: w.\n  Costs: c.\n- B) y.\n  Why: w.\n  Costs: c.\n\n**Answer:** A\n",
        a_id
    );
    write_record(&dir, "adrdom/decisions/topic-a.md", &a_content);

    // B: never approved -- its only question stands on A, named by A's
    // heading text, still unrewritten on disk.
    let b_content = "# Topic B\n\n### 1.1 Is B stand on A?\ndepends: 1.1 Is A do a thing?\n\nProblem: p2.\n\nStandard: s2.\n\n- A) x.\n  Why: w.\n  Costs: c.\n- B) y.\n  Why: w.\n  Costs: c.\n";
    write_record(&dir, "adrdom/decisions/topic-b.md", b_content);

    let out = adr(&dir, &["show", "adrdom/decisions/topic-b.md"], &[], "");
    assert!(out.status.success(), "stderr: {}", stderr(&out));
    let shown = stdout(&out);

    assert!(
        shown.contains("[new] Topic B (adrdom/decisions/topic-b.md)"),
        "{}",
        shown
    );
    assert!(
        shown.contains("\n+ \"1.1 Is B stand on A?\" adrdom/decisions/topic-b.md (not asked)\n  + depends: 1.1 Is A do a thing?\n"),
        "B's only question should be listed as unasked, its new lines marked: {}",
        shown
    );
    assert!(
        shown.lines().any(|l| l == "\"1.1 Is B stand on A?\" adrdom/decisions/topic-b.md (not asked) depends on \"1.1 Is A do a thing?\", a decision of another topic file; agent rewrites the depends line of \"1.1 Is B stand on A?\" adrdom/decisions/topic-b.md (not asked)"),
        "{}",
        shown
    );
    assert!(
        !shown.contains("no heading in this file"),
        "a heading of another file's decision is one finding, not a dangling reference too: {}",
        shown
    );
}

// adr: 9afe335c-2a7a-4625-b115-f74d3f091cac
//
// A heading text that is a current decision in more than one other topic
// file is no question of the file either: `show` names the entry and the
// move, and guesses no "stands on" line.
#[test]
fn show_prints_no_guess_for_a_heading_naming_decisions_of_two_other_files() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "decision");

    let a_id = "88888888-8888-8888-8888-888888888888";
    append_ledger_row_at(
        &dir,
        "asked",
        a_id,
        "h1",
        "1.1 Shared heading?",
        "2024-01-01T00:00:00Z",
    );
    append_ledger_row_at(&dir, "answered", a_id, "h1", "A", "2024-01-01T00:00:01Z");
    let a_content = format!(
        "# Topic A\n\n### 1.1 Shared heading?\ndepends: decision\nid: {}\n\nProblem: p.\n\nStandard: s.\n\n- A) x.\n  Why: w.\n  Costs: c.\n- B) y.\n  Why: w.\n  Costs: c.\n\n**Answer:** A\n",
        a_id
    );
    write_record(&dir, "adrdom/decisions/topic-a.md", &a_content);

    let c_id = "99999999-8888-8888-8888-888888888888";
    append_ledger_row_at(
        &dir,
        "asked",
        c_id,
        "h1",
        "1.1 Shared heading?",
        "2024-01-01T00:00:02Z",
    );
    append_ledger_row_at(&dir, "answered", c_id, "h1", "A", "2024-01-01T00:00:03Z");
    let c_content = format!(
        "# Topic C\n\n### 1.1 Shared heading?\ndepends: decision\nid: {}\n\nProblem: p.\n\nStandard: s.\n\n- A) x.\n  Why: w.\n  Costs: c.\n- B) y.\n  Why: w.\n  Costs: c.\n\n**Answer:** A\n",
        c_id
    );
    write_record(&dir, "adrdom/decisions/topic-c.md", &c_content);

    let b_content = "# Topic B\n\n### 1.1 Does B stand on the shared heading?\ndepends: 1.1 Shared heading?\n\nProblem: p2 of the decision.\n\nStandard: s2.\n\n- A) x.\n  Why: w.\n  Costs: c.\n- B) y.\n  Why: w.\n  Costs: c.\n";
    write_record(&dir, "adrdom/decisions/topic-b.md", b_content);

    let out = adr(&dir, &["show", "adrdom/decisions/topic-b.md"], &[], "");
    assert!(out.status.success(), "stderr: {}", stderr(&out));
    let shown = stdout(&out);

    // Everything `show` prints for file B: its question as written, marked
    // new, and the finding whose move is the agent rewriting the depends
    // line -- never a guess at which of the two decisions the heading means.
    assert!(shown.starts_with("[new] Topic B"), "{}", shown);
    assert!(
        shown.contains("  + depends: 1.1 Shared heading?\n"),
        "{}",
        shown
    );
    assert!(
        shown.lines().any(|l| l == "\"1.1 Does B stand on the shared heading?\" adrdom/decisions/topic-b.md (not asked) depends on \"1.1 Shared heading?\", a decision of another topic file; agent rewrites the depends line of \"1.1 Does B stand on the shared heading?\" adrdom/decisions/topic-b.md (not asked)"),
        "an ambiguous cross-file dependency names the agent's move and no guess: {}",
        shown
    );
}

/// The lines `adr show` prints for `STAYS_REL` after `change_second_line`.
fn show_after_line_change(
    line: impl Fn(&str, &[String]) -> String,
    supersede: bool,
) -> Vec<String> {
    let (dir, text, ids) = two_answered_decisions();
    change_second_line(&dir, &text, &ids, line, supersede);
    let out = adr(&dir, &["show", STAYS_REL], &[], "");
    stdout(&out).lines().map(str::to_string).collect()
}

// adr: 5a9d5075-6e44-48ac-8c86-f5e4d7280f74
//
// A decision whose depends line moved off a question the plan supersedes
// stays current: show prints it apart from every other change of the plan,
// one line at the left edge after the questions, naming the superseded
// question it left and the decision.
#[test]
fn show_prints_a_decision_that_stays_current_off_a_superseded_question_apart() {
    let (dir, text, ids) = two_answered_decisions();
    change_second_line(&dir, &text, &ids, off_first, true);
    let lines: Vec<String> = stdout(&adr(&dir, &["show", STAYS_REL], &[], ""))
        .lines()
        .map(str::to_string)
        .collect();
    let stays = stays_line(&ids);
    let at = lines
        .iter()
        .position(|l| *l == stays)
        .unwrap_or_else(|| panic!("the line is printed: {:#?}", lines));
    assert_eq!(lines.iter().filter(|l| **l == stays).count(), 1);
    let last_question = lines
        .iter()
        .rposition(|l| {
            l.starts_with("+ \"Is A do another thing?\" adrdom/decisions/topic-a.md (not asked)")
        })
        .unwrap();
    let last_change = lines.iter().rposition(|l| l.starts_with("  ")).unwrap();
    assert!(
        at > last_question && at > last_change,
        "apart, after every other change: {:#?}",
        lines
    );
}

// adr: 5a9d5075-6e44-48ac-8c86-f5e4d7280f74
//
// A depends line moved off a question no question of the plan supersedes:
// the decision is no part of the group; its line shows as any other change.
#[test]
fn show_leaves_a_moved_line_with_no_supersede_out_of_the_group() {
    let lines = show_after_line_change(off_first, false);
    assert!(
        !lines.iter().any(|l| l.starts_with("stays current")),
        "{:#?}",
        lines
    );
    assert!(
        lines.iter().any(|l| l == "  - depends: Is A do a thing?=A")
            && lines.iter().any(|l| l == "  + depends: decision"),
        "the line shows as a change: {:#?}",
        lines
    );
}

// adr: 5a9d5075-6e44-48ac-8c86-f5e4d7280f74
//
// A decision whose changed depends line still names the question the plan
// supersedes does not stay current by its line (the supersedes line has to
// name it): no part of the group.
#[test]
fn show_leaves_a_changed_line_still_naming_the_superseded_question_out_of_the_group() {
    let lines = show_after_line_change(|old, _| old.replacen("=A", "=A|B", 1), true);
    assert!(
        !lines.iter().any(|l| l.starts_with("stays current")),
        "{:#?}",
        lines
    );
    assert!(
        lines
            .iter()
            .any(|l| l == "  + depends: Is A do a thing?=A|B"),
        "the line shows as a change: {:#?}",
        lines
    );
}
