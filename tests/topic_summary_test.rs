// The topic summary: the text at the top of a topic file that tells what its
// decisions say together. What stands there, what approve writes of it, and
// what each command prints of it and leaves out.

mod common;

use common::*;
use std::path::{Path, PathBuf};
use std::process::Output;

const REL: &str = "adrdom/decisions/gate.md";
const OTHER: &str = "adrdom/decisions/door.md";
const OPEN: &str = "Is the widget gate open?";
const WIDE: &str = "Is the widget gate wide?";
const TALL: &str = "Is the widget gate tall?";
const BINDS: &str = "binds: the option the owner picked; the rest explains it";
const EXPLAINS: &str = "topic summary: explains the decisions below, whose options bind";

/// A question whose option texts are its own, so a print of one is told from
/// a print of another.
fn q(heading: &str, lines: &str) -> String {
    format!(
        "### {}\ndepends: widget\n{}\nProblem: the widget creaks.\n\nStandard: plain words.\n\n- A) The gate of the widget moves.\n  Why: hinges turn.\n  Costs: oil.\n- B) The gate stays.\n  Why: nails hold.\n  Costs: a wall.\n\n",
        heading, lines
    )
}

fn read(dir: &Path, rel: &str) -> String {
    std::fs::read_to_string(dir.join(rel)).unwrap()
}

fn ledger(dir: &Path) -> String {
    read(dir, "adrdom/state/ledger.tsv")
}

fn id_of(dir: &Path, rel: &str, heading: &str) -> String {
    let text = read(dir, rel);
    let at = text.find(&format!("### {}\n", heading)).expect(&text);
    extract_ids(&text[at..])[0].clone()
}

/// The owner's command itself: the helpers of `common` write a fixture's
/// topic summary on the way, and here the summary is the point.
fn owner(dir: &Path, args: &[&str]) -> Output {
    adr(dir, args, &[("ADR_OWNER_BYPASS", "1")], "")
}

fn approve(dir: &Path, rel: &str) -> Output {
    plan_record(dir, rel);
    owner(dir, &["approve", dir.join(rel).to_str().unwrap()])
}

fn approve_ok(dir: &Path, rel: &str) -> String {
    let out = approve(dir, rel);
    assert!(out.status.success(), "{}", stderr(&out));
    stdout(&out)
}

fn answer(dir: &Path, rel: &str, heading: &str, letter: &str) {
    let id = id_of(dir, rel, heading);
    let out = owner(dir, &["answer", &id_at_version(dir, &id), letter]);
    assert!(out.status.success(), "{}", stderr(&out));
}

fn check(dir: &Path) -> (bool, String) {
    let out = adr(dir, &["check"], &[], "");
    (out.status.success(), stdout(&out))
}

fn show(dir: &Path, args: &[&str]) -> String {
    let mut all = vec!["show"];
    all.extend_from_slice(args);
    let out = adr(dir, &all, &[], "");
    assert!(out.status.success(), "{}", stderr(&out));
    stdout(&out)
}

/// The text above the first question of `rel` set to `summary`.
fn write_summary(dir: &Path, rel: &str, summary: &str) {
    let text = read(dir, rel);
    let title = text.lines().next().unwrap();
    let questions = &text[text.find("### ").unwrap()..];
    std::fs::write(
        dir.join(rel),
        format!("{}\n\n{}\n{}", title, summary, questions),
    )
    .unwrap();
}

/// `OPEN` and `WIDE` in `REL`, approved and both answered A, with no topic
/// summary.
fn decided() -> (TestRepo, PathBuf) {
    let dir = widget_repo();
    let path = write_record(
        &dir,
        REL,
        &format!("# Gate\n\n{}{}", q(OPEN, ""), q(WIDE, "")),
    );
    approve_ok(&dir, REL);
    answer(&dir, REL, OPEN, "A");
    answer(&dir, REL, WIDE, "A");
    (dir, path)
}

fn two_sentences() -> String {
    format!(
        "The gate moves.\ndecisions: {}\n\nIt moves wide.\ndecisions: {}, {}\n",
        OPEN, WIDE, OPEN
    )
}

/// `decided` with a topic summary of two sentences approved.
fn told() -> (TestRepo, PathBuf) {
    let (dir, path) = decided();
    write_summary(&dir, REL, &two_sentences());
    approve_ok(&dir, REL);
    (dir, path)
}

