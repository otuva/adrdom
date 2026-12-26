// `adr show --tree`: what each thing named stands on and what stands on it,
// level after level, each node an entry at the indent of its depth when
// piped. Every run is the real binary on a repository built with `approve`
// and `answer`.
mod common;

use common::*;
use std::path::{Path, PathBuf};

const BODY: &str = "\nProblem: p.\n\nStandard: s.\n\n- A) x.\n  Why: w.\n  Costs: c.\n- B) y.\n  Why: w.\n  Costs: c.\n";

const Q1: &str = "Is the widget red?";
const Q2: &str = "Is the widget glossy?";
const Q3: &str = "Is the widget polished?";
const Q4: &str = "Is the widget blue?";
const Q5: &str = "Is the widget hollow?";
const A: &str = "adrdom/decisions/a.md";

fn sec(heading: &str, deps: &str, sup: Option<&str>) -> String {
    let mut s = format!("\n### {}\ndepends: {}\n", heading, deps);
    if let Some(x) = sup {
        s.push_str(&format!("supersedes: {}\n", x));
    }
    s.push_str(BODY);
    s
}

fn append(path: &Path, text: &str) {
    let mut c = std::fs::read_to_string(path).unwrap();
    c.push_str(text);
    std::fs::write(path, c).unwrap();
}

fn id_of(path: &Path, heading: &str) -> String {
    let c = std::fs::read_to_string(path).unwrap();
    let at = c.find(&format!("### {}\n", heading)).unwrap();
    extract_ids(&c[at..])[0].clone()
}

fn approve(dir: &Path) -> std::process::Output {
    adr_owner(dir, &["approve", dir.join(A).to_str().unwrap()], "")
}

/// The identifier as a listed line prints it: its first 8 characters.
fn short(id: &str) -> String {
    id[..8].to_string()
}

fn show(dir: &Path, args: &[&str]) -> String {
    let mut all = vec!["show"];
    all.extend_from_slice(args);
    let out = adr(dir, &all, &[], "");
    assert!(out.status.success(), "{}", stderr(&out));
    stdout(&out)
}

/// `a.md` with `Q1` answered, `Q2` and `Q4` answered standing on it, and
/// `Q3` answered standing on `Q2`. Returns the repository and the file.
fn chain() -> (common::TestRepo, PathBuf) {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_minimal_terms(&dir, "widget");
    let path = write_record(&dir, A, &format!("# A\n{}", sec(Q1, "widget", None)));
    for (heading, on) in [(Q1, ""), (Q2, Q1), (Q3, Q2), (Q4, Q1)] {
        if !on.is_empty() {
            append(&path, &sec(heading, on, None));
        }
        let out = approve(&dir);
        assert!(out.status.success(), "{}", stderr(&out));
        let out = adr_answer(&dir, &id_of(&path, heading), "A");
        assert!(out.status.success(), "{}", stderr(&out));
    }
    (dir, path)
}

/// The lines under the label `label` of `shown`, to the next line at no
/// indent: each as its depth and the identifier or word it opens with.
fn block(shown: &str, label: &str) -> Vec<(usize, String)> {
    shown
        .lines()
        .skip_while(|l| *l != label)
        .skip(1)
        .take_while(|l| l.starts_with(' '))
        .map(|l| {
            let depth = (l.len() - l.trim_start().len()) / 2;
            (depth, l.split_whitespace().next().unwrap().to_string())
        })
        .collect()
}

// adr: 297c6a8f-227d-4e31-9132-7cd6ff7ac3ad
// adr: 8de020ad-a554-4b3a-82f5-9b0ddd254c39
// adr: d9e7a3fc-1539-4aeb-a83a-d2332e3cedee
//
// Under the flag a question prints what stands on it to the end, each
// question under the one it stands on, and what it stands on to the end.
// The first level of each is the block the whole form prints, answer sets
// included; without the flag no deeper level is printed.
#[test]
fn a_question_under_the_flag_prints_both_trees_to_the_end() {
    let (dir, path) = chain();
    let [q1, q2, q3, q4] = [Q1, Q2, Q3, Q4].map(|h| id_of(&path, h));
    let tree = show(&dir, &[&q1, "--tree"]);
    assert_eq!(
        block(&tree, "stands on it:"),
        vec![(1, short(&q2)), (2, short(&q3)), (1, short(&q4))],
        "{}",
        tree
    );
    // The flag deepens the blocks and keeps every other line of the whole
    // form: the text of the question, the option picked marked.
    assert!(tree.lines().any(|l| l == "  * - A) x."), "{}", tree);
    let whole = show(&dir, &[&q1]);
    let outside_blocks = |shown: &str| -> Vec<String> {
        shown
            .lines()
            .take_while(|l| *l != "stands on:")
            .map(str::to_string)
            .collect()
    };
    assert_eq!(outside_blocks(&tree), outside_blocks(&whole), "{}", tree);
    assert_eq!(
        block(&whole, "stands on it:"),
        vec![(1, short(&q2)), (1, short(&q4))],
        "{}",
        whole
    );
    // Upward from the last of the chain: the question it stands on, then
    // what that stands on, down to the term.
    let tree = show(&dir, &[&q3, "--tree"]);
    let up = block(&tree, "stands on:");
    assert_eq!(up.len(), 3, "{}", tree);
    assert_eq!((up[0].0, &up[0].1), (1, &short(&q2)), "{}", tree);
    assert_eq!((up[1].0, &up[1].1), (2, &short(&q1)), "{}", tree);
    assert_eq!(up[2].0, 3, "{}", tree);
    assert!(
        tree.lines()
            .any(|l| l.starts_with("      ") && l.contains("\"widget\" adrdom/terms.md")),
        "{}",
        tree
    );
    // Level one is the whole form's block, line for line.
    let level_one = |shown: &str| -> Vec<String> {
        shown
            .lines()
            .skip_while(|l| *l != "stands on:")
            .skip(1)
            .take_while(|l| l.starts_with(' '))
            .filter(|l| !l.starts_with("    "))
            .map(str::to_string)
            .collect()
    };
    assert_eq!(level_one(&tree), level_one(&show(&dir, &[&q3])), "{}", tree);
    // An answer set a depends entry carries stays on its node.
    append(&path, &sec(Q5, &format!("{}=A", Q4), None));
    let tree = show(&dir, &[Q5, "--tree"]);
    assert!(
        tree.lines()
            .any(|l| l.starts_with(&format!("  {} ", short(&q4))) && l.ends_with(" =A")),
        "{}",
        tree
    );
    assert_eq!(level_one(&tree), level_one(&show(&dir, &[Q5])), "{}", tree);
}

