// adr: a9e9e370-7768-4a79-b67b-7fe0926b5670
//
// "Does the ui show what the terminal prints?" A: the page renders the same
// statuses, findings, moves and events the commands print, from the one
// computation; the page shows nothing the terminal cannot. At each status
// of a fixture repository every line a page shows is a line `adr show`,
// `adr show --all` or `adr check` prints for the same records, and every
// line `adr show` prints is on the overview; after an act from the page,
// the lines it shows are the lines the command prints for the same act on
// the same records, one per ledger row it wrote.
mod common;

use common::*;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

const REL: &str = "adrdom/decisions/example.md";

const TWO_QUESTIONS: &str = r#"# Example

### 1.1 What is the unit of authority called?
depends: example

Problem: names leaked into decisions.

Standard: plain words.

- A) The authoritative sentence is a decision.
  Why: plainest word.
  Costs: two nouns.
- B) The whole unit is a block.
  Why: matches predecessors.
  Costs: names a region.

### 1.2 What is the second unit called?
depends: 1.1 What is the unit of authority called?=A

Problem: naming the second unit of a decision.

Standard: plain words.

- A) The second thing is a widget.
  Why: reasons.
  Costs: costs.
- B) The second thing is a gadget.
  Why: other reasons.
  Costs: other costs.
"#;

struct Page {
    child: Child,
    port: u16,
    token: String,
}

impl Page {
    fn start(dir: &Path) -> Page {
        let mut child = scrubbed(Command::new(adr_bin()))
            .current_dir(dir)
            .args(["serve", "--port", "0"])
            .env_remove("CLAUDECODE")
            .env("ADR_OWNER_BYPASS", "1")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("adr serve should spawn");
        let mut line = String::new();
        BufReader::new(child.stdout.as_mut().unwrap())
            .read_line(&mut line)
            .unwrap();
        let rest = line
            .trim()
            .strip_prefix("open: http://127.0.0.1:")
            .expect("open line");
        let (port, token) = rest.split_once("/?t=").expect("port and token");
        Page {
            port: port.parse().unwrap(),
            token: token.to_string(),
            child,
        }
    }

    fn request(&self, head: &str, body: &str) -> (u16, String, String) {
        let mut stream = TcpStream::connect(("127.0.0.1", self.port)).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let req = format!(
            "{}\r\nHost: 127.0.0.1\r\nConnection: close\r\nCookie: adr_t={}\r\nContent-Type: application/x-www-form-urlencoded\r\nContent-Length: {}\r\n\r\n{}",
            head,
            self.token,
            body.len(),
            body
        );
        stream.write_all(req.as_bytes()).unwrap();
        let mut raw = String::new();
        stream.read_to_string(&mut raw).unwrap();
        let (head, body) = raw.split_once("\r\n\r\n").unwrap_or((raw.as_str(), ""));
        let status = head
            .split_whitespace()
            .nth(1)
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        let location = head
            .lines()
            .find_map(|l| l.strip_prefix("Location: "))
            .unwrap_or("")
            .trim()
            .to_string();
        (status, location, body.to_string())
    }

    /// The lines of the page at `path`.
    fn lines(&self, path: &str) -> Vec<String> {
        let (status, _, body) = self.request(&format!("GET {} HTTP/1.1", path), "");
        assert_eq!(status, 200, "{}", body);
        page_lines(&body)
    }

    /// Posts `form` (the token added) to `path` and returns the lines of the
    /// page the act leads to.
    fn act(&self, path: &str, form: &str) -> Vec<String> {
        let form = format!("{}&t={}", form, self.token);
        let (status, location, body) = self.request(&format!("POST {} HTTP/1.1", path), &form);
        assert_eq!(status, 302, "{}", body);
        self.lines(&location)
    }
}

