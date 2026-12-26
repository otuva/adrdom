# Prints

No command names a status or computes a move of its own, and a command prints only what was asked, with the findings and the moves.
decisions: Does a command name a status of its own?, Does a command compute a move of its own?, What does a command print of what it reads in the records?
Of a thing it names the tool prints the identifier, the heading or name and the file; of one asked for whole, its text as the record holds it, with what binds; of one that has a move, who makes the move, the act and what the move reads.
decisions: What does the tool print of a thing in the records it names?, What does the tool print of a thing in the records asked for whole?, Does the tool print what binds where it prints text of the record that does not?, What does the tool print of a thing in the records that has a move?
Show prints what its arguments name, an identifier or its opening, a heading, a name, a topic, a file or words, and with no argument what has a move.
decisions: What does show print of the records?, What names a thing in the records to show?
Words match the questions that hold any of them whole, and when they match nothing show prints the three questions nearest by embedding.
decisions: What do words given to show match?, What does show print when words match nothing in the records?
Of a topic file show prints the sentences of its topic summary, then its questions; a command keeps a computed view under a flag.
decisions: What does show print of a topic file?, Does a command keep a computed view under a flag?
A writing command prints the event it wrote or the finding that stopped it; a finding line holds what it found and the move, and a refusal names the command that clears it and who runs it.
decisions: What does a writing command print?, What does a finding line hold?, Does a refusal name the command that clears it?
The ui renders what the commands print.
decisions: Does the ui render what the commands print?

### Does a command name a status of its own?
depends: 209081f4-864f-4ef6-8909-65da87f135e5, e18b82d8-5271-4385-bbab-2b89e5da278f, 08193e75-dd89-4857-8e9f-b19e1a9e75e6, 277a8338-c57a-43cc-8b28-6b42e9347f6a, f590059d-b681-40ec-8a1c-c8916d71f6bb, 108053a8-c2c3-4561-874c-2f573a5409f2
unrelated: b0e865b4-9204-4c55-9f5b-dcb755b3a03b, 902bd279-e6c1-4a21-9637-a3a43f360bae, aa275fac-def5-42a2-8a61-660142acad8e, b3cb190d-d6f1-4930-bdcd-7827e31ac62a, 796a2544-43e5-43db-b5d3-8a4e737ec9c6, c6da863d-5085-402f-815a-9bb832b4df7e, dfd32ef6-c2ac-40ef-b8b3-9c58732516b1, aefa7f3c-70c3-412e-8d73-16ff9e2b703a, 61e73795-63de-4669-b09f-48be96919325, aa475aa3-05b2-429a-b33a-46b1dcb52049, 7cad9922-9bd1-4c1a-aedc-df1f77c83e1f, aef1b384-2b33-47a2-92a8-ec7f8fb258ef, 75075c78-fe3c-4fd8-8a33-29a5913d9d34, c3127af2-4c96-48d5-a164-bac49a9a09ec, 38216d39-b064-4927-ab60-951a3c89e388, fe14991d-9715-4ae0-9a23-d314a950d3b9, aac5c313-dedd-466b-a0c3-ead5e99ce913, 848e1b76-9cfe-483b-94dd-094eb9b2f995, 069a6b4a-de35-45f3-8c6c-8e254bf40565, 3fc35d4f-90f3-4425-9dac-951a89631fdf, bceceda8-133a-4c9b-b439-b5c1a4414a02, 36dfbeaa-698d-4a57-b3b0-d425348e14a5, c84a4bd9-fc2d-44f0-b333-172978f61544, 6addc2f4-ff23-4fc6-851e-7cd67063b9f8, 7857d633-2055-47eb-857f-cb70da9fa7ba, d981f6b0-df0d-428f-8c0e-e220b1651fa1
id: f53ac3b9-efde-427c-8027-19988aa8fda7
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, approval=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approved=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, blame file=108053a8-c2c3-4561-874c-2f573a5409f2, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, status=209081f4-864f-4ef6-8909-65da87f135e5, statuses=209081f4-864f-4ef6-8909-65da87f135e5, term=f590059d-b681-40ec-8a1c-c8916d71f6bb, topic file=08193e75-dd89-4857-8e9f-b19e1a9e75e6

Problem: the statuses of a question are one list in the code, and the statuses of a topic file, a term and a blame file are words each message picks for itself: new or changed, awaiting approval, not approved, removed.
Standard: a state machine with a closed set of statuses, each named once.

- A) No.
  Why: every thing's statuses are one closed list the tool holds, and every command prints a status by that name.
  Costs: a list per thing; a message that needs a status the list lacks waits for a decision.
- B) Yes.
  Why: each command describes what it sees in its own words.
  Costs: two commands name one status two ways, and an agent adds a status no decision gave.

**Answer:** A

### Does a command compute a move of its own?
depends: f53ac3b9-efde-427c-8027-19988aa8fda7
unrelated: 902bd279-e6c1-4a21-9637-a3a43f360bae, dfd32ef6-c2ac-40ef-b8b3-9c58732516b1, aefa7f3c-70c3-412e-8d73-16ff9e2b703a, d3be71e4-ce7b-43b0-86a8-e86868521f99, 98d5d389-8315-41da-9970-666e31f3a94d, bc4291c8-98f1-499d-8e02-46e371035e70, 61e73795-63de-4669-b09f-48be96919325, f422c5db-13d0-4ff7-9e43-b68ab44a7cb9, b0e865b4-9204-4c55-9f5b-dcb755b3a03b, c3127af2-4c96-48d5-a164-bac49a9a09ec, 796a2544-43e5-43db-b5d3-8a4e737ec9c6, ce19c883-c61d-477b-a6d4-fee5134c6e9a, 23d53545-c238-48cc-ae5e-21a2c7aab83e, ae63df95-0643-4108-af65-1e7a0009d631, fe14991d-9715-4ae0-9a23-d314a950d3b9, 848e1b76-9cfe-483b-94dd-094eb9b2f995, 069a6b4a-de35-45f3-8c6c-8e254bf40565, 3fc35d4f-90f3-4425-9dac-951a89631fdf, bceceda8-133a-4c9b-b439-b5c1a4414a02, 36dfbeaa-698d-4a57-b3b0-d425348e14a5, c84a4bd9-fc2d-44f0-b333-172978f61544, 6addc2f4-ff23-4fc6-851e-7cd67063b9f8, 7857d633-2055-47eb-857f-cb70da9fa7ba
id: aac5c313-dedd-466b-a0c3-ead5e99ce913
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, answered=b36113a1-1384-4e4c-a798-8399f4181366, approval=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approved=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, asked=3c8d4c9c-abca-4faa-b7c1-aae39951376c, move=d904dc0d-231f-4e93-ac74-7babe888107d, moves=d904dc0d-231f-4e93-ac74-7babe888107d, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, status=209081f4-864f-4ef6-8909-65da87f135e5

