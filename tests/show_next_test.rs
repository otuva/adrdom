// What `adr show` prints under a topic file as "next": one line per move,
// each naming who makes it. One plan is walked from its first draft to the
// last test tie, and at every step the lines are read. The agent reads its
// next move there and never works it out from the tiers.
//
// Decision f8d92841-aef7-4cd7-bd94-0e07c03e4cb6: "Does the agent build on a
// decision before its tier is fully answered?" Answer: "No: a tier is built
// once every question in it is answered, and nothing in a tier is built
// while a sibling is open."
// Decision fa90692a-150e-4a89-91e2-1d575cb59d0f: "Does a depends entry
// carry the answers it holds under?"
// Decision 11be073c-ce91-44d8-833a-ef0b5e0b1672: "Does an answer carry the
// version of the question the owner read?"

mod common;

use common::*;
use std::path::{Path, PathBuf};

const REL: &str = "adrdom/decisions/gate.md";
const ONE: &str = "Is the widget gate open?";
const TWO: &str = "Is the widget gate close?";
const THREE: &str = "Is the widget gate lock once it closes?";

const BODY: &str = "\nProblem: the widget breaks.\n\nStandard: plain words.\n\n\
- A) Yes the widget holds.\n  Why: reasons.\n  Costs: costs.\n\
- B) No the widget does not hold.\n  Why: other reasons.\n  Costs: other costs.\n";

/// A heading, its depends line and a full body, as written before approval.
fn q(heading: &str, depends: &str) -> String {
    format!("### {}\ndepends: {}\n{}\n", heading, depends, BODY)
}

fn commit_all(dir: &Path, message: &str) {
    run_git(dir, &["add", "-A"]);
    let out = run_git(dir, &["commit", "-q", "-m", message]);
    assert!(out.status.success(), "commit failed: {}", stderr(&out));
}

fn setup() -> (common::TestRepo, PathBuf) {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "widget");
    let plan = format!(
        "# Gate\n\n{}{}{}",
        q(ONE, "widget"),
        q(TWO, "widget"),
        q(THREE, &format!("{}=A", TWO))
    );
    let path = write_record(&dir, REL, &plan);
    (dir, path)
}

/// The moves and findings `show` prints for the one topic file: every line
/// that is not an entry, the file's topic line, a status line or a line
/// under one of them.
fn next(dir: &Path) -> Vec<String> {
    let out = adr(dir, &["show"], &[], "");
    assert!(out.status.success(), "{}", stderr(&out));
    moves_in(&stdout(&out))
}

/// Whether `line` is an entry: `<id> "<name>" <file> (<tail>)`, the id its
/// first 8 characters and left out for a question without one, the file left
/// out in the listing of its own file. A finding starts with an entry and goes
/// on after a semicolon.
fn is_entry(line: &str) -> bool {
    let starts = line.starts_with('"')
        || line
            .split_once(' ')
            .is_some_and(|(id, rest)| id.len() == 8 && rest.starts_with('"'));
    starts && !line.contains("; ")
}

fn moves_in(shown: &str) -> Vec<String> {
    shown
        .lines()
        .filter(|l| {
            !l.starts_with(' ')
                && !l.starts_with("# ")
                && !l.starts_with(['[', '+', '-'])
                && !is_entry(l)
        })
        .map(str::to_string)
        .collect()
}

/// The entry of the asked question `id`, as a move names it.
fn asked_e(dir: &Path, id: &str, heading: &str) -> String {
    format!(
        "{} \"{}\" {} (asked @{})",
        id,
        heading,
        REL,
        current_version(dir, id)
    )
}

/// The entry of the question `id` answered A.
fn picked_e(id: &str, heading: &str) -> String {
    format!("{} \"{}\" {} (Yes the widget holds.)", id, heading, REL)
}

/// The entry of the question `id` refused.
fn refused_e(id: &str, heading: &str) -> String {
    format!("{} \"{}\" {} (refused)", id, heading, REL)
}

