// The server of the owner's page: who it answers, and the acts it takes. What
// the page reads of the records is in page_test.rs.
mod common;

use common::serve::Served;
use common::*;
use serde_json::json;
use std::path::Path;
use std::process::{Command, Stdio};

const REL: &str = "adrdom/decisions/example.md";

/// A repository whose one topic file is approved, its questions asked.
fn asked() -> common::TestRepo {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_terms_with(&dir, &["decision", "example"]);
    write_record(&dir, REL, EXAMPLE_RECORD);
    approve_record(&dir, REL);
    dir
}

/// The first question of `REL`: its identifier, and the version `adr show`
/// prints in the owner's move.
fn first_question(dir: &Path) -> (String, String) {
    let id = extract_ids(&read(dir, REL))[0].clone();
    let shown = stdout(&adr(dir, &["show"], &[], ""));
    let version = shown
        .lines()
        .find_map(|l| {
            l.trim()
                .strip_prefix(&format!("owner runs: adr answer {id}@"))
        })
        .unwrap_or_else(|| panic!("no answer move for {id}: {shown}"))
        .split(' ')
        .next()
        .unwrap()
        .to_string();
    (id, version)
}

fn read(dir: &Path, rel: &str) -> String {
    std::fs::read_to_string(dir.join(rel)).unwrap()
}

fn ledger(dir: &Path) -> String {
    read(dir, "adrdom/state/ledger.tsv")
}

/// The ledger rows after the first `before`, each without its time, its
/// identifier, its hash and its version: the event and what it says.
fn rows_since(dir: &Path, before: &str) -> Vec<String> {
    ledger(dir)
        .lines()
        .skip(before.lines().count())
        .map(|l| l.split('\t').nth(1).unwrap().to_string())
        .collect()
}

/// The owner's command alone: `adr_owner` also does the agent's moves that
/// come before and after it.
fn command(dir: &Path, args: &[&str], stdin: &str) -> std::process::Output {
    adr(dir, args, &[("ADR_OWNER_BYPASS", "1")], stdin)
}

/// The lines a command of the owner prints, without their indent.
fn printed(out: &std::process::Output) -> Vec<String> {
    format!("{}{}", stdout(out), stderr(out))
        .lines()
        .map(|l| l.trim_start().to_string())
        .filter(|l| !l.is_empty())
        .collect()
}

fn trimmed(lines: &[String]) -> Vec<String> {
    lines.iter().map(|l| l.trim_start().to_string()).collect()
}

// --- who the server answers -----------------------------------------------

// adr: df452a5a-1e2d-497e-93e9-7d6a80e8540d
//
// serve is an owner command: with no terminal on standard input it stops
// before it binds a port or prints a link.
#[test]
fn serve_stops_without_an_interactive_terminal() {
    let dir = asked();
    let out = scrubbed(Command::new(adr_bin()))
        .current_dir(&dir)
        .args(["serve", "--port", "0"])
        .env_remove("CLAUDECODE")
        .env_remove("ADR_OWNER_BYPASS")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(stdout(&out).is_empty(), "{}", stdout(&out));
    assert!(
        stderr(&out).contains("owner runs: adr serve"),
        "{}",
        stderr(&out)
    );
}

// adr: df452a5a-1e2d-497e-93e9-7d6a80e8540d
//
// The link holds a fresh token once per start, and the browser swaps it for
// a cookie no script reads and no other site sends; the address it lands on
// no longer holds the token.
#[test]
fn the_printed_link_swaps_a_fresh_token_for_a_cookie() {
    let dir = asked();
    let first = Served::start(&dir);
    let second = Served::start(&dir);
    assert_ne!(first.token, second.token);

    let resp = first.request("GET", &format!("/?t={}", first.token), &[], "");
    assert_eq!(resp.status, 302, "{}", resp.body);
    let cookie = resp.header("Set-Cookie").unwrap();
    assert!(cookie.starts_with(&first.cookie()), "{}", cookie);
    assert!(
        cookie.contains("HttpOnly") && cookie.contains("SameSite=Strict"),
        "{}",
        cookie
    );
    assert_eq!(resp.header("Location"), Some("/"));

    // The token of another start opens nothing.
    let resp = first.request("GET", &format!("/?t={}", second.token), &[], "");
    assert_eq!(resp.status, 403, "{}", resp.body);
}

