//! The `/tree` route: every topic file as the tree `adr show <file> --tree`
//! prints, each question under the question it stands on, with what stands
//! on it in every file. The lines are the command's (`show::tree_file_lines`),
//! rendered through `out::html` and nested by their depth (per "Does the ui
//! render what the commands print?", a9e9e370 A); the page walks no depends
//! line of its own.
use super::html::{banner, esc, lines, page};
use crate::commands::show::{self, Records};
use crate::out::Line;

pub(super) fn render_tree(r: &Records, last: &[Line]) -> String {
    let mut body = banner(last);
    body.push_str("<header class=\"lead\">\n<h1>Tree</h1>\n");
    body.push_str(
        "<p class=\"summary\">Each question under the question it stands on.</p>\n</header>\n",
    );
    for rf in &r.topic_files {
        body.push_str("<article class=\"topic\">\n");
        body.push_str(&format!(
            "<h2>{}</h2>\n",
            esc(rf.topic.as_deref().unwrap_or(&rf.rel))
        ));
        body.push_str(&lines(&show::tree_file_lines(r, rf)));
        body.push_str("</article>\n");
    }
    page("Tree", "/tree", &body, true)
}
