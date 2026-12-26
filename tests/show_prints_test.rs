// What `adr show` prints, with no file named, with a file approve takes, and
// under its flags: what it reads from the records, statuses, findings and
// moves, and nothing else.

mod common;

use common::*;
use std::path::{Path, PathBuf};

const REL: &str = "adrdom/decisions/gate.md";
const ONE: &str = "Is the widget gate open?";
const TWO: &str = "Is the widget gate close?";

const BODY: &str = "\nProblem: the widget breaks.\n\nStandard: plain words.\n\n\
- A) Yes the widget holds.\n  Why: reasons.\n  Costs: costs.\n\
- B) No the widget does not hold.\n  Why: other reasons.\n  Costs: other costs.\n";

fn q(heading: &str) -> String {
    format!("### {}\ndepends: widget\n{}\n", heading, BODY)
}

fn commit_all(dir: &Path, message: &str) {
    run_git(dir, &["add", "-A"]);
    let out = run_git(dir, &["commit", "-q", "-m", message]);
    assert!(
        out.status.success(),
        "commit failed: {}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

fn show(dir: &Path, args: &[&str]) -> String {
    let mut all = vec!["show"];
    all.extend_from_slice(args);
    let out = adr(dir, &all, &[], "");
    assert!(out.status.success(), "{}", stderr(&out));
    stdout(&out)
}

fn id_of(path: &Path, heading: &str) -> String {
    let text = std::fs::read_to_string(path).unwrap();
    let at = text.find(&format!("### {}\n", heading)).unwrap();
    extract_ids(&text[at..])[0].clone()
}

/// A repository with the terms approved and the two questions of `REL`
/// approved and asked, the first answered; everything committed.
fn asked() -> (common::TestRepo, PathBuf) {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "widget");
    let path = write_record(&dir, REL, &format!("# Gate\n\n{}{}", q(ONE), q(TWO)));
    approve_record(&dir, REL);
    let one = id_of(&path, ONE);
    assert!(adr_answer(&dir, &one, "A").status.success());
    commit_all(&dir, "the gate, asked");
    (dir, path)
}

/// Whether `line` is one of the kinds `show` prints: a topic file's line, a
/// status line, an entry, a line under either (what it read), or a move.
fn is_a_kind_show_prints(line: &str) -> bool {
    let is_entry = line.starts_with('"')
        || line
            .split_once(' ')
            .is_some_and(|(id, rest)| id.len() == 8 && rest.starts_with('"'));
    is_entry
        || line.starts_with("# ")
        || line.starts_with('[')
        || line.starts_with("  ")
        || line.starts_with("agent ")
        || line.starts_with("owner runs: ")
        || line.starts_with("not yet: ")
}

/// The body an asked question prints under its entry, indented by `by`.
fn asked_body(by: &str) -> String {
    [
        "Problem: the widget breaks.",
        "Standard: plain words.",
        "- A) Yes the widget holds.",
        "  Why: reasons.",
        "  Costs: costs.",
        "- B) No the widget does not hold.",
        "  Why: other reasons.",
        "  Costs: other costs.",
    ]
    .iter()
    .map(|l| format!("{}{}\n", by, l))
    .collect()
}

// adr: 0b065754-5de8-45ee-8831-7e73629d830f
//
// With no argument, show prints what has a move: the entries the moves read,
// then the moves of every file, each once.
#[test]
fn show_with_no_file_prints_all_moves_after_all_decisions() {
    let (dir, path) = asked();
    let rel2 = "adrdom/decisions/door.md";
    let three = "Is the widget door open?";
    let path2 = write_record(&dir, rel2, &format!("# Door\n\n{}", q(three)));
    approve_record(&dir, rel2);
    let (one_id, two_id, three_id) = (id_of(&path, ONE), id_of(&path, TWO), id_of(&path2, three));
    assert!(adr_answer(&dir, &three_id, "A").status.success());
    commit_all(&dir, "the door, asked");
    let version = current_version(&dir, &two_id);
    assert_eq!(
        show(&dir, &[]),
        format!(
            "{two_short} \"{two}\" {rel} (asked @{version})\n{body}\
agent builds {three_id} \"{three}\" {rel2} (Yes the widget holds.)\n\
owner runs: adr answer {two_id}@{version} <letter>  # \"{two}\" {rel}\n\
not yet: {one_id} \"{one}\" {rel} (Yes the widget holds.) is built once {two_id} \"{two}\" {rel} (asked @{version}) is answered\n",
            body = asked_body("  "),
            one = ONE,
            two = TWO,
            rel = REL,
            two_short = &two_id[..8],
        )
    );
}

// adr: 0b065754-5de8-45ee-8831-7e73629d830f
//
// With no argument: the asked question a move reads, as its entry and body,
// and every move; an answered decision with no move of its own is left out.
#[test]
fn show_with_no_file_prints_every_current_decision_and_every_move() {
    let (dir, path) = asked();
    let (one_id, two_id) = (id_of(&path, ONE), id_of(&path, TWO));
    let version = current_version(&dir, &two_id);
    assert_eq!(
        show(&dir, &[]),
        format!(
            "{two_short} \"{two}\" {rel} (asked @{version})\n{body}\
owner runs: adr answer {two_id}@{version} <letter>  # \"{two}\" {rel}\n\
not yet: {one_id} \"{one}\" {rel} (Yes the widget holds.) is built once {two_id} \"{two}\" {rel} (asked @{version}) is answered\n",
            body = asked_body("  "),
            one = ONE,
            two = TWO,
            rel = REL,
            two_short = &two_id[..8],
        )
    );
}

// adr: a99d89df-824d-46aa-8966-63301dfc429f
//
// With a file named: the status line, every question as its entry, the body
// of the asked one alone, then the moves of that file.
#[test]
fn show_with_a_file_prints_each_question_its_lines_and_an_asked_body() {
    let (dir, path) = asked();
    let (one_id, two_id) = (id_of(&path, ONE), id_of(&path, TWO));
    let version = current_version(&dir, &two_id);
    let shown = show(&dir, &[REL]);
    assert_eq!(
        shown,
        format!(
            "[approved] Gate ({rel})\n\
{one_short} \"{one}\" (Yes the widget holds.)\n\
{two_short} \"{two}\" (asked @{version})\n  depends: widget\n{body}\
owner runs: adr answer {two_id}@{version} <letter>  # \"{two}\" {rel}\n\
not yet: {one_id} \"{one}\" {rel} (Yes the widget holds.) is built once {two_id} \"{two}\" {rel} (asked @{version}) is answered\n",
            body = asked_body("  "),
            rel = REL,
            one = ONE,
            two = TWO,
            one_short = &one_id[..8],
            two_short = &two_id[..8],
        )
    );
}

// adr: a065dced-a3b3-467c-b299-17bb70742046
//
// An `unrelated:` line of an earlier record form under an answered question
// is left where it stands: check passes, the question stays answered as it
// is, and show prints the line in no form.
#[test]
fn an_old_unrelated_line_under_an_answered_question_stays_and_is_never_printed() {
    let (dir, path) = asked();
    let two = id_of(&path, TWO);
    let text = std::fs::read_to_string(&path).unwrap();
    // Under the first question's depends line, which approve wrote with ids.
    let at = text.find(&format!("### {}\n", ONE)).unwrap();
    let depends_end = at + text[at..].find("\nid: ").unwrap() + 1;
    let edited = format!(
        "{}unrelated: {}\n{}",
        &text[..depends_end],
        two,
        &text[depends_end..]
    );
    std::fs::write(&path, &edited).unwrap();
    // The record as the ledger held it when the line was written: approved
    // and answered with the line in place.
    let rf = adr::record::load(&path).unwrap();
    for sec in &rf.sections {
        append_ledger_row_at(
            &dir,
            "approved",
            sec.id.as_deref().unwrap(),
            &adr::record::question_hash(&rf, sec),
            REL,
            "2030-01-01T00:00:00Z",
        );
    }
    append_ledger_row_at(
        &dir,
        "approved",
        "-",
        &adr::record::plan_hash(&rf),
        REL,
        "2030-01-01T00:00:00Z",
    );
    let one = id_of(&path, ONE);
    let sec = rf
        .sections
        .iter()
        .find(|s| s.id.as_deref() == Some(one.as_str()))
        .unwrap();
    let section = adr::record::section_hash(&rf.lines, sec);
    append_ledger_row_at(&dir, "asked", &one, &section, ONE, "2030-01-01T00:00:01Z");
    append_ledger_row_at(
        &dir,
        "answered",
        &one,
        &section,
        "A",
        "2030-01-01T00:00:02Z",
    );
    commit_all(&dir, "the gate, with a line of an earlier form");

    let checked = adr(&dir, &["check"], &[], "");
    assert!(checked.status.success(), "{}", stderr(&checked));
    assert!(
        !format!("{}{}", stdout(&checked), stderr(&checked)).contains("unrelated"),
        "{}{}",
        stdout(&checked),
        stderr(&checked)
    );
    let plain = show(&dir, &[REL]);
    assert!(
        plain.contains(&format!(
            "{} \"{}\" (Yes the widget holds.)\n",
            &one[..8],
            ONE
        )),
        "{}",
        plain
    );
    assert!(!plain.contains("unrelated"), "{}", plain);
    let whole = show(&dir, &[&one]);
    assert!(
        whole.contains(
            "stands on:\n  99999999 \"widget\" adrdom/terms.md (A fixture term for tests.)\n"
        ),
        "{}",
        whole
    );
    assert!(!whole.contains("unrelated"), "{}", whole);
    assert!(!show(&dir, &[]).contains("unrelated"));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), edited);
}