Problem: plan computes its next line on its own and names the owner's approval on a file approved, asked or answered; show computes the move elsewhere, and the two disagree.
Standard: one function per fact, every caller reads it.

- A) No.
  Why: one computation of the move from the status, printed the same by every command that prints one.
  Costs: plan's step lines come from that computation too, and a test holds every command to it.
- B) Yes.
  Why: each command knows its own step best.
  Costs: two commands name two moves for one status, and the agent follows the wrong one.

**Answer:** A

### What does a command print of what it reads in the records?
depends: aac5c313-dedd-466b-a0c3-ead5e99ce913
supersedes: 1af76f91-5644-42ef-97ea-8f70f934c26c, bd83aa22-94fc-49ac-b215-a82990ff8c65, cdc905a2-5b58-4c38-beff-4a8bd3b6f42e, 91f9652a-f053-4b32-9534-c9c39e7639a4, c5e10ae8-258d-4f29-b9fe-13cb7ad2a550, b0acc95b-3dd5-4158-ac5c-65a2159972a9, d1d6fed2-4e1a-44bd-b9cb-22f779a00bce, 6e72f34e-d484-4c63-8332-d284857176fc
id: f699dd2d-cb01-4d32-85de-7fd3ddec7165
terms: ask=3c8d4c9c-abca-4faa-b7c1-aae39951376c, asked=3c8d4c9c-abca-4faa-b7c1-aae39951376c, check=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, findings=ce1bfaa9-0ae8-4065-b8f5-4dc8a67fa862, move=d904dc0d-231f-4e93-ac74-7babe888107d, moves=d904dc0d-231f-4e93-ac74-7babe888107d, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, records=68536615-d17e-4399-ad6c-2a2cf8622b2b, status=209081f4-864f-4ef6-8909-65da87f135e5

Problem: a command prints what the one who runs it did not ask for, and the thing asked for hides in it.
Standard: a query prints its result set and a count of what it left out, as a search engine does.

- A) Only what was asked, with the findings and the moves, and a line where it cut or found nothing.
  Why: one rule for show, check, plan and read; a pass prints nothing, and a cut says what it left out.
  Costs: a count line carries no move; more takes a second run.
- B) What it reads from the records, its status, the findings and the move, and nothing else.
  Why: every line is read for a move.
  Costs: a cut listing cannot say what it left out; a search with no move prints nothing.
- C) Everything it computed on the way.
  Why: the one who runs it sees what the command covered.
  Costs: hundreds of lines around the one thing asked for.

**Answer:** A

### What does the tool print of a thing in the records it names?
depends: f699dd2d-cb01-4d32-85de-7fd3ddec7165
id: d9e7a3fc-1539-4aeb-a83a-d2332e3cedee
terms: definition=607cb55f-c0fa-40af-b290-c17f3ba0f812, finding=ce1bfaa9-0ae8-4065-b8f5-4dc8a67fa862, identifier=e877e4a9-2caf-4fe6-9f82-5476a2abb00b, move=d904dc0d-231f-4e93-ac74-7babe888107d, neighbour=daec9ffd-676f-4111-a359-2827bfd4527c, option=43778946-d44c-4acf-a766-0a4915fce199, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, records=68536615-d17e-4399-ad6c-2a2cf8622b2b, status=209081f4-864f-4ef6-8909-65da87f135e5

Problem: a move, a neighbour or a finding names a question by its heading alone, and a second command is run to find its identifier and file.
Standard: a reference carries its key and its location, as a compiler message carries file and line.

- A) Its identifier, its heading or name, its file, then the option picked, the status or the definition.
  Why: one form in every command; what the tool names is fetched by identifier with no second search.
  Costs: every line that names a question grows by an identifier and a file.
- B) Its heading or name alone, and the identifier under a flag.
  Why: the shortest line.
  Costs: a second run for the identifier; a heading reworded later finds nothing.

**Answer:** A

### What does the tool print of a thing in the records asked for whole?
depends: d9e7a3fc-1539-4aeb-a83a-d2332e3cedee
id: 8de020ad-a554-4b3a-82f5-9b0ddd254c39
terms: asked=3c8d4c9c-abca-4faa-b7c1-aae39951376c, builder=c49997ee-10e7-48e0-b66b-43f8b09758a6, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, option=43778946-d44c-4acf-a766-0a4915fce199, reader=be0d6f5c-ae1b-4753-8ec7-0f4b03d84641, record=68536615-d17e-4399-ad6c-2a2cf8622b2b, records=68536615-d17e-4399-ad6c-2a2cf8622b2b, stands on=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, topic file=08193e75-dd89-4857-8e9f-b19e1a9e75e6

Problem: the body of a decision is read from the topic file, among sections and lines the tool would have left out.
Standard: a listing prints a summary and the full item on request, as git log and git show do.

- A) Its text as the record holds it, the option picked marked, what it stands on, what stands on it.
  Why: one request brings all a builder reads of a decision; nobody opens the file.
  Costs: the whole form is one size; a reader after one line gets them all.
- B) Its text as the record holds it, and each reference line under a flag of its own.
  Why: each run prints one kind of line.
  Costs: three runs to read one decision with what stands around it.

**Answer:** A

### Does the tool print what binds where it prints text of the record that does not?
depends: 8de020ad-a554-4b3a-82f5-9b0ddd254c39
id: 323021f1-3545-48a0-b20d-0bdf90048cb6
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, brief=1d9df88a-40f6-4235-a083-e063fde634fe, option=43778946-d44c-4acf-a766-0a4915fce199, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, record=68536615-d17e-4399-ad6c-2a2cf8622b2b

Problem: text that does not bind is printed beside option sentences, and an agent builds from it as if the owner picked it.
Standard: a specification marks its notes as informative beside the normative text.

- A) Yes.
  Why: an agent reads which sentence binds at the place it reads the rest.
  Costs: one more line in each such print.
- B) No.
  Why: the print holds the text of the record and no word of the tool.
  Costs: the rule stands once in the brief, far from where the text is read.

**Answer:** A