impl Drop for Page {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// The lines `adr <args>` prints, each without its indent: standard output,
/// or standard error with `err`.
fn cli(dir: &Path, args: &[&str], owner: bool, err: bool) -> Vec<String> {
    let env: &[(&str, &str)] = if owner {
        &[("ADR_OWNER_BYPASS", "1")]
    } else {
        &[]
    };
    let out = adr(dir, args, env, "");
    let text = if err { stderr(&out) } else { stdout(&out) };
    text.lines()
        .map(|l| l.trim_start().to_string())
        .filter(|l| !l.is_empty())
        .collect()
}

/// The files `adr show` takes by path in `dir`: the terms file and every
/// topic file.
fn files(dir: &Path) -> Vec<String> {
    let mut files = vec!["adrdom/terms.md".to_string()];
    let mut topics: Vec<String> = std::fs::read_dir(dir.join("adrdom/decisions"))
        .map(|d| {
            d.filter_map(|e| e.ok())
                .map(|e| format!("adrdom/decisions/{}", e.file_name().to_string_lossy()))
                .filter(|f| f.ends_with(".md"))
                .collect()
        })
        .unwrap_or_default();
    topics.sort();
    files.extend(topics);
    files
}

/// Every line a command that writes nothing prints for the records of `dir`:
/// `adr show`, `adr show` of each file and `adr check`.
fn terminal(dir: &Path) -> Vec<String> {
    let mut lines = cli(dir, &["show"], false, false);
    for f in files(dir) {
        lines.extend(cli(dir, &["show", &f], false, false));
    }
    lines.extend(cli(dir, &["check"], false, false));
    lines
}

/// An entry line `<id> "<name>" <file> (<tail>)`, with the mark of a change
/// and the id left off: its name, file and tail. In the listing of its own
/// file the line holds no file, and the file here is empty.
fn entry_parts(line: &str) -> Option<(String, String, String)> {
    let bare = line
        .strip_prefix("+ ")
        .or_else(|| line.strip_prefix("- "))
        .unwrap_or(line);
    let bare = match bare.split_once(' ') {
        Some((id, rest)) if id.len() == 8 && id.chars().all(|c| c.is_ascii_hexdigit()) => rest,
        _ => bare,
    };
    let rest = bare.strip_prefix('"')?;
    let (name, rest) = rest.split_once("\" ")?;
    let (file, tail) = match rest.strip_prefix('(') {
        Some(tail) => ("", tail),
        None => rest.split_once(" (")?,
    };
    Some((
        name.to_string(),
        file.to_string(),
        tail.strip_suffix(')')?.to_string(),
    ))
}

/// The text of `html` without its tags, the entities of a page decoded.
fn page_text(html: &str) -> String {
    let mut text = String::new();
    let mut in_tag = false;
    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            c if !in_tag => text.push(c),
            _ => {}
        }
    }
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

/// The text of a line of a question's body or of the lines under its heading,
/// without its label.
fn body_text(line: &str) -> Option<String> {
    let bare = line
        .strip_prefix("+ ")
        .or_else(|| line.strip_prefix("- "))
        .unwrap_or(line);
    for label in ["depends: ", "Problem: ", "Standard: ", "Why: ", "Costs: "] {
        if let Some(t) = bare.strip_prefix(label) {
            return Some(t.to_string());
        }
    }
    // An option is `- A) sentence`, behind the mark of a change if any.
    let mut option = line.strip_prefix("+ ").unwrap_or(line);
    for _ in 0..2 {
        let mut chars = option.chars();
        if let (Some(c), Some(')'), Some(' ')) = (chars.next(), chars.next(), chars.next()) {
            if c.is_ascii_uppercase() {
                return Some(chars.as_str().to_string());
            }
        }
        option = match option.strip_prefix("- ") {
            Some(rest) => rest,
            None => break,
        };
    }
    None
}

/// What the page shows of a line a command prints: an entry whose tail is a
/// status as the badge and the name (`[asked] name`), the version left off,
/// any other line as `page_words` has it.
fn page_form(line: &str) -> String {
    const STATUSES: [&str; 8] = [
        "asked",
        "not asked",
        "no body",
        "superseded",
        "withdrawn",
        "refused",
        "changed since asked",
        "answered",
    ];
    if let Some((name, _, tail)) = entry_parts(line) {
        let status = tail.split(" @").next().unwrap_or(&tail);
        if STATUSES.contains(&status) {
            return format!("[{}] {}", status, name);
        }
    }
    page_words(line)
}