/// `TALL` in another file takes the place of `WIDE`; `WIDE` leaves force.
fn wide_leaves_force(dir: &Path) {
    let wide = id_of(dir, REL, WIDE);
    write_record(
        dir,
        REL,
        &format!(
            "{}{}",
            read(dir, REL),
            q(TALL, &format!("supersedes: {}\n", wide))
        ),
    );
    approve_ok(dir, REL);
    answer(dir, REL, TALL, "B");
}

// adr: 58483c6b-d339-4a6f-91ad-b76beedeff93
// adr: c882254e-3213-4e51-bbdd-dda88ff7f82c
// adr: 912f4f3b-1213-435a-af0d-7617017fcff4
//
// The life of a summary. A file with no decision has none, and its approval
// writes no event for one. While a question waits for its answer nothing asks
// for it; the last answer does, on an approved file as a failure. The draft
// turns it into a file that awaits approval, which check passes; the
// approval turns the headings into identifiers and writes one event.
#[test]
fn a_topic_summary_is_asked_for_after_the_last_answer_and_approved_on_its_own() {
    let dir = widget_repo();
    write_record(
        &dir,
        REL,
        &format!("# Gate\n\n{}{}", q(OPEN, ""), q(WIDE, "")),
    );
    let printed = approve_ok(&dir, REL);
    assert!(!printed.contains("topic summary"), "{}", printed);
    assert!(!ledger(&dir).contains("\tcontext\t"));
    assert!(show(&dir, &[REL]).starts_with("[approved] "));

    answer(&dir, REL, OPEN, "A");
    let (ok, report) = check(&dir);
    assert!(ok, "{}", report);
    assert!(!report.contains("topic summary"), "{}", report);

    answer(&dir, REL, WIDE, "A");
    let missing = format!(
        "{}: no topic summary; agent writes the topic summary, what its decisions say together, one sentence a line and under each `decisions: <heading>, <heading>`",
        REL
    );
    let (ok, report) = check(&dir);
    assert!(!ok, "{}", report);
    assert!(report.lines().any(|l| l == missing), "{}", report);
    assert!(show(&dir, &[REL]).lines().any(|l| l == missing));

    write_summary(&dir, REL, &two_sentences());
    let (ok, report) = check(&dir);
    assert!(ok, "{}", report);
    let printed = approve_ok(&dir, REL);
    assert_eq!(printed, format!("approved: topic summary of {}\n", REL));
    let (open, wide) = (id_of(&dir, REL, OPEN), id_of(&dir, REL, WIDE));
    let text = read(&dir, REL);
    assert!(
        text.starts_with(&format!(
            "# Gate\n\nThe gate moves.\ndecisions: {open}\n\nIt moves wide.\ndecisions: {wide}, {open}\n\n### "
        )),
        "{}",
        text
    );
    assert_eq!(ledger(&dir).matches("\tcontext\t").count(), 1);
    let (ok, report) = check(&dir);
    assert!(ok, "{}", report);
    assert!(!report.contains("topic summary"), "{}", report);
}

// adr: 58483c6b-d339-4a6f-91ad-b76beedeff93
// adr: 11e89c94-826e-4820-883b-b49f1d0bccc2
//
// The lines of a scope, as files held them before, are no topic summary: with
// a decision the finding asks for one, with none it asks for their removal.
#[test]
fn text_that_names_no_decision_is_no_topic_summary() {
    let (dir, _) = decided();
    write_summary(&dir, REL, "What the gate of the widget does.\n");
    let line = format!(
        "{}:3: the text above the first question names no decision; agent rewrites the topic summary, what its decisions say together, one sentence a line and under each `decisions: <heading>, <heading>`",
        REL
    );
    let out = approve(&dir, REL);
    assert!(!out.status.success());
    assert_eq!(stderr(&out).trim_end(), line);

    write_record(
        &dir,
        OTHER,
        &format!("# Door\n\nWhat the door does.\n\n{}", q(TALL, "")),
    );
    let out = approve(&dir, OTHER);
    assert!(!out.status.success());
    assert_eq!(
        stderr(&out).trim_end(),
        format!(
            "{}:3: text above the first question of a file with no decision; agent removes the text",
            OTHER
        )
    );
}