// adr: 796a2544-43e5-43db-b5d3-8a4e737ec9c6
// adr: 297c6a8f-227d-4e31-9132-7cd6ff7ac3ad
//
// Under a question not yet answered the supersedes line is the tree of what
// leaves force with it: the decision the line names, and under it every
// current decision standing on it, whether the line names it or not. Those
// the line leaves out are the ones approve refuses it for; once the line
// names them all the tree is the same.
#[test]
fn the_supersedes_tree_is_the_line_and_what_approve_names_as_left_out() {
    let (dir, path) = chain();
    let [q1, q2, q3, q4] = [Q1, Q2, Q3, Q4].map(|h| id_of(&path, h));
    append(&path, &sec(Q5, "widget", Some(Q1)));
    let falls = vec![
        (1, short(&q1)),
        (2, short(&q2)),
        (3, short(&q3)),
        (2, short(&q4)),
    ];
    let tree = show(&dir, &[Q5, "--tree"]);
    assert_eq!(block(&tree, "supersedes:"), falls, "{}", tree);

    let out = approve(&dir);
    assert!(!out.status.success(), "{}", stdout(&out));
    let refused = stderr(&out);
    for left_out in [Q2, Q3, Q4] {
        assert!(refused.contains(left_out), "{}", refused);
    }

    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::write(
        &path,
        text.replace(
            &format!("supersedes: {}\n", Q1),
            &format!("supersedes: {}, {}, {}, {}\n", Q3, Q1, Q4, Q2),
        ),
    )
    .unwrap();
    let out = approve(&dir);
    assert!(out.status.success(), "{}", stderr(&out));
    let tree = show(&dir, &[Q5, "--tree"]);
    assert_eq!(block(&tree, "supersedes:"), falls, "{}", tree);
    // Without the flag the line is printed flat, in its own order.
    let whole = show(&dir, &[Q5]);
    assert_eq!(
        block(&whole, "supersedes:"),
        vec![
            (1, short(&q3)),
            (1, short(&q1)),
            (1, short(&q4)),
            (1, short(&q2))
        ],
        "{}",
        whole
    );
}

// adr: 297c6a8f-227d-4e31-9132-7cd6ff7ac3ad
//
// A topic file under the flag is its status line, then each question that
// stands on no question of the file with what stands on it; a term is the
// questions whose depends line names it with what stands on each; words
// print each match as the root of what stands on it.
#[test]
fn a_file_a_term_and_words_under_the_flag_print_trees() {
    let (dir, path) = chain();
    let [q1, q2, q3, q4] = [Q1, Q2, Q3, Q4].map(|h| id_of(&path, h));
    let nodes = |shown: &str| -> Vec<(usize, String)> {
        shown
            .lines()
            .filter(|l| l.contains(" \"Is the widget") && !l.contains(" builds "))
            .map(|l| {
                let depth = (l.len() - l.trim_start().len()) / 2;
                (depth, l.split_whitespace().next().unwrap().to_string())
            })
            .collect()
    };
    let file = show(&dir, &[A, "--tree"]);
    assert!(file.lines().next().unwrap().contains(A), "{}", file);
    assert_eq!(
        nodes(&file),
        vec![
            (0, short(&q1)),
            (1, short(&q2)),
            (2, short(&q3)),
            (1, short(&q4))
        ],
        "{}",
        file
    );
    let term = show(&dir, &["widget", "--tree"]);
    assert_eq!(
        block(&term, "stands on it:"),
        vec![
            (1, short(&q1)),
            (2, short(&q2)),
            (3, short(&q3)),
            (2, short(&q4))
        ],
        "{}",
        term
    );
    let words = show(&dir, &["glossy", "--tree"]);
    assert_eq!(
        nodes(&words),
        vec![(0, short(&q2)), (1, short(&q3))],
        "{}",
        words
    );
}