//
// adr: a99d89df-824d-46aa-8966-63301dfc429f
//
// Before approve the owner reads, in show, what approve would sign: a new
// file whole, marked; on a plan change, the question changed with the lines
// it lost and gained, and a question struck from the plan with its approved
// lines; a terms entry changed; a blame file's rows.
#[test]
fn show_marks_what_a_file_holds_beyond_its_latest_approval() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "widget");
    // A new topic file: every question, its heading and every line, is
    // marked new.
    let path = write_record(&dir, REL, &format!("# Gate\n\n{}{}", q(ONE), q(TWO)));
    let shown = show(&dir, &[REL]);
    assert!(
        shown.starts_with(&format!(
            "[new] Gate (adrdom/decisions/gate.md)\n+ \"{}\"",
            ONE
        )),
        "{}",
        shown
    );
    assert!(
        shown.contains(&format!(
            "+ \"{}\" (not asked)\n  + depends: widget\n  + Problem: the widget breaks.\n",
            ONE
        )),
        "{}",
        shown
    );
    assert!(
        shown.ends_with(&format!("; agent runs: adr plan {}\n", REL)),
        "{}",
        shown
    );

    // Approved and asked, then changed: ONE's body edited, TWO struck.
    approve_record(&dir, REL);
    commit_all(&dir, "the gate, asked");
    let text = std::fs::read_to_string(&path).unwrap();
    let at = text.find(&format!("### {}\n", TWO)).unwrap();
    let edited = text[..at].replacen("the widget breaks.", "the widget breaks in use.", 1);
    std::fs::write(&path, edited).unwrap();
    let shown = show(&dir, &[REL]);
    // The `id:` line approve signs is part of the change, unmarked here.
    let id_one = extract_ids(&text[text.find(&format!("### {}\n", ONE)).unwrap()..])[0].clone();
    assert!(
        shown.starts_with("[changed] Gate (adrdom/decisions/gate.md)\n"),
        "{}",
        shown
    );
    assert!(
        shown.contains(&format!(
            "{short} \"{h}\" (changed since asked)\n    depends: widget\n    id: {id}\n  - Problem: the widget breaks.\n  + Problem: the widget breaks in use.\n    Standard: plain words.\n",
            id = id_one,
            short = &id_one[..8],
            h = ONE
        )),
        "{}",
        shown
    );
    assert!(
        shown.contains(&format!(
            "- {short} \"{}\" (removed)\n  - depends: widget\n  - id: {id}\n  - Problem: the widget breaks.\n",
            TWO,
            short = &extract_ids(&text[at..])[0][..8],
            id = extract_ids(&text[at..])[0]
        )),
        "{}",
        shown
    );
    // Nothing else of the file is marked: it has no topic summary.
    assert!(!shown.contains("topic summary"), "{}", shown);
    std::fs::write(&path, text).unwrap();

    // A terms entry changed: the entry and the lines it lost and gained.
    std::fs::write(
        dir.join("adrdom/terms.md"),
        "# Terms\n\n## widget\nid: 99999999-9999-9999-9999-999999999999\ndefinition: A part of a gate.\naliases:\n\n## gate\ndefinition: A way through a wall.\naliases:\n",
    )
    .unwrap();
    let out = adr_owner(&dir, &["approve", "adrdom/terms.md"], "");
    assert!(out.status.success(), "{}", stderr(&out));
    commit_all(&dir, "the terms");
    let terms = std::fs::read_to_string(dir.join("adrdom/terms.md")).unwrap();
    std::fs::write(
        dir.join("adrdom/terms.md"),
        terms.replace("A part of a gate.", "A moving part of a gate."),
    )
    .unwrap();
    let shown = show(&dir, &["adrdom/terms.md"]);
    assert!(
        shown.starts_with(
            "[changed] adrdom/terms.md\n99999999 \"widget\" (A moving part of a gate.)\n"
        ),
        "{}",
        shown
    );
    assert!(
        shown.contains("  - definition: A part of a gate.\n  + definition: A moving part of a gate.\n    aliases:\n")
            && shown.contains(" \"gate\" (A way through a wall.)\n"),
        "{}",
        shown
    );
    assert!(
        shown.ends_with("owner runs: adr approve adrdom/terms.md widget\nnot yet: commit, after the owner approves adrdom/terms.md\n"),
        "{}",
        shown
    );

    // A new blame file: its lines, marked.
    let blob = write_origin(&dir, "docs/x.md", "one\n");
    write_blame_file(
        &dir,
        "adrdom/blame/x.md",
        "docs/x.md",
        &blob,
        "1-1\tdetail\n",
    );
    let shown = show(&dir, &["adrdom/blame/x.md"]);
    assert!(
        shown.starts_with("[new] adrdom/blame/x.md\n  + origin: docs/x.md\n"),
        "{}",
        shown
    );
    assert!(shown.contains("  + 1-1\tdetail\n"), "{}", shown);
}

