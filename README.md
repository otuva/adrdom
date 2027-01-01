<p align="center"><img src="docs/logo.svg" alt="adrdom" width="360"></p>

<p align="center">
  <a href="https://github.com/otuva/adrdom/actions/workflows/check.yml"><img src="https://github.com/otuva/adrdom/actions/workflows/check.yml/badge.svg" alt="check"></a>
  <a href="https://github.com/otuva/adrdom/releases/latest"><img src="https://img.shields.io/github/v/release/otuva/adrdom" alt="release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-blue" alt="license"></a>
</p>

**An adr condom between production and your AI agent.**

The agent writes the questions. Only you answer. Git hooks refuse what breaks an answer.

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/otuva/adrdom/releases/latest/download/adrdom-installer.sh | sh
cd your-repo && adr install --claude
adr show        # whose move is next; adr show <id, heading or words> finds a decision
```

<p align="center"><img src="docs/demo.gif" alt="adr demo: approve, answer, then a refused commit" width="900"></p>

## What it solves

**The agent decides while it codes.** It picks a design mid-task, changes the spec to fit, forgets the spec, or asks a question that contains its answer. You find out at review, or never.
> A behaviour with no decision is a question first. Questions have a fixed shape, no lean. The session that writes a question never builds. Owner commands refuse an agent.

**Spec and code drift apart.** Decisions live in chat and prose; nothing at commit time notices. ADRs go stale.
> Every answer is a ledger row with a hash of what you read. A decision is built once a test carries `adr: <id>`. `adr check` runs at every commit, push and in CI.

**No shared vocabulary.** Each session invents words. Secrets and names leak into the repo.
> One terms file fixes meaning, frozen at answer time. Every agent reads the brief first. Banned words are stored as hashes and scanned at every commit.

**Decisions don't see each other.** The same decision is taken twice, differently. What stands on what is nowhere.
> Every question names what it depends on and supersedes. `adr plan` embeds a new question and has the agent read it against its neighbours. `adr read` reads the current set against itself.

Limit: the hooks verify a test names the decision, not that the code follows it. The guard stops an agent that runs an owner command by mistake, not one that impersonates you.

## Install

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/otuva/adrdom/releases/latest/download/adrdom-installer.sh | sh
```

Windows: `irm https://github.com/otuva/adrdom/releases/latest/download/adrdom-installer.ps1 | iex`. From a clone: `cargo install --path .`.

Inside the repository:

```sh
adr install            # adrdom/, hooks, AGENTS.md
adr install --claude   # + deny rules in .claude/settings.json
adr install --codex    # + .codex/rules/adrdom.rules
adr install --planning # once per machine: embedding model + onnxruntime into the user cache
adr install --satellite ../api   # ../api keeps no record: its hooks and tests read this one
adr uninstall          # owner only; leaves adrdom/ and the cache
```

`--planning` refuses on Intel Macs (no onnxruntime build); everything else works there.

A hook the repository already has moves to `.githooks/<name>.own` and runs once check passes. Install stops while another hook manager holds `core.hooksPath`.

## The loop

```
agent                                      owner
  terms in adrdom/terms.md        ----->    adr approve adrdom/terms.md <name>
  headings in adrdom/decisions/<topic>.md
  adr plan <file>                 ----->    adr approve <file>  (asks the file's questions)
                                            adr answer <id>@<version> <letter>
builder
  code + a test with `adr: <id>`
  adr check at every commit and push
```

Planner and builder are never one session. A planner's commits hold only `adrdom/`. A test in a satellite counts the same. Every command ends with the next move and who makes it: `agent`, `builder`, `owner runs: <command>` or `not yet`.

## The records

A question in `adrdom/decisions/http.md`:

```
### Does the client retry a failed request?
depends: 48429496-398b-49e0-a670-4d5b5deadcae
id: de980582-c508-4d73-a581-0444e7a6d52c
terms: retry=48429496-398b-49e0-a670-4d5b5deadcae

Problem: a request that fails once fails the whole job, though the next attempt would pass.
Standard: retry with backoff, bounded.

- A) Yes.
  Why: a transient failure costs one more request, not the job.
  Costs: a request that is not idempotent may run twice.
- B) No.
  Why: every failure is seen once, where it happened.
  Costs: every transient failure fails the job.

**Answer:** A
```

```
$ adr show adrdom/decisions/http.md
[approved] Http (adrdom/decisions/http.md)
de980582-c508-4d73-a581-0444e7a6d52c "Does the client retry a failed request?" adrdom/decisions/http.md
  Yes.
```

```
$ tail -1 adrdom/state/ledger.tsv
2026-10-16T10:56:55Z	answered	de980582-c508-4d73-a581-0444e7a6d52c	7ea5a8572f03caec72701e2a0dc844652d0098528d16a6d995a043260e13296d	A	0.3.0
```

## Commands

| agent | |
|---|---|
| `plan <file>` | do the file's next step, print the move |
| `read` | read current decisions against each other |
| `show [name or words]` | the moves; a decision, term or file by id, heading, name or words |
| `show --bans` | what is banned: the opening of its hash, the day, the number of words and the term |
| `check` | what the hooks run |
| `ban` | ban the lines on stdin |

| owner | |
|---|---|
| `approve <file> [entry]` | topic file (and ask its questions), terms entry or blame file |
| `answer <id>@<version> <letter\|refuse>` | pick an option, or refuse the question |
| `serve` | owner's page on 127.0.0.1 |
| `unban` | unban the lines on stdin |
| `uninstall` | remove what install wrote outside `adrdom/` |

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Security reports: [SECURITY.md](SECURITY.md).

## License

Apache-2.0.