### What does the tool print of a thing in the records that has a move?
depends: d9e7a3fc-1539-4aeb-a83a-d2332e3cedee
supersedes: b0acc95b-3dd5-4158-ac5c-65a2159972a9, d1d6fed2-4e1a-44bd-b9cb-22f779a00bce, 6e72f34e-d484-4c63-8332-d284857176fc
id: 91c63162-ddba-43de-a5fd-f595b0170209
terms: answer=b36113a1-1384-4e4c-a798-8399f4181366, answers=b36113a1-1384-4e4c-a798-8399f4181366, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approves=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, asked=3c8d4c9c-abca-4faa-b7c1-aae39951376c, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, move=d904dc0d-231f-4e93-ac74-7babe888107d, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, records=68536615-d17e-4399-ad6c-2a2cf8622b2b

Problem: the one whose move it is reads the lines that move needs from a listing built for a file, not for the move.
Standard: a task list prints each task with what it needs, as a review queue shows the change beside the request.

- A) Who makes the move, the act, and what that move reads.
  Why: approve reads lines, answer reads bodies, a build reads the decision; a new kind of move adds no rule.
  Costs: what a move reads is derived from that move's decision, not listed in this one.
- B) Who makes the move and the act; what the move reads is asked for whole.
  Why: the shortest move line.
  Costs: the owner approves lines and answers bodies after a second run.

**Answer:** A

### Does show print an answered question's reference lines?
depends: 91c63162-ddba-43de-a5fd-f595b0170209
supersedes: d1d6fed2-4e1a-44bd-b9cb-22f779a00bce
id: 852f2fcc-e9d5-422c-aa2c-b962f926281d
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, answered=b36113a1-1384-4e4c-a798-8399f4181366, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, asked=3c8d4c9c-abca-4faa-b7c1-aae39951376c, asks=3c8d4c9c-abca-4faa-b7c1-aae39951376c, blame lines=108053a8-c2c3-4561-874c-2f573a5409f2, depends=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, move=d904dc0d-231f-4e93-ac74-7babe888107d, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, supersedes=2bae531b-c4df-48a0-89a0-3d52726741ea

Problem: the depends, supersedes and blame lines of every answered question fill half of show's listing of a file, and no move on an answered question reads them.
Standard: a listing prints what the next step reads; what stands behind a closed item is shown on request.

- A) No.
  Why: approve reads the lines of an unanswered question; an answered one's print when it is asked for whole.
  Costs: an agent after an answered question's lines asks for the question whole.
- B) Yes.
  Why: every line of every question in one listing.
  Costs: lines no move reads make most of the listing of a settled file.

**Answer:** A

### Does a command read the records for what it does not print?
depends: f699dd2d-cb01-4d32-85de-7fd3ddec7165
id: 39745cad-29da-4e1a-8d45-88d41511f2e0
terms: decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, record=68536615-d17e-4399-ad6c-2a2cf8622b2b, records=68536615-d17e-4399-ad6c-2a2cf8622b2b, status=209081f4-864f-4ef6-8909-65da87f135e5

Problem: a command that prints one decision reads every test file of the repository before it prints.
Standard: lazy evaluation: a query computes what its result needs.

- A) No.
  Why: a command that prints one decision reads what that decision needs; its time follows what it prints.
  Costs: each view computes its own inputs; what the tool keeps between runs is a cache it can lose.
- B) Yes.
  Why: one pass computes every status, and each command prints its part.
  Costs: every run pays for the whole record, whatever it prints.

**Answer:** A

### What does show print of the records?
depends: f699dd2d-cb01-4d32-85de-7fd3ddec7165
supersedes: c5e10ae8-258d-4f29-b9fe-13cb7ad2a550
id: 0b065754-5de8-45ee-8831-7e73629d830f
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, asked=3c8d4c9c-abca-4faa-b7c1-aae39951376c, asks=3c8d4c9c-abca-4faa-b7c1-aae39951376c, current=e2533580-1486-4dc9-8697-e6c53605fe72, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, decisions=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, move=d904dc0d-231f-4e93-ac74-7babe888107d, moves=d904dc0d-231f-4e93-ac74-7babe888107d, record=68536615-d17e-4399-ad6c-2a2cf8622b2b, records=68536615-d17e-4399-ad6c-2a2cf8622b2b, status=209081f4-864f-4ef6-8909-65da87f135e5, topic=292a10b8-c287-4d71-b2bd-840da0a6de61

Problem: show with no argument prints every current decision, and an agent after one decision filters hundreds of lines or reads the files.
Standard: a query tool prints what the query names; with no query, what needs attention, as git status does.

- A) What its arguments name; with no argument, what has a move.
  Why: an agent asks for a decision and gets that decision; a bare run is the list of moves.
  Costs: nothing prints the whole record in one run; a topic is asked for by name.
- B) Every current decision and every move; an argument narrows it to a file.
  Why: one run holds everything an agent builds on.
  Costs: the listing grows with every decision, and one decision is found by filtering it.
- C) Every move, and the decisions under a flag.
  Why: the shortest bare listing.
  Costs: the flag prints every decision again; one decision is found by filtering.

**Answer:** A

### What names a thing in the records to show?
depends: 0b065754-5de8-45ee-8831-7e73629d830f
id: d6281523-7525-41ec-8cb5-ab10eb345d44
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, identifier=e877e4a9-2caf-4fe6-9f82-5476a2abb00b, identifiers=e877e4a9-2caf-4fe6-9f82-5476a2abb00b, records=68536615-d17e-4399-ad6c-2a2cf8622b2b, topic=292a10b8-c287-4d71-b2bd-840da0a6de61

Problem: show takes a file path alone, and an agent holding a word, an identifier or a heading has nothing to give it.
Standard: one search box takes whatever the user has, as a code host finds by hash, path or words.

- A) Its identifier or the opening of one, its heading, name, topic or file, or words it holds.
  Why: whatever the agent holds finds the thing; several identifiers bring several things in one run.
  Costs: show tells a word from a name, a topic and an identifier by what the records hold.
- B) Its identifier or its file; words are searched with another command.
  Why: each command takes one kind of argument.
  Costs: the agent learns two commands and picks before it knows what it holds.

**Answer:** A

### What names a superseded question to show?
depends: d6281523-7525-41ec-8cb5-ab10eb345d44
id: 414b7128-b4ca-4875-89ee-876ccc5753bb
terms: current=e2533580-1486-4dc9-8697-e6c53605fe72, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, identifier=e877e4a9-2caf-4fe6-9f82-5476a2abb00b, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, questions=277a8338-c57a-43cc-8b28-6b42e9347f6a, superseded=2bae531b-c4df-48a0-89a0-3d52726741ea

