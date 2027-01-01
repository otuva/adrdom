// What the page reads of the records (`GET /api/record`) against what the
// commands print of the same records.
mod common;

use common::serve::Served;
use common::*;
use serde_json::{json, Value};
use std::path::Path;

const REL: &str = "adrdom/decisions/example.md";

/// The question `heading` with its reference lines: yes or no.
fn question(heading: &str, lines: &str) -> String {
    format!("### {heading}\n{lines}\n\nProblem: p1.\n\nStandard: s1.\n\n{GATE_OPTIONS}\n")
}

/// A repository with the terms approved and `REL` holding `text`, planned.
fn drafted(text: &str) -> TestRepo {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_terms_with(&dir, &["decision", "other"]);
    write_record(&dir, REL, text);
    plan_record(&dir, REL);
    dir
}

/// Two questions of one file, the second standing on the first.
fn two() -> String {
    format!(
        "# Example\n\n{}{}",
        question("Does a decision hold?", "depends: decision"),
        question("Does a decision last?", "depends: Does a decision hold?=A"),
    )
}

fn record(dir: &Path) -> Value {
    let resp = Served::start(dir).get("/api/record");
    assert_eq!(resp.status, 200, "{}", resp.body);
    serde_json::from_str(&resp.body).unwrap()
}

/// Every value of `v`, itself first.
fn walk<'a>(v: &'a Value, out: &mut Vec<&'a Value>) {
    out.push(v);
    match v {
        Value::Array(a) => a.iter().for_each(|x| walk(x, out)),
        Value::Object(o) => o.values().for_each(|x| walk(x, out)),
        _ => {}
    }
}

/// The lines the page shows as lines.
fn lines_of(page: &Value) -> Vec<String> {
    const ROWS: [&str; 9] = [
        "record", "change", "status", "word", "entry", "finding", "stop", "move", "event",
    ];
    let mut all = Vec::new();
    walk(page, &mut all);
    let mut out = Vec::new();
    for v in all {
        if v["kind"].as_str().is_some_and(|k| ROWS.contains(&k)) {
            out.push(v["text"].as_str().unwrap().trim_start().to_string());
        }
    }
    out
}

/// The texts of the questions and every name on the page, the runs of a text
/// put together.
fn texts_of(page: &Value) -> Vec<String> {
    let mut all = Vec::new();
    walk(page, &mut all);
    let mut out = Vec::new();
    for v in all {
        match v {
            Value::String(s) => out.push(s.clone()),
            Value::Array(a) if a.iter().any(|p| p["text"].is_string()) => out.push(
                a.iter()
                    .filter_map(|p| p["text"].as_str())
                    .collect::<String>(),
            ),
            _ => {}
        }
    }
    out
}

fn printed(dir: &Path, args: &[&str]) -> Vec<String> {
    let out = adr(dir, args, &[], "");
    format!("{}{}", stdout(&out), stderr(&out))
        .lines()
        .map(|l| l.trim_start().to_string())
        .filter(|l| !l.is_empty())
        .collect()
}

/// Every line `show` and `check` print of the records of `dir`.
fn terminal(dir: &Path, page: &Value) -> Vec<String> {
    let mut lines = printed(dir, &["show", "--all"]);
    lines.extend(printed(dir, &["check"]));
    lines.extend(printed(dir, &["show", "adrdom/terms.md"]));
    for o in page["others"].as_array().unwrap() {
        lines.extend(printed(dir, &["show", o["file"].as_str().unwrap()]));
    }
    for t in page["topics"].as_array().unwrap() {
        let file = t["file"].as_str().unwrap();
        for flags in [vec![], vec!["--tree"], vec!["--neighbours"]] {
            lines.extend(printed(dir, &[vec!["show", file], flags].concat()));
        }
        for q in t["questions"].as_array().unwrap() {
            let key = q["key"].as_str().unwrap();
            lines.extend(printed(dir, &["show", key]));
            lines.extend(printed(dir, &["show", key, "--tree"]));
        }
    }
    for t in page["terms"]["entries"].as_array().into_iter().flatten() {
        lines.extend(printed(dir, &["show", t["key"].as_str().unwrap()]));
    }
    lines
}

