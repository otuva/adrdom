//! The `/tree` route: every topic file as the tree `adr show <file> --tree`
//! prints, each question under the question it stands on, with what stands
//! on it in every file. The lines are the command's (`show::tree_file_lines`),
//! drawn by `html::tree` and nested by their depth (per "Does the ui
//! render what the commands print?", a9e9e370 A); the page walks no depends
//! line of its own.
use super::html::{banner, esc, lines_of, page, plural, st};
use crate::commands::show::{self, Records};
use crate::out::Line;

/// The anchor of a topic file's tree on the page.
fn anchor(rel: &str) -> String {
    let name = rel.rsplit('/').next().unwrap_or(rel);
    format!("t-{}", name.strip_suffix(".md").unwrap_or(name))
}

pub(super) fn render_tree(r: &Records, last: &[Line]) -> String {
    let mut body = banner(last);
    body.push_str("<header class=\"lead\">\n<h1>Tree</h1>\n");
    body.push_str(
        "<p class=\"summary\">Each question under the question it stands on.</p>\n</header>\n",
    );
    let trees: Vec<(&crate::record::RecordFile, Vec<Line>)> = r
        .topic_files
        .iter()
        .map(|rf| (rf, show::tree_file_lines(r, rf)))
        .collect();
    let questions = |lines: &[Line]| {
        let mut ids: Vec<&str> = lines
            .iter()
            .filter_map(|l| match l {
                Line::Entry { entry, .. } => Some(entry.id.as_deref().unwrap_or(&entry.name)),
                _ => None,
            })
            .collect();
        ids.sort();
        ids.dedup();
        ids.len()
    };
    body.push_str("<nav class=\"topics\">\n");
    for (rf, lines) in &trees {
        body.push_str(&format!(
            "<a href=\"#{}\">{} <span class=\"n\">{}</span></a>\n",
            esc(&anchor(&rf.rel)),
            esc(rf.topic.as_deref().unwrap_or(&rf.rel)),
            questions(lines)
        ));
    }
    body.push_str("</nav>\n");
    for (rf, lines) in &trees {
        body.push_str(&format!(
            "<article class=\"topic\" id=\"{}\">\n<h2>{}</h2>\n",
            esc(&anchor(&rf.rel)),
            esc(rf.topic.as_deref().unwrap_or(&rf.rel))
        ));
        // The status line of the file as the overview shows it, then its
        // nodes.
        let (status, nodes) = match lines.split_first() {
            Some((first @ Line::Status { .. }, rest)) => (Some(first), rest),
            _ => (None, lines.as_slice()),
        };
        if let Some(status) = status {
            body.push_str(&format!(
                "<div class=\"path state done\">{} <span class=\"n\">{}</span></div>\n",
                st(status, false, None),
                plural(questions(nodes), "question", "questions")
            ));
        }
        body.push_str(&lines_of(nodes, &rf.rel));
        body.push_str("</article>\n");
    }
    page("Tree", "/tree", &body, true)
}