fn id_of(path: &Path, heading: &str) -> String {
    let text = std::fs::read_to_string(path).unwrap();
    let at = text.find(&format!("### {}\n", heading)).unwrap();
    extract_ids(&text[at..])[0].clone()
}

/// The owner's approve as the move of a file with a question to ask.
fn approve_move() -> String {
    format!("owner runs: adr approve {}", REL)
}

fn plan_for() -> String {
    format!("agent runs: adr plan {}", REL)
}

/// Asserts `lines` are the findings of one planning step: one or more per
/// heading of `headings`, each a finding about its heading, named by its
/// entry, that ends with the move `mv` names for it.
fn assert_each_names(lines: &[String], headings: &[&str], mv: impl Fn(&str) -> String) {
    assert!(!lines.is_empty(), "no finding");
    for l in lines {
        assert!(l.starts_with('"'), "{}", l);
        assert!(
            headings
                .iter()
                .any(|h| l.ends_with(&format!("; {}", mv(h)))),
            "{}",
            l
        );
    }
    for h in headings {
        assert!(
            lines
                .iter()
                .any(|l| l.starts_with(&format!("\"{}\" {} (", h, REL))),
            "no finding for {}: {:?}",
            h,
            lines
        );
    }
}

fn answer_for(dir: &Path, id: &str, heading: &str) -> String {
    format!(
        "owner runs: adr answer {} <letter>  # \"{}\" {}",
        id_at_version(dir, id),
        heading,
        REL
    )
}

fn build_of(heading: &str, id: &str) -> String {
    format!("agent builds {}", picked_e(id, heading))
}

/// The line for an asked question `answer` would refuse: it names, by their
/// entries, what the question waits on.
fn waits(waiter: String, on: &[String]) -> String {
    format!("not yet: {} waits for {}", waiter, on.join(", "))
}

/// THREE waits for TWO alone.
fn three_waits(dir: &Path, three: &str, two: &str) -> String {
    waits(asked_e(dir, three, THREE), &[asked_e(dir, two, TWO)])
}

// adr: f8d92841-aef7-4cd7-bd94-0e07c03e4cb6
// adr: 11be073c-ce91-44d8-833a-ef0b5e0b1672
#[test]
fn show_names_the_next_move_at_every_step() {
    let (dir, path) = setup();
    let p = path.to_str().unwrap();

    // A plan that waits for its approval follows the planning steps: the
    // agent plans it, and only then does the owner approve.
    // Each step's findings carry the step's move (per "Does a command
    // compute a move of its own?", aac5c313 A): one per question.
    assert_each_names(&next(&dir), &[ONE, TWO, THREE], |_| plan_for());
    assert!(adr(&dir, &["plan", p], &[], "").status.success());
    assert_eq!(next(&dir), vec![format!("owner runs: adr approve {}", REL)]);

    // The approve asks every question in one run, whatever its tier.
    let ledger_path = dir.join("adrdom/state/ledger.tsv");
    approve_record(&dir, REL);
    assert_eq!(asked_row_count(&dir), 3);
    let (one, two, three) = (id_of(&path, ONE), id_of(&path, TWO), id_of(&path, THREE));
    // `answer` takes THREE only once TWO has a decision: it stands on it.
    let waiting = vec![
        answer_for(&dir, &one, ONE),
        answer_for(&dir, &two, TWO),
        three_waits(&dir, &three, &two),
    ];
    assert_eq!(next(&dir), waiting);

    // An approve with nothing to ask writes nothing and prints nothing (per
    // "What does a command that writes print?", 069a6b4a A): the moves are
    // show's.
    let ledger = std::fs::read_to_string(&ledger_path).unwrap();
    let file = std::fs::read_to_string(&path).unwrap();
    let again = adr_owner(&dir, &["approve", p], "");
    assert!(again.status.success());
    assert_eq!(stdout(&again), "", "{}", stdout(&again));
    assert_eq!(std::fs::read_to_string(&ledger_path).unwrap(), ledger);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), file);

    // A body edited after it was asked: its line in the listing names it
    // changed since asked and carries no version for the owner to use; the
    // move is the owner's approve, which asks it again.
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::write(
        &path,
        text.replacen("the widget breaks.", "the widget breaks in use.", 1),
    )
    .unwrap();
    let shown = stdout(&adr(&dir, &["show", p], &[], ""));
    assert!(
        shown.contains(&format!(
            "\n{} \"{}\" (changed since asked)\n",
            &one[..8],
            ONE
        )),
        "{}",
        shown
    );
    assert_eq!(
        next(&dir),
        vec![
            approve_move(),
            answer_for(&dir, &two, TWO),
            three_waits(&dir, &three, &two)
        ]
    );
    approve_record(&dir, REL);
    assert_eq!(asked_row_count(&dir), 4);
    assert_eq!(
        next(&dir),
        vec![
            answer_for(&dir, &one, ONE),
            answer_for(&dir, &two, TWO),
            three_waits(&dir, &three, &two)
        ]
    );

    // One of two answered: it is not built while the other is open.
    assert!(adr_answer(&dir, &one, "A").status.success());
    assert_eq!(
        next(&dir),
        vec![
            answer_for(&dir, &two, TWO),
            format!(
                "not yet: {} is built once {} is answered",
                picked_e(&one, ONE),
                asked_e(&dir, &two, TWO)
            ),
            three_waits(&dir, &three, &two),
        ]
    );

    // Both answered: they are built first, and the owner's answer to THREE
    // is named, since what it stands on has its decision.
    assert!(adr_answer(&dir, &two, "A").status.success());
    assert_eq!(
        next(&dir),
        vec![
            build_of(ONE, &one),
            build_of(TWO, &two),
            answer_for(&dir, &three, THREE)
        ]
    );

    write_test_comment(&dir, &one);
    write_test_comment(&dir, &two);
    assert_eq!(next(&dir), vec![answer_for(&dir, &three, THREE)]);

    assert!(adr_answer(&dir, &three, "refuse").status.success());
    assert_eq!(next(&dir), vec!["agent rewrites the plan".to_string()]);
}

