//! Shared page chrome: escaping, pluralization, the banner, and the page
//! frame every route renders through.
use crate::out::{self, Line};

const STYLE: &str = include_str!("../../../assets/style.css");

/// The page's one escaper: `out::esc`, the one every line renders through
/// (a control or bidirectional character is shown written out).
pub(super) fn esc(s: &str) -> String {
    out::esc(s)
}

pub(super) fn plural(n: usize, one: &str, many: &str) -> String {
    if n == 1 {
        format!("1 {}", one)
    } else {
        format!("{} {}", n, many)
    }
}

/// The lines as the page renders them, each through `out::html`, in the
/// groups a terminal shows (`out::groups`): a group with a header word is an
/// element that carries it (per "What does the tool add to the shape of what
/// it prints to a terminal?", f3c9e736 A; per "Does the ui show what the
/// terminal prints?", 7857d633 A).
pub(super) fn lines(lines: &[Line]) -> String {
    let mut s = String::new();
    for (group, run) in out::groups(&out::present(lines)) {
        let body = nested(&run);
        match group.header() {
            Some(h) => s.push_str(&format!(
                "<section class=\"group {}\"><h3>{}</h3>\n{}</section>\n",
                group.class(),
                esc(&h),
                body
            )),
            None => s.push_str(&body),
        }
    }
    s
}

/// The lines of one group, each through `out::html`; a run of nodes of a
/// tree (an entry with `tree` set) as `tree` draws it.
fn nested(run: &[&Line]) -> String {
    let mut s = String::new();
    let mut i = 0;
    while i < run.len() {
        let end = (i..run.len())
            .find(|&j| !matches!(run[j], Line::Entry { tree: true, .. }))
            .unwrap_or(run.len());
        if end > i {
            s.push_str(&tree(&run[i..end], &Tree::default()));
            i = end;
        } else {
            s.push_str(&format!("{}\n", out::html(run[i])));
            i += 1;
        }
    }
    s
}

/// The lines as `lines` renders them, for a page that shows the tree of the
/// file `home`: a node of another file says which.
pub(super) fn lines_of(all: &[Line], home: &str) -> String {
    let shown = out::present(all);
    let mut s = String::new();
    let mut i = 0;
    while i < shown.len() {
        let end = (i..shown.len())
            .find(|&j| !matches!(shown[j], Line::Entry { tree: true, .. }))
            .unwrap_or(shown.len());
        if end > i {
            s.push_str(&tree(
                &shown[i..end],
                &Tree {
                    home: Some(home),
                    ..Tree::default()
                },
            ));
            i = end;
        } else {
            s.push_str(&lines(std::slice::from_ref(shown[i])));
            i += 1;
        }
    }
    s
}

/// How `tree` draws a run of nodes.
#[derive(Default)]
pub(super) struct Tree<'a> {
    /// The file whose tree this is: a node of another file says which.
    pub(super) home: Option<&'a str>,
    /// Every node open, not the roots alone.
    pub(super) open: bool,
    /// The identifiers of the nodes that carry `tag`, and the tag.
    pub(super) tagged: &'a [String],
    pub(super) tag: &'a str,
}

