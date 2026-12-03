//! The `/terms` route: every entry of the terms file with its status line
//! and the decisions that stand on it, a filter box, and the approval of
//! the file with the change it signs above its button.
use super::html::{banner, esc, page, plural, st};
use crate::commands::show::{self, Records};
use crate::out::{self, Line, Status};
use crate::repo;

pub(super) fn render_terms(r: &Records, last: &[Line], token: &str) -> String {
    let mut body = banner(last);
    body.push_str("<header class=\"lead\">\n<h1>Terms</h1>\n");

    let Some(tf) = &r.terms_file else {
        // The finding `show` prints for a terms file that cannot be read.
        match r.terms_unreadable_finding() {
            Some(l) => body.push_str(&format!("{}\n", out::html(&l))),
            None => body.push_str(&format!(
                "{}\n",
                out::html(&out::refusal(
                    crate::rules::Command::Show,
                    &crate::msg::read_failed(
                        repo::TERMS_PATH,
                        "no such file",
                        crate::msg::Next::agent(crate::msg::Act::Rewrites(crate::msg::Part::Path))
                    ),
                ))
            )),
        }
        body.push_str("</header>\n");
        return page("Terms", "/terms", &body, false);
    };

    let (file_status, report) = show::terms_report(r, tf);
    let summary = format!(
        "{} in {}.",
        plural(tf.terms.len(), "term", "terms"),
        esc(repo::TERMS_PATH)
    );
    body.push_str(&format!("<p class=\"summary\">{}</p>\n", summary));
    let st_line = Line::Status {
        subject: repo::TERMS_PATH.to_string(),
        status: Status::File(file_status),
        mark: None,
    };
    body.push_str(&format!(
        "<div class=\"state {}\">{}</div>\n",
        if file_status.awaits_approval() {
            "waiting"
        } else {
            "done"
        },
        st(&st_line, false, None)
    ));

    body.push_str("<div class=\"tools\">");
    body.push_str(
        "<input class=\"filter\" type=\"search\" placeholder=\"Filter by word, alias, or definition\" aria-label=\"Filter terms\">",
    );
    body.push_str("</div>\n");
    body.push_str(&super::overview::terms_moves(
        r,
        tf,
        &report.moves,
        "Approve the terms",
        token,
    ));
    body.push_str("</header>\n");

    if !report.findings.is_empty() {
        let fl: Vec<Line> = report.findings.iter().cloned().map(Line::Finding).collect();
        body.push_str(&format!(
            "<div class=\"failures\">\n{}</div>\n",
            super::html::lines(&fl)
        ));
    }

    // The lines `adr show adrdom/terms.md` prints of the entries: each
    // entry, and the lines of its change under it; first a change of the
    // file as a whole.
    let listed: Vec<Line> = show::terms_file_lines(r, tf, file_status, false)
        .into_iter()
        .skip(1)
        .collect();
    let starts = |l: &Line| matches!(l, Line::Entry { .. } | Line::Status { .. });
    let first = listed.iter().position(starts).unwrap_or(listed.len());
    body.push_str(&super::html::lines(&listed[..first]));
    body.push_str("<ul class=\"terms-list\" id=\"terms\">\n");
    for (i, l) in listed[first..].iter().enumerate() {
        let name = match l {
            Line::Entry { entry, .. } => Some(&entry.name),
            Line::Status { subject, .. } => Some(subject),
            _ => None,
        };
        if let Some(name) = name {
            if i > 0 {
                body.push_str("</li>\n");
            }
            let t = tf.terms.iter().find(|t| &t.name == name);
            let data_k = match t {
                Some(t) => format!("{} {} {}", t.name, t.aliases.join(", "), t.definition),
                None => name.clone(),
            }
            .to_lowercase();
            body.push_str(&format!(
                "<li{} data-k=\"{}\">",
                if t.is_some_and(|t| t.retired) {
                    " class=\"retired\""
                } else {
                    ""
                },
                esc(&data_k)
            ));
        }
        body.push_str(&format!("{}\n", out::html(l)));
    }
    if first < listed.len() {
        body.push_str("</li>\n");
    }
    body.push_str("</ul>\n");
    body.push_str("<p class=\"no-match\" id=\"no-match\" hidden>No term matches.</p>\n");
    body.push_str(
        r#"<script>
(function(){var f=document.querySelector('input.filter'),items=[].slice.call(document.querySelectorAll('#terms li')),none=document.getElementById('no-match');
f.addEventListener('input',function(){var q=f.value.trim().toLowerCase(),n=0;items.forEach(function(li){var hit=!q||li.dataset.k.indexOf(q)>=0;li.hidden=!hit;if(hit)n++;});none.hidden=n>0;});})();
</script>
"#,
    );

    page("Terms", "/terms", &body, false)
}