// adr: 11e89c94-826e-4820-883b-b49f1d0bccc2
//
// Every sentence names a decision of its file. Each way to miss that is one
// finding that says where, and approve refuses on each.
#[test]
fn every_sentence_of_a_topic_summary_names_a_decision_of_its_file() {
    let (dir, _) = decided();
    write_record(&dir, OTHER, &format!("# Door\n\n{}", q(TALL, "")));
    approve_ok(&dir, OTHER);
    answer(&dir, OTHER, TALL, "A");
    write_summary(&dir, OTHER, &format!("It stands.\ndecisions: {}\n", TALL));
    approve_ok(&dir, OTHER);
    let tall = id_of(&dir, OTHER, TALL);
    let good = format!("The gate moves.\ndecisions: {}\n", OPEN);
    let from = "agent rewrites the sentence to say what decisions of this file say, with their names under it: `decisions: <heading>, <heading>`";
    for (added, line, found) in [
        (
            "It is red.\n".to_string(),
            6,
            format!("a sentence of the topic summary names no decision; {from}"),
        ),
        (
            "It is red.\ndecisions:\n".to_string(),
            7,
            format!("the decisions line names nothing; {from}"),
        ),
        (
            "It is red.\ndecisions: Is the widget gate red?\n".to_string(),
            7,
            format!("\"Is the widget gate red?\" is no current decision of this file; {from}"),
        ),
        (
            // A decision of another file, by its heading and by its identifier.
            format!("It is tall.\ndecisions: {}\n", TALL),
            7,
            format!("\"{TALL}\" is no current decision of this file; {from}"),
        ),
        (
            format!("It is tall.\ndecisions: {}\n", tall),
            7,
            format!(
                "{tall} \"{TALL}\" {OTHER} (The gate of the widget moves.) is no current decision of this file; {from}"
            ),
        ),
        (
            format!("It is wide. It is open.\ndecisions: {}\n", WIDE),
            6,
            "a line of the topic summary holds 2 sentences, the most is 1; agent rewrites the line"
                .to_string(),
        ),
        (
            format!("decisions: {}\n", WIDE),
            6,
            "a decisions line stands under no sentence of its own; agent removes the line"
                .to_string(),
        ),
    ] {
        write_summary(&dir, REL, &format!("{}\n{}", good, added));
        let out = approve(&dir, REL);
        assert!(!out.status.success(), "approved: {}", added);
        assert_eq!(
            stderr(&out).trim_end(),
            format!("{}:{}: {}", REL, line, found),
            "{}",
            added
        );
        // The file awaits approval, so check names it and passes.
        let (ok, _) = check(&dir);
        assert!(ok, "{}", added);
    }
}

// adr: dbed7677-d319-4b6a-926f-7a3b9dd4033e
// adr: 45dde93e-9b20-4c87-a111-f41ece03a44a
//
// Two hundred words, the names of the decisions not among them.
#[test]
fn a_topic_summary_holds_two_hundred_words() {
    let (dir, _) = decided();
    let of = |words: usize| {
        let sentence = format!("The {}gate.", "gate ".repeat(words / 2 - 2));
        format!("{sentence}\ndecisions: {OPEN}\n\n{sentence}\ndecisions: {WIDE}\n")
    };
    write_summary(&dir, REL, &of(202));
    let out = approve(&dir, REL);
    assert!(!out.status.success());
    assert_eq!(
        stderr(&out).trim_end(),
        format!(
            "{}: the topic summary has 202 words, the most is 200; agent rewrites the topic summary",
            REL
        )
    );
    write_summary(&dir, REL, &of(200));
    approve_ok(&dir, REL);
}

// adr: 8563f049-e30f-4d26-b606-f897eca64041
// adr: 323021f1-3545-48a0-b20d-0bdf90048cb6
//
// A topic file asked for: the line on what binds, the sentences under it, then
// the questions. The names under a sentence are left out, the questions after
// it are those decisions; under `--tree` too.
#[test]
fn show_prints_the_sentences_of_a_topic_file_then_its_questions() {
    let (dir, _) = told();
    for args in [vec![REL], vec!["gate"], vec![REL, "--tree"]] {
        let shown = show(&dir, &args);
        assert!(
            shown.starts_with(&format!(
                "[approved] Gate ({REL})\n{EXPLAINS}\n  The gate moves.\n  It moves wide.\n"
            )),
            "{:?}: {}",
            args,
            shown
        );
        assert!(!shown.contains("decisions:"), "{}", shown);
        assert_eq!(shown.matches(EXPLAINS).count(), 1, "{}", shown);
        assert!(!shown.contains(BINDS), "{}", shown);
        assert!(shown.contains(&format!("\"{}\"", WIDE)), "{}", shown);
    }
}

