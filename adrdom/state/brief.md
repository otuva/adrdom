# adrdom

This repository is governed by `adr`. What the code does is a decision: the option the owner picked when they answered a question.
Agents write the questions. Only the owner approves a plan and answers a question, at their own terminal.
The git hooks run `adr check` at every commit and push; check refuses what breaks a decision.

## The record

Every word the owner gave a fixed meaning is a term, and in the records it means the term only. The terms brief holds one line per term; every agent reads it before it writes a question, code or a reply:

@terms-brief.md

Ask the tool for a thing in the records instead of searching the files for it: `adr show <what>` takes an identifier or its opening, a heading, a term, a topic, a file, or words, and prints what they name.
Before a question, code or a reply on a subject, look the subject up by its words. When no question holds them, show prints the three nearest: read them before calling the subject uncovered, it may be written in other words.
When those do not hold it either, or you do not know what to look for, ask for the topic file nearest the subject: `adr show adrdom/decisions/<topic>.md` prints its topic summary, what its decisions say together, then its questions. Find the decision there and read it.
A decision's id is on the `id:` line under its heading, and opens every line the tool prints of it.

A decision binds by its option sentence; Why, Costs and the topic summary explain it, and on a clash the option holds.
What decisions give together is decided too, and binds as each of them does. With "the kitchen cuts an apple" and "a slice keeps its peel", the apple goes to the knife unpeeled, and no question asks it. An agent that relies on such a thing names the decisions; where they leave more than one way, it is a question.
Behaviour no current decision covers is a question for the owner before it is built.

### What an answer fixes

An answer fixes what the owner picked, and that alone: the word of a term in it, the place its question stands in and the file it is in stay free.
So every change to the record is one of two kinds:
- Something new is picked, or what the owner picked changes: a question, which the owner answers. A decision stays as it was answered, and leaves force when a question supersedes it.
- What the owner picked stays: the record is put in order, a planner's work, with nothing answered again. A word, a place or a file that is wrong is put right when it is seen, in an answered decision as in an open question, and the owner approves each change.
Putting in order leaves every decision saying what it said. A change that leaves a decision saying another thing is of the first kind.
A decision that looks wrong is said in chat, and stands until a question replaces it.

## Sessions and moves

A session that runs `adr plan` is a planner until it ends: its commits hold only paths under `adrdom/`, and the decisions it planned are another session's to build.
A builder is another session; it builds from the record alone.
A subagent runs under the session's identifier and carries its role. With no session identifier in the environment, no role applies.
The owner's commands are `adr approve`, `adr answer`, `adr unban`, `adr serve` and `adr uninstall`; they refuse an agent. Every other command is the agent's.

`adr show` with no argument prints what has a move. A finding is what the tool found and the one move that clears it. A move opens with who makes it:
- `agent`: make it, in the order printed.
- `builder`: another session's; leave it.
- `owner runs: <command>`: post the command in chat and stop.
- `not yet`: its turn has not come; leave it.
A refusal names what failed and the move that clears it, and nothing of what the limit is for. A limit that refuses shows a fault in the plan: find the fault before the move, and make the move so that it puts the fault right.
An edit that only clears the refusal keeps the fault and hides it: a heading reworded to differ from one that stands, an option cut to twenty words, a question hung where a place is free. After an edit that clears a refusal, read the sentence again for what it now says.
The owner has no override: an approval or an answer comes where a move names it, and a refusal that leaves no move is a question.
Every commit and push runs the tool's hooks: none is made with `--no-verify`, and `adr install` alone writes the hooks.
The tool writes `adrdom/state/`, and its tracked files are staged with the commit as it wrote them. Approve writes the `id:` and `terms:` lines, answer the `**Answer:**` line, and plan the decisions a `replaced:` line reaches.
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

A term's identifier carries its meaning: the name, the definition and the aliases may change under it. An alias is a form of the name; a former name leaves the entry.
A definition is reworded to say the same meaning better; another meaning is another term, with an entry of its own.
Terms are approved before any topic file that names them, one entry at a time: `owner runs: adr approve adrdom/terms.md <name>`.

### A question

