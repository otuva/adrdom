# adrdom

This repository is governed by `adr`. What the code does is a decision: the option the owner picked when they answered a question. <!-- from: c3127af2-4c96-48d5-a164-bac49a9a09ec, 125ee772-d011-4dab-b53e-97a09ec03198, 41c41584-1ea3-4f15-b7ec-76a1dc99d32f, b36113a1-1384-4e4c-a798-8399f4181366 -->
Agents write the questions. Only the owner approves a plan and answers a question, at their own terminal. <!-- from: 23d53545-c238-48cc-ae5e-21a2c7aab83e, aa275fac-def5-42a2-8a61-660142acad8e, e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, b36113a1-1384-4e4c-a798-8399f4181366 -->
The git hooks run `adr check` at every commit and push; check refuses what breaks a decision. <!-- from: 34e81f57-9b3c-4dc4-a2ba-ca227523177d, 19e1c023-a678-4842-a414-bb0e45c41601, 4f925b13-ad16-48b8-acd1-3e30d6e308b6, 78f2f2d0-cbef-40ef-ae75-cc2ff3f953de -->

## The record

Every word the owner gave a fixed meaning is a term, and in the records it means the term only. The terms brief holds one line per term; every agent reads it before it writes a question, code or a reply: <!-- from: 521e6211-344a-4b56-a1aa-07be956b3b29, f1294391-48b0-4ba3-82b4-c1d6b1c2c884, adee66f2-c8ff-477f-8ac4-a497f694c912, f590059d-b681-40ec-8a1c-c8916d71f6bb, 7d44030a-3589-4f29-aaa6-12fa09908ab8 -->

@terms-brief.md

Ask the tool for a thing in the records instead of searching the files for it: `adr show <what>` takes an identifier or its opening, a heading, a term, a topic, a file, or words, and prints what they name. <!-- from: 0b065754-5de8-45ee-8831-7e73629d830f, d6281523-7525-41ec-8cb5-ab10eb345d44 -->
Before a question, code or a reply on a subject, look the subject up by its words. When no question holds them, show prints the three nearest: read them before calling the subject uncovered, it may be written in other words. <!-- from: 87e93b8e-885a-4ab0-ad9d-62aa658fdbc6, ca2ec4d5-78d5-4013-93b4-1b7d19b0d521 -->
When those do not hold it either, or you do not know what to look for, ask for the topic file nearest the subject: `adr show adrdom/decisions/<topic>.md` prints its topic summary, what its decisions say together, then its questions. Find the decision there and read it. <!-- from: 8563f049-e30f-4d26-b606-f897eca64041, 8d996338-4bd9-4362-9838-de3dd806be32, 28b5837d-46ae-459e-ba4c-12265ef07ac1 -->
A decision's id is on the `id:` line under its heading, and opens every line the tool prints of it. <!-- from: d9e7a3fc-1539-4aeb-a83a-d2332e3cedee, 7c0b9fe3-6038-4a23-93fe-88a31c7eaf40, 7a1e7b81-0967-4ed2-8a8a-c7153056836f -->

A decision binds by its option sentence; Why, Costs and the topic summary explain it, and on a clash the option holds. <!-- from: 28b5837d-46ae-459e-ba4c-12265ef07ac1, 323021f1-3545-48a0-b20d-0bdf90048cb6, 8d996338-4bd9-4362-9838-de3dd806be32 -->
What decisions give together is decided too, and binds as each of them does. With "the kitchen cuts an apple" and "a slice keeps its peel", the apple goes to the knife unpeeled, and no question asks it. An agent that relies on such a thing names the decisions; where they leave more than one way, it is a question. <!-- from: c3127af2-4c96-48d5-a164-bac49a9a09ec, dad5273c-afe2-4ab1-a451-e2a5d4d9a26d, 2bae531b-c4df-48a0-89a0-3d52726741ea, 41c41584-1ea3-4f15-b7ec-76a1dc99d32f, e2533580-1486-4dc9-8697-e6c53605fe72, 28b5837d-46ae-459e-ba4c-12265ef07ac1 -->
Behaviour no current decision covers is a question for the owner before it is built. <!-- from: c3127af2-4c96-48d5-a164-bac49a9a09ec, dad5273c-afe2-4ab1-a451-e2a5d4d9a26d, 2bae531b-c4df-48a0-89a0-3d52726741ea, 41c41584-1ea3-4f15-b7ec-76a1dc99d32f, e2533580-1486-4dc9-8697-e6c53605fe72 -->

### What an answer fixes

An answer fixes what the owner picked, and that alone: the word of a term in it, the place its question stands in and the file it is in stay free. <!-- from: 9d443eeb-dcb9-4f67-b975-ebc70a48d187, dad5273c-afe2-4ab1-a451-e2a5d4d9a26d, a45bcd34-1d7e-45c9-8a2e-ac9a3f4ca9cc, 6a85588b-7fb4-4a28-a94f-4498a8690966 -->
So every change to the record is one of two kinds: <!-- from: 9d443eeb-dcb9-4f67-b975-ebc70a48d187, dad5273c-afe2-4ab1-a451-e2a5d4d9a26d -->
- Something new is picked, or what the owner picked changes: a question, which the owner answers. A decision stays as it was answered, and leaves force when a question supersedes it. <!-- from: dad5273c-afe2-4ab1-a451-e2a5d4d9a26d, c3127af2-4c96-48d5-a164-bac49a9a09ec, 2bae531b-c4df-48a0-89a0-3d52726741ea, 41c41584-1ea3-4f15-b7ec-76a1dc99d32f -->
- What the owner picked stays: the record is put in order, a planner's work, with nothing answered again. A word, a place or a file that is wrong is put right when it is seen, in an answered decision as in an open question, and the owner approves each change. <!-- from: 9d443eeb-dcb9-4f67-b975-ebc70a48d187, 1ae15839-2d24-49bd-9d32-ff7204b068f6, a45bcd34-1d7e-45c9-8a2e-ac9a3f4ca9cc, 6a85588b-7fb4-4a28-a94f-4498a8690966, 3aedf314-f25f-49cb-b7b3-d2302e4543ca -->
Putting in order leaves every decision saying what it said. A change that leaves a decision saying another thing is of the first kind. <!-- from: 9d443eeb-dcb9-4f67-b975-ebc70a48d187, a45bcd34-1d7e-45c9-8a2e-ac9a3f4ca9cc, dad5273c-afe2-4ab1-a451-e2a5d4d9a26d -->
A decision that looks wrong is said in chat, and stands until a question replaces it. <!-- from: c3127af2-4c96-48d5-a164-bac49a9a09ec, dad5273c-afe2-4ab1-a451-e2a5d4d9a26d, 2bae531b-c4df-48a0-89a0-3d52726741ea, 41c41584-1ea3-4f15-b7ec-76a1dc99d32f, e2533580-1486-4dc9-8697-e6c53605fe72 -->