Problem: a superseded question among the matches of a search reads as a decision in force.
Standard: a search over live data leaves out the archive, and a direct key still resolves, as a permalink does.

- A) Its identifier alone.
  Why: a test comment that names it still finds what it was; no search and no listing prints it.
  Costs: what a decision replaced is found by identifier, from the line that names it.
- B) Everything that names a current decision.
  Why: the history of a subject comes with the subject.
  Costs: every search prints questions that bind nothing, beside those that do.

**Answer:** A

### What do words given to show match?
depends: d6281523-7525-41ec-8cb5-ab10eb345d44
id: 87e93b8e-885a-4ab0-ad9d-62aa658fdbc6
terms: asked=3c8d4c9c-abca-4faa-b7c1-aae39951376c, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, embedding=fa0b0e24-b7cf-471b-94b6-6d167e8ad269, embedding index=bf7da2dd-d8a7-41b8-9898-11cf68d0e833, embedding model=a7b0b910-57f6-4c59-b904-b42f78db63f7, option=43778946-d44c-4acf-a766-0a4915fce199, options=43778946-d44c-4acf-a766-0a4915fce199, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, questions=277a8338-c57a-43cc-8b28-6b42e9347f6a

Problem: a pattern over the listing matches headings and options alone, and a decision that names the word in its body is not found.
Standard: full-text search ranked by field weight, as BM25 with a boosted title field.

- A) Questions holding any of the words whole, in heading, option or body; more words and the heading rank first.
  Why: the decision that names the word anywhere is found, and the one about it comes first.
  Costs: the tool keeps a word index beside the embedding index; a word in another form is not matched.
- B) Questions nearest the words by embedding.
  Why: a subject is found whatever words name it.
  Costs: a question holding the word may rank below ten that hold none; every run loads the embedding model.
- C) Questions holding every word whole.
  Why: the shortest list.
  Costs: two subjects asked for together match nothing.

**Answer:** A

### What does show print of a question that words match in its body alone?
depends: 87e93b8e-885a-4ab0-ad9d-62aa658fdbc6
id: 91c4dfbb-618e-42ef-a901-617c7ef21f0d
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, asking=3c8d4c9c-abca-4faa-b7c1-aae39951376c, checked=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, option=43778946-d44c-4acf-a766-0a4915fce199, question=277a8338-c57a-43cc-8b28-6b42e9347f6a

Problem: an entry found by a word in its body shows a heading and an option that do not hold the word, and reads as a wrong match.
Standard: a search result prints the line that matched, as grep and a search engine's snippet do.

- A) The line that holds the word, under the entry.
  Why: the agent sees why the question matched without asking for it whole.
  Costs: one more line on such entries; a long line is cut.
- B) Nothing beyond the entry.
  Why: every entry has one size.
  Costs: a match in the body is checked by asking for each question whole.

**Answer:** A

### What does show print when words match nothing in the records?
depends: 87e93b8e-885a-4ab0-ad9d-62aa658fdbc6
id: ca2ec4d5-78d5-4013-93b4-1b7d19b0d521
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, answer=b36113a1-1384-4e4c-a798-8399f4181366, embedding=fa0b0e24-b7cf-471b-94b6-6d167e8ad269, embedding model=a7b0b910-57f6-4c59-b904-b42f78db63f7, questions=277a8338-c57a-43cc-8b28-6b42e9347f6a, records=68536615-d17e-4399-ad6c-2a2cf8622b2b

Problem: an agent that finds nothing cannot tell an uncovered subject from a subject written in other words.
Standard: a search with no hit says so and offers the nearest, as did-you-mean does.

- A) One line saying so, then the three questions nearest by embedding, marked as near.
  Why: no hit is one line; a subject written in other words still surfaces.
  Costs: the run loads the embedding model; the three may be unrelated, and the mark says so.
- B) One line saying so.
  Why: the shortest answer, with no model.
  Costs: a subject written in other words is found by guessing words.

**Answer:** A

### What bounds the questions show prints?
depends: 0b065754-5de8-45ee-8831-7e73629d830f
supersedes: c5e10ae8-258d-4f29-b9fe-13cb7ad2a550
id: 7ed5147d-a851-4353-a3d4-f5eea88f1d6d
terms: questions=277a8338-c57a-43cc-8b28-6b42e9347f6a, record=68536615-d17e-4399-ad6c-2a2cf8622b2b, topic file=08193e75-dd89-4857-8e9f-b19e1a9e75e6

Problem: a common word matches dozens of questions, and all of them printed is the listing nobody reads.
Standard: a result page: the best few, the total, and the way to the next, as a search engine prints.

- A) Ten of what words or no argument found, then the count per topic file and the command for the rest.
  Why: the best ten fit a screen; the line says how much is left and how to get it.
  Costs: a survey of a subject takes a second run; ten is one number for every record.
- B) Every match.
  Why: nothing is left out.
  Costs: a common word prints dozens of entries; the best is found by reading down.
- C) Ten, and a count.
  Why: the shortest closing line.
  Costs: the rest is found by guessing a flag.

**Answer:** A

### What does check print of a finding that waits for a builder?
depends: 7ed5147d-a851-4353-a3d4-f5eea88f1d6d
id: 0ccc4bce-6254-46cf-9880-1a61973bccf0
terms: builder=c49997ee-10e7-48e0-b66b-43f8b09758a6, check=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, finding=ce1bfaa9-0ae8-4065-b8f5-4dc8a67fa862

Problem: check prints each untested decision and each test tied to a decision out of force at every commit and push, and a finding that fails is found among them.
Standard: a gate prints what failed and a count of its warnings; the list is a query of its own (a linter's summary line).

- A) One line for each kind: how many there are, and the show command that lists them.
  Why: a run that passes prints a few lines, and what fails stands alone.
  Costs: a builder reads the list from show, and check names no single decision of them.
- B) Each finding on a line of its own.
  Why: every waiting decision is named at every commit.
  Costs: the output grows with every decision that waits, and a finding that fails is searched for.

**Answer:** A

### Does show print what changed in a file since its latest approval?
depends: 0b065754-5de8-45ee-8831-7e73629d830f
supersedes: 91f9652a-f053-4b32-9534-c9c39e7639a4, d1d6fed2-4e1a-44bd-b9cb-22f779a00bce, b0acc95b-3dd5-4158-ac5c-65a2159972a9, 6e72f34e-d484-4c63-8332-d284857176fc
id: a99d89df-824d-46aa-8966-63301dfc429f
terms: approval=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approves=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, blame=108053a8-c2c3-4561-874c-2f573a5409f2, blame file=108053a8-c2c3-4561-874c-2f573a5409f2, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, refuses=0942e445-0163-423e-8ba7-84dd8ac07045, status=209081f4-864f-4ef6-8909-65da87f135e5, terms file=528fe6f6-6d77-42d5-9086-017048d1448d, topic file=08193e75-dd89-4857-8e9f-b19e1a9e75e6

