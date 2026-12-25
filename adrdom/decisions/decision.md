# Decision

What an answer fixes in a question and what it leaves free, how a newer decision takes an older one out of force, how the owner refuses a question, and what leaves a topic file.

### Does a decision change after it is answered?
depends: 41c41584-1ea3-4f15-b7ec-76a1dc99d32f, b36113a1-1384-4e4c-a798-8399f4181366, 2bae531b-c4df-48a0-89a0-3d52726741ea
id: dad5273c-afe2-4ab1-a451-e2a5d4d9a26d
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, answered=b36113a1-1384-4e4c-a798-8399f4181366, answers=b36113a1-1384-4e4c-a798-8399f4181366, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, identifier=e877e4a9-2caf-4fe6-9f82-5476a2abb00b, ledger=e18b82d8-5271-4385-bbab-2b89e5da278f, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, supersedes=2bae531b-c4df-48a0-89a0-3d52726741ea

Problem: when an answered decision can be edited, the spec moves under the owner and nobody can say what the owner picked when a line of code was written.
Standard: architecture decision records are immutable once accepted; a change is a new record that supersedes the old one.

- A) No: an answered decision never changes; it leaves force only when a newer decision supersedes it.
  Why: what the owner picked stays readable exactly as picked, and every change is a new question the owner answers.
  Costs: a decision that is slightly wrong is replaced whole by a new question, and its test moves to the successor.
- B) Yes, through separate owner commands to amend, drop or split a decision, each written to the ledger.
  Why: each kind of change has its own named route.
  Costs: three more owner commands to guard, and a decision's sentence changes under its own identifier.
- C) Yes: the owner edits the decision in place and the ledger records the edit.
  Why: the cheapest change for the owner.
  Costs: the text an agent built against moves without a new question, which is how a spec drifts.

**Answer:** A

### Does check fail an answered question whose text changed?
depends: dad5273c-afe2-4ab1-a451-e2a5d4d9a26d
id: cd83e277-ebf0-4458-a77a-c526ab4cfeca
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, answered=b36113a1-1384-4e4c-a798-8399f4181366, check=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, depends=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, ledger=e18b82d8-5271-4385-bbab-2b89e5da278f, question=277a8338-c57a-43cc-8b28-6b42e9347f6a

Problem: an answered decision never changes, but it sits in a text file an agent can edit; an edit nothing notices moves the decision silently.
Standard: tamper-evident logs store a hash of each record and verify it on every read.

- A) Yes: the ledger holds a hash of each answered question's text, and check fails any answered question whose text no longer matches it.
  Why: a silent edit becomes a failed check at the next commit.
  Costs: a harmless edit, such as a typo fix, fails the same way and needs a new question.
- B) No: git history shows every edit, and review catches it.
  Why: nothing new in the tool.
  Costs: the catch depends on someone reading the diff.

**Answer:** A

### Does check at a commit read the staged files?
depends: cd83e277-ebf0-4458-a77a-c526ab4cfeca
id: 34e81f57-9b3c-4dc4-a2ba-ca227523177d
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, answered=b36113a1-1384-4e4c-a798-8399f4181366, check=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, question=277a8338-c57a-43cc-8b28-6b42e9347f6a

Problem: a changed answered question can be staged while the working tree holds the old text, and check reads the working tree, so the commit passes.
Standard: pre-commit hooks judge the content the commit records, the way the pre-commit framework and lint-staged set unstaged changes aside first.

- A) Yes: at a commit, check reads every file it judges from the staged content, and the working tree only when it runs outside a commit.
  Why: what check passes is exactly what enters git.
  Costs: a fix left unstaged does not count until it is staged.
- B) No: check reads the working tree at a commit as it does outside one.
  Why: one way of reading, and the result matches what the agent sees on disk.
  Costs: a staged file that differs from the working tree enters git unchecked.

**Answer:** A

### What does an answer leave free to change in a question?
depends: dad5273c-afe2-4ab1-a451-e2a5d4d9a26d
id: 9d443eeb-dcb9-4f67-b975-ebc70a48d187
terms: answer=b36113a1-1384-4e4c-a798-8399f4181366, asked=3c8d4c9c-abca-4faa-b7c1-aae39951376c, asking=3c8d4c9c-abca-4faa-b7c1-aae39951376c, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, depends=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, identifier=e877e4a9-2caf-4fe6-9f82-5476a2abb00b, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, question=277a8338-c57a-43cc-8b28-6b42e9347f6a

