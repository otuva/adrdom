// `adr show --bans`: what is banned now, and never the phrase.
mod common;

use common::*;

// adr: 297c6a8f-227d-4e31-9132-7cd6ff7ac3ad
// adr: 375a51df-6817-40e5-afba-647a2147f3c2
//
// One line for each ban the ledger holds in force, the oldest first, with the
// opening of its hash, the day, the number of words and the term; a ban lifted is gone from it, and
// with none left one line says so.
#[test]
fn show_bans_lists_every_ban_in_force_and_no_phrase() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    let bans = |dir: &std::path::Path| {
        let out = adr(dir, &["show", "--bans"], &[], "");
        assert!(out.status.success(), "{}", stderr(&out));
        stdout(&out)
    };
    assert_eq!(bans(&dir), "nothing is banned\n");

    let term = "77777777-7777-7777-7777-777777777777";
    std::fs::write(
        dir.join("adrdom/terms.md"),
        format!(
            "# Terms\n\n## widget\nid: {}\ndefinition: A small thing.\naliases: \n",
            term
        ),
    )
    .unwrap();
    let hash = adr::record::sha256_hex;
    append_ledger_row_at(
        &dir,
        "banned",
        "-",
        &hash("zorblax quuxly"),
        &format!("2 {}", term),
        "2026-03-02T10:00:00Z",
    );
    append_ledger_row_at(
        &dir,
        "banned",
        "-",
        &hash("frobnic"),
        "1",
        "2026-03-01T10:00:00Z",
    );
    // As versions before the number of words wrote it.
    append_ledger_row_at(
        &dir,
        "banned",
        "-",
        &hash("glimmerat"),
        "",
        "2026-03-03T10:00:00Z",
    );
    let opening = |phrase: &str| hash(phrase)[..12].to_string();
    let widget = format!(
        "{} banned 2026-03-02: a phrase of 2 words, term \"widget\"\n",
        opening("zorblax quuxly")
    );
    assert_eq!(
        bans(&dir),
        format!(
            "{} banned 2026-03-01: a phrase of 1 word\n\
             {widget}\
             {} banned 2026-03-03: a phrase\n",
            opening("frobnic"),
            opening("glimmerat")
        )
    );

    for phrase in ["frobnic\n", "glimmerat\n"] {
        assert!(adr_owner(&dir, &["unban"], phrase).status.success());
    }
    assert_eq!(bans(&dir), widget);

    // A view of the whole record: it narrows to nothing named.
    assert!(!adr(&dir, &["show", "--bans", "widget"], &[], "")
        .status
        .success());
}