/// What the page shows of an entry whose tail is the option picked: the
/// heading, the option's sentence and the badge `[answered]` of the heading
/// (the page adds the letter), as the page words of the line.
fn answered_forms(line: &str) -> Option<Vec<String>> {
    let (name, _, tail) = entry_parts(line)?;
    let status = tail.split(" @").next().unwrap_or(&tail).to_string();
    let known = [
        "asked",
        "not asked",
        "no body",
        "superseded",
        "withdrawn",
        "refused",
        "changed since asked",
    ];
    if known.contains(&status.as_str())
        || line.contains(" terms.md (")
        || line.contains("/terms.md (")
    {
        return None;
    }
    Some(vec![name.clone(), tail, format!("[answered] {}", name)])
}

/// A line of a page without the letter of an answer in its badge.
fn without_letter(line: String) -> String {
    match line.strip_prefix("[answered ") {
        Some(rest) => match rest.split_once("] ") {
            Some((_, name)) => format!("[answered] {}", name),
            None => line,
        },
        None => line,
    }
}

/// The pages the terminal's lines are compared with. The terms page is
/// compared in its own test.
const PAGES: [&str; 3] = ["/", "/next", "/decisions"];

/// What the page shows of a line the terminal prints, by kind: a status, a
/// finding or an agent's or a waiting move as text; the owner's move as the
/// form or link that makes it; a topic's heading line as the card's title.
#[derive(PartialEq)]
enum Kind {
    Owner,
    Heading,
    Text,
}

fn kind(l: &str) -> Kind {
    if is_owner_move(l) {
        Kind::Owner
    } else if l.starts_with("# ") {
        Kind::Heading
    } else {
        Kind::Text
    }
}

/// A status or a move as `show --all` prints it, not a line of a record.
fn is_status_or_move(l: &str) -> bool {
    let bare = l
        .strip_prefix("+ ")
        .or_else(|| l.strip_prefix("- "))
        .unwrap_or(l);
    bare.starts_with('[')
        || l.starts_with("agent ")
        || l.starts_with("not yet:")
        || is_owner_move(l)
}

/// Every page shows only lines the terminal prints; the overview shows every
/// line `adr show` and `adr check` print (an owner's move as its form or
/// link); and every status and move of `adr show --all` is on a page,
/// whichever, the owner's moves as the form or link that makes them and
/// never as the command's text.
fn assert_page_is_terminal(dir: &Path, page: &Page) {
    let terminal = terminal(dir);
    // A term's line holds no answer: its tail is its definition.
    let terms = cli(dir, &["show", "adrdom/terms.md"], false, false);
    let mut words: Vec<String> = terminal.iter().map(|l| page_form(l)).collect();
    for l in terminal.iter().filter(|l| !terms.contains(l)) {
        words.extend(answered_forms(l).unwrap_or_default());
    }
    let mut every_page: Vec<String> = Vec::new();
    let mut bodies = String::new();
    for path in PAGES {
        let (status, _, body) = page.request(&format!("GET {} HTTP/1.1", path), "");
        assert_eq!(status, 200, "{}", body);
        assert!(
            !body.contains("class=\"move owner\""),
            "{} shows an owner move as text",
            path
        );
        for l in page_lines(&body).into_iter().map(without_letter) {
            assert!(
                words.contains(&l),
                "{} shows {:?}, which no command prints: {:#?}",
                path,
                l,
                terminal
            );
            every_page.push(l);
        }
        bodies.push_str(&body);
    }
    let (_, _, overview_body) = page.request("GET / HTTP/1.1", "");
    let overview: Vec<String> = page_lines(&overview_body)
        .into_iter()
        .map(without_letter)
        .collect();
    let mut owed = cli(dir, &["show"], false, false);
    owed.extend(cli(dir, &["check"], false, false));
    for l in owed {
        match kind(&l) {
            Kind::Owner => assert_owner_move_shown(&l, &overview_body),
            Kind::Heading => {}
            // A line of a question's body is shown by the page that asks
            // it, as the question's text; any other line is on the overview.
            Kind::Text => match body_text(&l) {
                Some(text) => assert!(
                    page_text(&bodies).contains(&text),
                    "no page shows the body line {:?}",
                    l
                ),
                None => assert!(
                    overview.contains(&page_form(&l)),
                    "/ lacks {:?}: {:#?}",
                    l,
                    overview
                ),
            },
        }
    }
    let mut shown_files = Vec::new();
    for f in files(dir) {
        shown_files.extend(cli(dir, &["show", &f], false, false));
    }
    for l in shown_files.iter().filter(|l| !terms.contains(l)) {
        if let Some(forms) = answered_forms(l) {
            let badge = forms.last().unwrap();
            assert!(
                every_page.contains(badge),
                "no page shows {:?} of {:?}: {:#?}",
                badge,
                l,
                every_page
            );
        }
    }
    for l in shown_files
        .into_iter()
        .filter(|l| is_status_or_move(l) || page_form(l).starts_with('['))
    {
        match kind(&l) {
            Kind::Owner => assert_owner_move_shown(&l, &bodies),
            _ => assert!(
                every_page.contains(&page_form(&l)),
                "no page shows {:?}: {:#?}",
                l,
                every_page
            ),
        }
    }
}