// adr: da80931c-68cf-4c51-acce-060307bbd973
// adr: 506b3c6d-3d0a-4a02-98de-3b8a573d2fe9
//
// `next` and `answer` read one rule: an owner line is printed only for a
// question `answer` takes now. THREE stands on TWO and sits a tier above
// ONE. While TWO has no decision, THREE is under `not yet` and `answer`
// refuses it. With ONE refused, THREE waits on it too, though it does not
// stand on ONE; TWO stays answerable (same tier as the refused one).
#[test]
fn next_names_an_owner_answer_only_where_answer_takes_the_question() {
    let (dir, path) = setup();
    approve_record(&dir, REL);
    let (one, two, three) = (id_of(&path, ONE), id_of(&path, TWO), id_of(&path, THREE));
    assert_eq!(
        next(&dir),
        vec![
            answer_for(&dir, &one, ONE),
            answer_for(&dir, &two, TWO),
            three_waits(&dir, &three, &two)
        ]
    );
    assert!(!adr_answer(&dir, &three, "A").status.success());

    // ONE refused: THREE waits on ONE as well; TWO is still taken.
    assert!(adr_answer(&dir, &one, "refuse").status.success());
    let lines = next(&dir);
    assert!(lines.contains(&answer_for(&dir, &two, TWO)), "{:?}", lines);
    assert!(
        lines.contains(&waits(
            asked_e(&dir, &three, THREE),
            &[asked_e(&dir, &two, TWO), refused_e(&one, ONE)]
        )),
        "{:?}",
        lines
    );
    assert!(
        !lines
            .iter()
            .any(|l| l.contains(&format!("adr answer {}@", three))),
        "{:?}",
        lines
    );

    // TWO answered: THREE still waits, for the refused ONE alone.
    assert!(adr_answer(&dir, &two, "A").status.success());
    let lines = next(&dir);
    assert!(
        lines.contains(&waits(
            asked_e(&dir, &three, THREE),
            &[refused_e(&one, ONE)]
        )),
        "{:?}",
        lines
    );
    let refused = adr_answer(&dir, &three, "A");
    assert!(!refused.status.success());
    assert!(
        stderr(&refused).contains("is refused and holds the tiers above it"),
        "{}",
        stderr(&refused)
    );
}