## Sessions and moves

A session that runs `adr plan` is a planner until it ends: its commits hold only paths under `adrdom/`, and the decisions it planned are another session's to build. <!-- from: 3afef03f-9017-4638-9759-e010d44d536b, f90dbd5b-8fbe-4899-8588-f8762795c2e2, 3aedf314-f25f-49cb-b7b3-d2302e4543ca, 6c406624-b874-4697-9a44-91941019b7d1, 1ee664a1-cac0-4917-9e46-8199a387d235, 9ba58b6a-bc85-44a5-a720-d8e7a6ff7b31, db07a54d-4d80-4035-a9ef-eabcc0c872b3, 3762e14b-6dfe-45ee-b407-d2718e817348 -->
A builder is another session; it builds from the record alone. <!-- from: c49997ee-10e7-48e0-b66b-43f8b09758a6, 9ba58b6a-bc85-44a5-a720-d8e7a6ff7b31, 4319a653-6901-446c-94ab-6420ef472134, 3460d220-e523-448b-aeff-baa8051b7d06 -->
A subagent runs under the session's identifier and carries its role. With no session identifier in the environment, no role applies. <!-- from: e53b805c-9272-4b89-985d-61426fb5fa48, 6c406624-b874-4697-9a44-91941019b7d1, 3afef03f-9017-4638-9759-e010d44d536b, 8081c82d-e5c6-485b-a302-07d586f1a01b -->
The owner's commands are `adr approve`, `adr answer`, `adr unban`, `adr serve` and `adr uninstall`; they refuse an agent. Every other command is the agent's. <!-- from: aa275fac-def5-42a2-8a61-660142acad8e, 292359a4-0512-465b-b6a7-79838e66e5a5, ef7ec04d-9cdd-40a1-8246-42a4a0200828, ece60954-56d4-4622-883e-265f3b997c9f, df452a5a-1e2d-497e-93e9-7d6a80e8540d, ae63df95-0643-4108-af65-1e7a0009d631, e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, b36113a1-1384-4e4c-a798-8399f4181366, 1d7e59ea-99e3-4d4b-9928-5dabca62723d -->

`adr show` with no argument prints what has a move. A finding is what the tool found and the one move that clears it. A move opens with who makes it: <!-- from: 50b31713-4fea-4aa3-842a-79c2750660ba, ce1bfaa9-0ae8-4065-b8f5-4dc8a67fa862, b0e865b4-9204-4c55-9f5b-dcb755b3a03b, d904dc0d-231f-4e93-ac74-7babe888107d, 9a2ff21b-c20b-4c63-95f2-a7a3cbe236b8, 0b065754-5de8-45ee-8831-7e73629d830f, d6281523-7525-41ec-8cb5-ab10eb345d44 -->
- `agent`: make it, in the order printed. <!-- from: d904dc0d-231f-4e93-ac74-7babe888107d, 9a2ff21b-c20b-4c63-95f2-a7a3cbe236b8 -->
- `builder`: another session's; leave it. <!-- from: d904dc0d-231f-4e93-ac74-7babe888107d, 9a2ff21b-c20b-4c63-95f2-a7a3cbe236b8, 9ba58b6a-bc85-44a5-a720-d8e7a6ff7b31 -->
- `owner runs: <command>`: post the command in chat and stop. <!-- from: d904dc0d-231f-4e93-ac74-7babe888107d, b0e865b4-9204-4c55-9f5b-dcb755b3a03b -->
- `not yet`: its turn has not come; leave it. <!-- from: d904dc0d-231f-4e93-ac74-7babe888107d, f8d92841-aef7-4cd7-bd94-0e07c03e4cb6 -->
A refusal names what failed and the move that clears it, and nothing of what the limit is for. A limit that refuses shows a fault in the plan: find the fault before the move, and make the move so that it puts the fault right. <!-- from: b0e865b4-9204-4c55-9f5b-dcb755b3a03b, 50b31713-4fea-4aa3-842a-79c2750660ba, 0942e445-0163-423e-8ba7-84dd8ac07045 -->
An edit that only clears the refusal keeps the fault and hides it: a heading reworded to differ from one that stands, an option cut to twenty words, a question hung where a place is free. After an edit that clears a refusal, read the sentence again for what it now says. <!-- from: b0e865b4-9204-4c55-9f5b-dcb755b3a03b, 98eb92d7-09c9-4f79-bb73-18f554488845, d808917b-0717-45ad-ab83-9fa274b9a9d4, b30c29aa-f2b4-4792-9c9f-acc645a29d4e -->
The owner has no override: an approval or an answer comes where a move names it, and a refusal that leaves no move is a question. <!-- from: 48f4647d-8c81-4e8a-a936-6b32f5fb0699, b0e865b4-9204-4c55-9f5b-dcb755b3a03b -->
Every commit and push runs the tool's hooks: none is made with `--no-verify`, and `adr install` alone writes the hooks. <!-- from: 4f925b13-ad16-48b8-acd1-3e30d6e308b6, 292359a4-0512-465b-b6a7-79838e66e5a5, 98d5d389-8315-41da-9970-666e31f3a94d, 6ac1dde1-fe11-47af-861a-334dbf917b11, db76c9a0-b4fc-4aa2-8afb-47cd78ef7138 -->
The tool writes `adrdom/state/`, and its tracked files are staged with the commit as it wrote them. Approve writes the `id:` and `terms:` lines, answer the `**Answer:**` line, and plan the decisions a `replaced:` line reaches. <!-- from: bf6697e3-8832-4b90-b036-8fecedb55406, 06b7e003-4d9f-427a-a798-c1af97865411, ec3f875c-a0f8-4085-8da1-fec9dcb14377, 30ca5d13-e68b-465f-aa84-ea4000c9330a, 7a1e7b81-0967-4ed2-8a8a-c7153056836f, f571a454-3e6c-46c1-b754-0822a5d1d667, b36113a1-1384-4e4c-a798-8399f4181366, 3762e14b-6dfe-45ee-b407-d2718e817348, b23d52fe-5300-4097-a043-c8837cb32a0a -->
`adr ban` bans a word the owner does not want in the repository; only the owner unbans. <!-- from: ef7ec04d-9cdd-40a1-8246-42a4a0200828, 4f04bae4-98e3-48eb-9403-3257268e2d87, ef83beae-6857-4200-b251-a0fcc3c72f9d -->