Problem: a question that stands in the wrong place is put right only by asking it again, and every decision standing on it leaves force.
Standard: a change keeps its identity while its parent changes (a Jujutsu change ID, a Gerrit Change-Id).

- A) Its depends line alone.
  Why: what the owner picked stays fixed, and a wrong place is put right without a new question.
  Costs: where a decision stands is not fixed by its answer.
- B) Nothing.
  Why: an answer fixes all the owner read, the place of the question with it.
  Costs: a question in the wrong place is asked again, under a new identifier, with every test comment rewritten.

**Answer:** A

### What does change the depends line of an answered question?
depends: 9d443eeb-dcb9-4f67-b975-ebc70a48d187=A
id: 1ae15839-2d24-49bd-9d32-ff7204b068f6
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, answered=b36113a1-1384-4e4c-a798-8399f4181366, approval=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, depends=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, supersede=2bae531b-c4df-48a0-89a0-3d52726741ea, topic file=08193e75-dd89-4857-8e9f-b19e1a9e75e6

Problem: a depends line free to change says what falls at a supersede, and an agent may change it so that nothing falls.
Standard: a new patch set of a merged structure goes through review again (Gerrit).

- A) An approval of its topic file.
  Why: the owner accepted where each question stands, and accepts each change of it.
  Costs: a wrong change passes when the owner misses it at the approval.
- B) A commit that carries the changed line.
  Why: a wrong place is put right with no act of the owner.
  Costs: an agent alone settles what a supersede takes out of force.

**Answer:** A

### What does the owner see of a decision that stays current through a changed depends line?
depends: 1ae15839-2d24-49bd-9d32-ff7204b068f6=A
id: 5a9d5075-6e44-48ac-8c86-f5e4d7280f74
terms: approval=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approvals=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, current=e2533580-1486-4dc9-8697-e6c53605fe72, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, depends=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, refuses=0942e445-0163-423e-8ba7-84dd8ac07045, supersedes=2bae531b-c4df-48a0-89a0-3d52726741ea

Problem: a decision taken off a question that the same plan supersedes stays current, whether or not its meaning stood on that question.
Standard: a changed requirement marks each link to it suspect for a person to clear (DOORS suspect links).

- A) At the approval, each such decision apart from every other change of the plan.
  Why: the owner reads the few changes that keep a decision current, not all of them alike.
  Costs: what is shown judges nothing; a right change and a wrong one look the same.
- B) Nothing: approve refuses a plan that supersedes a question and changes a depends line naming it.
  Why: no decision stays current by a change the owner could miss.
  Costs: two approvals for one reordering, and the first alone hides what the second does.

**Answer:** A

### What does the ledger hold of the depends lines of an answered question?
depends: 9d443eeb-dcb9-4f67-b975-ebc70a48d187=A
id: 68982893-6a13-42f7-aac2-c038a1caec30
terms: answer=b36113a1-1384-4e4c-a798-8399f4181366, answered=b36113a1-1384-4e4c-a798-8399f4181366, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, depends=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, ledger=e18b82d8-5271-4385-bbab-2b89e5da278f, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, topic file=08193e75-dd89-4857-8e9f-b19e1a9e75e6

Problem: once a depends line changes after the answer, the topic file shows only where the decision stands now.
Standard: a rewrite leaves a marker from the old version to the new (Mercurial obsolescence markers).

- A) Every depends line it had since its answer.
  Why: the ledger alone says where a decision stood at any time.
  Costs: the ledger grows with each change of a line.
- B) Nothing; git history holds them.
  Why: the ledger holds no new kind of row.
  Costs: where a decision stood is found only by reading git history.

**Answer:** A