// adr: f8d92841-aef7-4cd7-bd94-0e07c03e4cb6
//
// The question beside an answered one is refused: no answer is coming, and
// the line says what the answered one waits for.
#[test]
fn show_names_the_plan_change_an_answered_decision_waits_for() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "widget");
    const FOUR: &str = "Is the widget gate stay shut?";
    let plan = format!(
        "# Gate\n\n{}{}{}",
        q(ONE, "widget"),
        q(TWO, "widget"),
        q(FOUR, "widget")
    );
    let path = write_record(&dir, REL, &plan);
    approve_record(&dir, REL);
    assert!(adr_answer(&dir, &id_of(&path, ONE), "A").status.success());
    assert!(adr_answer(&dir, &id_of(&path, TWO), "refuse")
        .status
        .success());

    let refused = "agent rewrites the plan".to_string();
    let (one, two) = (id_of(&path, ONE), id_of(&path, TWO));
    let waits_for_plan = |entry: String| {
        format!(
            "not yet: {} is built once the plan changes, {} beside it is refused",
            entry,
            refused_e(&two, TWO)
        )
    };

    // One question beside it is refused and one still waits for its
    // answer: the answer is named, the refused one has its own line.
    let four = id_of(&path, FOUR);
    assert_eq!(
        next(&dir),
        vec![
            answer_for(&dir, &four, FOUR),
            refused.clone(),
            format!(
                "not yet: {} is built once {} is answered",
                picked_e(&one, ONE),
                asked_e(&dir, &four, FOUR)
            ),
        ]
    );

    assert!(adr_answer(&dir, &four, "A").status.success());
    assert_eq!(
        next(&dir),
        vec![
            refused,
            waits_for_plan(picked_e(&one, ONE)),
            waits_for_plan(picked_e(&four, FOUR))
        ]
    );
}

// adr: b0e865b4-9204-4c55-9f5b-dcb755b3a03b
//
// A heading added to an approved file, beside four answered questions. The
// refusal is the agent's next move: show prints it whole and names no
// owner command, and check prints it ahead of one line for the file.
#[test]
fn show_prints_the_refusal_of_a_plan_as_the_next_move() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "widget");
    let mut plan = String::from("# Gate\n");
    for n in ["one", "two", "three", "four"] {
        plan.push_str(&format!(
            "\n{}",
            q(&format!("Is the widget gate {} hold?", n), "widget")
        ));
    }
    let path = write_record(&dir, REL, &plan);
    approve_record(&dir, REL);
    for id in extract_ids(&std::fs::read_to_string(&path).unwrap()) {
        assert!(adr_answer(&dir, &id, "A").status.success());
        write_test_comment(&dir, &id);
    }

    let mut text = std::fs::read_to_string(&path).unwrap();
    text.push_str("\n### Is the widget gate five hold?\ndepends: widget\n");
    std::fs::write(&path, text).unwrap();

    let refusal = format!(
        "{}: 5 questions stand on terms alone, 4 approved, the most is 4: \"Is the widget gate five hold?\" {} (no body); \
agent writes the question",
        REL, REL
    );
    let five = "Is the widget gate five hold?";
    assert_eq!(
        next(&dir),
        vec![
            refusal.clone(),
            format!(
                "\"{}\" {} (no body) has no neighbours on record for its heading; {}",
                five,
                REL,
                plan_for()
            ),
        ]
    );

    let out = adr(&dir, &["check"], &[], "");
    // The edited file awaits approval again: check prints the refusal as a
    // note (912f4f3b-1213-435a-af0d-7617017fcff4), beside what else approve
    // refuses in it (fe14991d): the planning step the file is at, its new
    // heading not yet read, is one more note.
    assert!(out.status.success());
    let plan_lines: Vec<String> = stdout(&out)
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| l.to_string())
        .collect();
    assert_eq!(plan_lines.first(), Some(&refusal), "{:?}", plan_lines);
    assert!(
        plan_lines
            .iter()
            .any(|l| l.contains("has no neighbours on record for its heading")),
        "{:?}",
        plan_lines
    );
}

