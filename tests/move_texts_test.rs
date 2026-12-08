//! The move a stop prints is one the tool takes: a heading the tool wrote
//! twice is changed by the line that wrote it, and a retire held by a depends
//! line alone is cleared on that line.
// adr: 48f4647d-8c81-4e8a-a936-6b32f5fb0699
// adr: b0e865b4-9204-4c55-9f5b-dcb755b3a03b
mod common;
use common::*;
use std::path::Path;

const F: &str = "adrdom/decisions/apple.md";
const G: &str = "adrdom/decisions/wedge.md";

fn said(dir: &Path, who: &str, args: &[&str]) -> String {
    let out = if who == "owner" {
        adr_owner(dir, args, "")
    } else {
        adr(dir, args, &[], "")
    };
    format!("{}{}", stdout(&out), stderr(&out))
}

fn term(name: &str, def: &str, al: &str) -> String {
    format!("\n## {}\ndefinition: {}\naliases: {}\n", name, def, al)
}

fn q(h: &str, dep: &str, why: &str) -> String {
    format!(
        "### {h}\ndepends: {dep}\n\nProblem: the kitchen's cut is unclear.\n\nStandard: plain words.\n\n- A) Yes.\n  Why: {why}\n  Costs: The edge browns.\n- B) No.\n  Why: the other way.\n  Costs: the other cost.\n\n"
    )
}

fn terms() -> String {
    format!(
        "# Terms\n{}{}{}",
        term("apple", "The fruit of the tree Malus domestica.", "apples"),
        term("slice", "A flat piece cut from an apple.", "slices"),
        term("wedge", "A thick piece cut from an apple.", "wedges")
    )
}

/// Writes `file` at `rel`, has it approved and every question answered A.
fn answered(dir: &Path, rel: &str, file: &str) {
    write_record(dir, rel, file);
    said(dir, "agent", &["plan", rel]);
    said(dir, "agent", &["plan", rel]);
    said(dir, "owner", &["approve", rel]);
    for id in extract_ids(&std::fs::read_to_string(dir.join(rel)).unwrap()) {
        said(dir, "owner", &["answer", &id_at_version(dir, &id), "A"]);
    }
}

fn repo(apple: &str) -> TestRepo {
    let dir = init_repo();
    said(&dir, "agent", &["install"]);
    write_record(&dir, "adrdom/terms.md", &terms());
    said(&dir, "owner", &["approve", "adrdom/terms.md"]);
    answered(&dir, F, apple);
    dir
}

fn add_line(dir: &Path, after: &str, line: &str) {
    let p = dir.join("adrdom/terms.md");
    let t = std::fs::read_to_string(&p).unwrap();
    assert!(t.contains(after), "{}", t);
    std::fs::write(&p, t.replacen(after, &format!("{}\n{}", after, line), 1)).unwrap();
}

fn cut() -> String {
    q(
        "Does the kitchen cut an apple?",
        "apple",
        "The kitchen serves cut fruit.",
    )
}

fn slice_peel() -> String {
    q(
        "Does a slice keep its peel?",
        "Does the kitchen cut an apple?=A",
        "The peel holds a slice together.",
    )
}

fn wedge_peel(dep: &str) -> String {
    q(
        "Does a wedge keep its peel?",
        dep,
        "The peel holds a wedge together.",
    )
}

#[test]
fn a_heading_the_tool_wrote_twice_in_a_file_is_changed_by_its_line() {
    let file = format!(
        "# Apple\n\nThe kitchen and its apples.\n\n{}{}{}",
        cut(),
        slice_peel(),
        wedge_peel("Does the kitchen cut an apple?=A")
    );
    let dir = repo(&file);
    add_line(&dir, "aliases: slices", "replaced: a slice = a wedge");
    let text = said(&dir, "agent", &["plan", F]);
    let line = text
        .lines()
        .find(|l| l.contains("appears twice"))
        .unwrap_or_else(|| panic!("{}", text));
    assert!(
        line.ends_with("; agent rewrites the replaced line, then writes the question"),
        "{}",
        line
    );
    // The line taken out, the tool asks for its own section back.
    let p = dir.join("adrdom/terms.md");
    let t = std::fs::read_to_string(&p).unwrap();
    std::fs::write(&p, t.replace("replaced: a slice = a wedge\n", "")).unwrap();
    let text = said(&dir, "agent", &["show"]);
    assert!(
        text.contains("agent removes the section, then runs: adr plan"),
        "{}",
        text
    );
}

#[test]
fn a_heading_an_agent_wrote_twice_in_a_file_keeps_its_move() {
    let dir = repo(&format!(
        "# Apple\n\nThe kitchen and its apples.\n\n{}",
        cut()
    ));
    let p = dir.join(F);
    let mut t = std::fs::read_to_string(&p).unwrap();
    t += "\n### Does a wedge keep its peel?\n\n### Does a wedge keep its peel?\n";
    std::fs::write(&p, t).unwrap();
    let text = said(&dir, "agent", &["plan", F]);
    assert!(
        text.contains("appears twice") && text.contains("; agent rewrites one of the headings"),
        "{}",
        text
    );
}