### Does one decision supersede several?
depends: dad5273c-afe2-4ab1-a451-e2a5d4d9a26d
id: f4f667ad-8714-4e65-897b-c7002e423c28
terms: answer=b36113a1-1384-4e4c-a798-8399f4181366, answered=b36113a1-1384-4e4c-a798-8399f4181366, asked=3c8d4c9c-abca-4faa-b7c1-aae39951376c, current=e2533580-1486-4dc9-8697-e6c53605fe72, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, decisions=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, questions=277a8338-c57a-43cc-8b28-6b42e9347f6a, supersede=2bae531b-c4df-48a0-89a0-3d52726741ea, superseded=2bae531b-c4df-48a0-89a0-3d52726741ea, supersedes=2bae531b-c4df-48a0-89a0-3d52726741ea, topic=292a10b8-c287-4d71-b2bd-840da0a6de61

Problem: when a whole topic's premise turns out wrong, replacing its decisions one at a time costs one question and one answer per decision, and splitting one decision into several has no route.
Standard: architecture decision records let a new record supersede an earlier one by reference; most tools allow one link each way.

- A) Yes, in both directions: a supersedes line may name several decisions, and several newer decisions may name the same older one; each target must be current when the question is asked, and the older one leaves force when the first replacement is answered.
  Why: a wrong premise costs one question, and each part of a split stays its own decision.
  Costs: one answer can end many decisions at once, so the chosen sentence has to say what holds now for all of them.
- B) One to one: a supersedes line names one decision, and a decision is superseded once.
  Why: every link reads alone.
  Costs: replacing a topic of ten decisions is ten questions, and a split has no route.

**Answer:** A

### Does a question bear the heading of a decision of its topic file that it supersedes?
depends: f4f667ad-8714-4e65-897b-c7002e423c28
id: 98eb92d7-09c9-4f79-bb73-18f554488845
terms: answer=b36113a1-1384-4e4c-a798-8399f4181366, asked=3c8d4c9c-abca-4faa-b7c1-aae39951376c, asks=3c8d4c9c-abca-4faa-b7c1-aae39951376c, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, depends=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, record=68536615-d17e-4399-ad6c-2a2cf8622b2b, supersedes=2bae531b-c4df-48a0-89a0-3d52726741ea, topic file=08193e75-dd89-4857-8e9f-b19e1a9e75e6

Problem: a question that asks a decision's question again takes other words to pass, and its heading is bent for the tool.
Standard: a new version of a record keeps its title; the version tells the two apart.

- A) Yes.
  Why: the question keeps its words; a name means the question on a depends line, the decision on a supersedes line.
  Costs: two sections of one heading stand in the file until the answer strikes the older.
- B) No.
  Why: one heading names one section of a file at every moment.
  Costs: a question asked again is reworded to differ from the decision it replaces.

**Answer:** A

### Does a supersedes line name every current decision standing on its target?
depends: f4f667ad-8714-4e65-897b-c7002e423c28
id: 796a2544-43e5-43db-b5d3-8a4e737ec9c6
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, answer=b36113a1-1384-4e4c-a798-8399f4181366, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, check=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, current=e2533580-1486-4dc9-8697-e6c53605fe72, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, decisions=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, questions=277a8338-c57a-43cc-8b28-6b42e9347f6a, refuses=0942e445-0163-423e-8ba7-84dd8ac07045, superseded=2bae531b-c4df-48a0-89a0-3d52726741ea, supersedes=2bae531b-c4df-48a0-89a0-3d52726741ea, topic file=08193e75-dd89-4857-8e9f-b19e1a9e75e6

Problem: a decision leaves force while decisions standing on it stay current, and nothing says so.
Standard: referential integrity: a record that others reference is not removed while the references stand.

- A) Yes: the line names every current decision standing on a named target, in every topic file and through the decisions standing on those, and approve refuses a line that leaves one out and names the missing ones.
  Why: no decision loses its ground unnoticed; the plan holds the whole tree that changes, and the owner reads it as one.
  Costs: approve reads every topic file to find the tree; a dependent in another file leaves force with the root, and its replacement is written in the root's file or after the root's answer.
- B) No: the line names what the agent chooses, and check reports every current decision left standing on a superseded one until a question supersedes it.
  Why: a small change stays small; the owner is not made to decide again what would not move.
  Costs: between the answer and the follow-up questions, current decisions stand on nothing; the report is the only guard, and the follow-up rests on the agent.