// adr: df452a5a-1e2d-497e-93e9-7d6a80e8540d
//
// Every act verifies the cookie, and the token beside it: without either,
// or with a wrong one, an act is refused and nothing is written.
#[test]
fn an_act_without_the_cookie_or_the_token_writes_nothing() {
    let dir = asked();
    let served = Served::start(&dir);
    let (id, version) = first_question(&dir);
    let (record, rows) = (read(&dir, REL), ledger(&dir));
    let cookie = served.cookie();
    let body = json!({ "id": id, "version": version, "answer": "A" }).to_string();
    for headers in [
        vec![],
        vec![("X-Adr-Token", served.token.as_str())],
        vec![("Cookie", "adr_t=wrong"), ("X-Adr-Token", &served.token)],
        vec![("Cookie", cookie.as_str())],
        vec![("Cookie", cookie.as_str()), ("X-Adr-Token", "wrong")],
    ] {
        for path in ["/api/answer", "/api/approve", "/api/ban", "/api/unban"] {
            let resp = served.request("POST", path, &headers, &body);
            assert_eq!(resp.status, 403, "{path} {headers:?}: {}", resp.body);
        }
    }
    assert_eq!(read(&dir, REL), record);
    assert_eq!(ledger(&dir), rows);

    // With both, the same body answers.
    let act = served.act(
        "/api/answer",
        json!({ "id": id, "version": version, "answer": "A" }),
    );
    assert!(act.wrote, "{:?}", act.lines);
}

// adr: ece60954-56d4-4622-883e-265f3b997c9f
//
// The binary holds the page whole: its document at every address of its own,
// its script and its style, and a policy that lets it load nothing else. Who
// has no cookie gets none of it.
#[test]
fn the_binary_serves_the_page() {
    let dir = asked();
    let served = Served::start(&dir);
    for path in ["/", "/waiting?work=x", "/topic/example/some%20question%3F"] {
        let resp = served.get(path);
        assert_eq!(resp.status, 200, "{path}");
        assert_eq!(
            resp.header("Content-Type"),
            Some("text/html; charset=utf-8"),
            "{path}"
        );
        let policy = resp.header("Content-Security-Policy").unwrap();
        for part in [
            "default-src 'none'",
            "script-src 'self'",
            "connect-src 'self'",
            "font-src data:",
            "form-action 'none'",
            "frame-ancestors 'none'",
        ] {
            assert!(policy.contains(part), "{path}: {policy}");
        }
        // What the document asks for is what the binary serves.
        let asked: Vec<&str> = resp
            .body
            .split(['"', '\''])
            .filter(|s| s.starts_with('/') || s.contains("//"))
            .filter(|s| !s.starts_with("/>"))
            .collect();
        assert_eq!(asked, ["/app.js", "/app.css"], "{}", resp.body);
    }
    for (path, kind) in [
        ("/app.js", "text/javascript; charset=utf-8"),
        ("/app.css", "text/css; charset=utf-8"),
    ] {
        let resp = served.get(path);
        assert_eq!(resp.status, 200, "{path}");
        assert_eq!(resp.header("Content-Type"), Some(kind), "{path}");
        assert!(!resp.body.is_empty(), "{path}");
        assert_eq!(served.request("GET", path, &[], "").status, 403, "{path}");
    }
    // The style holds its fonts: it asks for no file the binary does not hold.
    let style = served.get("/app.css").body;
    assert!(style.contains("url(data:font/woff2"));
    for at in style.split("url(").skip(1) {
        let at = at.trim_start_matches(['"', '\'']);
        assert!(at.starts_with("data:"), "{}", &at[..at.len().min(60)]);
    }
    assert_eq!(served.request("GET", "/", &[], "").status, 403);
    assert_eq!(served.get("/api/other").status, 404);
}

// A body past what an act holds, or one that is no act, is refused unread.
#[test]
fn a_body_that_is_no_act_is_refused() {
    let dir = asked();
    let served = Served::start(&dir);
    let rows = ledger(&dir);
    let cookie = served.cookie();
    let headers = [
        ("Cookie", cookie.as_str()),
        ("X-Adr-Token", served.token.as_str()),
    ];
    let long = "x".repeat(65 * 1024);
    assert_eq!(
        served.request("POST", "/api/unban", &headers, &long).status,
        413
    );
    assert_eq!(
        served
            .request("POST", "/api/answer", &headers, "id=1&answer=A")
            .status,
        400
    );
    assert_eq!(ledger(&dir), rows);
}

// --- the acts -------------------------------------------------------------