#[test]
fn a_heading_the_tool_wrote_into_a_second_file_is_changed_by_its_line() {
    let file = format!(
        "# Apple\n\nThe kitchen and its apples.\n\n{}{}",
        cut(),
        slice_peel()
    );
    let dir = repo(&file);
    answered(
        &dir,
        G,
        &format!(
            "# Wedge\n\nThe wedges of the kitchen.\n\n{}",
            wedge_peel("wedge")
        ),
    );
    add_line(&dir, "aliases: slices", "replaced: a slice = a wedge");
    let text = said(&dir, "agent", &["plan", F]);
    let line = text
        .lines()
        .find(|l| l.starts_with("duplicate heading: "))
        .unwrap_or_else(|| panic!("{}", text));
    assert!(
        line.ends_with("; agent rewrites the replaced line, then writes the question"),
        "{}",
        line
    );
    let check = said(&dir, "agent", &["check"]);
    assert!(
        check.contains("; agent rewrites the replaced line, then writes the question")
            && !check.contains("rewrites one of the sections"),
        "{}",
        check
    );
}

#[test]
fn a_retire_held_by_a_depends_line_alone_is_cleared_on_that_line() {
    let file = format!(
        "# Apple\n\nThe kitchen and its apples.\n\n{}{}",
        cut(),
        q(
            "Does the kitchen weigh a slice?",
            "slice",
            "A slice is sold by weight."
        )
    );
    let dir = repo(&file);
    add_line(&dir, "aliases: slices", "replaced: a slice = a wedge");
    said(&dir, "agent", &["plan", F]);
    said(&dir, "owner", &["approve", "adrdom/terms.md", "slice"]);
    said(&dir, "agent", &["plan", F]);
    said(&dir, "owner", &["approve", F]);
    let t = std::fs::read_to_string(dir.join(F)).unwrap();
    assert!(t.contains("### Does the kitchen weigh a wedge?"), "{}", t);

    add_line(&dir, "aliases: slices", "retired: yes");
    let text = said(&dir, "agent", &["show"]);
    let line = text
        .lines()
        .find(|l| l.contains("retired but used by"))
        .unwrap_or_else(|| panic!("{}", text));
    assert!(
        line.ends_with("; agent rewrites the depends line"),
        "{}",
        line
    );

    // The move clears it: the line moved, the approvals alone are left.
    let tf = std::fs::read_to_string(dir.join("adrdom/terms.md")).unwrap();
    let id = tf
        .split("## slice\n")
        .nth(1)
        .unwrap()
        .lines()
        .find_map(|l| l.strip_prefix("id: "))
        .unwrap()
        .to_string();
    let old = format!("depends: {}", id);
    assert_eq!(t.matches(&old).count(), 1, "{}", t);
    std::fs::write(dir.join(F), t.replace(&old, "depends: wedge")).unwrap();
    let text = said(&dir, "agent", &["show"]);
    assert!(!text.contains("retired but used by"), "{}", text);
    said(&dir, "owner", &["approve", "adrdom/terms.md", "slice"]);
    said(&dir, "owner", &["approve", F]);
    let out = adr(&dir, &["check"], &[], "");
    let all = format!("{}{}", stdout(&out), stderr(&out));
    assert!(!all.contains("retired"), "{}", all);
}

#[test]
fn a_retire_held_by_a_word_in_the_text_keeps_its_move() {
    let file = format!(
        "# Apple\n\nThe kitchen and its apples.\n\n{}{}",
        cut(),
        slice_peel()
    );
    let dir = repo(&file);
    add_line(&dir, "aliases: slices", "retired: yes");
    let text = said(&dir, "agent", &["show"]);
    let line = text
        .lines()
        .find(|l| l.contains("retired but used by"))
        .unwrap_or_else(|| panic!("{}", text));
    assert!(
        line.ends_with("; agent rewrites the entry of \"slice\", then writes the question"),
        "{}",
        line
    );
}

#[test]
fn a_heading_the_tool_wrote_beside_one_an_agent_wrote_keeps_its_move() {
    let file = format!(
        "# Apple\n\nThe kitchen and its apples.\n\n{}{}",
        cut(),
        slice_peel()
    );
    let dir = repo(&file);
    let p = dir.join(F);
    let mut t = std::fs::read_to_string(&p).unwrap();
    t += "\n### Does a wedge keep its peel?\n";
    std::fs::write(&p, t).unwrap();
    add_line(&dir, "aliases: slices", "replaced: a slice = a wedge");
    let text = said(&dir, "agent", &["plan", F]);
    let line = text
        .lines()
        .find(|l| l.contains("appears twice"))
        .unwrap_or_else(|| panic!("{}", text));
    assert!(
        line.ends_with("; agent rewrites one of the headings"),
        "{}",
        line
    );
}