## Planning

### Terms

A new word enters `adrdom/terms.md` under its `# Terms` line: <!-- from: 711a7636-9f4d-402d-ae62-265208adf0ac, c0677721-1d13-4b83-bdce-7e9c64b65e8c, fcc1c1ec-d8e8-428e-9731-9817cdeb8e76, 528fe6f6-6d77-42d5-9086-017048d1448d -->

```
## <name>
definition: What the thing is, never what it does, in twenty words at most.
aliases: the other forms of the name, comma separated
```

A term's name and its definition are of one breadth: a wide name holds a wide meaning, and a narrow meaning takes a narrow name. <!-- from: fcc1c1ec-d8e8-428e-9731-9817cdeb8e76, c0677721-1d13-4b83-bdce-7e9c64b65e8c, 80275cd3-13f2-4d22-a130-212525ec3608, c584a68d-e54a-4ad2-8a6b-9d64ed098ae5, 0bf93fd0-f147-4fc8-a55f-18cf92e36aa3, aa475aa3-05b2-429a-b33a-46b1dcb52049, da0dc8b1-58cd-4a16-8e64-234e4bfd5320, 528fe6f6-6d77-42d5-9086-017048d1448d -->

```
## apple
definition: The fruit of the tree Malus domestica.
aliases: apples

## golden apple
definition: An apple covered in gold.
aliases: golden apples
```

A term's identifier carries its meaning: the name, the definition and the aliases may change under it. An alias is a form of the name; a former name leaves the entry. <!-- from: c0677721-1d13-4b83-bdce-7e9c64b65e8c, 1929dc82-4128-4621-af0e-043ac181459f, fcc1c1ec-d8e8-428e-9731-9817cdeb8e76 -->
A definition is reworded to say the same meaning better; another meaning is another term, with an entry of its own. <!-- from: c0677721-1d13-4b83-bdce-7e9c64b65e8c, 607cb55f-c0fa-40af-b290-c17f3ba0f812 -->
Terms are approved before any topic file that names them, one entry at a time: `owner runs: adr approve adrdom/terms.md <name>`. <!-- from: aa475aa3-05b2-429a-b33a-46b1dcb52049, da0dc8b1-58cd-4a16-8e64-234e4bfd5320, 528fe6f6-6d77-42d5-9086-017048d1448d -->

### A question

A topic file, `adrdom/decisions/<topic>.md`, holds the questions of one subject: a `# <Topic>` line, its topic summary, then the headings. A new file has no topic summary; it comes after the answers. <!-- from: 58483c6b-d339-4a6f-91ad-b76beedeff93, 625dea67-13a7-4e8e-913f-e997081a120c, 08193e75-dd89-4857-8e9f-b19e1a9e75e6, 11e89c94-826e-4820-883b-b49f1d0bccc2, 8d996338-4bd9-4362-9838-de3dd806be32 -->
A heading is a `###` line and one question: "Does X ..." or "What does X ...". It asks one thing and leaves its answer open. Where the matter is which, where, how many or how much, the heading asks for the thing that does it: "What does bound the slices a customer picks?" for how many slices, "What does keep the slices?" for where. Those words at the opening of a heading assume an answer, and "and" or "or" in one asks two. <!-- from: 58483c6b-d339-4a6f-91ad-b76beedeff93, 149c9a73-16eb-46aa-9806-2950423ee1a2, b3cb190d-d6f1-4930-bdcd-7827e31ac62a, 277a8338-c57a-43cc-8b28-6b42e9347f6a -->
Every question holds at least one term. <!-- from: 711a7636-9f4d-402d-ae62-265208adf0ac, c0677721-1d13-4b83-bdce-7e9c64b65e8c, fcc1c1ec-d8e8-428e-9731-9817cdeb8e76, 528fe6f6-6d77-42d5-9086-017048d1448d -->
Approve writes the terms the whole question names, its Why and Costs too, on the `terms:` line; from then on the question names those terms alone, whatever words a term gains later. <!-- from: f571a454-3e6c-46c1-b754-0822a5d1d667, 6108b8b2-911e-443b-abe0-4c6f8b407384 -->
Under the heading sit its lines, `depends:`, `supersedes:` and `blame:`, entries comma separated; then the body: <!-- from: a065dced-a3b3-467c-b299-17bb70742046, 9afe335c-2a7a-4625-b115-f74d3f091cac, 796a2544-43e5-43db-b5d3-8a4e737ec9c6, 69708a07-469c-406b-9e25-63da1605b432, b0554224-15e4-4e91-a2bb-9ae5667803f4 -->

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