// adr: 297c6a8f-227d-4e31-9132-7cd6ff7ac3ad
//
// The neighbours with the reader's word and what stands on a question are
// computed from the records: the plain listing has none of them, the
// neighbours come under their flag, what stands on a question comes in the
// form of the question asked for whole.
#[test]
fn a_view_computed_from_the_records_comes_under_its_flag() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "widget");
    let three = "Is the widget gate lock once it closes?";
    let path = write_record(
        &dir,
        REL,
        &format!(
            "# Gate\n\n{}{}### {}\ndepends: {}=A\n{}\n",
            q(ONE),
            q(TWO),
            three,
            ONE,
            BODY
        ),
    );
    approve_record(&dir, REL);
    let (one_id, three_id) = (id_of(&path, ONE), id_of(&path, three));

    let plain = show(&dir, &[REL]);
    for word in ["neighbour", "stands on it:", "replaced by"] {
        assert!(!plain.contains(word), "{}: {}", word, plain);
    }
    assert!(!plain.contains(": heading"), "{}", plain);
    let bare = show(&dir, &[]);
    assert!(
        !bare.contains("neighbour") && !bare.contains(": heading"),
        "{}",
        bare
    );
    // The one carve-out (per "What does show print of the word a reader gave
    // on a question?", 4e2c1edd A): a reader's word line, inconsistent, same
    // or closes with its letter.
    for l in plain
        .lines()
        .filter(|l| l.trim_start().starts_with('[') && l.starts_with(' '))
    {
        assert!(
            l.starts_with("  [inconsistent] ")
                || l.starts_with("  [same] ")
                || l.starts_with("  [closes "),
            "{}",
            plain
        );
    }

    let neighbours = show(&dir, &[REL, "--neighbours"]);
    assert!(
        neighbours.contains(
            "  term 99999999-9999-9999-9999-999999999999 \"widget\" adrdom/terms.md (A fixture term for tests.): heading; on the depends line\n"
        ),
        "{}",
        neighbours
    );

    let whole = show(&dir, &[&one_id]);
    assert!(
        whole.contains(&format!(
            "stands on it:\n  {} \"{}\" {} (asked @",
            &three_id[..8],
            three,
            REL
        )),
        "{}",
        whole
    );
    assert!(!whole.contains(": heading"), "{}", whole);
    assert!(!whole.contains("replaced by"), "{}", whole);
}