Problem: the owner runs approve without a view of what it approves: show prints a topic file the same before and after approval, never its bodies, and refuses the terms file and a blame path.
Standard: a diff before a commit: the change is read before it is signed.

- A) Yes.
  Why: show takes every file approve takes and prints the headings, lines, bodies, entries or rows beyond its latest approval, marked.
  Costs: show parses the terms file and a blame file; a plan change prints the change, not the file.
- B) No.
  Why: show prints status, and a draft is read with git diff.
  Costs: the owner leaves the tool to see what approve will sign.

**Answer:** A

### What does show print of a topic file?
depends: 0b065754-5de8-45ee-8831-7e73629d830f
id: 8563f049-e30f-4d26-b606-f897eca64041
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, decisions=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, questions=277a8338-c57a-43cc-8b28-6b42e9347f6a, topic=292a10b8-c287-4d71-b2bd-840da0a6de61, topic file=08193e75-dd89-4857-8e9f-b19e1a9e75e6, topic summary=8d996338-4bd9-4362-9838-de3dd806be32

Problem: an agent whose words matched no question has no text to read for what the decisions of a topic say together.
Standard: a directory listing opens with its readme.

- A) The sentences of its topic summary, then its questions.
  Why: an agent that looks a topic up reads the whole before the parts.
  Costs: the print of a topic file grows by its topic summary.
- B) Its questions alone.
  Why: the shortest print.
  Costs: the topic summary is read only by opening the file.

**Answer:** A

### Does a command keep a computed view under a flag?
depends: f699dd2d-cb01-4d32-85de-7fd3ddec7165
supersedes: cdc905a2-5b58-4c38-beff-4a8bd3b6f42e, d1d6fed2-4e1a-44bd-b9cb-22f779a00bce, b0acc95b-3dd5-4158-ac5c-65a2159972a9, 6e72f34e-d484-4c63-8332-d284857176fc, c5e10ae8-258d-4f29-b9fe-13cb7ad2a550
id: 297c6a8f-227d-4e31-9132-7cd6ff7ac3ad
terms: decisions=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, finding=ce1bfaa9-0ae8-4065-b8f5-4dc8a67fa862, move=d904dc0d-231f-4e93-ac74-7babe888107d, neighbours=daec9ffd-676f-4111-a359-2827bfd4527c, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, reader=be0d6f5c-ae1b-4753-8ec7-0f4b03d84641, status=209081f4-864f-4ef6-8909-65da87f135e5

Problem: show prints the neighbours of every unasked question with the reader's word in its plain listing, five lines per heading that no move reads.
Standard: a computed view is printed on request, under a flag named for it, as git log --graph and ls -l do.

- A) Yes.
  Why: status and move in the listing; a computed view under a flag, or inside a finding or move needing it.
  Costs: a flag per view; a view with no flag is read from the files the tool writes.
- B) No.
  Why: a command prints the status and the move, and nothing computed, flag or not.
  Costs: the nearest decisions and the reader's word are read from plan's output or the reader's file alone.

**Answer:** A

### What does show print of the word a reader gave on a question?
depends: 91c63162-ddba-43de-a5fd-f595b0170209, 297c6a8f-227d-4e31-9132-7cd6ff7ac3ad
supersedes: 6e72f34e-d484-4c63-8332-d284857176fc
id: 4e2c1edd-abb0-48a2-a396-6facfcaf2de5
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, approval=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approves=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approving=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, move=d904dc0d-231f-4e93-ac74-7babe888107d, moves=d904dc0d-231f-4e93-ac74-7babe888107d, neighbour=daec9ffd-676f-4111-a359-2827bfd4527c, option=43778946-d44c-4acf-a766-0a4915fce199, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, reader=be0d6f5c-ae1b-4753-8ec7-0f4b03d84641, record=68536615-d17e-4399-ad6c-2a2cf8622b2b, supersedes=2bae531b-c4df-48a0-89a0-3d52726741ea

Problem: the owner approves a plan reading the agent's lines, and the reader's word on those lines, inconsistent, same or closes, is printed to the agent alone.
Standard: a review listing shows a disputed item beside the item, and the full analysis on request.

- A) Under the question, inconsistent, same or closes with its letter, beside a neighbour no supersedes line names; all under --reader.
  Why: the owner sees a disputed line and the option the record forces before approving; the rest stays under the flag.
  Costs: a view with no move on its line; show reads the reader's file for each question.
- B) Every word under --reader, nothing in the plain listing.
  Why: the plain listing stays the agent's lines and the moves.
  Costs: the owner runs the flag before each approval, or approves a disputed line unseen.
- C) Nothing: the reader's word is read in plan's output alone.
  Why: no new line form.
  Costs: the owner never sees the reader's word; the agent's line stands alone at approval.

**Answer:** A

### What does plan print of a neighbour at the body step?
depends: 4e2c1edd-abb0-48a2-a396-6facfcaf2de5
id: 9984884d-4708-4754-80ad-44347af284ea
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, ask=3c8d4c9c-abca-4faa-b7c1-aae39951376c, move=d904dc0d-231f-4e93-ac74-7babe888107d, neighbour=daec9ffd-676f-4111-a359-2827bfd4527c, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, reader=be0d6f5c-ae1b-4753-8ec7-0f4b03d84641, supersedes=2bae531b-c4df-48a0-89a0-3d52726741ea

Problem: plan prints every neighbour with the reader's word, and the move stands under rows that ask nothing of the agent.
Standard: a review tool lists the comments that differ from the author's change, not each line a reviewer passed.

- A) What show prints of it: inconsistent, same or closes beside a neighbour no supersedes line names; nothing of any other.
  Why: the agent reads the pairs a second reading differs on, and the move beside them.
  Costs: a word that agrees is read under show --reader alone.
- B) Every neighbour, with the reader's word and the line the agent wrote.
  Why: one run shows the whole second reading.
  Costs: the rows that differ are found by reading every row.

**Answer:** A

