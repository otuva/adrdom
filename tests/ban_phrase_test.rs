// A ban holds a phrase: one line given to ban is one phrase with one hash,
// and the scan finds its words in a row, whatever stands between them.
mod common;

use adr::record;
use common::*;
use std::path::Path;

fn installed() -> TestRepo {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    dir
}

fn ban(dir: &Path, phrase: &str) {
    let out = adr(dir, &["ban"], &[], &format!("{}\n", phrase));
    assert!(out.status.success(), "ban failed: {}", stderr(&out));
}

fn list(dir: &Path) -> String {
    std::fs::read_to_string(dir.join("adrdom/state/banned.sha256")).unwrap()
}

fn ledger(dir: &Path) -> String {
    std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv")).unwrap()
}

/// Writes `text` as the tracked file notes.txt and returns the lines of it
/// check names for a banned phrase.
fn banned_at(dir: &Path, text: &str) -> Vec<String> {
    std::fs::write(dir.join("notes.txt"), text).unwrap();
    run_git(dir, &["add", "notes.txt"]);
    let out = adr(dir, &["check"], &[], "");
    let said = stdout(&out);
    let at: Vec<String> = said
        .lines()
        .filter(|l| l.contains(": banned phrase"))
        .map(|l| l.split(": ").next().unwrap().to_string())
        .collect();
    assert_eq!(out.status.success(), at.is_empty(), "{}", said);
    at
}

// adr: b2015069-81b4-4439-b139-cfb96b82d053
#[test]
fn a_banned_phrase_fails_wherever_its_words_stand_in_a_row() {
    let dir = installed();
    ban(&dir, "zorblax quuxly");
    for text in [
        "a zorblax quuxly here\n",
        "Zorblax, QUUXLY\n",
        "zorblax-quuxly\n",
        "they said \"zorblax quuxly\"\n",
        "`zorblax quuxly`\n",
        "zorblax\nquuxly\n",
    ] {
        assert_eq!(banned_at(&dir, text), ["notes.txt:1"], "{:?}", text);
    }
    // Over a line end the line named is the one the phrase begins on.
    assert_eq!(
        banned_at(&dir, "one\n// two zorblax\n// quuxly\n"),
        ["notes.txt:2"]
    );
}

// adr: 375a51df-6817-40e5-afba-647a2147f3c2
//
// The repository holds the hash of the phrase, and no hash of its words: a
// word of it alone, or its words in another order, are free.
#[test]
fn a_banned_phrase_leaves_its_words_free() {
    let dir = installed();
    ban(&dir, "Zorblax  quuxly");
    let hash = record::sha256_hex("zorblax quuxly");
    assert_eq!(list(&dir), format!("{} 2\n", hash));
    let rows = ledger(&dir);
    assert_eq!(rows.matches("\tbanned\t").count(), 1, "{}", rows);
    for text in ["zorblax\n", "quuxly zorblax\n", "zorblax or quuxly\n"] {
        assert!(banned_at(&dir, text).is_empty(), "{:?}", text);
    }
}

// adr: 85605a04-d003-4826-b9a3-64295cae47fb
// adr: 47ccb92f-169f-4282-9da9-e13e31c4cdcf
// adr: f422c5db-13d0-4ff7-9e43-b68ab44a7cb9
//
// A line of the list holds the number of words of its phrase, then the term
// when there is one; the ledger holds both, so a rebuild from it alone
// gives the same bytes back.
#[test]
fn a_line_holds_the_number_of_words_and_a_rebuild_gives_it_back() {
    let dir = installed();
    let term_id = "66666666-6666-6666-6666-666666666666";
    std::fs::write(
        dir.join("adrdom/terms.md"),
        format!(
            "# Terms\n\n## widget\nid: {}\ndefinition: A small thing.\naliases: \n",
            term_id
        ),
    )
    .unwrap();
    ban(&dir, "zorblax quuxly");
    let out = adr(
        &dir,
        &["ban", "--term", "widget"],
        &[],
        "frobnic one two\n***\n\nglimmerat\n",
    );
    assert!(out.status.success(), "{}", stderr(&out));
    // Two phrases of the term; a line with no word in it holds none.
    assert_eq!(
        stdout(&out),
        "banned: a phrase of term \"widget\"\n".repeat(2)
    );

    let written = list(&dir);
    let mut expected = [
        format!("{} 2\n", record::sha256_hex("zorblax quuxly")),
        format!("{} 3 {}\n", record::sha256_hex("frobnic one two"), term_id),
        format!("{} 1 {}\n", record::sha256_hex("glimmerat"), term_id),
    ];
    expected.sort();
    assert_eq!(written, expected.concat());

    std::fs::remove_file(dir.join("adrdom/state/banned.sha256")).unwrap();
    let rows = ledger(&dir);
    assert!(adr(&dir, &["ban", "--rebuild"], &[], "").status.success());
    assert_eq!(list(&dir), written);
    assert_eq!(ledger(&dir), rows);
}

