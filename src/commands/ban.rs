use crate::actions;
use crate::msg::{self, Actor};
use crate::out;
use crate::repo;
use crate::rules::Command;
use std::io::Read;

pub fn run(term: Option<String>, rebuild: bool) -> i32 {
    let args: Vec<&str> = match &term {
        _ if rebuild => vec!["--rebuild"],
        Some(name) => vec!["--term", name],
        None => Vec::new(),
    };
    let root = match repo::find_root() {
        Some(r) => r,
        None => {
            out::eprint_stop(Command::Ban, &msg::not_a_repo("ban", &args, Actor::Agent));
            return 1;
        }
    };
    if super::refused_in_satellite(&root, Command::Ban, &args, Actor::Agent) {
        return 1;
    }
    if rebuild {
        return super::print_outcome(actions::rebuild_ban_list(&root));
    }

    // The term first: a name no term has stops before a phrase is typed.
    let under = match term.as_deref().map(|name| actions::ban_term(&root, name)) {
        Some(Err(stops)) => {
            out::eprint(&stops);
            return 1;
        }
        Some(Ok(under)) => Some(under),
        None => None,
    };
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() {
        let again = msg::after_fix_agent_runs(actions::ban_command(term.as_deref()));
        out::eprint_stop(Command::Ban, &msg::stdin_read_failed(again));
        return 1;
    }
    super::print_outcome(actions::do_ban(&root, &input, under.as_ref()))
}