### Does a command refuse what check lets pass?
depends: 78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, 0942e445-0163-423e-8ba7-84dd8ac07045, ce1bfaa9-0ae8-4065-b8f5-4dc8a67fa862
supersedes: fe14991d-9715-4ae0-9a23-d314a950d3b9, 069a6b4a-de35-45f3-8c6c-8e254bf40565, 184b5bcb-fa72-436b-92cb-4d4605366c59, de1c5329-e448-45eb-b14c-88b8654447a4, 7857d633-2055-47eb-857f-cb70da9fa7ba, b80e29dc-3f25-4aa8-8fc8-fa5ea57cd051, f3c9e736-157c-4197-b49e-19e3674e4e0c
unrelated: aac5c313-dedd-466b-a0c3-ead5e99ce913, f53ac3b9-efde-427c-8027-19988aa8fda7, 8081c82d-e5c6-485b-a302-07d586f1a01b, b0e865b4-9204-4c55-9f5b-dcb755b3a03b, 4f04bae4-98e3-48eb-9403-3257268e2d87, db07a54d-4d80-4035-a9ef-eabcc0c872b3, 3fc35d4f-90f3-4425-9dac-951a89631fdf, 902bd279-e6c1-4a21-9637-a3a43f360bae, 796a2544-43e5-43db-b5d3-8a4e737ec9c6, 6108b8b2-911e-443b-abe0-4c6f8b407384, c3127af2-4c96-48d5-a164-bac49a9a09ec, aa475aa3-05b2-429a-b33a-46b1dcb52049, 05141f49-d9d2-407c-b60c-ebb195a05864, 44d02e7a-c902-4b89-973c-cf9d5c67c70e, 3cf56867-3918-4ce6-a296-2cc62a91b154, 343d0d28-2c5d-40fc-99aa-22bfba4ea79f, 8846f6d1-cd8c-4b87-b6f2-35bc8adf6763, 6875e4df-207a-4b62-8a89-d3179722a6d7
id: 80b89c24-7d65-43f4-bb03-55e9d85c327d
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, approval=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, ban=ef83beae-6857-4200-b251-a0fcc3c72f9d, check=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, move=d904dc0d-231f-4e93-ac74-7babe888107d, refusal=0942e445-0163-423e-8ba7-84dd8ac07045, refuse=0942e445-0163-423e-8ba7-84dd8ac07045, refused=0942e445-0163-423e-8ba7-84dd8ac07045, refuses=0942e445-0163-423e-8ba7-84dd8ac07045

Problem: approve refuses a draft with a refused word that check passes, and refuses a removed file that check and show report as awaiting approval; each command judges the records on its own.
Standard: one judgement per rule on the records, read by every command that acts on it.

- A) No.
  Why: every rule is judged once and read by every judging command; what approve refuses, check reports with the same move.
  Costs: check reads every rule those commands read; a rule on the input of one command, like ban, stays there.
- B) Yes.
  Why: each command judges what it needs when it writes.
  Costs: a draft passes check and the commit, then stops at approve, and the agent learns the rule from the refusal.

**Answer:** A

### What does a writing command print?
depends: e18b82d8-5271-4385-bbab-2b89e5da278f, ce1bfaa9-0ae8-4065-b8f5-4dc8a67fa862, d904dc0d-231f-4e93-ac74-7babe888107d
supersedes: 069a6b4a-de35-45f3-8c6c-8e254bf40565, 184b5bcb-fa72-436b-92cb-4d4605366c59, 7857d633-2055-47eb-857f-cb70da9fa7ba, b80e29dc-3f25-4aa8-8fc8-fa5ea57cd051, f3c9e736-157c-4197-b49e-19e3674e4e0c, de1c5329-e448-45eb-b14c-88b8654447a4
unrelated: 36dfbeaa-698d-4a57-b3b0-d425348e14a5, aefa7f3c-70c3-412e-8d73-16ff9e2b703a, 3fc35d4f-90f3-4425-9dac-951a89631fdf, 848e1b76-9cfe-483b-94dd-094eb9b2f995, a6f41dee-2381-421a-bcc4-b14af243209b, c84a4bd9-fc2d-44f0-b333-172978f61544, dfd32ef6-c2ac-40ef-b8b3-9c58732516b1, 21ae8ae0-6884-4d3c-8464-024a8a5aae2d, 4f04bae4-98e3-48eb-9403-3257268e2d87, c3127af2-4c96-48d5-a164-bac49a9a09ec, 05141f49-d9d2-407c-b60c-ebb195a05864, 8f81dee1-9c19-447d-baa8-d7d0af691db8, 80b89c24-7d65-43f4-bb03-55e9d85c327d, 44d02e7a-c902-4b89-973c-cf9d5c67c70e, 3cf56867-3918-4ce6-a296-2cc62a91b154, 343d0d28-2c5d-40fc-99aa-22bfba4ea79f, 6875e4df-207a-4b62-8a89-d3179722a6d7
id: 8846f6d1-cd8c-4b87-b6f2-35bc8adf6763
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, answer=b36113a1-1384-4e4c-a798-8399f4181366, answers=b36113a1-1384-4e4c-a798-8399f4181366, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approved=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, ask=3c8d4c9c-abca-4faa-b7c1-aae39951376c, ban=ef83beae-6857-4200-b251-a0fcc3c72f9d, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, finding=ce1bfaa9-0ae8-4065-b8f5-4dc8a67fa862, install=1b98cdea-dc1b-4789-8f67-68d130d7a49d, move=d904dc0d-231f-4e93-ac74-7babe888107d, moves=d904dc0d-231f-4e93-ac74-7babe888107d, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, tier=f4819229-0bf1-4ca0-a2a7-bd2f318fbe8c

Problem: approve, answer and ask print tier lines and the lines of other commands, install and the ban rebuild print lines no decision names, and what the owner reads after an act has no decision behind it.
Standard: a command that writes prints one line per event, as git commit does, or nothing, as mv does.

- A) The event it wrote, one line each, or the finding that stopped it, and nothing else.
  Why: the one who runs it reads what changed; the move after it comes from show.
  Costs: the move after an act takes a second command.
- B) Nothing on success; the finding that stopped it on a stop.
  Why: silence is success.
  Costs: an owner who runs approve sees no sign of what was approved.
- C) The event it wrote and the moves that follow it.
  Why: one command gives the agent its next move.
  Costs: ask repeats what show prints, and the owner's answer lines reach a terminal the owner answers from the page.

**Answer:** A

