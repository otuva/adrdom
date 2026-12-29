mod common;

use common::*;

// adr: 947584e3-f15f-461a-b5d6-9bc6babf5936
// `unban` reads the phrase from standard input, removes its hash from the
// list, and writes an `unbanned` event to the ledger.
#[test]
fn unban_removes_hash_and_writes_row() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());

    let ban_out = adr(&dir, &["ban"], &[], "forbiddenword\n");
    assert!(ban_out.status.success(), "ban failed: {}", stderr(&ban_out));

    let banned_before = std::fs::read_to_string(dir.join("adrdom/state/banned.sha256")).unwrap();
    assert!(!banned_before.trim().is_empty());

    let out = adr_owner(&dir, &["unban"], "forbiddenword\n");
    assert!(out.status.success(), "unban failed: {}", stderr(&out));
    // One line for the one unbanned row (per "What does a command that
    // writes print?", 069a6b4a A).
    assert_eq!(stdout(&out), "unbanned: a phrase\n", "{}", stdout(&out));

    let banned_after = std::fs::read_to_string(dir.join("adrdom/state/banned.sha256")).unwrap();
    assert!(
        banned_after.trim().is_empty(),
        "expected hash removed: {}",
        banned_after
    );

    let ledger = std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv")).unwrap();
    assert!(
        ledger.lines().any(|l| l.contains("\tunbanned\t")),
        "ledger missing unbanned row: {}",
        ledger
    );
}

#[test]
fn unban_of_a_word_not_banned_writes_no_row_and_says_so() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());

    let out = adr_owner(&dir, &["unban"], "neverbanned\n");
    assert!(out.status.success(), "unban failed: {}", stderr(&out));
    // No row written, so nothing printed on standard output; the word given
    // that was not banned is a finding on the input, on standard error.
    assert_eq!(stdout(&out), "", "{}", stdout(&out));
    assert!(stderr(&out).contains("not banned"), "{}", stderr(&out));

    let ledger = std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv")).unwrap();
    assert!(!ledger.lines().any(|l| l.contains("\tunbanned\t")));
}

#[test]
fn unban_leaves_the_lines_of_the_other_bans() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());

    let term_id = "33333333-3333-3333-3333-333333333333";
    let terms_content = format!(
        "# Terms\n\n## widget\nid: {}\ndefinition: A small thing.\naliases: \n",
        term_id
    );
    std::fs::write(dir.join("adrdom/terms.md"), terms_content).unwrap();

    assert!(
        adr(&dir, &["ban", "--term", "widget"], &[], "forbiddenword\n")
            .status
            .success()
    );
    assert!(adr(&dir, &["ban"], &[], "plainword\n").status.success());

    let before = std::fs::read_to_string(dir.join("adrdom/state/banned.sha256")).unwrap();
    assert_eq!(before.lines().count(), 2, "{}", before);
    assert!(
        before
            .lines()
            .any(|l| l.ends_with(&format!(" {}", term_id))),
        "expected a line with the term before unban: {}",
        before
    );
    assert!(
        before.lines().any(|l| l.ends_with(" 1")),
        "expected a line with no term before unban: {}",
        before
    );

    let out = adr_owner(&dir, &["unban"], "forbiddenword\n");
    assert!(out.status.success(), "unban failed: {}", stderr(&out));

    let after = std::fs::read_to_string(dir.join("adrdom/state/banned.sha256")).unwrap();
    assert_eq!(after.lines().count(), 1, "{}", after);
    assert!(
        !after.contains(term_id),
        "removed line's uuid must not remain: {}",
        after
    );
    assert!(
        after.trim().ends_with(" 1"),
        "remaining line should carry no uuid column: {}",
        after
    );
}

// adr: 947584e3-f15f-461a-b5d6-9bc6babf5936
// unban is an owner command: it refuses to run at all without owner
// authorization, leaving the list and ledger untouched.
#[test]
fn unban_refuses_without_an_interactive_terminal() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());

    let ban_out = adr(&dir, &["ban"], &[], "forbiddenword\n");
    assert!(ban_out.status.success(), "ban failed: {}", stderr(&ban_out));

    // No owner bypass: stdin is piped (never a TTY) in this harness, so the
    // gate (9.2 A: stdin is an interactive terminal, no env var) refuses.
    let out = adr(&dir, &["unban"], &[], "forbiddenword\n");
    assert_eq!(out.status.code(), Some(2), "stderr: {}", stderr(&out));
    assert!(
        stderr(&out).contains("this is the owner's command"),
        "stderr: {}",
        stderr(&out)
    );

    let banned_after = std::fs::read_to_string(dir.join("adrdom/state/banned.sha256")).unwrap();
    assert!(
        !banned_after.trim().is_empty(),
        "unban must not have modified the banned list without owner authorization: {}",
        banned_after
    );

    let ledger = std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv")).unwrap();
    assert!(!ledger.lines().any(|l| l.contains("\tunbanned\t")));
}