Two or three options. Under a heading that opens with Does, an option is one word with its full stop, `- A) Yes.`; the Why and Costs lines carry the rest. Two options that answer the heading the same way are one option. <!-- from: 178a232e-b51c-4122-a1a9-9e9ed6970748, b3cb190d-d6f1-4930-bdcd-7827e31ac62a, 43778946-d44c-4acf-a766-0a4915fce199 -->
A question is true on any day it is read: it states the thing and what the owner picks of it. It holds nothing of the day it was written: no word on what the code does now ("already", "currently", "as built", "unchanged"), who said what ("agreed", "decided", "in chat", an agent's name), or a date. <!-- from: 149c9a73-16eb-46aa-9806-2950423ee1a2 -->
An origin or another system is read for the problem it solved, not for its mechanism; the question asks whether this repository has that problem. <!-- from: a469ecb9-a4f1-4a2a-89c5-7378cc1138b4 -->

### Where a question stands

A question stands on what it loses its meaning without or gains its meaning from. Its depends line says where it stands in its file: on one or two questions of the file, or, when it stands on none, on terms alone, which opens a tree. A line names questions or terms, never both: approve writes a question's terms on its `terms:` line. <!-- from: b5be5e03-1a5b-4147-9909-b9296f7d3a05, 9afe335c-2a7a-4625-b115-f74d3f091cac, 010901e0-c02d-49eb-98bc-d584756d7f51, aef1b384-2b33-47a2-92a8-ec7f8fb258ef, 7c0b9fe3-6038-4a23-93fe-88a31c7eaf40, 946263aa-519a-47aa-b743-5cdcf52f5d35, 9d634996-475e-4ddc-8113-05c404ad9d5c -->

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

What an apple is, its term says; a tree opens with the first thing the owner picks of it. <!-- from: c0677721-1d13-4b83-bdce-7e9c64b65e8c, b5be5e03-1a5b-4147-9909-b9296f7d3a05, 9afe335c-2a7a-4625-b115-f74d3f091cac, 010901e0-c02d-49eb-98bc-d584756d7f51, aef1b384-2b33-47a2-92a8-ec7f8fb258ef, 7c0b9fe3-6038-4a23-93fe-88a31c7eaf40, 946263aa-519a-47aa-b743-5cdcf52f5d35, 9d634996-475e-4ddc-8113-05c404ad9d5c -->
The planner came to ask what bounds the slices a customer picks. That question is written last: first what it stands on, down to the question that opens the tree. <!-- from: b5be5e03-1a5b-4147-9909-b9296f7d3a05, 9afe335c-2a7a-4625-b115-f74d3f091cac, 010901e0-c02d-49eb-98bc-d584756d7f51, aef1b384-2b33-47a2-92a8-ec7f8fb258ef, 7c0b9fe3-6038-4a23-93fe-88a31c7eaf40, 946263aa-519a-47aa-b743-5cdcf52f5d35, 9d634996-475e-4ddc-8113-05c404ad9d5c -->
The peel of a slice and the customer's pick both stand on the cut, and neither on the other: a question stands on the question both stand on, never on one beside it whose answer it would survive. <!-- from: b5be5e03-1a5b-4147-9909-b9296f7d3a05, 9afe335c-2a7a-4625-b115-f74d3f091cac, 010901e0-c02d-49eb-98bc-d584756d7f51, aef1b384-2b33-47a2-92a8-ec7f8fb258ef, 7c0b9fe3-6038-4a23-93fe-88a31c7eaf40, 946263aa-519a-47aa-b743-5cdcf52f5d35, 9d634996-475e-4ddc-8113-05c404ad9d5c -->
A question that stands on a question of its file sits a tier above it. Tiers have no bound; a tree grows in height. In width it holds four at most: four questions on one question, four of a file on terms alone. Four is a bound, not places to fill. <!-- from: b30c29aa-f2b4-4792-9c9f-acc645a29d4e, f1b4c4cc-97bd-446f-87b4-df5f1b6f4da2, f4819229-0bf1-4ca0-a2a7-bd2f318fbe8c, 9afe335c-2a7a-4625-b115-f74d3f091cac, aef1b384-2b33-47a2-92a8-ec7f8fb258ef -->
When a fifth comes to a question that holds four, test each of the five: does it lose its meaning without that question? One that does not moves to what it does stand on. When all five belong, write under that question a new one that some of the five stand on and the rest do not, and move those to it. <!-- from: b30c29aa-f2b4-4792-9c9f-acc645a29d4e, f1b4c4cc-97bd-446f-87b4-df5f1b6f4da2, f4819229-0bf1-4ca0-a2a7-bd2f318fbe8c, 9afe335c-2a7a-4625-b115-f74d3f091cac, aef1b384-2b33-47a2-92a8-ec7f8fb258ef -->

Before approval an entry on any line is the term's name or the heading of the question or decision; approve turns them into ids. A depends entry on an open question carries its answer set, `=A`, `=A|B` or `=*`: the letters under which the question still makes sense. One written on a decision carries none: its answer is known, and a set from before the answer stays as it is. <!-- from: b5be5e03-1a5b-4147-9909-b9296f7d3a05, 9afe335c-2a7a-4625-b115-f74d3f091cac, 010901e0-c02d-49eb-98bc-d584756d7f51, aef1b384-2b33-47a2-92a8-ec7f8fb258ef, 7c0b9fe3-6038-4a23-93fe-88a31c7eaf40, 946263aa-519a-47aa-b743-5cdcf52f5d35, 9d634996-475e-4ddc-8113-05c404ad9d5c, 462e22c6-8b23-4061-9a2a-bbf8691fce60 -->

### The steps

`adr plan <file>` does the step the file is at and prints the next move, until the move is `owner runs: adr approve <file>`. The steps: <!-- from: 46fc51ff-66b9-4841-a953-ae0d4c2fc424, d3be71e4-ce7b-43b0-86a8-e86868521f99 -->
1. Write the headings, then run plan: for each heading it brings the nearest current decisions and terms, its neighbours. <!-- from: 46fc51ff-66b9-4841-a953-ae0d4c2fc424, de8ef568-3a8d-42ba-bef7-d7fd467b27be, daec9ffd-676f-4111-a359-2827bfd4527c -->
2. Write a line for each neighbour the question stands on or replaces: `depends:` when the question loses its meaning without it or gains its meaning from it, `supersedes:` when the question replaces that decision. Any other neighbour gets no line. <!-- from: a065dced-a3b3-467c-b299-17bb70742046, de8ef568-3a8d-42ba-bef7-d7fd467b27be, aef1b384-2b33-47a2-92a8-ec7f8fb258ef, 796a2544-43e5-43db-b5d3-8a4e737ec9c6, f4f667ad-8714-4e65-897b-c7002e423c28 -->
3. Write the bodies. Before an option, read the code and the decisions it meets: what the code has to keep is the option's Costs. A second question found on the way is a new heading. <!-- from: f5eeaacf-1c9f-478b-8a97-2df1aaf39458, 178a232e-b51c-4122-a1a9-9e9ed6970748 -->
4. Run plan again: the reader reads each body against its neighbours and those brought for its heading. Plan prints each pair whose word is `same`, `inconsistent` or `closes <letter>`, with a reason; `adr show --reader <file>` prints every pair. Run plan until the move it prints is the owner's. <!-- from: 46fc51ff-66b9-4841-a953-ae0d4c2fc424, d10dab89-1d42-4764-9d72-22d6fd6a9260, e1cbe055-5638-41ea-853e-13991b945ae1, 9984884d-4708-4754-80ad-44347af284ea, 4e2c1edd-abb0-48a2-a396-6facfcaf2de5, be0d6f5c-ae1b-4753-8ec7-0f4b03d84641 -->
5. Say the plan is ready, post `owner runs: adr approve <file>` and stop. <!-- from: 46fc51ff-66b9-4841-a953-ae0d4c2fc424, 23d53545-c238-48cc-ae5e-21a2c7aab83e, aa275fac-def5-42a2-8a61-660142acad8e -->

The reader is a second reading of the same pairs, made apart from the planner's on the owner's behalf; the owner reads its word beside the planner's line. Its word is not a ruling, and not a finding to clear. Where it differs from that line, the planner reads the pair again. <!-- from: 46fc51ff-66b9-4841-a953-ae0d4c2fc424, d10dab89-1d42-4764-9d72-22d6fd6a9260, 55a6a2d8-03af-4db9-a4c7-e2790e38357e, e1cbe055-5638-41ea-853e-13991b945ae1, aae3f502-1395-4812-96ef-71510a1df4db, a065dced-a3b3-467c-b299-17bb70742046, e78b8297-fd89-4e09-9c3e-9eeb0fd0f654, be0d6f5c-ae1b-4753-8ec7-0f4b03d84641, f4f667ad-8714-4e65-897b-c7002e423c28, 21ae8ae0-6884-4d3c-8464-024a8a5aae2d, 0a742360-83c2-479d-b858-4bea646c9b36 -->
When the planner finds the reader right: <!-- from: d10dab89-1d42-4764-9d72-22d6fd6a9260, f4f667ad-8714-4e65-897b-c7002e423c28, 21ae8ae0-6884-4d3c-8464-024a8a5aae2d, 0a742360-83c2-479d-b858-4bea646c9b36 -->
- `closes <letter>`: the record leaves only that option of the question standing. Strike the heading; or, when the question is there to change that decision, write the neighbour on `supersedes:`, naming every decision standing on it. <!-- from: d10dab89-1d42-4764-9d72-22d6fd6a9260, f4f667ad-8714-4e65-897b-c7002e423c28, 21ae8ae0-6884-4d3c-8464-024a8a5aae2d, 0a742360-83c2-479d-b858-4bea646c9b36 -->
- `inconsistent`: write the neighbour on `supersedes:`, or reword the question so the two agree. <!-- from: d10dab89-1d42-4764-9d72-22d6fd6a9260, f4f667ad-8714-4e65-897b-c7002e423c28, 21ae8ae0-6884-4d3c-8464-024a8a5aae2d, 0a742360-83c2-479d-b858-4bea646c9b36 -->
When the planner finds its own line right, it keeps the line and says in chat why. <!-- from: d10dab89-1d42-4764-9d72-22d6fd6a9260, f4f667ad-8714-4e65-897b-c7002e423c28, 21ae8ae0-6884-4d3c-8464-024a8a5aae2d, 0a742360-83c2-479d-b858-4bea646c9b36 -->
The owner reads the whole plan at each approval; a plan changes as a whole, not line by line: when one heading is wrong, check every heading of the file for the same flaw and propose the changes together, once. To change an approved plan, edit the file, run plan to the owner's move, and say in chat what changed and why. <!-- from: 796a2544-43e5-43db-b5d3-8a4e737ec9c6, f5eeaacf-1c9f-478b-8a97-2df1aaf39458, 23d53545-c238-48cc-ae5e-21a2c7aab83e, e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd -->

### Ask and answer

`adr approve <file>` asks every unanswered question of the file at once and prints one line per ledger row it writes; or it prints everything that stops it, each with its move. A question carries no lean; the agent's lean goes in chat. <!-- from: 1d7c758d-1fd5-4e0c-8559-517315b15aaa, 0a742360-83c2-479d-b858-4bea646c9b36, 8846f6d1-cd8c-4b87-b6f2-35bc8adf6763, b0e865b4-9204-4c55-9f5b-dcb755b3a03b, 3762e14b-6dfe-45ee-b407-d2718e817348 -->
After approve: commit, post the lean for each question, post the `owner runs: adr answer ...` lines `adr show` prints, and stop. The owner answers with a letter or `refuse`. <!-- from: 0a742360-83c2-479d-b858-4bea646c9b36, b782664f-7465-4e1e-99e0-13f6dd2de774, c3127af2-4c96-48d5-a164-bac49a9a09ec, 9ba58b6a-bc85-44a5-a720-d8e7a6ff7b31 -->
An answer outside the answer set a question carries removes that question and every question standing on it from the file. An answer strikes the section of every superseded question; the next commit carries those files. <!-- from: 462e22c6-8b23-4061-9a2a-bbf8691fce60, f5c242b6-e2f6-45a3-8c61-c743f3ad794f, 9d634996-475e-4ddc-8113-05c404ad9d5c, 6a85588b-7fb4-4a28-a94f-4498a8690966, eb8546f6-0653-4c69-a6b0-65cb7dd6b4e0, dfd32ef6-c2ac-40ef-b8b3-9c58732516b1 -->

### The topic summary

Once the questions of a file are answered, the planner writes its topic summary, or brings the one it holds up to date: what the decisions of the file say together, for an agent that has read none of them. Each sentence takes one line, and the line under it names the decisions it tells: <!-- from: 8d996338-4bd9-4362-9838-de3dd806be32, 58483c6b-d339-4a6f-91ad-b76beedeff93, 11e89c94-826e-4820-883b-b49f1d0bccc2, 8563f049-e30f-4d26-b606-f897eca64041, 7c0b9fe3-6038-4a23-93fe-88a31c7eaf40 -->

```
# Apple

The kitchen cuts an apple into slices that keep their peel.
decisions: Does the kitchen cut an apple?, Does a slice keep its peel?
The customer picks how many slices.
decisions: Does the customer pick the number of slices?
```

It holds two hundred words at most, the `decisions:` lines not counted, and need not tell every decision: what bounds the slices is left to its question. <!-- from: dbed7677-d319-4b6a-926f-7a3b9dd4033e, 11e89c94-826e-4820-883b-b49f1d0bccc2 -->
A sentence says what the headings and their picked options say, and nothing they leave open. Reading the decisions together shows the gaps between them. What none of them says stays out; it becomes a question only where a builder would have to pick it. <!-- from: 11e89c94-826e-4820-883b-b49f1d0bccc2, 28b5837d-46ae-459e-ba4c-12265ef07ac1, c3127af2-4c96-48d5-a164-bac49a9a09ec -->
`adr show <file>` then prints what to put right; once it prints `owner runs: adr approve <file>`, post it and stop. <!-- from: 0b065754-5de8-45ee-8831-7e73629d830f, 91c63162-ddba-43de-a5fd-f595b0170209, c882254e-3213-4e51-bbdd-dda88ff7f82c, 23d53545-c238-48cc-ae5e-21a2c7aab83e, aa275fac-def5-42a2-8a61-660142acad8e -->

## Replacing a decision

A question that replaces a current decision names it on `supersedes:`, with every current decision standing on it and those standing on them; each leaves force once the question is answered. One that still holds under the new question carries an answer set on its entry: at an answer in the set it stands on the new decision and stays current. <!-- from: 796a2544-43e5-43db-b5d3-8a4e737ec9c6, f4f667ad-8714-4e65-897b-c7002e423c28, 2bae531b-c4df-48a0-89a0-3d52726741ea, 76d61368-2837-486a-9e62-5448b5a32b11 -->

```
### What does cut an apple?
depends: apple
supersedes: Does the kitchen cut an apple?, Does the customer pick the number of slices?=A, What does bound the slices a customer picks?=A, Does a slice keep its peel?=A|B

- A) The kitchen cuts the apple.
- B) The customer cuts the apple.
```

A slice keeps its peel whoever cuts; the customer's pick holds only while the kitchen cuts. At the answer A all three stay current, at B the peel alone. <!-- from: 76d61368-2837-486a-9e62-5448b5a32b11 -->
A question that asks a decision's question again bears its heading: on a `supersedes:` line the heading names the decision, on a `depends:` line the question. <!-- from: 98eb92d7-09c9-4f79-bb73-18f554488845, 7c0b9fe3-6038-4a23-93fe-88a31c7eaf40 -->
Two decisions that say one thing become one by a question that bears the heading to keep and supersedes both. <!-- from: f4f667ad-8714-4e65-897b-c7002e423c28, 98eb92d7-09c9-4f79-bb73-18f554488845 -->

## Putting the record in order

Once a change of this kind is written, `adr show` prints each next move up to the last approval. <!-- from: 91c63162-ddba-43de-a5fd-f595b0170209, 0b065754-5de8-45ee-8831-7e73629d830f, b0e865b4-9204-4c55-9f5b-dcb755b3a03b -->

### A word

A word changes in the terms file, and the tool writes it into the decisions. The entry of the term that gives the word up takes a line for each text the decisions hold the word in, `replaced: <text> = <text put in>`. The text holds a word of the term, the text put in a word of a term: <!-- from: a45bcd34-1d7e-45c9-8a2e-ac9a3f4ca9cc, 2aeb2a98-90d9-4c53-a6c4-7c0ad45cdf84, b23d52fe-5300-4097-a043-c8837cb32a0a -->

```
## slice
definition: A flat piece cut from an apple.
aliases: slices
replaced: a slice = a wedge
replaced: slices = wedges
```

- The word of a term is wrong: the entry's own name and aliases change to `wedge` and `wedges`, and the lines carry every decision to the new word. <!-- from: a45bcd34-1d7e-45c9-8a2e-ac9a3f4ca9cc, c0677721-1d13-4b83-bdce-7e9c64b65e8c -->
- Two terms are one subject: `wedge` is another term, the lines give it every decision of `slice`, and `slice` is retired after. <!-- from: a45bcd34-1d7e-45c9-8a2e-ac9a3f4ca9cc, 2aeb2a98-90d9-4c53-a6c4-7c0ad45cdf84, 0bf93fd0-f147-4fc8-a55f-18cf92e36aa3 -->
- One decision is under the wrong term: its line ends in `; <heading>, <heading>` and reaches those decisions only. <!-- from: 5742d0d1-8c34-4787-b334-5c0c4ba9f83d -->
- A decision means the term by a form that was no word of it when it was asked, `sliver` for `slice`: its `terms:` line does not hold the form, so the form enters the aliases first and the line names the decision, `replaced: a sliver = a slice; <heading>`. <!-- from: 8fe9ed40-551a-4ccb-b0d9-3f9e7b7b9a0f, 2aeb2a98-90d9-4c53-a6c4-7c0ad45cdf84, c0677721-1d13-4b83-bdce-7e9c64b65e8c, 6108b8b2-911e-443b-abe0-4c6f8b407384 -->

A line holds a text: `a slice` takes the noun with its article, where a bare `slice` takes every place the word stands in, a verb of the same form too. <!-- from: 2aeb2a98-90d9-4c53-a6c4-7c0ad45cdf84 -->
A line changes the word and what goes with it, its article or its ending. One that changes what a sentence says changes what the owner picked. <!-- from: 2aeb2a98-90d9-4c53-a6c4-7c0ad45cdf84, b23d52fe-5300-4097-a043-c8837cb32a0a, dad5273c-afe2-4ab1-a451-e2a5d4d9a26d -->
The tool writes each decision again in the new text: a new decision under a new id, with the answer and the place of the one it supersedes, and no word limit on what the tool wrote. The reader reads each, and the owner reads the old text against the new at the approvals. <!-- from: b23d52fe-5300-4097-a043-c8837cb32a0a, e4a046f8-7dbd-4595-8dea-0b69706c0e91, 45dde93e-9b20-4c87-a111-f41ece03a44a, 8f2855b6-a6f7-418c-9b7a-e6d7f2d299a3, e109f056-2d70-4922-a848-9109221c8a11 -->
The tool does not touch the sentences of a topic summary: the planner puts the new word into those that hold the old one, before the approval of the file. <!-- from: e4a046f8-7dbd-4595-8dea-0b69706c0e91, 11e89c94-826e-4820-883b-b49f1d0bccc2, 8d996338-4bd9-4362-9838-de3dd806be32 -->
Where the new word gives two decisions one heading, the two are one decision: the question that supersedes both comes before the word changes. <!-- from: 23f21671-e34c-44aa-8804-6163d975807f, f4f667ad-8714-4e65-897b-c7002e423c28, 98eb92d7-09c9-4f79-bb73-18f554488845 -->
A term is retired by `retired: yes` in its entry once no question names it, after the approvals of its lines. A retired term holds no words. <!-- from: 80275cd3-13f2-4d22-a130-212525ec3608, 0bf93fd0-f147-4fc8-a55f-18cf92e36aa3, c584a68d-e54a-4ad2-8a6b-9d64ed098ae5 -->
A decision that holds the word in its plain sense too, a verb beside the noun, names the term still. The word leaves the term, by a rename or a retire, once no decision names the term by it; a decision that still does is superseded first, by a question that says it in other words. <!-- from: 521e6211-344a-4b56-a1aa-07be956b3b29, 0bf93fd0-f147-4fc8-a55f-18cf92e36aa3, a45bcd34-1d7e-45c9-8a2e-ac9a3f4ca9cc -->

### A place

- A question stands in the wrong place: its depends line moves to what it stands on. In an answered question that line alone is free, and the owner approves the change. <!-- from: 9d443eeb-dcb9-4f67-b975-ebc70a48d187, 1ae15839-2d24-49bd-9d32-ff7204b068f6, 9afe335c-2a7a-4625-b115-f74d3f091cac -->
- A section belongs in another topic file: the planner moves it there whole, with its `id:` and `**Answer:**` lines. Its depends line names a question of its new file or a term, what stood on it moves with it or takes another line, and both files wait for their approvals. <!-- from: 6a85588b-7fb4-4a28-a94f-4498a8690966, 9afe335c-2a7a-4625-b115-f74d3f091cac, 9d443eeb-dcb9-4f67-b975-ebc70a48d187 -->
- A subject is scattered over several topic files: its words go to one term, its sections to one topic file. <!-- from: 6a85588b-7fb4-4a28-a94f-4498a8690966, a45bcd34-1d7e-45c9-8a2e-ac9a3f4ca9cc -->
Every bound holds where an agent wrote: a moved or carried question counts among the four where it now stands. <!-- from: 45dde93e-9b20-4c87-a111-f41ece03a44a, b30c29aa-f2b4-4792-9c9f-acc645a29d4e -->

## Planner notes

What a planner learns of the code and the field ends with its session; a planner note carries it to the session that makes the next move. A planner that learned what that session needs writes one. <!-- from: 4ba98e6d-0dd7-47fd-9c8e-185517e7d4c0, fdcfbfa2-6184-4283-8bff-185462713098 -->

A planner note is a report, not the record. It holds what its planner saw, with the path, and what it measured, with how and with what it did not run, each against a decision or a question, and the decisions beside those. A decision is named by its identifier and quoted, never retold. It says nothing of what must be done, and nothing of what no decision covers: a planner that sees such a thing writes the question, or writes nothing; written down is not settled. A sentence on what the system does with no decision behind it is not a fact; a builder does not build it or test for it, and says it in chat. <!-- from: 4ba98e6d-0dd7-47fd-9c8e-185517e7d4c0, f839c27f-822b-4ed4-8f88-92e05a691bf4 -->

Planner notes lie untracked in `adrdom/notes`: a handoff in `handoff/`, with a line `decisions: <id>, <id>` naming the decisions of its build; every other one in `research/<topic>/`. A move that ends in `with <path>` has a planner note: read it before the move. <!-- from: 640f10f8-6c4e-43a1-b4fe-8eacaad3ab50, c95e9dbe-ffc9-4bd5-ab0a-09dd9196a5a9, 524f844e-2209-4574-8fd8-388a35df30e2, 123402f4-314a-4b16-9cb9-47444db8f4b2 -->

## Build

A decision is built when a move names it, by a session other than the one that wrote its question. <!-- from: 9ba58b6a-bc85-44a5-a720-d8e7a6ff7b31, f8d92841-aef7-4cd7-bd94-0e07c03e4cb6, 9a2ff21b-c20b-4c63-95f2-a7a3cbe236b8 -->
A builder that finds a gap names the decisions it read and why none settles it; the planner weighs the gap and writes a question only when the record does not settle it, saying in chat what it found settled and by which decision. <!-- from: c3127af2-4c96-48d5-a164-bac49a9a09ec -->
A decision is built once a test outside `adrdom/` carries the comment `adr: <id>` and shows the code follows it; write the test if none exists. One test may carry several `adr:` comments. <!-- from: 4319a653-6901-446c-94ab-6420ef472134, 3460d220-e523-448b-aeff-baa8051b7d06, c49997ee-10e7-48e0-b66b-43f8b09758a6 -->
A current decision no test names, and a test whose `adr: <id>` names a decision that is not current, fail nothing: check prints a count of each, and `adr show --all` lists them with their moves. <!-- from: 3460d220-e523-448b-aeff-baa8051b7d06, 2381d759-f85f-484e-9031-fadbe6ea045a, 0ccc4bce-6254-46cf-9880-1a61973bccf0 -->
Code that follows a decision may carry the comment `adr-code: <id>`, found by search; it counts as no test and no rule judges it. <!-- from: 1259323f-cdec-4101-9d47-a165a286089f -->
In a satellite, `adrdom/primary` holds the path to the record; a test there with `adr: <id>` counts for the primary, and a command that writes the record runs in the primary. <!-- from: a8280dd1-4bfa-4eeb-9656-1cd06381590a, 13ddec51-ce03-4645-99ae-2bbf4f30712d, 0e16fbf3-1401-4538-bd12-25303994af10 -->

## Review

A behaviour is what the code does or prints. In a review of a build, name the decision behind each behaviour the diff adds or changes; a behaviour with no decision behind it is a finding. Findings go in chat. <!-- from: 125ee772-d011-4dab-b53e-97a09ec03198, c3127af2-4c96-48d5-a164-bac49a9a09ec, 41c41584-1ea3-4f15-b7ec-76a1dc99d32f, 0a742360-83c2-479d-b858-4bea646c9b36 -->

## Blame

An old prose file, the origin, enters the records through a blame file, `adrdom/blame/<name>.md`, which the owner approves before any heading is written from it. Git keeps the text; the blame file copies none of it. <!-- from: e879fe72-ec07-48cd-9902-2b158aaae726, d2851ea1-fcb6-476a-b321-c813a594d5e5, ecb18413-cb3e-437e-9444-3cdd406ed67d, 108053a8-c2c3-4561-874c-2f573a5409f2 -->

```
origin: docs/adr/old-file.md
blob: <git hash-object docs/adr/old-file.md>

1-9	detail
10-14	decision
15-22	detail
```

A row is a line range, a tab, and one word: `decision` marks a range the owner settles by picking an option, `detail` every other range. A single line is the range `3-3`. The ranges reach every line of the origin, counted as an editor shows them; a range may appear in more than one row. Whether a decision is in the records, or contradicts one, is found in planning, not in the row. <!-- from: d2851ea1-fcb6-476a-b321-c813a594d5e5, 5c399a14-1e5c-48eb-b502-b57524c01c24, e879fe72-ec07-48cd-9902-2b158aaae726, 41c41584-1ea3-4f15-b7ec-76a1dc99d32f -->
Approve writes an `id:` line under `blob:`. While the origin is in the repository, check compares it with `blob:`: when the origin changes, write the rows and `blob:` again, keep `id:`, and the owner approves again. Once approved, the owner may delete the origin. <!-- from: e879fe72-ec07-48cd-9902-2b158aaae726, d2851ea1-fcb6-476a-b321-c813a594d5e5, 6f6e7f4a-d733-4f3a-99f9-6a47fec5db70, 0c3d498a-c540-47f3-8384-050fc044c109 -->
Then write the headings from the decision rows, each in the topic file of its subject, with a blame line under the heading: `blame: old-file 10-14 23-30, other 3-9`: the name without `.md`, then the range of each row the question came from; a second blame file after a comma. A blame line says the question was written from the origin. A question that supersedes a decision was written in its place, not from the origin, and holds none. A row that planning merges into another heading, or drops as a copy, needs no heading; `adr show --questions <blame file>` prints how many rows each question names and how many none does. From there the plan goes through the steps above. <!-- from: 27ce61b1-dc7a-4cc7-b767-26a1a3628510, 69708a07-469c-406b-9e25-63da1605b432, e879fe72-ec07-48cd-9902-2b158aaae726, a469ecb9-a4f1-4a2a-89c5-7378cc1138b4, 46fc51ff-66b9-4841-a953-ae0d4c2fc424 -->