### What does a finding line hold?
depends: 8846f6d1-cd8c-4b87-b6f2-35bc8adf6763
supersedes: 343d0d28-2c5d-40fc-99aa-22bfba4ea79f, 44d02e7a-c902-4b89-973c-cf9d5c67c70e, 3cf56867-3918-4ce6-a296-2cc62a91b154, 6875e4df-207a-4b62-8a89-d3179722a6d7
unrelated: 80b89c24-7d65-43f4-bb03-55e9d85c327d, 24bdcbde-d9f4-45a0-8c3d-37e53569e950, b0554224-15e4-4e91-a2bb-9ae5667803f4, bd83aa22-94fc-49ac-b215-a82990ff8c65, d1d6fed2-4e1a-44bd-b9cb-22f779a00bce, c96518bf-470d-45c0-8b86-eaf8f54cb490, 0487a1cf-eb61-4bf8-bd16-eed899d22d2c, 010901e0-c02d-49eb-98bc-d584756d7f51, 8846f6d1-cd8c-4b87-b6f2-35bc8adf6763, 209081f4-864f-4ef6-8909-65da87f135e5, 6ef9eca6-fd8b-4211-aae7-00b37a2a9245, c3127af2-4c96-48d5-a164-bac49a9a09ec, d2851ea1-fcb6-476a-b321-c813a594d5e5, 4319a653-6901-446c-94ab-6420ef472134, 05141f49-d9d2-407c-b60c-ebb195a05864, 9a2ff21b-c20b-4c63-95f2-a7a3cbe236b8, 17059963-8eb3-479c-8f12-1df7b25b19f6, a9e9e370-7768-4a79-b67b-7fe0926b5670, a5503032-f7f1-45a2-874a-5580d1211d37
id: 50b31713-4fea-4aa3-842a-79c2750660ba
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, brief=1d9df88a-40f6-4235-a083-e063fde634fe, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, finding=ce1bfaa9-0ae8-4065-b8f5-4dc8a67fa862, move=d904dc0d-231f-4e93-ac74-7babe888107d, moves=d904dc0d-231f-4e93-ac74-7babe888107d, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d

Problem: the middle part of a finding is the writer's words, held by review alone, and it moves no agent.
Standard: a compiler error names what failed and where, and leaves the fix to the writer.

- A) What it found and the move, from the tool's fixed set of acts; nothing on what the rule protects.
  Why: the line holds only what the tool knows, and the brief teaches the agent the acts.
  Costs: an agent that skipped the brief sees no purpose in the line.
- B) What it found, what the rule protects in the writer's words, and the move.
  Why: the purpose stands beside the fault for an agent that read nothing else.
  Costs: a hand-written text for every rule, held by review alone, changing no act.
- C) What it found, the heading of the decision it judges, and the move.
  Why: the record names the rule in the owner's words, nothing hand-written.
  Costs: a terminal in any repository prints the headings of this tool's own record.

**Answer:** A

### Does a finding hold the identifier of the decision it judges?
depends: 50b31713-4fea-4aa3-842a-79c2750660ba
supersedes: de1c5329-e448-45eb-b14c-88b8654447a4
unrelated: 946263aa-519a-47aa-b743-5cdcf52f5d35, 7a1e7b81-0967-4ed2-8a8a-c7153056836f, 7cad9922-9bd1-4c1a-aedc-df1f77c83e1f, 796a2544-43e5-43db-b5d3-8a4e737ec9c6, c6da863d-5085-402f-815a-9bb832b4df7e, 6108b8b2-911e-443b-abe0-4c6f8b407384, de5ed5b1-3a83-4403-8953-941cb7e94390, c3127af2-4c96-48d5-a164-bac49a9a09ec, 14180eab-60a4-48d3-8efc-c1b23a96ce3a, 4b407ee1-1e64-4ca1-842b-69773fc0e48a, 7c306235-6243-4d79-b9aa-08ed19662779, 4319a653-6901-446c-94ab-6420ef472134, 3460d220-e523-448b-aeff-baa8051b7d06, e2533580-1486-4dc9-8697-e6c53605fe72, 2bae531b-c4df-48a0-89a0-3d52726741ea, 1259323f-cdec-4101-9d47-a165a286089f, 184b5bcb-fa72-436b-92cb-4d4605366c59, ee27fd4c-89b7-411f-a3e4-2535c49b6d1b, d2851ea1-fcb6-476a-b321-c813a594d5e5
id: 24bdcbde-d9f4-45a0-8c3d-37e53569e950
terms: current=e2533580-1486-4dc9-8697-e6c53605fe72, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, finding=ce1bfaa9-0ae8-4065-b8f5-4dc8a67fa862, findings=ce1bfaa9-0ae8-4065-b8f5-4dc8a67fa862, identifier=e877e4a9-2caf-4fe6-9f82-5476a2abb00b, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, superseded=2bae531b-c4df-48a0-89a0-3d52726741ea

Problem: a finding is tagged with a name the code picks, tells, plan, ids; nothing ties a message to the decision it judges, and a message with no decision behind it is written like the rest.
Standard: every diagnostic carries a stable code that documentation and tests key on.

- A) Yes.
  Why: a finding with no current decision behind it cannot be built; one test holds every finding to its decision.
  Costs: the identifier stays in the code and the test, never on the line; a superseded decision re-tags its findings.
- B) No.
  Why: the code names its rules as it likes; the record and the messages stay apart.
  Costs: a message with no decision behind it passes every gate and is caught at review alone.

**Answer:** A

### Does a refusal name the command that clears it?
depends: 50b31713-4fea-4aa3-842a-79c2750660ba
id: b0e865b4-9204-4c55-9f5b-dcb755b3a03b
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, refusal=0942e445-0163-423e-8ba7-84dd8ac07045

Problem: a refusal that names only what failed leaves the agent to guess the next move, and a guess can route around a decision or take a step that belongs to the owner.
Standard: actionable error messages state what failed and what to do next.

- A) Yes: every refusal names what failed, the command that clears it and who runs that command, the agent or the owner.
  Why: the agent's next move is given, and a line ending in the owner's command tells the agent to stop and hand that command over.
  Costs: every new refusal needs a known next move before it can be written.
- B) No: a refusal names what failed, and the agent works out the fix.
  Why: messages stay short and prescribe nothing for cases nobody foresaw.
  Costs: the agent guesses, and nothing marks a step as the owner's.

**Answer:** A

