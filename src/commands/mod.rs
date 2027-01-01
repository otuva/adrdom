pub mod answer;
pub mod approve;
pub mod ban;
pub mod check;
pub mod install;
pub mod plan;
pub mod read;
pub mod serve;
pub mod show;
pub mod unban;
pub mod uninstall;

/// Per "Does a command that writes the record run in a satellite?" (no): in a
/// satellite, prints the refusal naming the primary's path and returns true.
/// The caller returns 1 before it reads or writes anything.
pub(crate) fn refused_in_satellite(
    root: &std::path::Path,
    cmd: crate::rules::Command,
    args: &[&str],
    actor: crate::msg::Actor,
) -> bool {
    use crate::rules::Command;
    let Some(primary) = crate::satellite::primary_of(root) else {
        return false;
    };
    // The move runs from the primary, so the file the command names is
    // printed from the primary's root when it lies inside it (the other
    // arguments, the entry of approve, as given).
    let mut shown: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    if matches!(cmd, Command::Plan | Command::Approve) {
        if let (Some(file), Ok(record)) = (
            shown.first_mut(),
            std::fs::canonicalize(crate::repo::main_root(root).join(&primary)),
        ) {
            if let Ok(abs) = crate::satellite::absolute(std::path::Path::new(file.as_str())) {
                if let Ok(inside) = abs.strip_prefix(&record) {
                    *file = crate::satellite::relative_path(&record, &record.join(inside));
                }
            }
        }
    }
    let shown: Vec<&str> = shown.iter().map(String::as_str).collect();
    crate::out::eprint_stop(
        cmd,
        &crate::msg::record_elsewhere(
            cmd.as_str(),
            &shown,
            actor,
            &crate::satellite::from_checkout(root, &primary),
        ),
    );
    true
}

/// Prints what an act of `ban` or `unban` came to and gives its exit code:
/// one line per event, and on standard error the finding on each line of the
/// input that gave nothing, or what stopped the act (per "What does a writing
/// command print?", 8846f6d1 A).
fn print_outcome(result: Result<crate::actions::Outcome, crate::actions::Stops>) -> i32 {
    match result {
        Ok(outcome) => {
            crate::out::print_events(&outcome.events);
            crate::out::eprint(&outcome.input_findings);
            0
        }
        Err(stops) => {
            crate::out::eprint(&stops);
            1
        }
    }
}

/// The five commands only the owner runs (matches the brief's "Commands"
/// section and `repo::owner_authorized`'s callers): the one list the Claude
/// deny entries and the Codex rules are both derived from.
pub const OWNER_COMMANDS: &[&str] = &["answer", "approve", "unban", "serve", "uninstall"];

/// The deny entries `adr install` installs into `.claude/settings.json` and
/// `adr check`'s `install` check verifies are present: three `Bash` patterns
/// per `OWNER_COMMANDS` entry, then the `Edit(adrdom/state/**)` entry
/// (Claude Code's `Edit` rule covers `Write` too; a `Write` rule never
/// matches and Claude Code warns about it). A Bash rule matches the text of
/// the command, not the program it runs: `adr <command>` is the command by
/// its name, `* adr <command>` the same after other words, and
/// `*/adr <command>` the binary run by a path (`./target/debug/adr`,
/// `~/.cargo/bin/adr`), which neither of the first two matches.
/// `check` (`commands/check/install.rs`) compares this list against the
/// entries of `.claude/settings.json` in the tool's form (`is_tool_deny_entry`)
/// by membership only, not by order, so an install with the entries in a
/// different order (or interleaved with owner-added ones) still passes.
pub fn deny_entries() -> Vec<String> {
    let mut out = Vec::new();
    for cmd in OWNER_COMMANDS {
        out.push(format!("Bash(adr {}*)", cmd));
        out.push(format!("Bash(* adr {}*)", cmd));
        out.push(format!("Bash(*/adr {}*)", cmd));
    }
    out.push("Edit(adrdom/state/**)".to_string());
    out
}

/// Whether a deny entry is in the form install writes, and so of the block
/// install owns (per "Does check hold the files install writes?", 6ef9eca6
/// A): a rule on an adr command or on adrdom/state. Every other entry is
/// the repository's own, which install and check leave alone.
pub fn is_tool_deny_entry(entry: &str) -> bool {
    entry.starts_with("Bash(adr ")
        || entry.starts_with("Bash(* adr ")
        || entry.starts_with("Bash(*/adr ")
        || entry.ends_with("(adrdom/state/**)")
}