// adr: 644b43ce-be10-4e9a-a7d5-71b27c51e365
// adr: ece60954-56d4-4622-883e-265f3b997c9f
// adr: a9e9e370-7768-4a79-b67b-7fe0926b5670
//
// Approve, answer, refuse, ban and unban run from the page as their commands
// run: on two copies of one repository the act and the command print the same
// lines and write the same rows.
#[test]
fn an_act_prints_and_writes_what_its_command_does() {
    // Approve, of a plan that waits.
    let drafted = || {
        let dir = init_repo();
        assert!(adr(&dir, &["install"], &[], "").status.success());
        approve_terms_with(&dir, &["decision", "example"]);
        write_record(&dir, REL, EXAMPLE_RECORD);
        plan_record(&dir, REL);
        dir
    };
    let (page, terminal) = (drafted(), drafted());
    let (p, c) = (ledger(&page), ledger(&terminal));
    let act = Served::start(&page).act("/api/approve", json!({ "file": REL }));
    let out = command(&terminal, &["approve", REL], "");
    assert!(act.wrote);
    assert_eq!(trimmed(&act.lines), printed(&out));
    assert_eq!(rows_since(&page, &p), rows_since(&terminal, &c));

    // Answer and refuse, of a question asked.
    for answer in ["A", "refuse"] {
        let (page, terminal) = (asked(), asked());
        let (p, c) = (ledger(&page), ledger(&terminal));
        let (id, version) = first_question(&page);
        let act = Served::start(&page).act(
            "/api/answer",
            json!({ "id": id, "version": version, "answer": answer }),
        );
        let (id, version) = first_question(&terminal);
        let out = command(
            &terminal,
            &["answer", &format!("{id}@{version}"), answer],
            "",
        );
        assert!(act.wrote, "{answer}: {:?}", act.lines);
        assert_eq!(trimmed(&act.lines), printed(&out), "{answer}");
        assert_eq!(rows_since(&page, &p), rows_since(&terminal, &c), "{answer}");
    }

    // Ban: under a term, of a phrase in use, of a phrase banned before, of
    // a line with no word, and under a name no term has.
    for (phrases, term) in [
        ("purple walrus\ngrey seal", ""),
        ("purple walrus", "example"),
        ("example", ""),
        ("***\npurple walrus", ""),
        ("", ""),
        ("purple walrus", "no such name"),
    ] {
        let (page, terminal) = (asked(), asked());
        let (p, c) = (ledger(&page), ledger(&terminal));
        let act = Served::start(&page).act("/api/ban", json!({ "phrases": phrases, "term": term }));
        let args = [
            vec!["ban"],
            if term.is_empty() {
                vec![]
            } else {
                vec!["--term", term]
            },
        ]
        .concat();
        let out = command(&terminal, &args, phrases);
        let case = format!("{phrases:?} under {term:?}: {:?}", act.lines);
        assert_eq!(act.wrote, out.status.success(), "{case}");
        assert!(!act.lines.is_empty(), "{case}");
        assert_eq!(trimmed(&act.lines), printed(&out), "{case}");
        assert_eq!(rows_since(&page, &p), rows_since(&terminal, &c), "{case}");
    }

    // Unban, of a ban picked in the list: the phrase is typed in the
    // terminal alone.
    let banned = || {
        let dir = asked();
        let out = adr(&dir, &["ban"], &[], "purple walrus\n");
        assert!(out.status.success(), "{}", stderr(&out));
        dir
    };
    let (page, terminal) = (banned(), banned());
    let (p, c) = (ledger(&page), ledger(&terminal));
    let hash = adr::record::sha256_hex("purple walrus");
    let act = Served::start(&page).act("/api/unban", json!({ "hash": hash }));
    let out = command(&terminal, &["unban"], "purple walrus\n");
    assert!(act.wrote, "{:?}", act.lines);
    assert_eq!(trimmed(&act.lines), printed(&out));
    assert_eq!(rows_since(&page, &p), rows_since(&terminal, &c));

    // A ban lifted since the page was read, and no ban at all, write nothing.
    for hash in [hash.as_str(), "", "no hash"] {
        let held = ledger(&page);
        let act = Served::start(&page).act("/api/unban", json!({ "hash": hash }));
        assert!(!act.wrote, "{hash:?}: {:?}", act.lines);
        assert!(act.lines[0].contains("not banned"), "{:?}", act.lines);
        assert_eq!(ledger(&page), held, "{hash:?}");
    }
}

// adr: 11be073c-ce91-44d8-833a-ef0b5e0b1672
//
// An answer carries the version the owner read: one that no longer matches,
// or none, is refused with the line the command prints, and nothing is
// written.
#[test]
fn an_answer_to_another_version_is_refused() {
    let dir = asked();
    let served = Served::start(&dir);
    let (id, _) = first_question(&dir);
    let rows = ledger(&dir);
    for version in ["0000", ""] {
        let act = served.act(
            "/api/answer",
            json!({ "id": id, "version": version, "answer": "A" }),
        );
        assert!(!act.wrote, "{:?}", act.lines);
        assert!(!act.lines.is_empty());
    }
    let act = served.act(
        "/api/answer",
        json!({ "id": id, "version": "0000", "answer": "A" }),
    );
    let out = command(&dir, &["answer", &format!("{id}@0000"), "A"], "");
    assert_eq!(trimmed(&act.lines), printed(&out));
    assert_eq!(ledger(&dir), rows);
}

// An answer that is no letter of the question, and none at all, stop as the
// command stops.
#[test]
fn an_answer_that_is_no_option_is_refused() {
    let dir = asked();
    let served = Served::start(&dir);
    let (id, version) = first_question(&dir);
    let rows = ledger(&dir);
    for answer in ["", "AB", "Z"] {
        let act = served.act(
            "/api/answer",
            json!({ "id": id, "version": version, "answer": answer }),
        );
        assert!(!act.wrote, "{answer:?}: {:?}", act.lines);
        assert!(
            act.lines.iter().all(|l| l.starts_with("answer: ")),
            "{answer:?}: {:?}",
            act.lines
        );
    }
    assert_eq!(ledger(&dir), rows);
}