**Answer:** A

### What does keep current a decision a supersedes line names for standing on its target?
depends: 796a2544-43e5-43db-b5d3-8a4e737ec9c6
id: 76d61368-2837-486a-9e62-5448b5a32b11
terms: answer=b36113a1-1384-4e4c-a798-8399f4181366, answer set=9d634996-475e-4ddc-8113-05c404ad9d5c, answered=b36113a1-1384-4e4c-a798-8399f4181366, answers=b36113a1-1384-4e4c-a798-8399f4181366, approval=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approves=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, current=e2533580-1486-4dc9-8697-e6c53605fe72, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, depends=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, stands on=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, superseded=2bae531b-c4df-48a0-89a0-3d52726741ea, supersedes=2bae531b-c4df-48a0-89a0-3d52726741ea, topic file=08193e75-dd89-4857-8e9f-b19e1a9e75e6

Problem: a decision that stands on a superseded one leaves force with it, though it holds under the newer decision as well.
Standard: a rebase carries a child change onto the new parent when it still applies (Gerrit, Jujutsu).

- A) An answer set on its entry; at an answer in it, the newer decision replaces each superseded one under it.
  Why: the owner approves under which answers each decision holds, and none stands on a question with no decision.
  Costs: the approval of its topic file judges the answer set as the depends entry it becomes.
- B) Nothing: it leaves force at the answer with the decision under it.
  Why: no decision stays current over a question the owner answered after it.
  Costs: one question and one answer for each decision that would have held.

**Answer:** A

### What turns the supersedes line into identifiers?
depends: f4f667ad-8714-4e65-897b-c7002e423c28
supersedes: 3b8da790-ea0c-4ca5-860a-980c7bc5f361
unrelated: 7a1e7b81-0967-4ed2-8a8a-c7153056836f, 7cad9922-9bd1-4c1a-aedc-df1f77c83e1f, a82db5b7-969c-44e9-9eec-876ead7099d3, 796a2544-43e5-43db-b5d3-8a4e737ec9c6, c6da863d-5085-402f-815a-9bb832b4df7e, 83190b10-8060-47c1-8194-f6a5c4f0d703, d2851ea1-fcb6-476a-b321-c813a594d5e5, 08a1b488-32fc-4dc7-b4b3-93a6e768725f, f4f667ad-8714-4e65-897b-c7002e423c28, f5c242b6-e2f6-45a3-8c61-c743f3ad794f, 46fc51ff-66b9-4841-a953-ae0d4c2fc424, 178a232e-b51c-4122-a1a9-9e9ed6970748, 277a8338-c57a-43cc-8b28-6b42e9347f6a
id: f19e7914-ad97-4f6b-87dd-9301e53cd068
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, approval=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approves=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, ask=3c8d4c9c-abca-4faa-b7c1-aae39951376c, checked=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, depends=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, identifier=e877e4a9-2caf-4fe6-9f82-5476a2abb00b, identifiers=e877e4a9-2caf-4fe6-9f82-5476a2abb00b, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, stands on=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, supersedes=2bae531b-c4df-48a0-89a0-3d52726741ea, topic file=08193e75-dd89-4857-8e9f-b19e1a9e75e6

Problem: the agent writes a supersedes line with the heading of the decision it replaces; one command turns the heading into its identifier, and which one sets when the line is written.
Standard: one rule for every reference in a topic file.

- A) Approve: the line belongs to the plan, written under the heading before approval, turned like a depends line.
  Why: the owner approves what a question replaces together with what it stands on, and one command turns every reference.
  Costs: a line written after approval waits for a second approval, and the target's currency is checked again at ask.
- B) Ask: the line is written with the body, after approval; ask turns it and freezes it with the body.
  Why: the plan comes first and the body with its line second; nothing under a heading changes between approval and ask.
  Costs: the line is no part of the plan the owner approves; approve turns one kind of reference, ask another.
- C) Whichever command sees a heading on the line.
  Why: the agent writes the line whenever it finds the need.
  Costs: two commands hold the same rule.

**Answer:** A