A topic file, `adrdom/decisions/<topic>.md`, holds the questions of one subject: a `# <Topic>` line, its topic summary, then the headings. A new file has no topic summary; it comes after the answers.
A heading is a `###` line and one question: "Does X ..." or "What does X ...". It asks one thing and leaves its answer open. Where the matter is which, where, how many or how much, the heading asks for the thing that does it: "What does bound the slices a customer picks?" for how many slices, "What does keep the slices?" for where. Those words at the opening of a heading assume an answer, and "and" or "or" in one asks two.
Every question holds at least one term.
Approve writes the terms the whole question names, its Why and Costs too, on the `terms:` line; from then on the question names those terms alone, whatever words a term gains later.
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
A question is true on any day it is read: it states the thing and what the owner picks of it. It holds nothing of the day it was written: no word on what the code does now ("already", "currently", "as built", "unchanged"), who said what ("agreed", "decided", "in chat", an agent's name), or a date.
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

Before approval an entry on any line is the term's name or the heading of the question or decision; approve turns them into ids. A depends entry on an open question carries its answer set, `=A`, `=A|B` or `=*`: the letters under which the question still makes sense. One written on a decision carries none: its answer is known, and a set from before the answer stays as it is.

### The steps

`adr plan <file>` does the step the file is at and prints the next move, until the move is `owner runs: adr approve <file>`. The steps:
1. Write the headings, then run plan: for each heading it brings the nearest current decisions and terms, its neighbours.
2. Write a line for each neighbour the question stands on or replaces: `depends:` when the question loses its meaning without it or gains its meaning from it, `supersedes:` when the question replaces that decision. Any other neighbour gets no line.
3. Write the bodies. Before an option, read the code and the decisions it meets: what the code has to keep is the option's Costs. A second question found on the way is a new heading.
4. Run plan again: the reader reads each body against its neighbours and those brought for its heading. Plan prints each pair whose word is `same`, `inconsistent` or `closes <letter>`, with a reason; `adr show --reader <file>` prints every pair. Run plan until the move it prints is the owner's.
5. Say the plan is ready, post `owner runs: adr approve <file>` and stop.

The reader is a second reading of the same pairs, made apart from the planner's on the owner's behalf; the owner reads its word beside the planner's line. Its word is not a ruling, and not a finding to clear. Where it differs from that line, the planner reads the pair again.
When the planner finds the reader right:
- `closes <letter>`: the record leaves only that option of the question standing. Strike the heading; or, when the question is there to change that decision, write the neighbour on `supersedes:`, naming every decision standing on it.
- `inconsistent`: write the neighbour on `supersedes:`, or reword the question so the two agree.
When the planner finds its own line right, it keeps the line and says in chat why.
The owner reads the whole plan at each approval; a plan changes as a whole, not line by line: when one heading is wrong, check every heading of the file for the same flaw and propose the changes together, once. To change an approved plan, edit the file, run plan to the owner's move, and say in chat what changed and why.

### Ask and answer

`adr approve <file>` asks every unanswered question of the file at once and prints one line per ledger row it writes; or it prints everything that stops it, each with its move. A question carries no lean; the agent's lean goes in chat.
After approve: commit, post the lean for each question, post the `owner runs: adr answer ...` lines `adr show` prints, and stop. The owner answers with a letter or `refuse`.
An answer outside the answer set a question carries removes that question and every question standing on it from the file. An answer strikes the section of every superseded question; the next commit carries those files.

### The topic summary

Once the questions of a file are answered, the planner writes its topic summary, or brings the one it holds up to date: what the decisions of the file say together, for an agent that has read none of them. Each sentence takes one line, and the line under it names the decisions it tells:

```
# Apple

The kitchen cuts an apple into slices that keep their peel.
decisions: Does the kitchen cut an apple?, Does a slice keep its peel?
The customer picks how many slices.
decisions: Does the customer pick the number of slices?
```

It holds two hundred words at most, the `decisions:` lines not counted, and need not tell every decision: what bounds the slices is left to its question.
A sentence says what the headings and their picked options say, and nothing they leave open. Reading the decisions together shows the gaps between them. What none of them says stays out; it becomes a question only where a builder would have to pick it.
`adr show <file>` then prints what to put right; once it prints `owner runs: adr approve <file>`, post it and stop.

## Replacing a decision

A question that replaces a current decision names it on `supersedes:`, with every current decision standing on it and those standing on them; each leaves force once the question is answered. One that still holds under the new question carries an answer set on its entry: at an answer in the set it stands on the new decision and stays current.

```
### What does cut an apple?
depends: apple
supersedes: Does the kitchen cut an apple?, Does the customer pick the number of slices?=A, What does bound the slices a customer picks?=A, Does a slice keep its peel?=A|B

- A) The kitchen cuts the apple.
- B) The customer cuts the apple.
```

A slice keeps its peel whoever cuts; the customer's pick holds only while the kitchen cuts. At the answer A all three stay current, at B the peel alone.
A question that asks a decision's question again bears its heading: on a `supersedes:` line the heading names the decision, on a `depends:` line the question.
Two decisions that say one thing become one by a question that bears the heading to keep and supersedes both.

## Putting the record in order

Once a change of this kind is written, `adr show` prints each next move up to the last approval.

### A word

A word changes in the terms file, and the tool writes it into the decisions. The entry of the term that gives the word up takes a line for each text the decisions hold the word in, `replaced: <text> = <text put in>`. The text holds a word of the term, the text put in a word of a term:

```
## slice
definition: A flat piece cut from an apple.
aliases: slices
replaced: a slice = a wedge
replaced: slices = wedges
```

- The word of a term is wrong: the entry's own name and aliases change to `wedge` and `wedges`, and the lines carry every decision to the new word.
- Two terms are one subject: `wedge` is another term, the lines give it every decision of `slice`, and `slice` is retired after.
- One decision is under the wrong term: its line ends in `; <heading>, <heading>` and reaches those decisions only.
- A decision means the term by a form that was no word of it when it was asked, `sliver` for `slice`: its `terms:` line does not hold the form, so the form enters the aliases first and the line names the decision, `replaced: a sliver = a slice; <heading>`.

A line holds a text: `a slice` takes the noun with its article, where a bare `slice` takes every place the word stands in, a verb of the same form too.
A line changes the word and what goes with it, its article or its ending. One that changes what a sentence says changes what the owner picked.
The tool writes each decision again in the new text: a new decision under a new id, with the answer and the place of the one it supersedes, and no word limit on what the tool wrote. The reader reads each, and the owner reads the old text against the new at the approvals.
The tool does not touch the sentences of a topic summary: the planner puts the new word into those that hold the old one, before the approval of the file.
Where the new word gives two decisions one heading, the two are one decision: the question that supersedes both comes before the word changes.
A term is retired by `retired: yes` in its entry once no question names it, after the approvals of its lines. A retired term holds no words.
A decision that holds the word in its plain sense too, a verb beside the noun, names the term still. The word leaves the term, by a rename or a retire, once no decision names the term by it; a decision that still does is superseded first, by a question that says it in other words.

### A place

- A question stands in the wrong place: its depends line moves to what it stands on. In an answered question that line alone is free, and the owner approves the change.
- A section belongs in another topic file: the planner moves it there whole, with its `id:` and `**Answer:**` lines. Its depends line names a question of its new file or a term, what stood on it moves with it or takes another line, and both files wait for their approvals.
- A subject is scattered over several topic files: its words go to one term, its sections to one topic file.
Every bound holds where an agent wrote: a moved or carried question counts among the four where it now stands.

## Planner notes

What a planner learns of the code and the field ends with its session; a planner note carries it to the session that makes the next move. A planner that learned what that session needs writes one.

A planner note is a report, not the record. It holds what its planner saw, with the path, and what it measured, with how and with what it did not run, each against a decision or a question, and the decisions beside those. A decision is named by its identifier and quoted, never retold. It says nothing of what must be done, and nothing of what no decision covers: a planner that sees such a thing writes the question, or writes nothing; written down is not settled. A sentence on what the system does with no decision behind it is not a fact; a builder does not build it or test for it, and says it in chat.

Planner notes lie untracked in `adrdom/notes`: a handoff in `handoff/`, with a line `decisions: <id>, <id>` naming the decisions of its build; every other one in `research/<topic>/`. A move that ends in `with <path>` has a planner note: read it before the move.

## Build

A decision is built when a move names it, by a session other than the one that wrote its question.
A builder that finds a gap names the decisions it read and why none settles it; the planner weighs the gap and writes a question only when the record does not settle it, saying in chat what it found settled and by which decision.
A decision is built once a test outside `adrdom/` carries the comment `adr: <id>` and shows the code follows it; write the test if none exists. One test may carry several `adr:` comments.
A current decision no test names, and a test whose `adr: <id>` names a decision that is not current, fail nothing: check prints a count of each, and `adr show --all` lists them with their moves.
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
Then write the headings from the decision rows, each in the topic file of its subject, with a blame line under the heading: `blame: old-file 10-14 23-30, other 3-9`: the name without `.md`, then the range of each row the question came from; a second blame file after a comma. A blame line says the question was written from the origin. A question that supersedes a decision was written in its place, not from the origin, and holds none. A row that planning merges into another heading, or drops as a copy, needs no heading; `adr show --questions <blame file>` prints how many rows each question names and how many none does. From there the plan goes through the steps above.
