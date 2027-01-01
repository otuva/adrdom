//! `adr show --bans`: every phrase banned now, computed from the ledger and
//! so under a flag (per "Does a command keep a computed view under a flag?",
//! 297c6a8f A). The repository holds the hash of a phrase alone (per "What
//! does the repository hold of a banned phrase?", 375a51df A): a line says
//! what stands beside it, never the phrase.
use super::Records;
use crate::banned::{self, Entry};
use crate::msg;
use crate::out::Line;

pub(crate) fn bans(r: &Records) -> Vec<Line> {
    let record = |text| Line::Record { depth: 0, text };
    let lines: Vec<Line> = banned::rows(&r.led)
        .into_iter()
        .map(|row| {
            let Entry { words, term, .. } = Entry::read(&row.hash, &row.detail);
            let term = term.map(|id| r.names().get(&id).cloned().unwrap_or(id));
            let day = row.time.split('T').next().unwrap_or_default();
            record(msg::show_ban(day, words, term.as_deref()))
        })
        .collect();
    if lines.is_empty() {
        return vec![record(msg::show_nothing_is_banned())];
    }
    lines
}