// adr: f699dd2d-cb01-4d32-85de-7fd3ddec7165
//
// Show writes nothing, so it prints what it read, statuses, findings and
// moves: no count, no tier heading, no line on how to read the rest.
#[test]
fn show_prints_no_count_tier_or_hint_line() {
    let (dir, _path) = asked();
    let blob = write_origin(&dir, "docs/x.md", "one\n");
    write_blame_file(
        &dir,
        "adrdom/blame/x.md",
        "docs/x.md",
        &blob,
        "1-1\tdetail\n",
    );
    for args in [
        vec![],
        vec![REL],
        vec!["--all"],
        vec!["adrdom/terms.md"],
        vec!["adrdom/blame/x.md"],
    ] {
        let shown = show(&dir, &args);
        for line in shown.lines() {
            assert!(
                is_a_kind_show_prints(line),
                "show {:?} printed {:?}:\n{}",
                args,
                line,
                shown
            );
            assert!(
                !line.starts_with("tier ") && !line.starts_with("next"),
                "{:?}: {}",
                args,
                shown
            );
        }
        assert!(!shown.contains("adr show <topic file>"), "{}", shown);
        assert!(
            !shown.contains("detail 1") && !shown.contains("from: "),
            "{}",
            shown
        );
    }
}

// adr: f53ac3b9-efde-427c-8027-19988aa8fda7
//
// A removed topic file is `[removed]`; each question of its approved plan
// keeps the status of its own list.
#[test]
fn a_removed_topic_file_shows_each_question_with_its_own_status() {
    let (dir, path) = asked();
    let (one_id, two_id) = (id_of(&path, ONE), id_of(&path, TWO));
    let version = current_version(&dir, &two_id);
    std::fs::remove_file(&path).unwrap();
    let shown = show(&dir, &[REL]);
    assert!(
        shown.starts_with(&format!("[removed] {}\n", REL)),
        "{}",
        shown
    );
    assert!(
        shown.contains(&format!(
            "\n{} \"{}\" (Yes the widget holds.)\n",
            &one_id[..8],
            ONE
        )),
        "{}",
        shown
    );
    assert!(
        shown.contains(&format!(
            "\n{} \"{}\" (asked @{})\n",
            &two_id[..8],
            TWO,
            version
        )),
        "{}",
        shown
    );
    assert!(!shown.contains("(removed)"), "{}", shown);
}

