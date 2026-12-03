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

/// The lines of one group, each through `out::html`. A run of nodes of a
/// tree (an entry with `tree` set) is nested lists, a node's deeper nodes in a list
/// inside its item: the page draws the branches a terminal draws, from the
/// same lines and their depths.
fn nested(run: &[&Line]) -> String {
    let mut s = String::new();
    // The depth of each list open, outermost first.
    let mut open: Vec<usize> = Vec::new();
    let close = |s: &mut String, open: &mut Vec<usize>, to: Option<usize>| {
        while open.last().is_some_and(|&top| to.is_none_or(|d| top > d)) {
            s.push_str("</li>\n</ul>\n");
            open.pop();
        }
    };
    for l in run {
        match l {
            Line::Entry {
                depth, tree: true, ..
            } => {
                close(&mut s, &mut open, Some(*depth));
                if open.last() == Some(depth) {
                    s.push_str("</li>\n<li>");
                } else {
                    s.push_str("<ul class=\"tree\">\n<li>");
                    open.push(*depth);
                }
                s.push_str(&out::html(l));
                s.push('\n');
            }
            _ => {
                close(&mut s, &mut open, None);
                s.push_str(&format!("{}\n", out::html(l)));
            }
        }
    }
    close(&mut s, &mut open, None);
    s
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