// adr: f4f667ad-8714-4e65-897b-c7002e423c28
//
// adr: 7c0b9fe3-6038-4a23-93fe-88a31c7eaf40
// adr: f19e7914-ad97-4f6b-87dd-9301e53cd068
//
// A superseded question stays in its topic file, and show of it by its full
// id names the question that took its place. The agent names the decision it
// replaces by its heading, under the heading of the plan; approve turns the
// heading into the identifier and show turns it back.
#[test]
fn show_names_what_replaced_a_superseded_question() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "widget");
    let path = write_record(&dir, REL, &format!("# Gate\n\n{}", q(ONE, "widget")));
    approve_record(&dir, REL);
    let p = path.to_str().unwrap();
    let one = id_of(&path, ONE);
    assert!(adr_answer(&dir, &one, "A").status.success());

    // The supersedes line is written with the plan, before approval.
    let mut text = std::fs::read_to_string(&path).unwrap();
    text.push_str(&format!(
        "\n### {}\ndepends: widget\nsupersedes: {}\n{}",
        TWO, ONE, BODY
    ));
    std::fs::write(&path, text).unwrap();
    approve_record(&dir, REL);
    let two = id_of(&path, TWO);
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(
        text.contains(&format!("\nsupersedes: {}\nid: {}\n", one, two)),
        "{}",
        text
    );
    // The approved plan is committed before the answer strikes the section of
    // the superseded question: its reference lines come from git.
    commit_all(&dir, "the replacement, asked");
    assert!(adr_answer(&dir, &two, "A").status.success());

    // What replaced a superseded question is computed from the records: it
    // comes in the form of the question asked for whole, by its full id.
    let shown = stdout(&adr(&dir, &["show", &one], &[], ""));
    assert!(
        shown.starts_with(&format!("{} \"{}\" {} (superseded)\n", one, ONE, REL)),
        "{}",
        shown
    );
    assert!(
        shown.contains(&format!(
            "replaced by:\n  {} \"{}\" {} (Yes the widget holds.)\n",
            &two[..8],
            TWO,
            REL
        )),
        "{}",
        shown
    );
    let shown = stdout(&adr(&dir, &["show", &two], &[], ""));
    assert!(
        shown.contains(&format!(
            "supersedes:\n  {} \"{}\" {} (superseded)\n",
            &one[..8],
            ONE,
            REL
        )),
        "{}",
        shown
    );

    // A heading that names no current decision: approve refuses it and
    // names the move.
    let mut text = std::fs::read_to_string(&path).unwrap();
    text.push_str(&format!(
        "\n### {}\ndepends: widget\nsupersedes: {}\n{}",
        THREE, ONE, BODY
    ));
    std::fs::write(&path, text).unwrap();
    let approved = adr_owner(&dir, &["approve", p], "");
    assert!(!approved.status.success());
    assert!(
        stderr(&approved).contains(&format!(
            "\"{}\" {} (not asked): supersedes \"{}\", which is not a current decision; agent rewrites the entry",
            THREE, REL, ONE
        )),
        "{}",
        stderr(&approved)
    );
}

// adr: f8d92841-aef7-4cd7-bd94-0e07c03e4cb6
//
// Every question answered and tied to a test: show prints no move at all.
#[test]
fn show_prints_no_next_when_nothing_is_left() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "widget");
    let path = write_record(&dir, REL, &format!("# Gate\n\n{}", q(ONE, "widget")));
    approve_record(&dir, REL);
    let one = id_of(&path, ONE);
    assert!(adr_answer(&dir, &one, "A").status.success());
    write_test_comment(&dir, &one);

    let out = adr(&dir, &["show"], &[], "");
    let moves: Vec<&str> = stdout(&out)
        .lines()
        .filter(|l| {
            l.starts_with("agent ") || l.starts_with("owner runs:") || l.starts_with("not yet")
        })
        .map(|_| "")
        .collect();
    assert!(moves.is_empty(), "no move is left: {}", stdout(&out));
}