/// The page shows only lines a command prints, and every line `adr show`
/// and `adr check` print: a line of a question's text as the question's
/// text, a reference line as the things it names. Check passes on the page
/// where the command exits 0, whatever it notes.
fn assert_page_is_terminal(dir: &Path, what: &str) -> Value {
    let page = record(dir);
    assert_eq!(
        page["check"]["fails"] == 0,
        adr(dir, &["check"], &[], "").status.success(),
        "{what}: {:#}",
        page["check"]
    );
    let terminal = terminal(dir, &page);
    let lines = lines_of(&page);
    for l in &lines {
        assert!(
            terminal.contains(l),
            "{what}: the page shows {l:?}, which no command prints: {terminal:#?}"
        );
    }
    let texts = texts_of(&page);
    let mut owed = printed(dir, &["show", "--all"]);
    owed.extend(printed(dir, &["check"]));
    for l in owed {
        if lines.contains(&l) || texts.contains(&l) {
            continue;
        }
        // The line that heads a file: its status and its name.
        let said = |v: &Value| v.as_str().unwrap().to_string();
        let heads =
            |f: &Value, subject: String| l == format!("[{}] {subject}", said(&f["status"]["text"]));
        let topics = page["topics"].as_array().unwrap();
        if topics
            .iter()
            .any(|t| heads(t, format!("{} ({})", said(&t["name"]), said(&t["file"]))))
            || heads(&page["terms"], said(&page["terms"]["file"]))
        {
            continue;
        }
        let bare = [
            "Problem: ",
            "Standard: ",
            "Why: ",
            "Costs: ",
            "- A) ",
            "- B) ",
        ]
        .iter()
        .find_map(|p| l.strip_prefix(p));
        if let Some(t) = bare {
            assert!(
                texts.iter().any(|x| x == t),
                "{what}: the page lacks {l:?}: {page:#}"
            );
            continue;
        }
        if let Some(names) = l
            .strip_prefix("depends: ")
            .or_else(|| l.strip_prefix("supersedes: "))
        {
            for n in names.split(", ") {
                let n = n.rsplit_once('=').map_or(n, |(n, _)| n);
                assert!(
                    texts.iter().any(|x| x == n),
                    "{what}: the page lacks {n:?} of {l:?}"
                );
            }
            continue;
        }
        // An entry: the question is on the page by its heading.
        let name = l.split('"').nth(1);
        assert!(
            name.is_some_and(|n| texts.iter().any(|x| x == n)),
            "{what}: the page lacks {l:?}: {page:#}"
        );
    }
    page
}

/// The work of the waiting list whose act is of `kind`.
fn work<'a>(page: &'a Value, kind: &str) -> Vec<&'a Value> {
    page["waiting"]["work"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|w| w["act"]["kind"] == kind)
        .collect()
}

fn names(rows: &Value) -> Vec<&str> {
    rows.as_array()
        .unwrap()
        .iter()
        .filter_map(|r| r["thing"]["name"].as_str())
        .collect()
}