/// A run of nodes of a tree as the page draws it: nested lists, a node's
/// deeper nodes in a list inside it, the same nodes at the same depths a
/// terminal draws with branches. Each node is the words of its entry laid
/// out for reading: the heading or name, the status of a question not
/// answered, the answer set its reference carries, how many nodes hang under
/// it, the file it is in when that is not `home`, then the option picked or
/// the definition, and its identifier. A node with nodes under it opens and
/// closes; a root starts open and every node under it closed. A question
/// that stands on two questions is a node under each: the page draws what
/// hangs under it once, and at each later place a link to the first.
pub(super) fn tree(run: &[&Line], how: &Tree) -> String {
    let depth_of = |l: &Line| match l {
        Line::Entry { depth, .. } => *depth,
        _ => 0,
    };
    let id_of = |l: &Line| match l {
        Line::Entry { entry, .. } => entry.id.clone(),
        _ => None,
    };
    let home = how.home;
    let anchor = |id: &str| format!("n-{}-{}", home.map(file_word).unwrap_or(""), id);
    let base = run.iter().map(|l| depth_of(l)).min().unwrap_or(0);
    let mut s = String::new();
    // The depth of each list open, outermost first, and whether its
    // current item holds a `<details>` to close.
    let mut open: Vec<(usize, bool)> = Vec::new();
    let end_item = |s: &mut String, folds: bool| {
        s.push_str(if folds {
            "</details></li>\n"
        } else {
            "</li>\n"
        });
    };
    let mut drawn: Vec<String> = Vec::new();
    let mut i = 0;
    while i < run.len() {
        let l = run[i];
        let d = depth_of(l);
        while open.last().is_some_and(|&(top, _)| top > d) {
            let (_, folds) = open.pop().unwrap();
            end_item(&mut s, folds);
            s.push_str("</ul>\n");
        }
        match open.last().copied() {
            Some((top, folds)) if top == d => {
                end_item(&mut s, folds);
                open.pop();
            }
            _ => s.push_str("<ul class=\"tree\">\n"),
        }
        let under = run[i + 1..].iter().take_while(|n| depth_of(n) > d).count();
        let id = id_of(l);
        let again = under > 0 && id.as_ref().is_some_and(|id| drawn.contains(id));
        let folds = under > 0 && !again;
        let mut words = node(l, home, if again { 0 } else { under });
        if id.as_ref().is_some_and(|id| how.tagged.contains(id)) {
            words = words.replacen(
                "</span><span class=\"tail\">",
                &format!(
                    " <span class=\"tag\">{}</span></span><span class=\"tail\">",
                    esc(how.tag)
                ),
                1,
            );
        }
        let class = node_class(l, home);
        if again {
            let first = anchor(id.as_deref().unwrap_or(""));
            s.push_str(&format!(
                "<li class=\"{} again\"><div class=\"leaf\">{}<a class=\"first\" href=\"#{}\">{} under it, shown above</a></div>",
                class,
                words,
                esc(&first),
                under
            ));
            i += under;
        } else if folds {
            let here = id.as_deref().map(&anchor).unwrap_or_default();
            s.push_str(&format!(
                "<li class=\"{}\" id=\"{}\"><details{}><summary>{}</summary>\n",
                class,
                esc(&here),
                if d == base || how.open { " open" } else { "" },
                words
            ));
            drawn.extend(id);
        } else {
            s.push_str(&format!(
                "<li class=\"{}\"><div class=\"leaf\">{}</div>",
                class, words
            ));
        }
        open.push((d, folds));
        i += 1;
    }
    while let Some((_, folds)) = open.pop() {
        end_item(&mut s, folds);
        s.push_str("</ul>\n");
    }
    s
}

/// The topic file a path names, as a node of another file says it: the
/// file's name without its directory and `.md`.
fn file_word(file: &str) -> &str {
    let name = file.rsplit('/').next().unwrap_or(file);
    name.strip_suffix(".md").unwrap_or(name)
}

fn node_class(line: &Line, home: Option<&str>) -> &'static str {
    match line {
        Line::Entry { entry, .. } => match &entry.tail {
            crate::entry::Tail::Definition(_) => "node term",
            _ if home.is_some_and(|h| h != entry.file) => "node elsewhere",
            _ => "node",
        },
        _ => "node",
    }
}

/// The words of one node: see `tree`.
fn node(line: &Line, home: Option<&str>, under: usize) -> String {
    let Line::Entry { entry, set, .. } = line else {
        return out::html(line);
    };
    let id = entry
        .id
        .as_ref()
        .map(|id| format!("<span class=\"id\">{}</span>", esc(id)))
        .unwrap_or_default();
    if entry.is_unheld() {
        return format!("<span class=\"what\">{}</span>", id);
    }
    let mut what = format!("<span class=\"name\">{}</span>", esc(&entry.name));
    if let crate::entry::Tail::Status(status) = &entry.tail {
        let name = status.name();
        let name = name.split_once(" @").map_or(name.as_str(), |(n, _)| n);
        what.push_str(&format!(
            " <span class=\"badge b-{}\">{}</span>",
            esc(name.split(' ').next().unwrap_or("")),
            esc(name)
        ));
    }
    if let Some(set) = set {
        what.push_str(&format!(" <span class=\"set\">{}</span>", esc(set)));
    }
    if under > 0 {
        what.push_str(&format!(" <span class=\"under\">{}</span>", under));
    }
    if matches!(entry.tail, crate::entry::Tail::Definition(_)) {
        what.push_str(" <span class=\"from\">term</span>");
    } else if home.is_some_and(|h| h != entry.file) || home.is_none() {
        what.push_str(&format!(
            " <span class=\"from\" title=\"{}\">{}</span>",
            esc(&entry.file),
            esc(file_word(&entry.file))
        ));
    }
    let tail = match &entry.tail {
        crate::entry::Tail::Option(t) | crate::entry::Tail::Definition(t) => {
            format!("<span class=\"tail\">{}</span>", esc(t))
        }
        _ => String::new(),
    };
    format!("<span class=\"what\">{}</span>{}{}", what, tail, id)
}