### Does the owner answer a question with a refusal?
depends: b36113a1-1384-4e4c-a798-8399f4181366, 0942e445-0163-423e-8ba7-84dd8ac07045, 277a8338-c57a-43cc-8b28-6b42e9347f6a
id: b782664f-7465-4e1e-99e0-13f6dd2de774
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, answer=b36113a1-1384-4e4c-a798-8399f4181366, answers=b36113a1-1384-4e4c-a798-8399f4181366, approved=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, asked=3c8d4c9c-abca-4faa-b7c1-aae39951376c, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, identifier=e877e4a9-2caf-4fe6-9f82-5476a2abb00b, ledger=e18b82d8-5271-4385-bbab-2b89e5da278f, options=43778946-d44c-4acf-a766-0a4915fce199, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, refusal=0942e445-0163-423e-8ba7-84dd8ac07045, refused=0942e445-0163-423e-8ba7-84dd8ac07045, tier=f4819229-0bf1-4ca0-a2a7-bd2f318fbe8c

Problem: a question whose heading assumes something nothing has settled, or whose options are all wrong, has no honest letter; without another move the owner picks a wrong letter or the plan is rolled back.
Standard: review tools let a reviewer reject a change without editing it.

- A) Yes: the owner answers with a letter or a refusal; a refused question closes with no decision and no test, its identifier never returns, and a replacement is a new question.
  Why: one owner move closes a bad question, and the work goes forward from where it is.
  Costs: a second kind of answer in the ledger and on the page.
- B) No: a letter only; a bad question is struck from the plan, the plan approved again, and the tier asked again.
  Why: one kind of answer.
  Costs: three owner moves per bad question.
- C) Yes, and the refused question stays open for the agent to rewrite under the same identifier.
  Why: the identifier and its place in the plan survive.
  Costs: an asked question's text moves under its identifier after the owner read it.

**Answer:** A

### Does a refused question stay in its topic file?
depends: b782664f-7465-4e1e-99e0-13f6dd2de774
id: 6b3d8e59-e145-49e1-860d-a79d753d745c
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, approved=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approves=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, asked=3c8d4c9c-abca-4faa-b7c1-aae39951376c, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, ledger=e18b82d8-5271-4385-bbab-2b89e5da278f, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, questions=277a8338-c57a-43cc-8b28-6b42e9347f6a, refusal=0942e445-0163-423e-8ba7-84dd8ac07045, refused=0942e445-0163-423e-8ba7-84dd8ac07045, topic file=08193e75-dd89-4857-8e9f-b19e1a9e75e6

Problem: a refused question has a body, a ledger event and no decision; if it leaves at once the file loses what was turned away, and if it never leaves the file carries it for good.
Standard: issue trackers keep a closed item visible until a deliberate act archives it.

- A) Yes, until the next plan change: the section stays, marked refused, and when the owner approves a plan that drops it, the section is gone.
  Why: the file shows what was turned away until the plan moves on, and removal stays the owner's act.
  Costs: a refused section sits in the file between the refusal and the next plan change.
- B) Yes, for good: no plan change may drop a refused section.
  Why: the file is a full record of what was asked.
  Costs: dead sections pile up with no way out.
- C) No: the agent removes the section at its next commit, and the ledger event is the only record.
  Why: the file holds only live questions.
  Costs: an agent edit removes an asked heading from an approved plan, and the plan fails until the owner approves again.

**Answer:** A

### What does leave a topic file by a plan change?
depends: 6b3d8e59-e145-49e1-860d-a79d753d745c
supersedes: 79da6500-2246-4a80-baf1-0eaf7cad49ee, b5ca161f-c88c-4f02-a9d9-1d406cf3a252
id: 6a85588b-7fb4-4a28-a94f-4498a8690966
terms: approval=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, current=e2533580-1486-4dc9-8697-e6c53605fe72, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, identifier=e877e4a9-2caf-4fe6-9f82-5476a2abb00b, move=d904dc0d-231f-4e93-ac74-7babe888107d, moves=d904dc0d-231f-4e93-ac74-7babe888107d, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, refused=0942e445-0163-423e-8ba7-84dd8ac07045, supersede=2bae531b-c4df-48a0-89a0-3d52726741ea, superseded=2bae531b-c4df-48a0-89a0-3d52726741ea, supersedes=2bae531b-c4df-48a0-89a0-3d52726741ea, topic=292a10b8-c287-4d71-b2bd-840da0a6de61, topic file=08193e75-dd89-4857-8e9f-b19e1a9e75e6, topic files=08193e75-dd89-4857-8e9f-b19e1a9e75e6