// adr: 91c63162-ddba-43de-a5fd-f595b0170209
// adr: 414b7128-b4ca-4875-89ee-876ccc5753bb
//
// A removed topic file is listed as a live one is: the option picked in the
// entry of a current decision, read by the letter the ledger names even when
// the committed text predates the answer line; a superseded question left
// out of it and found by its full id, which prints what replaced it.
#[test]
fn a_removed_topic_file_prints_the_option_picked_and_superseded_by_its_full_id() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "widget");
    let (c, d) = (
        "Is the widget gate replaced?",
        "Is the widget gate the replacement?",
    );
    let path = write_record(&dir, REL, &format!("# Gate\n\n{}", q(c)));
    approve_record(&dir, REL);
    assert!(adr_answer(&dir, &id_of(&path, c), "A").status.success());
    let c_id = id_of(&path, c);
    let mut text = std::fs::read_to_string(&path).unwrap();
    text.push_str(&format!(
        "### {}\ndepends: widget\nsupersedes: {}\n{}\n",
        d, c_id, BODY
    ));
    std::fs::write(&path, text).unwrap();
    approve_record(&dir, REL);
    // Committed before the answer: the approved text git holds has no
    // answer line under the replacement, the ledger has its answer.
    commit_all(&dir, "the gate, replaced");
    let d_id = id_of(&path, d);
    assert!(adr_answer(&dir, &d_id, "A").status.success());
    std::fs::remove_file(&path).unwrap();

    let plain = show(&dir, &[REL]);
    assert!(
        plain.starts_with(&format!("[removed] {}\n", REL)),
        "{}",
        plain
    );
    assert!(
        plain.contains(&format!(
            "\n{} \"{}\" (Yes the widget holds.)\n",
            &d_id[..8],
            d
        )),
        "{}",
        plain
    );
    assert!(!plain.contains(&format!("\"{}\"", c)), "{}", plain);
    assert!(!plain.contains("replaced by"), "{}", plain);
    // The finding that keeps the file from its removal names the decision
    // by its entry, the option picked.
    let all = show(&dir, &[]);
    assert!(
        all.contains(&format!(
            "{} cannot be removed: {} \"{}\" {} (Yes the widget holds.) is a current decision",
            REL, d_id, d, REL
        )),
        "{}",
        all
    );
    let whole = show(&dir, &[&c_id]);
    assert!(
        whole.contains(&format!(
            "replaced by:\n  {} \"{}\" {} (Yes the widget holds.)\n",
            &d_id[..8],
            d,
            REL
        )),
        "{}",
        whole
    );
}

// adr: a99d89df-824d-46aa-8966-63301dfc429f
//
// Approved (by rows alone, so nothing was asked) and not yet committed, then
// a question struck: no committed text holds the approved plan, and the
// struck question still shows, by its identifier.
#[test]
fn a_question_struck_from_an_uncommitted_approval_still_shows() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "widget");
    let path = write_record(&dir, REL, &format!("# Gate\n\n{}{}", q(ONE), q(TWO)));
    approve_record(&dir, REL);
    // The state of a file approved before approve asked: no `asked` row.
    let ledger_path = dir.join("adrdom/state/ledger.tsv");
    let ledger = std::fs::read_to_string(&ledger_path).unwrap();
    let kept: String = ledger
        .lines()
        .filter(|l| !l.contains("\tasked\t"))
        .map(|l| format!("{}\n", l))
        .collect();
    std::fs::write(&ledger_path, kept).unwrap();
    let two = id_of(&path, TWO);
    let text = std::fs::read_to_string(&path).unwrap();
    let at = text.find(&format!("### {}\n", TWO)).unwrap();
    std::fs::write(&path, &text[..at]).unwrap();
    let shown = show(&dir, &[REL]);
    assert!(shown.contains(&format!("[removed] {}\n", two)), "{}", shown);
}

// adr: b0e865b4-9204-4c55-9f5b-dcb755b3a03b
//
// Lines that cannot reach standard output (a full device) leave the output
// incomplete: the command stops with 1, and its refusal names what failed
// and the command to run again ("Does a refusal name the command that
// clears it?").
#[cfg(target_os = "linux")]
#[test]
fn show_into_a_full_device_does_not_pass() {
    let (dir, _) = asked();
    let full = std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .unwrap();
    let out = scrubbed(std::process::Command::new(adr_bin()))
        .args(["show", "--all"])
        .current_dir(&dir)
        .env("ADR_FAKE_MODEL", "1")
        .stdin(std::process::Stdio::null())
        .stdout(full)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("standard output cannot be written"), "{}", err);
    assert!(err.contains("runs: adr show --all"), "{}", err);
}