/// A status line as small badges: the status name (the version of an asked
/// question left off unless `version`) and the subject, which is `link`ed
/// when an href is given. Same words as the line `out::text` prints.
pub(super) fn st(line: &Line, version: bool, href: Option<&str>) -> String {
    let (subject, status) = match line {
        Line::Status {
            subject, status, ..
        } => (subject, status),
        Line::Entry {
            entry:
                crate::entry::Entry {
                    name,
                    tail: crate::entry::Tail::Status(status),
                    ..
                },
            ..
        } => (name, status),
        _ => return out::html(line),
    };
    let mut name = status.name();
    if !version {
        if let Some((n, _)) = name.split_once(" @") {
            name = n.to_string();
        }
    }
    let class = name.split(' ').next().unwrap_or("").to_string();
    let subject = match href {
        Some(h) => format!("<a href=\"{}\">{}</a>", h, esc(subject)),
        None => esc(subject),
    };
    format!(
        "<span class=\"st\"><span class=\"badge b-{}\">{}</span> <span class=\"subject\">{}</span></span>",
        esc(&class),
        esc(&name),
        subject
    )
}

/// What the last act printed (its events, and the findings on its input or
/// that stopped it), shown once above the page it leads to. Each line keeps
/// its own kind; the banner reads as a stop only when the act wrote nothing.
pub(super) fn banner(last: &[Line]) -> String {
    if last.is_empty() {
        return String::new();
    }
    let stopped = !last.iter().any(|l| matches!(l, Line::Event(_)));
    format!(
        "<div class=\"banner{}\">\n{}</div>\n",
        if stopped { " refused" } else { "" },
        lines(last)
    )
}

/// The neighbour lines of a question, folded under a summary that counts
/// them; the line that says no records exist stays outside the fold.
pub(super) fn neighbours(lines: &[String]) -> String {
    let none = crate::msg::show_no_records();
    let (plain, folded): (Vec<&str>, Vec<&str>) =
        lines.iter().map(|l| l.trim()).partition(|l| *l == none);
    let mut out = String::new();
    if !folded.is_empty() {
        out.push_str(&format!(
            "<details class=\"neighbours\"><summary>{}</summary><ul>",
            plural(folded.len(), "neighbour", "neighbours")
        ));
        for l in &folded {
            out.push_str(&format!("<li>{}</li>", esc(l)));
        }
        out.push_str("</ul></details>\n");
    }
    if !plain.is_empty() {
        out.push_str("<ul class=\"neighbours\">");
        for l in &plain {
            out.push_str(&format!("<li>{}</li>", esc(l)));
        }
        out.push_str("</ul>\n");
    }
    out
}

pub(super) fn forbidden_page() -> String {
    simple_page(
        "Forbidden",
        "<header class=\"lead\"><h1>This link is not valid</h1><p class=\"summary\">The server prints a new link every time it starts. Use the one from the terminal that started it.</p></header>",
    )
}

pub(super) fn simple_page(title: &str, body: &str) -> String {
    page(title, "", body, false)
}

pub(super) fn page(title: &str, current: &str, body: &str, wide: bool) -> String {
    let nav = |href: &str, label: &str| {
        if href == current {
            format!("<a href=\"{}\" aria-current=\"page\">{}</a>", href, label)
        } else {
            format!("<a href=\"{}\">{}</a>", href, label)
        }
    };
    let wide_class = if wide { " class=\"wide\"" } else { "" };
    format!(
        "<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>{title}</title><style>{style}</style></head><body{wide_class}>\n<nav class=\"bar\"><span class=\"mark\">adr</span>{home}{next}{decisions}{tree}{terms}</nav>\n<main{wide_class}>\n{body}</main>\n</body></html>\n",
        title = esc(title),
        style = STYLE,
        wide_class = wide_class,
        home = nav("/", "Overview"),
        next = nav("/next", "Answer"),
        decisions = nav("/decisions", "Decisions"),
        tree = nav("/tree", "Tree"),
        terms = nav("/terms", "Terms"),
        body = body
    )
}
