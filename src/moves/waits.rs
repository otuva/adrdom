//! What an `answer` of a question that waits is held by, and the moves that clear it.
use super::*;

/// What one question `answer` waits on, as the refusal of `answer` names it:
/// `Unanswered` with the owner's answer move once the question is asked and
/// stands as asked, `Asking` while it is not (its `moves` are what
/// `of_unasked_question` names for it), a question with no body, or a
/// refused question the plan has to drop or replace.
pub enum Waits {
    Unanswered {
        entry: Entry,
        answer: Move,
    },
    Asking {
        entry: Entry,
        report: Report,
    },
    /// No decision yet and no question to answer first: the chain it waits
    /// on ends on `refused`, a refused question.
    Stuck {
        entry: Entry,
        refused: Entry,
    },
    /// No decision yet and no body written.
    Unwritten {
        entry: Entry,
        report: Report,
    },
    RefusedTarget {
        entry: Entry,
    },
    RefusedTier {
        entry: Entry,
    },
}

/// `answer` (a letter or a refusal) of a question that waits: it stands on a
/// question of its file with no decision, or a question of a lower tier is
/// refused (per "Does answer take a question standing on a question that has no decision?" and
/// "Does a refused question hold the tiers above it?"). Every question it waits on is named, each
/// with the move that clears it: the agent's moves first, and the one owner move last.
pub fn answer_waits(
    entry: &Entry,
    rel: &str,
    waits: Vec<Waits>,
) -> (crate::msg::Said, Vec<Finding>) {
    let mut parts = Vec::new();
    let mut answer: Option<Move> = None;
    let mut refused: Vec<Entry> = Vec::new();
    let mut found: Vec<Finding> = Vec::new();
    let mut agent: Vec<Move> = Vec::new();
    let mut owner: Option<Move> = None;
    let mut unwritten: Vec<Entry> = Vec::new();
    let mut asking: Vec<Entry> = Vec::new();
    let add = |report: Report,
               found: &mut Vec<Finding>,
               agent: &mut Vec<Move>,
               owner: &mut Option<Move>| {
        for f in &report.findings {
            if !found.iter().any(|g| g.text() == f.text()) {
                found.push(f.clone());
            }
        }
        for m in report.moves {
            if m.actor() == Mover::Owner {
                owner.get_or_insert(m);
            } else if !agent.contains(&m) {
                agent.push(m);
            }
        }
    };
    let refuse_on = |e: Entry, refused: &mut Vec<Entry>| {
        if !refused.contains(&e) {
            refused.push(e);
        }
    };
    for w in waits {
        match w {
            Waits::Stuck {
                entry: e,
                refused: r,
            } => {
                parts.push(format!(
                    "{} has no decision yet and waits on the refused {}",
                    e.inline(),
                    r.inline()
                ));
                refuse_on(r, &mut refused);
            }
            Waits::Unwritten { entry: e, report } => {
                parts.push(format!("{} has no decision yet", e.inline()));
                unwritten.push(e);
                add(report, &mut found, &mut agent, &mut owner);
            }
            Waits::Asking { entry: e, report } => {
                parts.push(format!("{} has no decision yet", e.inline()));
                asking.push(e);
                add(report, &mut found, &mut agent, &mut owner);
            }
            Waits::Unanswered {
                entry: e,
                answer: m,
            } => {
                parts.push(format!("{} has no decision yet", e.inline()));
                answer = answer.or(Some(m));
            }
            Waits::RefusedTarget { entry: e } => {
                parts.push(format!(
                    "{} is refused and the question stands on it",
                    e.inline()
                ));
                refuse_on(e, &mut refused);
            }
            Waits::RefusedTier { entry: e } => {
                parts.push(format!(
                    "{} is refused and holds the tiers above it",
                    e.inline()
                ));
                refuse_on(e, &mut refused);
            }
        }
    }
    // One owner move, last: the plan's approval when a refused question has
    // to go or the plan waits for it, else the first answer owed.
    let mut clauses: Vec<Next> = Vec::new();
    clauses.extend(agent.iter().map(Move::clause));
    if !refused.is_empty() {
        clauses.push(Next::agent(Act::Rewrites(Part::Plan)));
        owner = Some(Move::new(MoveKind::Approve {
            path: rel.to_string(),
        }));
    }
    if owner.is_none() {
        owner = answer;
    }
    clauses.extend(owner.map(|m| m.clause()));
    if clauses.is_empty() {
        // No move of the questions it waits on: the act on each of them.
        if !unwritten.is_empty() {
            clauses.push(Next::agent(Act::Writes(Part::Body(unwritten.clone()))));
        }
        if !asking.is_empty() {
            clauses.push(Next::agent(Act::Rewrites(Part::Question)));
        }
    }
    // What the rules find in the files it waits on is returned apart: each
    // finding prints whole on a line of its own after the refusal's line.
    let rule = if refused.is_empty() {
        &crate::rule::ANSWER_NEEDS_LOWER_ANSWERS
    } else {
        &crate::rule::ANSWER_NEEDS_NO_REFUSED_BELOW
    };
    (
        crate::msg::said(
            rule,
            format!("{} waits: {}", entry.inline(), parts.join(", ")),
            Next::all(clauses),
        ),
        found,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bare(h: &str) -> Entry {
        Entry::bare(h, "x.md", QuestionStatus::NoBody)
    }

    #[test]
    fn answer_waits_merges_the_agent_moves_and_puts_the_owner_last() {
        let ask = |h: &str| {
            Move::new(MoveKind::WriteBodies {
                questions: vec![bare(h)],
            })
        };
        let (said, _) = answer_waits(
            &bare("heading"),
            "x.md",
            vec![
                Waits::Asking {
                    entry: bare("a"),
                    report: Report {
                        stops: Vec::new(),
                        findings: Vec::new(),
                        moves: vec![ask("a")],
                    },
                },
                Waits::Asking {
                    entry: bare("b"),
                    report: Report {
                        stops: Vec::new(),
                        findings: Vec::new(),
                        moves: vec![
                            ask("a"),
                            ask("b"),
                            Move::new(MoveKind::Approve {
                                path: "x.md".into(),
                            }),
                        ],
                    },
                },
            ],
        );
        assert_eq!(
            said.found,
            "\"heading\" x.md: [no body] waits: \"a\" x.md: [no body] has no decision yet, \"b\" x.md: [no body] has no decision yet"
        );
        assert_eq!(
            said.next.render(),
            "agent writes the body of \"a\" x.md: [no body], agent writes the body of \"b\" x.md: [no body], owner runs: adr approve x.md"
        );
    }
}