// adr: a99d89df-824d-46aa-8966-63301dfc429f
//
// A question new since the latest approval is marked as a whole, its
// heading line too, at every stage: a heading alone, its lines written, its
// body written, and a heading added to an approved plan.
#[test]
fn a_question_new_since_approval_marks_its_heading_at_every_stage() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "widget");
    let path = write_record(&dir, REL, &format!("# Gate\n\n### {}\n", ONE));
    assert!(
        show(&dir, &[REL]).contains(&format!("\n+ \"{}\" (no body)\n", ONE)),
        "headings only: {}",
        show(&dir, &[REL])
    );
    std::fs::write(&path, format!("# Gate\n\n### {}\ndepends: widget\n", ONE)).unwrap();
    let shown = show(&dir, &[REL]);
    assert!(
        shown.contains(&format!("\n+ \"{}\" (no body)\n  + depends: widget\n", ONE)),
        "lines written: {}",
        shown
    );
    std::fs::write(&path, format!("# Gate\n\n{}", q(ONE))).unwrap();
    let shown = show(&dir, &[REL]);
    assert!(
        shown.contains(&format!(
            "\n+ \"{}\" (not asked)\n  + depends: widget\n",
            ONE
        )),
        "body written: {}",
        shown
    );

    approve_record(&dir, REL);
    commit_all(&dir, "the gate");
    let shown = show(&dir, &[REL]);
    assert!(
        !shown
            .lines()
            .any(|l| l.starts_with("+ ") || l.starts_with("- ")),
        "approved: {}",
        shown
    );
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, format!("{}\n### {}\ndepends: widget\n", text, TWO)).unwrap();
    let shown = show(&dir, &[REL]);
    assert!(
        shown.contains(&format!("\n+ \"{}\" (no body)\n  + depends: widget\n", TWO)),
        "plan change: {}",
        shown
    );
    assert!(
        shown
            .lines()
            .any(|l| l.contains(&format!(" \"{}\" (asked @", ONE)) && !l.starts_with("+ ")),
        "the approved question is not marked: {}",
        shown
    );
}

// adr: 297c6a8f-227d-4e31-9132-7cd6ff7ac3ad
//
// What stands on a term entry is computed from the records: the questions
// whose terms line or depends line names the term come in the whole form of
// the term, and the file form of the terms file has none of them.
#[test]
fn the_decisions_standing_on_a_term_come_in_the_whole_form_of_the_term() {
    let (dir, path) = asked();
    let (one_id, two_id) = (id_of(&path, ONE), id_of(&path, TWO));
    let plain = show(&dir, &["adrdom/terms.md"]);
    assert!(!plain.contains("stands on it:"), "{}", plain);
    let whole = show(&dir, &["widget"]);
    // ONE is answered, a current decision; TWO is asked, not yet one.
    assert_eq!(
        whole,
        format!(
            "99999999-9999-9999-9999-999999999999 \"widget\" adrdom/terms.md (A fixture term for tests.)\nstands on it:\n  {} \"{}\" {} (Yes the widget holds.)\n",
            &one_id[..8],
            ONE,
            REL
        )
    );
    assert!(!whole.contains(&two_id), "{}", whole);
}