// adr: b2980c57-a6de-4d3a-bc22-a55df97100aa
#[test]
fn ban_refuses_a_phrase_that_stands_over_a_line_end() {
    let dir = installed();
    std::fs::write(dir.join("notes.txt"), "one\na zorblax\nquuxly here\n").unwrap();
    run_git(&dir, &["add", "notes.txt"]);
    let rows = ledger(&dir);

    let out = adr(&dir, &["ban"], &[], "zorblax quuxly\n");
    assert!(!out.status.success());
    let err = stderr(&out);
    assert!(err.contains("notes.txt:2: holds a phrase given"), "{}", err);
    assert!(!err.contains("zorblax"), "{}", err);
    assert_eq!(list(&dir), "");
    assert_eq!(ledger(&dir), rows);

    // One word of it in use holds nothing back.
    std::fs::write(dir.join("notes.txt"), "a zorblax here\n").unwrap();
    ban(&dir, "zorblax quuxly");
}

// adr: 947584e3-f15f-461a-b5d6-9bc6babf5936
#[test]
fn unban_lifts_the_phrase_given_and_no_ban_on_a_word_of_it() {
    let dir = installed();
    ban(&dir, "zorblax quuxly\nzorblax");
    let out = adr_owner(&dir, &["unban"], "ZORBLAX,   quuxly\n");
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(stdout(&out), "unbanned: a phrase\n");
    assert_eq!(list(&dir), format!("{} 1\n", record::sha256_hex("zorblax")));
    assert_eq!(banned_at(&dir, "zorblax quuxly\n"), ["notes.txt:1"]);
    assert!(banned_at(&dir, "quuxly\n").is_empty());
}

// adr: 85605a04-d003-4826-b9a3-64295cae47fb
//
// A number edited, or taken off the line, would leave a ban no scan finds.
#[test]
fn check_fails_a_line_with_another_number_of_words_and_a_rebuild_clears_it() {
    let dir = installed();
    ban(&dir, "zorblax quuxly");
    let right = list(&dir);
    let hash = record::sha256_hex("zorblax quuxly");
    for line in [format!("{} 3\n", hash), format!("{}\n", hash)] {
        std::fs::write(dir.join("adrdom/state/banned.sha256"), &line).unwrap();
        let out = adr(&dir, &["check"], &[], "");
        assert!(!out.status.success(), "{:?}", line);
        let expected = format!(
            "{} in the ban list, not with the number of words in ledger; agent runs: adr ban --rebuild",
            &hash[..12]
        );
        assert!(stdout(&out).contains(&expected), "{}", stdout(&out));
        assert!(adr(&dir, &["ban", "--rebuild"], &[], "").status.success());
        assert_eq!(list(&dir), right);
        assert!(adr(&dir, &["check"], &[], "").status.success());
    }
}

// adr: 85605a04-d003-4826-b9a3-64295cae47fb
//
// A `banned` row with no number of words, as versions before the number
// wrote it: check names the owner's move, and the move clears it.
#[test]
fn check_fails_a_ledger_row_without_the_number_and_unban_clears_it() {
    let dir = installed();
    let hash = record::sha256_hex("zorblax");
    append_ledger_row(&dir, "banned", "-", &hash, "");
    std::fs::write(
        dir.join("adrdom/state/banned.sha256"),
        format!("{}\n", hash),
    )
    .unwrap();
    let out = adr(&dir, &["check"], &[], "");
    assert!(!out.status.success());
    let expected = format!(
        "{} in ledger, without its number of words; owner runs: adr unban",
        &hash[..12]
    );
    assert!(stdout(&out).contains(&expected), "{}", stdout(&out));

    assert!(adr_owner(&dir, &["unban"], "zorblax\n").status.success());
    assert!(adr(&dir, &["check"], &[], "").status.success());
    ban(&dir, "zorblax");
    assert_eq!(list(&dir), format!("{} 1\n", hash));
    assert!(adr(&dir, &["check"], &[], "").status.success());
}

// adr: d8a9dfff-de89-442c-a08c-8276efab3f36
#[test]
fn a_banned_phrase_in_the_message_stops_the_commit() {
    let dir = installed();
    ban(&dir, "zorblax quuxly");
    run_git(&dir, &["add", "-A"]);
    let c = run_git(
        &dir,
        &["commit", "-q", "-m", "docs: one\n\nabout zorblax\nquuxly"],
    );
    assert!(!c.status.success(), "the commit must be refused");
    let said = format!("{}{}", stdout(&c), stderr(&c));
    assert!(said.contains("COMMIT_EDITMSG:3: banned phrase"), "{}", said);
    let c = run_git(&dir, &["commit", "-q", "-m", "docs: about zorblax"]);
    assert!(c.status.success(), "{}{}", stdout(&c), stderr(&c));
}