Problem: a topic gathered into another topic keeps its topic file for good, since a current decision's section leaves only by a supersede.
Standard: a file moves between directories with its history; version control keeps the old path.

- A) A superseded or refused section, a section moved to another topic file, and a file left with no question.
  Why: a decision moves to the topic of its subject under its identifier.
  Costs: one move changes two topic files, and each waits for its approval.
- B) A superseded or refused section, and a file left with no question.
  Why: a section leaves a topic file only once nothing current is in it.
  Costs: a decision reaches another topic file only by a question that supersedes it.

**Answer:** A

### What does strike a superseded question's section from its topic file?
depends: 6a85588b-7fb4-4a28-a94f-4498a8690966=*
supersedes: b5ca161f-c88c-4f02-a9d9-1d406cf3a252
id: eb8546f6-0653-4c69-a6b0-65cb7dd6b4e0
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, answer=b36113a1-1384-4e4c-a798-8399f4181366, answered=b36113a1-1384-4e4c-a798-8399f4181366, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approved=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approves=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, check=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, superseded=2bae531b-c4df-48a0-89a0-3d52726741ea, supersedes=2bae531b-c4df-48a0-89a0-3d52726741ea, topic file=08193e75-dd89-4857-8e9f-b19e1a9e75e6, topic files=08193e75-dd89-4857-8e9f-b19e1a9e75e6

Problem: a superseded section may leave by a plan change, and no command makes one, so topic files fill with sections show hides.
Standard: a working document drops what is replaced the moment it is replaced; version control keeps the old text.

- A) Answer: every run strikes each superseded section from every topic file, and check reports one still there.
  Why: the command that supersedes leaves no dead section behind, and the ones that piled up go at the next answer.
  Costs: answer writes topic files beyond the one answered; a file's approved hash is read without the struck sections.
- B) The agent, as a plan change the owner approves.
  Why: every edit of a topic file stays an edit the owner reads.
  Costs: nothing makes the change, so dead sections pile up until someone strikes them and the owner approves each file.
- C) Approve: it strikes each superseded section of the file it approves.
  Why: a file is cleaned by the owner's act, when the owner reads it anyway.
  Costs: a file with no plan change keeps its dead sections for good.

**Answer:** A

### Does a refused question hold the tiers above it?
depends: b782664f-7465-4e1e-99e0-13f6dd2de774
id: 506b3c6d-3d0a-4a02-98de-3b8a573d2fe9
terms: answered=b36113a1-1384-4e4c-a798-8399f4181366, approves=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, asked=3c8d4c9c-abca-4faa-b7c1-aae39951376c, asking=3c8d4c9c-abca-4faa-b7c1-aae39951376c, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, questions=277a8338-c57a-43cc-8b28-6b42e9347f6a, refusal=0942e445-0163-423e-8ba7-84dd8ac07045, refused=0942e445-0163-423e-8ba7-84dd8ac07045, tier=f4819229-0bf1-4ca0-a2a7-bd2f318fbe8c, tiers=f4819229-0bf1-4ca0-a2a7-bd2f318fbe8c, topic=292a10b8-c287-4d71-b2bd-840da0a6de61

Problem: a question above a refused one was written on the assumption the refused one would be answered; asking it anyway puts a question before the owner whose ground is gone.
Standard: dependency-ordered work stops at the unmet prerequisite and names it; nothing proceeds on a placeholder.

- A) Yes: a refused question counts as unanswered for its tier, so the next tier waits until the owner approves a plan change that drops or replaces it.
  Why: nothing is asked on ground the owner turned away, and the refusal sends the plan back through the one gate.
  Costs: one refusal holds every tier above it until a plan change.
- B) No: a refused question counts as settled, and the next tier opens.
  Why: a refusal never stalls the topic.
  Costs: questions standing on the refused one reach the owner with their ground gone.

**Answer:** A