// adr: 852f2fcc-e9d5-422c-aa2c-b962f926281d
//
// The reference lines of an answered question (picked, refused or
// superseded) stay out of show's listing of a file; the question asked for
// whole prints them; a question not answered keeps them.
#[test]
fn show_prints_no_reference_lines_of_an_answered_question_unless_asked_for_whole() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "widget");
    let (a, b, c, d, e) = (
        "Is the widget gate picked?",
        "Is the widget gate refused?",
        "Is the widget gate replaced?",
        "Is the widget gate the replacement?",
        "Is the widget gate waiting?",
    );
    let path = write_record(&dir, REL, &format!("# Gate\n\n{}{}{}", q(a), q(b), q(c)));
    approve_record(&dir, REL);
    assert!(adr_answer(&dir, &id_of(&path, a), "A").status.success());
    assert!(adr_answer(&dir, &id_of(&path, b), "refuse")
        .status
        .success());
    assert!(adr_answer(&dir, &id_of(&path, c), "A").status.success());
    let c_id = id_of(&path, c);
    let mut text = std::fs::read_to_string(&path).unwrap();
    text.push_str(&format!(
        "### {}\ndepends: widget\nsupersedes: {}\n{}\n",
        d, c_id, BODY
    ));
    text.push_str(&q(e));
    std::fs::write(&path, text).unwrap();
    approve_record(&dir, REL);
    // The approved plan is committed before the answer strikes the section of
    // the superseded question: its reference lines come from git.
    commit_all(&dir, "the replacement, asked");
    assert!(adr_answer(&dir, &id_of(&path, d), "A").status.success());

    let ids = [
        id_of(&path, a),
        id_of(&path, b),
        c_id.clone(),
        id_of(&path, d),
        id_of(&path, e),
    ];
    // The lines under the entry of `heading`, up to the next line that is
    // not indented.
    let under = |shown: &str, heading: &str| -> Vec<String> {
        shown
            .lines()
            .skip_while(|l| l.starts_with(' ') || !l.contains(&format!("\"{}\" ", heading)))
            .skip(1)
            .take_while(|l| l.starts_with(' '))
            .map(str::to_string)
            .collect()
    };
    let plain = show(&dir, &[REL]);
    for h in [a, b, d] {
        assert_eq!(under(&plain, h), Vec::<String>::new(), "{}: {}", h, plain);
    }
    assert!(
        plain.contains(&format!("{} \"{}\" (refused)\n", &ids[1][..8], b)),
        "{}",
        plain
    );
    assert!(!plain.contains("supersedes:"), "{}", plain);
    assert_eq!(
        under(&plain, e).first().map(String::as_str),
        Some("  depends: widget"),
        "{}",
        plain
    );

    // Whole, the reference lines of an answered question print.
    let term = "  99999999 \"widget\" adrdom/terms.md (A fixture term for tests.)\n";
    for id in [&ids[0], &ids[1], &ids[2], &ids[3]] {
        let whole = show(&dir, &[id]);
        assert!(
            whole.contains(&format!("stands on:\n{}", term)),
            "{}: {}",
            id,
            whole
        );
    }
    let whole = show(&dir, &[&ids[3]]);
    assert!(
        whole.contains(&format!(
            "supersedes:\n  {} \"{}\" {} (superseded)\n",
            &ids[2][..8],
            c,
            REL
        )),
        "{}",
        whole
    );
    let whole = show(&dir, &[&ids[2]]);
    assert!(
        whole.contains(&format!(
            "replaced by:\n  {} \"{}\" {} (Yes the widget holds.)\n",
            &ids[3][..8],
            d,
            REL
        )),
        "{}",
        whole
    );
}

// adr: 91c63162-ddba-43de-a5fd-f595b0170209
// adr: 414b7128-b4ca-4875-89ee-876ccc5753bb
//
// The listing of a topic file holds what the next move reads: the entry of
// an answered question names the option the owner picked; a superseded
// question, which no move reads, is left out of every listing and is found
// by its full id, which prints what replaced it.
#[test]
fn show_of_a_file_prints_the_option_picked_and_superseded_by_its_full_id() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "widget");
    let (c, d) = (
        "Is the widget gate replaced?",
        "Is the widget gate the replacement?",
    );
    let path = write_record(&dir, REL, &format!("# Gate\n\n{}", q(c)));
    approve_record(&dir, REL);
    assert!(adr_answer(&dir, &id_of(&path, c), "A").status.success());
    let c_id = id_of(&path, c);
    let mut text = std::fs::read_to_string(&path).unwrap();
    text.push_str(&format!(
        "### {}\ndepends: widget\nsupersedes: {}\n{}\n",
        d, c_id, BODY
    ));
    std::fs::write(&path, text).unwrap();
    approve_record(&dir, REL);
    // The approved plan is committed before the answer strikes the section of
    // the superseded question: its reference lines come from git.
    commit_all(&dir, "the replacement, asked");
    assert!(adr_answer(&dir, &id_of(&path, d), "A").status.success());

    let d_id = id_of(&path, d);
    let sentence = "Yes the widget holds.";
    let plain = show(&dir, &[REL]);
    assert!(
        plain.contains(&format!("{} \"{}\" ({})\n", &d_id[..8], d, sentence)),
        "{}",
        plain
    );
    assert!(!plain.contains(&format!("\"{}\"", c)), "{}", plain);
    assert!(!plain.contains("replaced by"), "{}", plain);
    assert!(!show(&dir, &[]).contains(&format!("\"{}\"", c)));
    assert!(!show(&dir, &["--all"]).contains(&format!("\"{}\"", c)));

    let superseded = show(&dir, &[&c_id]);
    assert!(
        superseded.starts_with(&format!("{} \"{}\" {} (superseded)\n", c_id, c, REL)),
        "{}",
        superseded
    );
    assert!(
        superseded.contains(&format!(
            "stands on:\n  99999999 \"widget\" adrdom/terms.md (A fixture term for tests.)\nreplaced by:\n  {} \"{}\" {} ({})\n",
            &d_id[..8],
            d,
            REL,
            sentence
        )),
        "{}",
        superseded
    );
    assert!(!superseded.contains("supersedes:"), "{}", superseded);
    let whole = show(&dir, &[&d_id]);
    assert!(
        whole.contains(&format!(
            "stands on:\n  99999999 \"widget\" adrdom/terms.md (A fixture term for tests.)\nsupersedes:\n  {} \"{}\" {} (superseded)\n",
            &c_id[..8],
            c,
            REL
        )),
        "{}",
        whole
    );
}