// adr: b2015069-81b4-4439-b139-cfb96b82d053
//
// A phrase in capitals is the phrase in small letters, whichever i the
// language of the text writes.
#[test]
fn a_banned_phrase_fails_in_capitals_of_any_language() {
    let dir = installed();
    ban(&dir, "İş Zorblaxı");
    for text in ["İŞ ZORBLAXI\n", "iş zorblaxı\n", "İş Zorblaxı\n"] {
        assert_eq!(banned_at(&dir, text), ["notes.txt:1"], "{:?}", text);
    }
    let out = adr_owner(&dir, &["unban"], "İŞ ZORBLAXI\n");
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(list(&dir), "");
}

// adr: b2015069-81b4-4439-b139-cfb96b82d053
// adr: d8a9dfff-de89-442c-a08c-8276efab3f36
//
// The path of a file is in the repository as its text is, and a line that
// names the file prints no word of the phrase, for a hit in its text too.
#[test]
fn a_banned_phrase_in_a_path_fails_and_is_never_printed() {
    let dir = installed();
    ban(&dir, "zorblax quuxly\nfrobnic");
    std::fs::create_dir_all(dir.join("docs")).unwrap();
    std::fs::write(dir.join("docs/Zorblax-quuxly.md"), "one\na frobnic\n").unwrap();
    // No text to read, and a name all the same.
    std::fs::write(dir.join("docs/frobnic.png"), [0xff, 0xfe, 0x00]).unwrap();
    std::fs::write(dir.join("docs/zorblax.md"), "free\n").unwrap();
    run_git(&dir, &["add", "-A"]);

    for args in [vec!["check"], vec!["check", "--staged"]] {
        let out = adr(&dir, &args, &[], "");
        assert!(!out.status.success(), "{:?}", args);
        let said = stdout(&out);
        for line in [
            "docs/***-***.md: banned phrase in the path; agent rewrites the path\n",
            "docs/***-***.md:2: banned phrase; agent rewrites the line\n",
            "docs/***.png: banned phrase in the path; agent rewrites the path\n",
        ] {
            assert!(said.contains(line), "{:?}: {}", args, said);
        }
        assert!(!said.contains("docs/zorblax.md"), "{}", said);
        let low = said.to_lowercase();
        assert!(
            !low.contains("quuxly") && !low.contains("frobnic"),
            "{}",
            said
        );
    }
    let c = run_git(&dir, &["commit", "-q", "-m", "docs: one"]);
    assert!(!c.status.success(), "the commit must be refused");
}

// adr: b2980c57-a6de-4d3a-bc22-a55df97100aa
#[test]
fn ban_refuses_a_phrase_that_stands_in_a_path() {
    let dir = installed();
    std::fs::write(dir.join("zorblax_quuxly.txt"), "free\n").unwrap();
    run_git(&dir, &["add", "zorblax_quuxly.txt"]);
    let rows = ledger(&dir);

    let out = adr(&dir, &["ban"], &[], "zorblax quuxly\n");
    assert!(!out.status.success());
    let err = stderr(&out);
    assert!(
        err.contains(
            "***_***.txt: its path holds a phrase given; agent rewrites the path, then runs: adr ban"
        ),
        "{}",
        err
    );
    assert!(!err.contains("zorblax"), "{}", err);
    assert_eq!((list(&dir), ledger(&dir)), (String::new(), rows));

    // Renamed on disk, the old name is no longer in the way.
    std::fs::rename(dir.join("zorblax_quuxly.txt"), dir.join("free.txt")).unwrap();
    ban(&dir, "zorblax quuxly");
}

// adr: d8a9dfff-de89-442c-a08c-8276efab3f36
//
// A path ban names holds no banned phrase: not the one given, and not one
// banned before it.
#[test]
fn ban_hides_a_phrase_banned_before_in_a_path_it_names() {
    let dir = installed();
    ban(&dir, "zorblax");
    std::fs::create_dir_all(dir.join("docs")).unwrap();
    std::fs::write(dir.join("docs/zorblax-frobnic.md"), "a frobnic\n").unwrap();
    run_git(&dir, &["add", "docs"]);
    let out = adr(&dir, &["ban"], &[], "frobnic\n");
    assert_eq!(out.status.code(), Some(1), "{}", stdout(&out));
    let said = stderr(&out);
    assert_eq!(said.matches("docs/***-***.md").count(), 2, "{}", said);
    for word in ["zorblax", "frobnic"] {
        assert!(!said.contains(word), "{}", said);
    }
}