//
// adr: 0b065754-5de8-45ee-8831-7e73629d830f
// adr: a99d89df-824d-46aa-8966-63301dfc429f
//
// With no argument show prints what has a move: the entry of the asked
// question with its body, and its move; the answered decision with no move
// is left out. With a topic file it prints the file form: every question as
// its entry, its lines and the body of an asked one; `--all` lifts the ten
// and changes nothing here.
#[test]
fn show_is_short_until_it_is_asked_for_the_whole() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "widget");
    let plan = format!(
        "# Gate\n\n{}{}",
        q(ONE, "widget"),
        q(THREE, &format!("{}=A", ONE))
    );
    let path = write_record(&dir, REL, &plan);
    approve_record(&dir, REL);
    let one = id_of(&path, ONE);
    let p = path.to_str().unwrap();
    // One run asks both questions, THREE (tier 2) as well.
    let three = id_of(&path, THREE);
    let version = current_version(&dir, &three);
    assert!(adr_answer(&dir, &one, "A").status.success());
    write_test_comment(&dir, &one);

    let body = "  Problem: the widget breaks.\n  Standard: plain words.\n  \
- A) Yes the widget holds.\n    Why: reasons.\n    Costs: costs.\n  \
- B) No the widget does not hold.\n    Why: other reasons.\n    Costs: other costs.\n";
    let short = stdout(&adr(&dir, &["show"], &[], ""));
    assert_eq!(
        short,
        format!(
            "{short_id} \"{three}\" {rel} (asked @{version})\n{body}owner runs: adr answer {id}@{version} <letter>  # \"{three}\" {rel}\n",
            rel = REL,
            three = THREE,
            id = three,
            short_id = &three[..8],
            version = version,
            body = body
        )
    );

    let whole = format!(
        "[approved] Gate ({rel})\n{one_id} \"{one}\" (Yes the widget holds.)\n\
{short_id} \"{three}\" (asked @{version})\n  depends: {one}=A\n{body}\
owner runs: adr answer {id}@{version} <letter>  # \"{three}\" {rel}\n",
        rel = REL,
        one_id = &one[..8],
        one = ONE,
        three = THREE,
        id = three,
        short_id = &three[..8],
        version = version,
        body = body
    );
    assert_eq!(stdout(&adr(&dir, &["show", p], &[], "")), whole);
    assert_eq!(stdout(&adr(&dir, &["show", "--all"], &[], "")), short);
}

// adr: cd83e277-ebf0-4458-a77a-c526ab4cfeca
// adr: 11be073c-ce91-44d8-833a-ef0b5e0b1672
// adr: b0e865b4-9204-4c55-9f5b-dcb755b3a03b
//
// `show` and `answer` read one rule: a question is answerable when its
// latest ledger row is `asked` and holds the hash of its text now. Asked
// and unedited, `next` names the owner's answer and the answer succeeds;
// asked and then edited, `next` names the owner's approve and `answer` on
// the version the owner read refuses.
#[test]
fn show_and_answer_agree_on_whether_the_asked_text_stands() {
    let (dir, path) = setup();
    approve_record(&dir, REL);
    let (one, two, three) = (id_of(&path, ONE), id_of(&path, TWO), id_of(&path, THREE));
    assert_eq!(
        next(&dir),
        vec![
            answer_for(&dir, &one, ONE),
            answer_for(&dir, &two, TWO),
            three_waits(&dir, &three, &two)
        ]
    );

    // Edited after it was asked: `next` hands the question back to the
    // owner's approve, and the version the owner read is refused.
    let old_version = current_version(&dir, &two);
    let text = std::fs::read_to_string(&path).unwrap();
    let at = text.find(&format!("### {}\n", TWO)).unwrap();
    let edited = format!(
        "{}{}",
        &text[..at],
        text[at..].replacen("the widget breaks.", "the widget breaks in use.", 1)
    );
    std::fs::write(&path, edited).unwrap();
    assert_eq!(
        next(&dir),
        vec![
            approve_move(),
            answer_for(&dir, &one, ONE),
            waits(
                asked_e(&dir, &three, THREE),
                &[format!("{} \"{}\" {} (changed since asked)", two, TWO, REL)]
            )
        ]
    );
    let refused = adr_owner(
        &dir,
        &["answer", &format!("{}@{}", two, old_version), "A"],
        "",
    );
    assert!(!refused.status.success());
    // The tool knows the owner's approve is the move: the refusal names it.
    assert_eq!(
        stderr(&refused).trim_end(),
        format!(
            "answer: {} \"{}\" {} (changed since asked) is changed since it was asked; {}",
            two,
            TWO,
            REL,
            approve_move()
        )
    );

    // The unedited question is still answerable.
    assert!(adr_answer(&dir, &one, "A").status.success());
}