// adr: a065dced-a3b3-467c-b299-17bb70742046
// adr: 178a232e-b51c-4122-a1a9-9e9ed6970748
//
// An `unrelated:` line under a question not answered is a stray line: check
// names it, approve refuses it; `--unrelated` is no flag.
#[test]
fn an_unrelated_line_under_a_new_question_is_a_stray_line_and_the_flag_is_refused() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "widget");
    let (a, b) = ("Is the widget gate picked?", "Is the widget gate waiting?");
    let with_unrelated = format!("### {}\ndepends: widget\nunrelated: {}\n{}\n", a, b, BODY);
    let path = write_record(&dir, REL, &format!("# Gate\n\n{}{}", with_unrelated, q(b)));
    let checked = adr(&dir, &["check"], &[], "");
    let text = format!("{}{}", stdout(&checked), stderr(&checked));
    assert!(text.contains("stray line 5"), "{}", text);
    let refused = adr_owner(&dir, &["approve", path.to_str().unwrap()], "");
    assert!(!refused.status.success());
    assert!(
        stderr(&refused).contains("stray line 5"),
        "{}",
        stderr(&refused)
    );

    let refused = adr(
        &dir,
        &["show", path.to_str().unwrap(), "--unrelated"],
        &[],
        "",
    );
    assert!(!refused.status.success());
    assert!(
        stderr(&refused).contains("--unrelated"),
        "{}",
        stderr(&refused)
    );
}

// The terms file waits for approval and two topic files carry findings with
// agent moves: the terms file's move is the first move line.
// adr: 0b065754-5de8-45ee-8831-7e73629d830f
#[test]
fn show_prints_the_terms_move_before_the_topic_files_moves() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    std::fs::write(
        dir.join("adrdom/terms.md"),
        "# Terms\n\n## widget\ndefinition: A part of a gate.\naliases: widgets\n",
    )
    .unwrap();
    write_record(
        &dir,
        "adrdom/decisions/a.md",
        "# A\n\n### Is the widget red?\n\n### Is the widget blue?\n",
    );
    write_record(
        &dir,
        "adrdom/decisions/b.md",
        "# B\n\n### Is the widget glossy?\n",
    );
    let shown = show(&dir, &[]);
    let lines: Vec<&str> = shown.lines().collect();
    // The terms file's entry, then the findings of the topic files with
    // their moves, then the moves; the first of those is the terms approval.
    assert_eq!(
        lines[0], "\"widget\" adrdom/terms.md (A part of a gate.)",
        "{}",
        shown
    );
    let first_move = lines
        .iter()
        .position(|l| {
            l.starts_with("agent ") || l.starts_with("owner runs: ") || l.starts_with("not yet: ")
        })
        .expect(&shown);
    assert_eq!(
        lines[first_move], "owner runs: adr approve adrdom/terms.md widget",
        "{}",
        shown
    );
    assert!(
        lines[1..first_move]
            .iter()
            .all(|l| l.contains(" adrdom/decisions/") && l.contains("; agent ")),
        "{}",
        shown
    );
}

// The refusal of a file that cannot be read carries a move: it is printed
// with the findings of the files that can be read.
// adr: 0b065754-5de8-45ee-8831-7e73629d830f
#[test]
fn show_prints_the_refusal_of_an_unreadable_file_after_the_decisions() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    write_record(
        &dir,
        "adrdom/decisions/z.md",
        "# Z\n\n### Is the widget red?\n",
    );
    std::fs::write(
        dir.join("adrdom/decisions/a-bad.md"),
        [0x23u8, 0x20, 0xff, 0xfe, 0x0a],
    )
    .unwrap();
    std::fs::create_dir_all(dir.join("adrdom/blame")).unwrap();
    std::fs::write(
        dir.join("adrdom/blame/bad.md"),
        [0x23u8, 0x20, 0xff, 0xfe, 0x0a],
    )
    .unwrap();
    let shown = show(&dir, &[]);
    assert!(
        shown.lines().any(|l| l
            == "show: adrdom/decisions/a-bad.md: cannot be read as text (e.g. its encoding): it holds no text the tool can read; agent rewrites adrdom/decisions/a-bad.md"),
        "{}",
        shown
    );
    assert!(
        shown.lines().any(|l| l
            == "show: adrdom/blame/bad.md: cannot be read as text (e.g. its encoding); agent rewrites adrdom/blame/bad.md"),
        "{}",
        shown
    );
    assert!(
        shown.lines().any(|l| l
            .starts_with("\"Is the widget red?\" adrdom/decisions/z.md (no body); agent writes")),
        "{}",
        shown
    );
}
