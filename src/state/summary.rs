//! What a name on a `decisions:` line of a topic summary stands for (per "Does
//! every sentence of a topic summary come from a decision?", 11e89c94 A).

use super::is_current;
use crate::ledger::Ledger;
use crate::record::{is_uuid, RecordFile, Section};

/// What an entry of a `decisions:` line names, by its identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SummaryName {
    /// A decision of this topic file.
    Decision(String),
    /// A decision that left force.
    Left(String),
    /// No decision of this topic file.
    Unknown,
}

/// Whether `sec` of `rf` is a decision a topic summary tells: a current one,
/// or one the tool wrote in another word, which this file's approval makes
/// current.
pub fn is_told(led: &Ledger, rf: &RecordFile, sec: &Section) -> bool {
    sec.id.as_deref().is_some_and(|id| is_current(led, id))
        || crate::status::written_by_tool(led, rf, sec).is_some()
}

/// Whether `rf` holds a decision its topic summary can tell.
pub fn holds_a_decision(led: &Ledger, rf: &RecordFile) -> bool {
    rf.sections.iter().any(|sec| is_told(led, rf, sec))
}

/// What the entry `written` of a `decisions:` line of `rf` names: an
/// identifier, or the heading of a decision of the file as the agent writes
/// it.
pub fn summary_name(led: &Ledger, rf: &RecordFile, written: &str) -> SummaryName {
    let told = |i: &usize| is_told(led, rf, &rf.sections[*i]);
    if !is_uuid(written) {
        return rf
            .bearers_of(written)
            .iter()
            .copied()
            .find(told)
            .and_then(|i| rf.sections[i].id.clone())
            .map_or(SummaryName::Unknown, SummaryName::Decision);
    }
    let id = written.to_string();
    if (0..rf.sections.len())
        .filter(|&i| rf.sections[i].id.as_deref() == Some(written))
        .any(|i| told(&i))
    {
        SummaryName::Decision(id)
    } else if !is_current(led, written) && led.rows_of(written).any(|(_, r)| r.event == "answered")
    {
        SummaryName::Left(id)
    } else {
        SummaryName::Unknown
    }
}