// adr: b0e865b4-9204-4c55-9f5b-dcb755b3a03b
//
// `answer` on a question that has a body and was never asked: show prints
// no version for it, so the refusal names the owner's approve, not show. A
// question re-asked after an edit gets the owner's line whole, with the
// version the tool now holds.
#[test]
fn answer_on_a_question_never_asked_names_the_approve() {
    let (dir, path) = setup();
    // A file approved by hand-written rows (no approve ran, so nothing was
    // asked), its questions carrying the identifiers an approve would give.
    let one = "aaaaaaaa-0000-4000-8000-000000000001";
    let content = format!(
        "# Gate\n\n### {}\ndepends: widget\nid: {}\n{}\n",
        ONE, one, BODY
    );
    approve_via_ledger(&dir, REL, &content);
    assert_eq!(asked_row_count(&dir), 0);
    let out = adr_owner(&dir, &["answer", &format!("{}@12345678", one), "A"], "");
    assert!(!out.status.success());
    assert_eq!(
        stderr(&out).trim_end(),
        format!(
            "answer: {} \"{}\" {} (not asked); {}",
            one,
            ONE,
            REL,
            approve_move()
        )
    );
    assert_eq!(next(&dir), vec![approve_move()], "show names the same move");

    // The approve asks it; edited and asked again, the version read is old,
    // the tool holds the current one and prints the owner's command with it.
    approve_record(&dir, REL);
    assert_eq!(asked_row_count(&dir), 1);
    let one = id_of(&path, ONE);
    let old = current_version(&dir, &one);
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::write(
        &path,
        text.replacen("the widget breaks.", "the widget breaks in use.", 1),
    )
    .unwrap();
    approve_record(&dir, REL);
    let out = adr_owner(&dir, &["answer", &format!("{}@{}", one, old), "A"], "");
    assert_eq!(
        stderr(&out).trim_end(),
        format!(
            "answer: {} has moved since that version was read; show prints it as it is now; owner runs: adr show {}",
            asked_e(&dir, &one, ONE),
            REL
        )
    );
}

// adr: d6281523-7525-41ec-8cb5-ab10eb345d44
// adr: ca2ec4d5-78d5-4013-93b4-1b7d19b0d521
//
// An argument that is no file approve takes is words, and the terms file is
// one approve takes, so show prints it as a file.
#[test]
fn show_takes_a_path_approve_does_not_take_as_words() {
    let (dir, _path) = setup();
    approve_record(&dir, REL);
    std::fs::write(dir.join("README.md"), "# Readme\n").unwrap();
    let out = adr(&dir, &["show", "README.md"], &[], "");
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(
        stdout(&out).starts_with("no question holds "),
        "{}",
        stdout(&out)
    );
    let terms = adr(&dir, &["show", "adrdom/terms.md"], &[], "");
    assert!(terms.status.success(), "{}", stderr(&terms));
    assert!(
        stdout(&terms).starts_with("[approved] adrdom/terms.md\n"),
        "{}",
        stdout(&terms)
    );
}