fn ledger_rows(dir: &Path) -> usize {
    std::fs::read_to_string(dir.join("adrdom/state/ledger.tsv"))
        .unwrap_or_default()
        .lines()
        .count()
}

/// A repository with the terms approved and the two questions written and
/// planned, the plan awaiting the owner's approval.
fn draft() -> common::TestRepo {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_terms_with(&dir, &["decision", "example"]);
    write_record(&dir, REL, TWO_QUESTIONS);
    plan_record(&dir, REL);
    dir
}

// The terms page is the page of the terms file: every line it shows is a
// line `adr show adrdom/terms.md` prints.
#[test]
fn the_terms_page_shows_what_the_terminal_prints_of_the_terms_file() {
    // adr: a9e9e370-7768-4a79-b67b-7fe0926b5670
    let dir = draft();
    let page = Page::start(&dir);
    let printed = cli(&dir, &["show", "adrdom/terms.md"], false, false);
    let shown = page.lines("/terms");
    for l in &shown {
        assert!(
            printed.contains(l),
            "/terms shows {:?}, which no command prints: {:#?}",
            l,
            printed
        );
    }
}

// adr: 0ccc4bce-6254-46cf-9880-1a61973bccf0
#[test]
fn every_page_shows_what_the_terminal_prints_at_each_status() {
    // adr: a9e9e370-7768-4a79-b67b-7fe0926b5670
    let dir = draft();
    let page = Page::start(&dir);

    // A plan awaiting approval: the owner's approve move, and the change.
    let show = cli(&dir, &["show"], false, false);
    assert!(
        show.contains(&format!("owner runs: adr approve {}", REL)),
        "{:?}",
        show
    );
    assert_page_is_terminal(&dir, &page);

    // Approved and asked: the owner's answer move, and what waits.
    let approve = adr(&dir, &["approve", REL], &[("ADR_OWNER_BYPASS", "1")], "");
    assert!(approve.status.success(), "{}", stderr(&approve));
    assert_page_is_terminal(&dir, &page);
    assert!(
        page.lines("/next")
            .iter()
            .any(|l| l.starts_with("not yet: ")),
        "{:#?}",
        page.lines("/next")
    );

    // Answered and untested: check's count line is on the page.
    let id = extract_ids(&std::fs::read_to_string(dir.join(REL)).unwrap())[0].clone();
    assert!(adr_answer(&dir, &id, "A").status.success());
    let check = cli(&dir, &["check"], false, false);
    assert!(
        check
            .iter()
            .any(|l| l == "1 answered decision no tracked file holds the tie of; adr show --all"),
        "{:?}",
        check
    );
    assert_page_is_terminal(&dir, &page);
    let overview = page.lines("/");
    for l in &check {
        assert!(overview.contains(l), "/ lacks check's {:?}", l);
    }

    // A refused question: its status and the agent's move on it are on the
    // page.
    let ids = extract_ids(&std::fs::read_to_string(dir.join(REL)).unwrap());
    let refused = adr_answer(&dir, &ids[1], "refuse");
    assert!(refused.status.success(), "{}", stderr(&refused));
    let show = cli(&dir, &["show", REL], false, false);
    assert!(show.iter().any(|l| l.ends_with(" (refused)")), "{:?}", show);
    assert!(
        show.iter().any(|l| l == "agent rewrites the plan"),
        "{:?}",
        show
    );
    assert_page_is_terminal(&dir, &page);

    // A finding: a loaded word in a new draft is check's note on the page.
    write_record(
        &dir,
        "adrdom/decisions/other.md",
        "# Other\n\n### Does the example hold?\ndepends: example\n\nProblem: the example currently breaks.\n\nStandard: s.\n\n- A) Yes.\n  Why: w.\n  Costs: c.\n- B) No.\n  Why: w.\n  Costs: c.\n",
    );
    let check = cli(&dir, &["check"], false, false);
    assert!(check.iter().any(|l| l.contains("currently")), "{:?}", check);
    assert_page_is_terminal(&dir, &page);
}

