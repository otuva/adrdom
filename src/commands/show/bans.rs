//! `adr show --bans`: every phrase banned now, computed from the ledger and
//! so under a flag (per "Does a command keep a computed view under a flag?",
//! 297c6a8f A). The repository holds the hash of a phrase alone (per "What
//! does the repository hold of a banned phrase?", 375a51df A): a line names a
//! ban by the opening of its hash and says what stands beside it, never the
//! phrase.
use super::Records;
use crate::banned::{self, Entry};
use crate::msg;
use crate::out::Line;

/// A phrase banned now, by its hash.
pub(crate) struct Ban {
    pub(crate) hash: String,
    /// What is said of it beside its name.
    pub(crate) says: String,
}

impl Ban {
    pub(crate) fn name(&self) -> &str {
        banned::opening(&self.hash)
    }

    pub(crate) fn line(&self) -> Line {
        record(msg::show_ban(self.name(), &self.says))
    }
}

pub(crate) fn bans(r: &Records) -> Vec<Ban> {
    banned::rows(&r.led)
        .into_iter()
        .map(|row| {
            let Entry { words, term, .. } = Entry::read(&row.hash, &row.detail);
            let term = term.map(|id| r.names().get(&id).cloned().unwrap_or(id));
            let day = row.time.split('T').next().unwrap_or_default();
            Ban {
                says: msg::ban_says(day, words, term.as_deref()),
                hash: row.hash.clone(),
            }
        })
        .collect()
}

/// The line printed with no phrase banned.
pub(crate) fn no_bans() -> Line {
    record(msg::show_nothing_is_banned())
}

/// The lines `adr show --bans` prints.
pub(super) fn lines(r: &Records) -> Vec<Line> {
    let bans = bans(r);
    if bans.is_empty() {
        return vec![no_bans()];
    }
    bans.iter().map(Ban::line).collect()
}

fn record(text: String) -> Line {
    Line::Record { depth: 0, text }
}