// adr: 323021f1-3545-48a0-b20d-0bdf90048cb6
// adr: 28b5837d-46ae-459e-ba4c-12265ef07ac1
//
// A decision asked for whole prints what binds once, however many are asked
// for, marks the option alone, and prints nothing of the topic summary.
#[test]
fn a_decision_asked_for_whole_says_what_binds_and_prints_no_summary() {
    let (dir, _) = told();
    let (open, wide) = (id_of(&dir, REL, OPEN), id_of(&dir, REL, WIDE));
    let shown = show(&dir, &[&open, &wide]);
    let lines: Vec<&str> = shown.lines().collect();
    assert_eq!(lines[1], BINDS, "{}", shown);
    assert_eq!(shown.matches(BINDS).count(), 1, "{}", shown);
    assert_eq!(
        lines.iter().filter(|l| l.starts_with("  * ")).count(),
        2,
        "one option of each is marked: {}",
        shown
    );
    assert!(
        lines.contains(&"  * - A) The gate of the widget moves."),
        "{}",
        shown
    );
    assert!(lines.contains(&"      Why: hinges turn."), "{}", shown);
    assert!(lines.contains(&"      Costs: oil."), "{}", shown);
    assert!(!shown.contains("It moves wide."), "{}", shown);
}

// adr: 323021f1-3545-48a0-b20d-0bdf90048cb6
//
// Nothing binds in an open question, nor any more in a superseded one.
#[test]
fn no_print_says_what_binds_where_nothing_does() {
    let (dir, _) = told();
    let wide = id_of(&dir, REL, WIDE);
    write_record(&dir, OTHER, &format!("# Door\n\n{}", q(TALL, "")));
    approve_ok(&dir, OTHER);
    let shown = show(&dir, &[&id_of(&dir, OTHER, TALL)]);
    assert!(!shown.contains(BINDS), "{}", shown);
    let shown = show(&dir, &[OTHER]);
    assert!(
        !shown.contains(BINDS) && !shown.contains(EXPLAINS),
        "{}",
        shown
    );
    commit(&dir, "the gate and the door");
    std::fs::remove_file(dir.join(OTHER)).unwrap();
    wide_leaves_force(&dir);
    let shown = show(&dir, &[&wide]);
    assert!(shown.contains("(superseded)"), "{}", shown);
    assert!(!shown.contains(BINDS), "{}", shown);
}

// adr: 323021f1-3545-48a0-b20d-0bdf90048cb6
//
// Words that a body alone holds print its line, and what binds once above the
// matches; words a heading holds print no body and say nothing.
#[test]
fn a_word_search_says_what_binds_only_with_a_line_of_a_body() {
    let (dir, _) = told();
    let shown = show(&dir, &["hinges"]);
    assert!(shown.starts_with(&format!("{BINDS}\n")), "{}", shown);
    assert_eq!(shown.matches(BINDS).count(), 1, "{}", shown);
    assert_eq!(shown.matches("  Why: hinges turn.").count(), 2, "{}", shown);
    let shown = show(&dir, &["wide"]);
    assert!(shown.contains(WIDE), "{}", shown);
    assert!(!shown.contains(BINDS), "{}", shown);
    // The summary is no question: its words find nothing of it.
    assert!(!shown.contains("It moves wide."), "{}", shown);
}

// adr: 8563f049-e30f-4d26-b606-f897eca64041
//
// `adr show` with no argument prints a summary only while it waits for the
// owner, each sentence with the decisions it came from by their headings.
#[test]
fn a_bare_show_prints_a_topic_summary_only_while_it_awaits_approval() {
    let (dir, _) = told();
    commit(&dir, "the gate");
    let shown = show(&dir, &["--all"]);
    assert!(!shown.contains("The gate moves."), "{}", shown);
    assert!(!shown.contains(EXPLAINS), "{}", shown);

    let text = read(&dir, REL).replacen("It moves wide.", "It is wide.", 1);
    std::fs::write(dir.join(REL), text).unwrap();
    let shown = show(&dir, &["--all"]);
    assert!(
        shown.contains(&format!(
            "[changed] topic summary\n{EXPLAINS}\n    The gate moves.\n    decisions: {OPEN}\n    \n  - It moves wide.\n  + It is wide.\n    decisions: {WIDE}, {OPEN}\n"
        )),
        "{}",
        shown
    );
    assert!(
        shown.contains(&format!("owner runs: adr approve {}", REL)),
        "{}",
        shown
    );
}