// adr: a9e9e370-7768-4a79-b67b-7fe0926b5670
// adr: a99d89df-824d-46aa-8966-63301dfc429f
//
// At every step of a topic file, from its draft to a decision superseded and
// the file gone, the page shows what the commands print and nothing else.
#[test]
fn the_page_shows_what_the_commands_print_at_every_step() {
    let dir = drafted(&two());
    let page = assert_page_is_terminal(&dir, "drafted");
    let approve = work(&page, "approve");
    assert_eq!(approve.len(), 1, "{page:#}");
    assert_eq!(approve[0]["act"]["file"], REL);
    let parts = approve[0]["act"]["parts"].as_array().unwrap();
    assert_eq!(parts.len(), 2, "{parts:#?}");
    assert!(
        parts.iter().all(|p| p["change"] == "added"),
        "both are new: {parts:#?}"
    );

    approve_record(&dir, REL);
    let page = assert_page_is_terminal(&dir, "asked");
    assert_eq!(work(&page, "approve").len(), 0);
    assert_eq!(
        work(&page, "answer").len() + work(&page, "none").len(),
        2,
        "the second waits for the first or is asked with it: {page:#}"
    );

    // A line names a question by its name alone, and the page knows which.
    let waits = work(&page, "none")[0];
    assert_eq!(
        waits["title"],
        "not yet: \"Does a decision last?\" waits for \"Does a decision hold?\""
    );
    let ids = extract_ids(&std::fs::read_to_string(dir.join(REL)).unwrap());
    assert_eq!(waits["question"], ids[1]);
    let named: Vec<&str> = waits["line"]["pieces"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|p| p["names"].as_str())
        .collect();
    assert_eq!(named, [ids[1].as_str(), ids[0].as_str()]);
    // What the line says of a question stays in it.
    let said = texts_of(&json!([waits["line"]["pieces"]]));
    let version = id_at_version(&dir, &ids[1]);
    let version = version.split_once('@').unwrap().1;
    assert!(
        said.iter().any(|t| t.starts_with(&format!(
            "not yet: \"Does a decision last?\" (asked @{version}) waits for"
        ))),
        "{said:#?}"
    );

    for id in &ids {
        assert!(adr_answer(&dir, id, "A").status.success());
    }
    commit(&dir, "answer");
    let page = assert_page_is_terminal(&dir, "answered");
    let first = &page["topics"][0]["questions"][0];
    assert_eq!(first["status"]["text"], "answered A");
    assert_eq!(first["options"][0]["picked"], true);
    assert_eq!(first["options"][1]["picked"], false);
    assert_eq!(names(&first["stands_on"]), ["decision"]);
    assert_eq!(names(&first["stands_on_it"]), ["Does a decision last?"]);

    // A question that supersedes the first: what leaves force with its
    // answer stands with the question the approval signs.
    let mut text = std::fs::read_to_string(dir.join(REL)).unwrap();
    text.push_str(&format!(
        "\n{}",
        question(
            "What does a decision hold?",
            "depends: decision\nsupersedes: Does a decision hold?, Does a decision last?"
        )
    ));
    std::fs::write(dir.join(REL), &text).unwrap();
    plan_record(&dir, REL);
    let page = assert_page_is_terminal(&dir, "superseding");
    let act = &work(&page, "approve")[0]["act"];
    assert_eq!(act["parts"][0]["question"], "What does a decision hold?");
    let superseding = page["topics"][0]["questions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|q| q["key"] == act["parts"][0]["question"])
        .unwrap();
    assert_eq!(
        names(&superseding["supersedes"]),
        ["Does a decision hold?", "Does a decision last?"],
        "{superseding:#}"
    );

    // A fault in the file: the finding, and no approval offered.
    std::fs::write(
        dir.join(REL),
        text.replace("Standard: s1.\n", "Standard: s1.\nstray\n"),
    )
    .unwrap();
    let page = assert_page_is_terminal(&dir, "faulty");
    assert!(work(&page, "approve").is_empty(), "{page:#}");

    std::fs::remove_file(dir.join(REL)).unwrap();
    let page = assert_page_is_terminal(&dir, "removed");
    assert_eq!(page["others"][0]["file"], REL);
}

// adr: 644b43ce-be10-4e9a-a7d5-71b27c51e365
// adr: 05141f49-d9d2-407c-b60c-ebb195a05864
//
// A fault of a draft is on the page among the lines of check, and not among
// those that fail it.
#[test]
fn a_note_of_check_is_no_failure_on_the_page() {
    let dir = drafted(&two().replace("Standard: s1.\n", "Standard: s1.\nstray\n"));
    let page = assert_page_is_terminal(&dir, "a faulty draft");
    let check = &page["check"];
    assert!(!lines_of(check).is_empty());
    assert_eq!(check["fails"], 0, "{check:#}");
}

// adr: 644b43ce-be10-4e9a-a7d5-71b27c51e365
//
// The approval of a file gone says that it signs a removal, of the file and
// of each question in it.
#[test]
fn a_removal_is_signed_as_one() {
    let dir = drafted(&format!(
        "# Example\n\n{}",
        question("Does a decision hold?", "depends: decision")
    ));
    approve_record(&dir, REL);
    let id = extract_ids(&std::fs::read_to_string(dir.join(REL)).unwrap())[0].clone();
    assert!(adr_answer(&dir, &id, "refuse").status.success());
    commit(&dir, "refused");
    std::fs::remove_file(dir.join(REL)).unwrap();
    let page = assert_page_is_terminal(&dir, "the removal waits");
    let act = &work(&page, "approve")[0]["act"];
    assert_eq!(act["status"]["name"], "removed", "{act:#}");
    let parts = act["parts"].as_array().unwrap();
    assert_eq!(parts.len(), 1, "{act:#}");
    assert_eq!(parts[0]["head"]["thing"]["name"], "Does a decision hold?");
    assert_eq!(parts[0]["change"], "removed", "{act:#}");
}

// A blame file approved for the first time is new, and so is each line of it.
#[test]
fn a_new_blame_file_is_signed_as_new() {
    let dir = blame_setup();
    blame_file(
        &dir,
        "old",
        "docs/old.md",
        "a\nb\nc\n",
        "1-2\tdecision\n3-3\tdetail\n",
    );
    let page = assert_page_is_terminal(&dir, "a new blame file");
    let act = &work(&page, "approve")[0]["act"];
    assert_eq!(act["status"]["name"], "new", "{act:#}");
    assert_eq!(act["parts"][0]["change"], "added", "{act:#}");
}

// A line said of every question struck from a plan stands by itself, not
// under the question it is printed after.
#[test]
fn a_line_on_the_questions_struck_is_no_questions_own() {
    let dir = drafted(&two());
    approve_record(&dir, REL);
    for i in 0..13 {
        append_ledger_row_at(
            &dir,
            "approved",
            &format!("aaaaaaaa-0000-4000-8000-{i:012}"),
            &format!("{:064}", 1),
            REL,
            "2999-01-01T00:00:00Z",
        );
    }
    append_ledger_row_at(
        &dir,
        "approved",
        "-",
        &format!("{:064}", 2),
        REL,
        "2999-01-01T00:00:01Z",
    );
    let page = record(&dir);
    let parts = work(&page, "approve")[0]["act"]["parts"].clone();
    let said: Vec<&Value> = parts
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| {
            lines_of(&p["rows"])
                .iter()
                .any(|l| l.contains("in no commit: every question"))
        })
        .collect();
    assert_eq!(said.len(), 1, "{parts:#}");
    assert!(said[0]["head"].is_null(), "{parts:#}");
}

