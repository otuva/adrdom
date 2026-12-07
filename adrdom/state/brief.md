# adrdom

This repository is governed by `adr`. What the code does is a decision: the option the owner picked when they answered a question.
Agents write the questions. Only the owner approves a plan and answers a question, at their own terminal.
The git hooks run `adr check` at every commit and push; check refuses what breaks a decision.

## The record

Every word the owner gave a fixed meaning is a term, and in the records it means the term only. The terms brief holds one line per term; every agent reads it before it writes a question, code or a reply:

@terms-brief.md

Ask the tool for a thing in the records instead of searching the files for it: `adr show <what>` takes an identifier or its opening, a heading, a term, a topic, a file, or words, and prints what they name.
Before a question, code or a reply on a subject, look the subject up by its words. When no question holds them, show prints the three nearest: read them before calling the subject uncovered, it may be written in other words.
A decision's id is on the `id:` line under its heading, and opens every line the tool prints of it.

A decision binds by its option sentence; Why and Costs explain it, and on a clash the option holds.
What decisions give together is decided too, and binds as each of them does. With "the kitchen cuts an apple" and "a slice keeps its peel", the apple goes to the knife unpeeled, and no question asks it. An agent that relies on such a thing names the decisions; where they leave more than one way, it is a question.
Behaviour no current decision covers is a question for the owner before it is built.
An answer fixes what the owner picked: not the word of a term in it, not where its question stands, not the file it is in. A decision never changes once answered: a later question supersedes it.
Putting the record in order is a planner's work, and it is cheap: a word, a place or a file that is wrong is put right with nothing answered again, each change approved by the owner. A question is written only for what is designed anew.
A decision that looks wrong is said in chat, never edited or worked around.

## Sessions and moves

A session that runs `adr plan` is a planner until it ends: it does not build the decisions it planned, and its commits hold only paths under `adrdom/`.
A builder is another session; it builds from the record alone.
A subagent runs under the session's identifier and carries its role. With no session identifier in the environment, no role applies.
The owner's commands are `adr approve`, `adr answer`, `adr unban`, `adr serve` and `adr uninstall`; they refuse an agent. Every other command is the agent's.

`adr show` with no argument prints what has a move. A finding is what the tool found and the one move that clears it. A move opens with who makes it:
- `agent`: make it, in the order printed.
- `builder`: another session's; leave it.
- `owner runs: <command>`: post the command in chat and stop.
- `not yet`: its turn has not come; leave it.
A refusal names what failed and the move that clears it; make that move and no other. The owner is not a way past a refusal: never change a file so that the owner's command clears it, and never ask for an approval or an answer the refusal did not name.
Never pass `--no-verify`; never edit or remove the tool's hooks.
The tool writes `adrdom/state/`; its tracked files are staged with the commit, never edited. Approve writes the `id:` and `terms:` lines, answer the `**Answer:**` line, and plan the decisions a `replaced:` line reaches.
`adr ban` bans a word the owner does not want in the repository; only the owner unbans.

## Planning

### Terms

A new word enters `adrdom/terms.md` under its `# Terms` line:

```
## <name>
definition: What the thing is, never what it does, in twenty words at most.
aliases: the other forms of the name, comma separated
```

A term's name and its definition are of one breadth: a wide name holds a wide meaning, and a narrow meaning takes a narrow name.

```
## apple
definition: The fruit of the tree Malus domestica.
aliases: apples

## golden apple
definition: An apple covered in gold.
aliases: golden apples
```

A term's identifier carries its meaning: the name, the definition and the aliases may change under it, and an alias is a form of the name, never a former name. A retired term, `retired: yes` in its entry, holds no words. A term is retired only once no question names it: the decisions naming it are superseded first. Terms are approved before any topic file that names them, one entry at a time: `owner runs: adr approve adrdom/terms.md <name>`.

When a word is wrong, or two terms are one subject, the word changes in the terms file, never in a decision. The entry takes a line for each word that decisions pair, `replaced: <word> = <word put in>`, a word of the same term or of another:

```
## slice
definition: A flat piece cut from an apple.
aliases: slices
replaced: slice = wedge
replaced: slices = wedges
```

Plan writes again, in the new word, each decision that pairs the word, with its answer and its place; the owner approves the entry, then each topic file plan wrote into.
Here `wedge` is another term and takes every decision of `slice`, and `slice` is retired once no question names it. With the entry's own name and aliases changed to `wedge` and `wedges`, the same lines rename the term. A line that ends in `; <heading>, <heading>` reaches those decisions only.

### A question