#[test]
fn an_act_from_the_page_shows_the_lines_the_command_prints() {
    // adr: a9e9e370-7768-4a79-b67b-7fe0926b5670
    // Two repositories with the same records: one acts from the page, the
    // other from the terminal.
    let on_page = draft();
    let in_terminal = draft();
    let page = Page::start(&on_page);

    let before = ledger_rows(&on_page);
    let shown = page.act("/approve", &format!("file={}", REL));
    let printed = cli(&in_terminal, &["approve", REL], true, false);
    assert!(!printed.is_empty());
    assert_eq!(
        &shown[..printed.len()],
        &printed[..],
        "the page leads with the act's lines"
    );
    assert_eq!(
        printed.len(),
        ledger_rows(&on_page) - before,
        "one line per ledger row written"
    );

    let id_of =
        |dir: &Path| extract_ids(&std::fs::read_to_string(dir.join(REL)).unwrap())[0].clone();
    let (page_id, cli_id) = (id_of(&on_page), id_of(&in_terminal));

    let before = ledger_rows(&on_page);
    let shown = page.act(
        "/answer",
        &format!(
            "id={}&v={}&answer=A",
            page_id,
            current_version(&on_page, &page_id)
        ),
    );
    let printed = cli(
        &in_terminal,
        &[
            "answer",
            &format!("{}@{}", cli_id, current_version(&in_terminal, &cli_id)),
            "A",
        ],
        true,
        false,
    );
    // The answered row and the depends row of its line.
    assert_eq!(printed.len(), 2, "{:?}", printed);
    assert_eq!(&shown[..2], &printed[..]);
    assert_eq!(ledger_rows(&on_page) - before, 2);

    // A stop: the same answer again, the same findings both ways.
    let shown = page.act(
        "/answer",
        &format!(
            "id={}&v={}&answer=B",
            page_id,
            current_version(&on_page, &page_id)
        ),
    );
    let stopped = cli(
        &in_terminal,
        &[
            "answer",
            &format!("{}@{}", cli_id, current_version(&in_terminal, &cli_id)),
            "B",
        ],
        true,
        true,
    );
    assert!(!stopped.is_empty());
    let shown: Vec<String> = shown
        .into_iter()
        .take(stopped.len())
        .map(|l| l.replace(&page_id, &cli_id))
        .collect();
    assert_eq!(shown, stopped);
}

/// Each entry of a tree on the page at `path`: how many lists it is nested
/// in, less one, and its identifier.
fn page_tree(page: &Page, path: &str) -> Vec<(usize, String)> {
    let (status, _, body) = page.request(&format!("GET {} HTTP/1.1", path), "");
    assert_eq!(status, 200, "{}", body);
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut rest = body.as_str();
    while let Some(i) = rest.find('<') {
        rest = &rest[i..];
        if rest.starts_with("<ul class=\"tree\">") {
            depth += 1;
        } else if rest.starts_with("</ul>") && depth > 0 {
            depth -= 1;
        } else if depth > 0 && rest.starts_with("<span class=\"id\">") {
            let id = &rest["<span class=\"id\">".len()..];
            out.push((depth - 1, id[..id.find('<').unwrap()].to_string()));
        }
        rest = &rest[1..];
    }
    out
}