// adr: da0dc8b1-58cd-4a16-8e64-234e4bfd5320
//
// Each entry of the terms file that waits is an act of its own, with the
// entry it signs beside it; approving one leaves the other waiting.
#[test]
fn each_waiting_term_is_approved_alone() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    std::fs::write(
        dir.join("adrdom/terms.md"),
        "# Terms\n\n## walrus\ndefinition: A large seal with tusks.\naliases: walruses\n\n## kelp\ndefinition: A large brown seaweed.\naliases: kelps\n",
    )
    .unwrap();

    let page = assert_page_is_terminal(&dir, "two terms wait");
    let waiting = work(&page, "approve_entry");
    let of = |w: &[&Value]| -> Vec<String> {
        w.iter()
            .map(|w| w["act"]["name"].as_str().unwrap().to_string())
            .collect()
    };
    assert_eq!(of(&waiting), ["walrus", "kelp"]);
    assert_eq!(
        waiting[0]["act"]["part"]["head"]["thing"]["says"],
        "A large seal with tusks."
    );
    assert_eq!(waiting[0]["act"]["part"]["change"], "added");

    let act = Served::start(&dir).act(
        "/api/approve",
        json!({ "file": "adrdom/terms.md", "entry": "walrus" }),
    );
    assert!(act.wrote, "{:?}", act.lines);
    let page = assert_page_is_terminal(&dir, "one term waits");
    assert_eq!(of(&work(&page, "approve_entry")), ["kelp"]);
}

// adr: 5a9d5075-6e44-48ac-8c86-f5e4d7280f74
//
// A decision that stays current through a changed depends line is shown
// apart from every other change of the plan.
#[test]
fn a_decision_that_stays_current_stands_apart() {
    let (dir, text, ids) = two_answered_decisions();
    change_second_line(&dir, &text, &ids, off_first, true);
    let page = assert_page_is_terminal(&dir, "stays current");
    let act = &work(&page, "approve")[0]["act"];
    assert_eq!(act["stays_current"][0]["text"], stays_line(&ids), "{act:#}");
    let parts = lines_of(&act["parts"]);
    assert!(
        !parts.contains(&stays_line(&ids)),
        "the line is in its own block alone: {parts:#?}"
    );
}

// adr: 11be073c-ce91-44d8-833a-ef0b5e0b1672
//
// The version the page carries is the one the answer takes, and a question
// the owner cannot answer carries none.
#[test]
fn a_question_carries_the_version_its_answer_takes() {
    let dir = drafted(&two());
    assert!(record(&dir)["topics"][0]["questions"][0]["version"].is_null());
    approve_record(&dir, REL);
    let page = record(&dir);
    let q = &page["topics"][0]["questions"][0];
    let id = q["key"].as_str().unwrap();
    assert_eq!(
        format!("{id}@{}", q["version"].as_str().unwrap()),
        id_at_version(&dir, id)
    );
    let act = Served::start(&dir).act(
        "/api/answer",
        json!({ "id": id, "version": q["version"], "answer": "A" }),
    );
    assert!(act.wrote, "{:?}", act.lines);
    assert!(record(&dir)["topics"][0]["questions"][0]["version"].is_null());
}

// The search of the page is `show` with the words as one argument: the same
// lines, for words, a heading, a term, and words nothing holds.
#[test]
fn the_search_lists_what_show_prints() {
    let dir = drafted(&two());
    let served = Served::start(&dir);
    for (q, words) in [
        ("decision+hold", "decision hold"),
        ("Does%20a%20decision%20last%3F", "Does a decision last?"),
        ("other", "other"),
        ("zzz", "zzz"),
    ] {
        let resp = served.get(&format!("/api/show?q={q}"));
        assert_eq!(resp.status, 200);
        let rows: Value = serde_json::from_str(&resp.body).unwrap();
        assert_eq!(lines_of(&rows), printed(&dir, &["show", words]), "{words}");
    }
}