### Does the tool colour what it prints on a terminal?
depends: 1d7e59ea-99e3-4d4b-9928-5dabca62723d, f90dbd5b-8fbe-4899-8588-f8762795c2e2
unrelated: 44d02e7a-c902-4b89-973c-cf9d5c67c70e, 3cf56867-3918-4ce6-a296-2cc62a91b154, 6875e4df-207a-4b62-8a89-d3179722a6d7, 27bd0855-a6c8-4cda-a82b-bf95022a14b0, c5e10ae8-258d-4f29-b9fe-13cb7ad2a550, bd83aa22-94fc-49ac-b215-a82990ff8c65, 8846f6d1-cd8c-4b87-b6f2-35bc8adf6763, d1d6fed2-4e1a-44bd-b9cb-22f779a00bce, cdc905a2-5b58-4c38-beff-4a8bd3b6f42e, b0acc95b-3dd5-4158-ac5c-65a2159972a9, 11be073c-ce91-44d8-833a-ef0b5e0b1672, 1af76f91-5644-42ef-97ea-8f70f934c26c, 9a2ff21b-c20b-4c63-95f2-a7a3cbe236b8, a9e9e370-7768-4a79-b67b-7fe0926b5670, a5503032-f7f1-45a2-874a-5580d1211d37
id: 17059963-8eb3-479c-8f12-1df7b25b19f6
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, check=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, findings=ce1bfaa9-0ae8-4065-b8f5-4dc8a67fa862, moves=d904dc0d-231f-4e93-ac74-7babe888107d, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, refusal=0942e445-0163-423e-8ba7-84dd8ac07045, statuses=209081f4-864f-4ef6-8909-65da87f135e5

Problem: statuses, findings and moves print in one shade, and the owner reads a disputed line, a refusal and a settled question alike.
Standard: a command colours its output when standard output is a terminal, prints plain when piped, and honours NO_COLOR.

- A) Yes.
  Why: the owner's eye finds the line to act on; an agent and the tests read piped output, plain.
  Costs: a palette per line kind, a terminal check before every print, and the page's own rendering of it.
- B) No.
  Why: one output everywhere; nothing to check.
  Costs: the owner reads every listing in one shade.

**Answer:** A

### What does the tool add to the shape of a terminal listing?
depends: 17059963-8eb3-479c-8f12-1df7b25b19f6
unrelated: 6875e4df-207a-4b62-8a89-d3179722a6d7, 44d02e7a-c902-4b89-973c-cf9d5c67c70e, 3cf56867-3918-4ce6-a296-2cc62a91b154, bf7da2dd-d8a7-41b8-9898-11cf68d0e833, c5e10ae8-258d-4f29-b9fe-13cb7ad2a550, de8ef568-3a8d-42ba-bef7-d7fd467b27be, 7127ab1e-c313-4c51-9134-c09d551682cf, 149c9a73-16eb-46aa-9806-2950423ee1a2, b0554224-15e4-4e91-a2bb-9ae5667803f4, 010901e0-c02d-49eb-98bc-d584756d7f51, bd83aa22-94fc-49ac-b215-a82990ff8c65, d1d6fed2-4e1a-44bd-b9cb-22f779a00bce, 8846f6d1-cd8c-4b87-b6f2-35bc8adf6763, b0acc95b-3dd5-4158-ac5c-65a2159972a9, 9a2ff21b-c20b-4c63-95f2-a7a3cbe236b8, a9e9e370-7768-4a79-b67b-7fe0926b5670, 50b31713-4fea-4aa3-842a-79c2750660ba
id: a5503032-f7f1-45a2-874a-5580d1211d37
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, check=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, findings=ce1bfaa9-0ae8-4065-b8f5-4dc8a67fa862, moves=d904dc0d-231f-4e93-ac74-7babe888107d, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, questions=277a8338-c57a-43cc-8b28-6b42e9347f6a, status=209081f4-864f-4ef6-8909-65da87f135e5, statuses=209081f4-864f-4ef6-8909-65da87f135e5

Problem: every line prints at one indent with no break between the questions, the findings and the moves, and a listing of a file runs on as one block.
Standard: a listing groups its lines, with a blank line between groups and a header per group, as git status does; piped output stays one line per item.

- A) Blank lines and headers between questions, findings and moves on a terminal; piped output one line per item.
  Why: the groups read apart, coloured or not; a line per item stays for the agent and the tests.
  Costs: a header per group, a terminal check before every listing, and the page's own rendering of the groups.
- B) Nothing.
  Why: one output on a terminal and in a pipe.
  Costs: the owner reads a file's listing as one block.
- C) Tables: columns aligned per group with a header row, on a terminal; piped output one line per item.
  Why: statuses and headings line up.
  Costs: column widths per group, wrapping of long headings, and a second form of every line.

**Answer:** A

### Does the ui render what the commands print?
depends: 8846f6d1-cd8c-4b87-b6f2-35bc8adf6763, a5503032-f7f1-45a2-874a-5580d1211d37
unrelated: 3cf56867-3918-4ce6-a296-2cc62a91b154, cdc905a2-5b58-4c38-beff-4a8bd3b6f42e, 44d02e7a-c902-4b89-973c-cf9d5c67c70e, 1af76f91-5644-42ef-97ea-8f70f934c26c, c5e10ae8-258d-4f29-b9fe-13cb7ad2a550, d1d6fed2-4e1a-44bd-b9cb-22f779a00bce, b0acc95b-3dd5-4158-ac5c-65a2159972a9, f53ac3b9-efde-427c-8027-19988aa8fda7, ece60954-56d4-4622-883e-265f3b997c9f, 11be073c-ce91-44d8-833a-ef0b5e0b1672, 644b43ce-be10-4e9a-a7d5-71b27c51e365, bd83aa22-94fc-49ac-b215-a82990ff8c65, 17059963-8eb3-479c-8f12-1df7b25b19f6, 50b31713-4fea-4aa3-842a-79c2750660ba
id: a9e9e370-7768-4a79-b67b-7fe0926b5670
terms: check=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, findings=ce1bfaa9-0ae8-4065-b8f5-4dc8a67fa862, moves=d904dc0d-231f-4e93-ac74-7babe888107d, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, statuses=209081f4-864f-4ef6-8909-65da87f135e5, ui=7127ab1e-c313-4c51-9134-c09d551682cf

Problem: the ui copies check's whole output into a block, shows one open question at a time with no count of the rest, and its lines have no decision behind them apart from the owner's acts.
Standard: one view model, two renderings.

- A) Yes.
  Why: the page renders the same statuses, findings, moves and events the commands print, from the one computation.
  Costs: the page shows nothing the terminal cannot; a page form for every line kind.
- B) No.
  Why: the page is laid out for the owner alone, with its own lines.
  Costs: two sets of lines to hold right, and a line on the page with no decision behind it.

**Answer:** A