// adr: a9e9e370-7768-4a79-b67b-7fe0926b5670
// adr: 297c6a8f-227d-4e31-9132-7cd6ff7ac3ad
//
// The tree page nests, for each topic file, the entries `adr show <file>
// --tree` prints, each as deep as the command indents it: the page draws the
// tree from the command's lines.
#[test]
fn the_tree_page_nests_the_nodes_show_prints_under_the_flag() {
    let dir = init_repo();
    assert!(adr(&dir, &["install"], &[], "").status.success());
    approve_terms_with(&dir, &["decision", "example"]);
    write_record(&dir, REL, TWO_QUESTIONS);
    plan_record(&dir, REL);
    approve_record(&dir, REL);
    let shown = stdout(&adr(&dir, &["show", REL, "--tree"], &[], ""));
    let printed: Vec<(usize, String)> = shown
        .lines()
        .filter(|l| {
            l.split_whitespace()
                .next()
                .is_some_and(|w| w.len() == 8 && w.chars().all(|c| c.is_ascii_hexdigit()))
        })
        .map(|l| {
            (
                (l.len() - l.trim_start().len()) / 2,
                l.split_whitespace().next().unwrap().to_string(),
            )
        })
        .collect();
    assert_eq!(
        printed.iter().map(|(d, _)| *d).collect::<Vec<_>>(),
        vec![0, 1],
        "{}",
        shown
    );
    let page = Page::start(&dir);
    assert_eq!(page_tree(&page, "/tree"), printed, "{}", shown);
}

// adr: a9e9e370-7768-4a79-b67b-7fe0926b5670
// adr: 796a2544-43e5-43db-b5d3-8a4e737ec9c6
//
// Under a question of a plan that is not answered and has a supersedes
// line, the overview draws the tree `adr show <question> --tree` prints for
// the line: the decision it names and under it the current decision
// standing on it, which the line leaves out and the page says so.
#[test]
fn the_overview_draws_what_an_open_question_takes_out_of_force() {
    let dir = draft();
    approve_record(&dir, REL);
    let path = dir.join(REL);
    let ids = extract_ids(&std::fs::read_to_string(&path).unwrap());
    for id in &ids[..2] {
        assert!(adr_answer(&dir, id, "A").status.success());
    }
    let mut text = std::fs::read_to_string(&path).unwrap();
    text.push_str(
        "\n### 1.3 What is the third unit called?\ndepends: example\nsupersedes: 1.1 What is the unit of authority called?\n\nProblem: naming the third unit of a decision.\n\nStandard: plain words.\n\n- A) The third thing is a cog.\n  Why: reasons.\n  Costs: costs.\n- B) The third thing is a pin.\n  Why: other reasons.\n  Costs: other costs.\n",
    );
    std::fs::write(&path, text).unwrap();
    let shown = stdout(&adr(
        &dir,
        &["show", "1.3 What is the third unit called?", "--tree"],
        &[],
        "",
    ));
    let printed: Vec<(usize, String)> = shown
        .lines()
        .skip_while(|l| *l != "supersedes:")
        .skip(1)
        .take_while(|l| l.starts_with(' '))
        .map(|l| {
            (
                (l.len() - l.trim_start().len()) / 2 - 1,
                l.split_whitespace().next().unwrap().to_string(),
            )
        })
        .collect();
    assert_eq!(
        printed,
        vec![(0, ids[0][..8].to_string()), (1, ids[1][..8].to_string())],
        "{}",
        shown
    );
    let page = Page::start(&dir);
    let (status, _, body) = page.request("GET / HTTP/1.1", "");
    assert_eq!(status, 200, "{}", body);
    let at = body.find("<div class=\"falls\">").expect(&body);
    let block = &body[at..at + body[at..].find("</div>\n</div>").unwrap_or(body.len() - at)];
    let mut drawn = Vec::new();
    let mut depth = 0usize;
    let mut rest = block;
    while let Some(i) = rest.find('<') {
        rest = &rest[i..];
        if rest.starts_with("<ul class=\"tree\">") {
            depth += 1;
        } else if rest.starts_with("</ul>") && depth > 0 {
            depth -= 1;
        } else if depth > 0 && rest.starts_with("<span class=\"id\">") {
            let id = &rest["<span class=\"id\">".len()..];
            drawn.push((depth - 1, id[..id.find('<').unwrap()].to_string()));
        }
        rest = &rest[1..];
    }
    assert_eq!(drawn, printed, "{}", block);
    assert!(
        block.contains("2 decisions, 1 not on the line"),
        "{}",
        block
    );
    assert_eq!(block.matches(" apart\"").count(), 1, "{}", block);
}
