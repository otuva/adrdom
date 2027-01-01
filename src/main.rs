use adr::commands;
use adr::version::VERSION;
use clap::{CommandFactory, FromArgMatches, Parser, Subcommand};
use std::path::PathBuf;

/// adr: a control layer between AI coding agents and a repository.
#[derive(Parser)]
#[command(
    name = "adr",
    about = "A control layer between AI coding agents and a repository"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Put the hooks and the brief into this repository
    Install {
        /// Also write the deny entries in .claude/settings.json against the owner's commands
        #[arg(long)]
        claude: bool,
        /// Also write .codex/rules/adrdom.rules against the owner's commands
        #[arg(long)]
        codex: bool,
        /// Also fetch the embedding model and the onnxruntime library into the user cache
        #[arg(long)]
        planning: bool,
        /// Make the git repository at this path a satellite of this one
        #[arg(long, conflicts_with_all = ["claude", "codex", "planning"])]
        satellite: Option<PathBuf>,
    },
    /// Owner: remove what install wrote outside adrdom/
    Uninstall {
        /// Drop the row of the satellite no longer at this path, and remove nothing else
        #[arg(long)]
        satellite: Option<PathBuf>,
    },
    /// Plan a topic file and print the next move
    Plan {
        /// The topic file, adrdom/decisions/<topic>.md
        topic_file: PathBuf,
    },
    /// Compare every current decision with its neighbours
    Read,
    /// Owner: approve a topic file and ask its questions, a terms entry or a blame file
    Approve {
        /// A topic file, adrdom/terms.md, or a blame file under adrdom/blame
        file: PathBuf,
        /// For adrdom/terms.md: the one entry to approve, as `adr show` names it
        entry: Option<String>,
    },
    /// Owner: answer a question with a letter or refuse
    Answer {
        /// The question, as `adr show` prints it: <id>@<version>
        id: String,
        /// The letter of the option picked, or the word refuse
        letter: String,
    },
    /// Print what the arguments name, or what has a move
    Show {
        /// An identifier or the opening of one, a heading, a term, a topic, a file approve takes, or words
        args: Vec<String>,
        /// Every match or move, not the first ten
        #[arg(long)]
        all: bool,
        /// Each unanswered question's neighbours, with the agent's line and the reader's word
        #[arg(long)]
        neighbours: bool,
        /// For a blame file: how many rows each question names, and how many none does
        #[arg(long)]
        questions: bool,
        /// Every word the reader gave on each neighbour, with its reason
        #[arg(long)]
        reader: bool,
        /// What each thing named stands on and what stands on it, to the end, as a tree
        #[arg(long)]
        tree: bool,
        /// Every phrase banned now: the day, how many words it holds and its term
        #[arg(long, conflicts_with_all = ["args", "all", "neighbours", "questions", "reader", "tree"])]
        bans: bool,
    },
    /// Ban phrases read from stdin, one a line
    Ban {
        /// The term the banned phrases belong to, by name or alias, any case
        #[arg(long, conflicts_with = "rebuild")]
        term: Option<String>,
        /// Rewrite the ban list from the ledger; reads nothing, bans nothing new
        #[arg(long)]
        rebuild: bool,
    },
    /// Owner: unban phrases read from stdin, one a line
    Unban,
    /// Owner: serve the owner's page on 127.0.0.1
    Serve {
        #[arg(long, default_value_t = 7357)]
        port: u16,
    },
    /// Run the checks the hooks run
    Check {
        /// Judge the files as staged for the commit, not as on disk
        #[arg(long, conflicts_with = "push")]
        staged: bool,
        /// For the commit-msg hook: look for banned phrases in this message file
        #[arg(long, conflicts_with_all = ["push", "staged", "since"])]
        message: Option<PathBuf>,
        /// Also fail when a ledger line present at <commit> is gone
        #[arg(long, conflicts_with = "push")]
        since: Option<String>,
        /// For the pre-push hook: fail when the push would drop a ledger line
        #[arg(long)]
        push: bool,
    },
}

fn main() {
    // fastembed lets `HF_HOME` override the cache directory it is given; ours
    // is the only place the model lives, so the variable is dropped before
    // anything spawns a thread (removing it later is not thread-safe).
    std::env::remove_var("HF_HOME");
    let shown: &'static str = Box::leak(
        adr::msg::version_shown(VERSION, cfg!(feature = "owner-bypass")).into_boxed_str(),
    );
    let matches = Cli::command().version(shown).get_matches();
    let cli = Cli::from_arg_matches(&matches).unwrap_or_else(|e| e.exit());
    let code = match cli.command {
        Command::Install {
            claude,
            codex,
            planning,
            satellite,
        } => commands::install::run(claude, codex, planning, satellite),
        Command::Uninstall { satellite } => commands::uninstall::run(satellite),
        Command::Plan { topic_file } => commands::plan::run(topic_file),
        Command::Read => commands::read::run(),
        Command::Approve { file, entry } => commands::approve::run(file, entry),
        Command::Answer { id, letter } => commands::answer::run(id, letter),
        Command::Show {
            args,
            all,
            neighbours,
            questions,
            reader,
            tree,
            bans,
        } => commands::show::run(
            args,
            all,
            commands::show::Views {
                neighbours,
                questions,
                reader,
                tree,
                bans,
            },
        ),
        Command::Ban { term, rebuild } => commands::ban::run(term, rebuild),
        Command::Unban => commands::unban::run(),
        Command::Serve { port } => commands::serve::run(port),
        Command::Check {
            staged,
            message,
            since,
            push,
        } => commands::check::run(staged, message, since, push),
    };
    std::process::exit(code);
}