A topic file, `adrdom/decisions/<topic>.md`, holds the questions of one subject: a `# <Topic>` line, a few lines of prose, then the headings.
A heading is a `###` line and one question: "Does X ..." or "What does X ...". It asks one thing and leaves its answer open. Where the matter is which, where, how many or how much, the heading asks for the thing that does it: "What does bound the slices a customer picks?" for how many slices, "What does keep the slices?" for where. Those words at the opening of a heading assume an answer, and "and" or "or" in one asks two.
Every question holds at least one term.
Under the heading sit its lines, `depends:`, `supersedes:` and `blame:`, entries comma separated; then the body:

```
### What does bound the slices a customer picks?
depends: Does the customer pick the number of slices?=A

Problem: what breaks, in one line.
Standard: the named practice for this, stated flat.

- A) One sentence that answers the heading, twenty words at most.
  Why: what this gains, twenty words at most.
  Costs: what this loses, twenty words at most.
- B) ...
```

Two or three options. Under a heading that opens with Does, an option is one word with its full stop, `- A) Yes.`; the Why and Costs lines carry the rest. Two options that answer the heading the same way are one option.
A question is true on any day it is read: it states the thing and what the owner picks of it, and holds nothing of the day it was written: no word on what the code does now ("already", "currently", "as built", "unchanged"), who said what ("agreed", "decided", "in chat", an agent's name), or a date.
An origin or another system is read for the problem it solved, not for its mechanism; the question asks whether this repository has that problem.

### Where a question stands

A question stands on what it loses its meaning without or gains its meaning from. Its depends line says where it stands in its file: on one or two questions of the file, or, when it stands on none, on terms alone, which opens a tree. A line names questions or terms, never both: approve writes a question's terms on its `terms:` line.

```
# Apple

### Does the kitchen cut an apple?
depends: apple

### Does the customer pick the number of slices?
depends: Does the kitchen cut an apple?=A

### What does bound the slices a customer picks?
depends: Does the customer pick the number of slices?=A

### Does a slice keep its peel?
depends: Does the kitchen cut an apple?=A
```

What an apple is, its term says; a tree opens with the first thing the owner picks of it.
The planner came to ask what bounds the slices a customer picks. That question is written last: first what it stands on, down to the question that opens the tree.
The peel of a slice and the customer's pick both stand on the cut, and neither on the other: a question stands on the question both stand on, never on one beside it whose answer it would survive.
A question that stands on a question of its file sits a tier above it. Tiers have no bound; a tree grows in height. In width it holds four at most: four questions on one question, four of a file on terms alone. Four is a bound, not places to fill.
When a fifth comes to a question that holds four, test each of the five: does it lose its meaning without that question? One that does not moves to what it does stand on. When all five belong, write under that question a new one that some of the five stand on and the rest do not, and move those to it.

Before approval an entry on any line is the term's name or the heading of the question or decision; approve turns them into ids. An entry on an open question carries its answer set, `=A`, `=A|B` or `=*`: the letters under which the question still makes sense.
A question that stands in the wrong place moves its depends line to what it stands on. A section that belongs in another topic file is moved there whole by the planner, with its `id:` and `**Answer:**` lines: its depends line names a question of its new file or a term, what stood on it moves with it or takes another line, and both files wait for their approvals.

A question that replaces a current decision names it on `supersedes:`, with every current decision standing on it and those standing on them; each leaves force once the question is answered. One that still holds under the new question carries an answer set on its entry: at an answer in the set it stands on the new decision and stays current.

```
### What does cut an apple?
depends: apple
supersedes: Does the kitchen cut an apple?, Does the customer pick the number of slices?=A, What does bound the slices a customer picks?=A, Does a slice keep its peel?=A|B

- A) The kitchen cuts the apple.
- B) The customer cuts the apple.
```

A slice keeps its peel whoever cuts; the customer's pick holds only while the kitchen cuts. At the answer A all three stay current, at B the peel alone.

A subject scattered over several topic files is gathered by these: its words go to one term, its sections to one topic file. Every bound holds where an agent wrote: a moved or carried question counts among the four where it now stands. Never bend a question to fit a place, and never leave one in the wrong place because it is answered.

### The steps

`adr plan <file>` does the step the file is at and prints the next move, until the move is `owner runs: adr approve <file>`. The steps:
1. Write the headings, then run plan: for each heading it brings the nearest current decisions and terms, its neighbours.
2. Write a line for each neighbour the question stands on or replaces: `depends:` when the question loses its meaning without it or gains its meaning from it, `supersedes:` when the question replaces that decision. A neighbour on neither gets no line.
3. Write the bodies. Before an option, read the code and the decisions it meets: what the code has to keep is the option's Costs. A second question found on the way is a new heading.
4. Run plan again: it brings the neighbours of each body, and those brought for its heading, with the reader's word, `same`, `consistent`, `inconsistent`, `unrelated` or `closes <letter>`, and a reason. Run plan until the move it prints is the owner's.
5. Say the plan is ready, post `owner runs: adr approve <file>` and stop.

The reader is a second reading of the same pairs, made apart from the planner's on the owner's behalf; the owner reads its word beside the planner's line. Its word is not a ruling, and not a finding to clear. Where it differs from that line, the planner reads the pair again.
When the planner finds the reader right: under `closes <letter>` the record leaves only that option of the question standing, so strike the heading, or write the neighbour on `supersedes:` when the question is there to change that decision, naming every decision standing on it; under `inconsistent`, write it on `supersedes:` or reword the question so the two agree.
When the planner finds its own line right, it keeps the line and says in chat why.
The owner reads the whole plan at each approval; a plan changes as a whole, not line by line: when one heading is wrong, check every heading of the file for the same flaw and propose the changes together, once. To change an approved plan, edit the file, run plan to the owner's move, and say in chat what changed and why.

### Ask and answer

`adr approve <file>` asks every unanswered question of the file at once and prints one line per ledger row it writes; or it prints everything that stops it, each with its move. A question carries no lean; the agent's lean goes in chat.
After approve: commit, post the lean for each question, post the `owner runs: adr answer ...` lines `adr show` prints, and stop. The owner answers with a letter or `refuse`.
An answer outside the answer set a question carries removes that question and every question standing on it from the file. An answer strikes the section of every superseded question; the next commit carries those files.

## Planner notes

What a planner learns of the code and the field ends with its session; a planner note carries it to the session that makes the next move. A planner that learned what that session needs writes one.

A planner note is a report, not the record. It holds what its planner saw, with the path, and what it measured, with how and with what it did not run, each against a decision or a question, and the decisions beside those. A decision is named by its identifier and quoted, never retold. It says nothing of what must be done, and nothing of what no decision covers: a planner that sees such a thing writes the question, or writes nothing; written down is not settled. A sentence on what the system does with no decision behind it is not a fact; a builder does not build it or test for it, and says it in chat.

Planner notes lie untracked in `adrdom/notes`: a handoff in `handoff/`, with a line `decisions: <id>, <id>` naming the decisions of its build; every other one in `research/<topic>/`. A move that ends in `with <path>` has a planner note: read it before the move.

## Build

Build a decision when a move names it, and not before; never one whose question this session wrote.
A builder that finds a gap names the decisions it read and why none settles it; the planner weighs the gap and writes a question only when the record does not settle it, saying in chat what it found settled and by which decision.
A decision is built once a test outside `adrdom/` carries the comment `adr: <id>` and shows the code follows it; write the test if none exists. One test may carry several `adr:` comments.
`adr check` reports each untested current decision until a test names it. A test whose `adr: <id>` names a decision that is not current is reported and fails nothing: change its `adr:` comment to the decision that took its place, or remove the comment.
Code that follows a decision may carry the comment `adr-code: <id>`, found by search; it counts as no test and no rule judges it.
In a satellite, `adrdom/primary` holds the path to the record; a test there with `adr: <id>` counts for the primary, and a command that writes the record runs in the primary.

## Review

A behaviour is what the code does or prints. In a review of a build, name the decision behind each behaviour the diff adds or changes; a behaviour with no decision behind it is a finding. Findings go in chat.

## Blame

An old prose file, the origin, enters the records through a blame file, `adrdom/blame/<name>.md`, which the owner approves before any heading is written from it. Git keeps the text; the blame file copies none of it.

```
origin: docs/adr/old-file.md
blob: <git hash-object docs/adr/old-file.md>

1-9	detail
10-14	decision
15-22	detail
```

A row is a line range, a tab, and one word: `decision` marks a range the owner settles by picking an option, `detail` every other range. A single line is the range `3-3`. The ranges reach every line of the origin, counted as an editor shows them; a range may appear in more than one row. Whether a decision is in the records, or contradicts one, is found in planning, not in the row.
Approve writes an `id:` line under `blob:`. While the origin is in the repository, check compares it with `blob:`: when the origin changes, write the rows and `blob:` again, keep `id:`, and the owner approves again. Once approved, the owner may delete the origin.
Then write the headings from the decision rows, each in the topic file of its subject, with a blame line under the heading: `blame: old-file 10-14 23-30, other 3-9`: the name without `.md`, then the range of each row the question came from; a second blame file after a comma. A blame line says the question was written from the origin. A question that supersedes a decision was written in its place and holds none: never carry over the blame line of the question it replaces. A row that planning merges into another heading, or drops as a copy, needs no heading; `adr show --questions <blame file>` prints how many rows each question names and how many none does. From there the plan goes its steps.