// adr: 11e89c94-826e-4820-883b-b49f1d0bccc2
// adr: 0ccc4bce-6254-46cf-9880-1a61973bccf0
//
// A decision a sentence names leaves force: no command stops on it. Check
// counts it in one line, show prints the sentence, what took the decision's
// place and the agent's move, once; the owner approves the new sentence.
#[test]
fn a_sentence_whose_decision_left_force_is_counted_and_stops_nothing() {
    let (dir, _) = told();
    commit(&dir, "the gate");
    let wide = id_of(&dir, REL, WIDE);
    wide_leaves_force(&dir);
    let tall = id_of(&dir, REL, TALL);

    let (ok, report) = check(&dir);
    assert!(ok, "{}", report);
    assert!(
        report.lines().any(|l| l
            == "1 sentence of a topic summary naming a decision that left force; adr show --all"),
        "{}",
        report
    );
    assert!(!report.contains(&wide), "{}", report);
    commit(&dir, "the gate is tall");

    let line = format!(
        "{REL}:6: \"It moves wide.\" stands on {wide} \"{WIDE}\" {REL} (superseded), out of force; agent rewrites the sentence to say what {tall} \"{TALL}\" {REL} (The gate stays.) says, and the decisions line under it"
    );
    for args in [vec![REL], vec!["--all"]] {
        let shown = show(&dir, &args);
        assert_eq!(
            shown.lines().filter(|l| *l == line).count(),
            1,
            "{:?}: {}",
            args,
            shown
        );
    }
    // Another change of the file is approved with the sentence as it is.
    let text = read(&dir, REL).replacen("The gate moves.", "The gate does move.", 1);
    std::fs::write(dir.join(REL), text).unwrap();
    approve_ok(&dir, REL);

    let text = read(&dir, REL)
        .replacen("It moves wide.", "It stays tall.", 1)
        .replacen(
            &format!("decisions: {}", wide),
            &format!("decisions: {}", TALL),
            1,
        );
    std::fs::write(dir.join(REL), text).unwrap();
    assert_eq!(
        approve_ok(&dir, REL),
        format!("approved: topic summary of {}\n", REL)
    );
    let (ok, report) = check(&dir);
    assert!(ok, "{}", report);
    assert!(!report.contains("topic summary"), "{}", report);
}

// adr: 58483c6b-d339-4a6f-91ad-b76beedeff93
// adr: 11e89c94-826e-4820-883b-b49f1d0bccc2
//
// The last decision of a file left force for one of another file: nothing is
// left for a summary to tell, so the move takes the text out, and the file
// without it passes.
#[test]
fn the_topic_summary_of_a_file_left_with_no_decision_is_removed() {
    let dir = widget_repo();
    write_record(&dir, REL, &format!("# Gate\n\n{}", q(OPEN, "")));
    approve_ok(&dir, REL);
    answer(&dir, REL, OPEN, "A");
    write_summary(
        &dir,
        REL,
        &format!("The gate moves.\ndecisions: {}\n", OPEN),
    );
    approve_ok(&dir, REL);
    commit(&dir, "the gate");
    let open = id_of(&dir, REL, OPEN);
    write_record(
        &dir,
        OTHER,
        &format!("# Door\n\n{}", q(TALL, &format!("supersedes: {}\n", open))),
    );
    approve_ok(&dir, OTHER);
    answer(&dir, OTHER, TALL, "B");

    let shown = show(&dir, &[REL]);
    let line = shown
        .lines()
        .find(|l| l.contains("out of force"))
        .expect(&shown);
    assert!(line.ends_with("; agent removes the text"), "{}", shown);
    std::fs::write(dir.join(REL), "# Gate\n").unwrap();
    assert!(!show(&dir, &[REL]).contains("out of force"));
    approve_ok(&dir, REL);
    let (_, report) = check(&dir);
    assert!(
        !report.contains("sentence of a topic summary"),
        "{}",
        report
    );
    assert!(!report.contains(REL), "{}", report);
}
