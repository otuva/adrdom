# Decision

How a question becomes a decision and how a decision leaves force: what the owner approves before a question is asked, what is asked at one run, the refusal, what binds once the owner answers and what stays free, and how a newer decision replaces an older one.

### Does ask stop a question outside the plan?
depends: 3c8d4c9c-abca-4faa-b7c1-aae39951376c, 94677ed8-eaf6-46e2-bc71-7392fa0805bf, e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd
id: da59b448-1afb-4469-b40e-69eda8f253c2
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, approval=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approved=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, ask=3c8d4c9c-abca-4faa-b7c1-aae39951376c, asked=3c8d4c9c-abca-4faa-b7c1-aae39951376c, check=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, questions=277a8338-c57a-43cc-8b28-6b42e9347f6a, topic file=08193e75-dd89-4857-8e9f-b19e1a9e75e6

Problem: an agent with a topic file open writes every question it can think of in one pass, and the owner faces a pile of questions instead of a design.
Standard: spec-driven tools have the human approve a plan before tasks are written; most keep approval as a file state and do not stop work that ignores it.

- A) Yes: ask stops any question whose heading is not in the plan the owner approved.
  Why: a rule written only as text did not hold within a single session; a stop in the tool does.
  Costs: every topic file costs the owner an approve before any question is asked.
- B) No: the agent shows the plan to the owner in conversation, and nothing in the tool reads it.
  Why: nothing new in the tool.
  Costs: the agent is the only guard, and the agent is the party that writes the pile.
- C) No: the tool records the approved plan and check warns about questions outside it, stopping nothing.
  Why: the plan is on record without a wall.
  Costs: a warning an agent can walk past holds no better than B.

**Answer:** A

### Does the agent write the bodies before approve?
depends: da59b448-1afb-4469-b40e-69eda8f253c2
supersedes: f01e20ae-00fc-4ec9-a25b-88a90dffc624, 258107eb-2a90-4ce9-a111-d1bba047d423
id: f5eeaacf-1c9f-478b-8a97-2df1aaf39458
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, answer=b36113a1-1384-4e4c-a798-8399f4181366, answer sets=9d634996-475e-4ddc-8113-05c404ad9d5c, answers=b36113a1-1384-4e4c-a798-8399f4181366, approval=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, options=43778946-d44c-4acf-a766-0a4915fce199, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, tiers=f4819229-0bf1-4ca0-a2a7-bd2f318fbe8c

Problem: a tie that shows only in the options is found after the plan is fixed, and fixing it is a plan change.
Standard: review a change whole, structure and content together, once.

- A) Yes.
  Why: the owner reads headings, lines and options once; a tie seen in the options moves the plan before approval.
  Costs: approval covers every body; bodies of upper tiers are written under declared answer sets before any answer.
- B) No.
  Why: approval stays small and early; a body follows the answers under it.
  Costs: a tie that shows only in the options is found after approval, and fixing it is a plan change.

**Answer:** A

### Does check fail a topic file awaiting approval?
depends: f5eeaacf-1c9f-478b-8a97-2df1aaf39458
id: 912f4f3b-1213-435a-af0d-7617017fcff4
terms: approval=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, check=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, refuse=0942e445-0163-423e-8ba7-84dd8ac07045, topic file=08193e75-dd89-4857-8e9f-b19e1a9e75e6

Problem: a plan with its bodies is written in git before the owner reads it; failing it blocks the draft, ignoring it hides it.
Standard: linters report pending items as counts and fail only what is wrong.

- A) No.
  Why: the draft is committed and read in git; the count keeps a stale plan visible.
  Costs: check counts the unapproved files on every run.
- B) Yes.
  Why: nothing unapproved enters git.
  Costs: the plan with its bodies is shown in conversation only, and the hooks refuse the draft commit.

**Answer:** A

### What does check do with a fault on a file awaiting approval?
depends: 912f4f3b-1213-435a-af0d-7617017fcff4
unrelated: 9c3cc17e-33f4-4855-b761-f8f82381cdca, 5fddeeb5-cf54-4550-a701-dd9e4a6a81d6, aa475aa3-05b2-429a-b33a-46b1dcb52049, c10c3a49-e993-4c9f-a46b-4a1ba3646dcf, bf6697e3-8832-4b90-b036-8fecedb55406, 4bb5ef1b-da16-4206-a7d2-c7380c36a4cc, 6ef9eca6-fd8b-4211-aae7-00b37a2a9245, e879fe72-ec07-48cd-9902-2b158aaae726, 751ef30c-6a2f-4936-bf9b-b9d487146e53, 19e1c023-a678-4842-a414-bb0e45c41601, 154e4b9a-c811-4a84-a522-598914eb39f1, c3127af2-4c96-48d5-a164-bac49a9a09ec, a26876ba-5789-4d05-965e-853d00d9edd2, 8b324fe0-621b-44d9-b7fe-f8e0ee15164e, 3ce82f34-a4fc-4918-bb9b-65a0d81a6853, 28b5837d-46ae-459e-ba4c-12265ef07ac1, 5b9170f9-a48e-4ddd-a7dc-73c3be1c2fb8, 178a232e-b51c-4122-a1a9-9e9ed6970748, 9913568f-6b85-4d26-946b-c6e108f9aa51, a82db5b7-969c-44e9-9eec-876ead7099d3, 23f21671-e34c-44aa-8804-6163d975807f
id: 05141f49-d9d2-407c-b60c-ebb195a05864
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, approval=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approved=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, ask=3c8d4c9c-abca-4faa-b7c1-aae39951376c, check=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, refuse=0942e445-0163-423e-8ba7-84dd8ac07045

Problem: a draft is in git before the owner reads it; a fault that approve or ask would stop blocks the draft's commit when check fails it, and hides when check is silent.
Standard: a draft gets warnings; the gate fails only what is submitted.

- A) Prints it as a note and fails nothing; the commit of the draft goes through.
  Why: the agent commits a draft at any point, and approve or ask stops the fault before it has force.
  Costs: a broken draft sits in git until approve or ask is run.
- B) Fails it, as on an approved file.
  Why: nothing broken enters git.
  Costs: a draft commits only when every line is right, and the hooks refuse a draft mid-work.

**Answer:** A

### Does approve hash each question on its own?
depends: da59b448-1afb-4469-b40e-69eda8f253c2
id: 61e73795-63de-4669-b09f-48be96919325
terms: approval=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, check=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, ledger=e18b82d8-5271-4385-bbab-2b89e5da278f, question=277a8338-c57a-43cc-8b28-6b42e9347f6a

Problem: one hash over the whole file means any section leaving or changing unsettles every other section's approval.
Standard: hash content by unit and derive the whole from the parts, so one part's change names itself.

- A) Yes.
  Why: a removed question takes its hash with it and nothing else moves; check sees which section changed.
  Costs: one approval row per question in the ledger; the file's hash is derived from the sorted question hashes.
- B) No.
  Why: one row and one comparison per file.
  Costs: a question removed after approval changes the file hash and the file waits for approval again.

**Answer:** A

### What does approve write for the prose above the first question?
depends: 61e73795-63de-4669-b09f-48be96919325
unrelated: b741b573-a2ee-498e-98fd-3a7e7d319470, f5eeaacf-1c9f-478b-8a97-2df1aaf39458, fcab4bf9-c02d-4094-b3cb-688c4ec312dc, 277a8338-c57a-43cc-8b28-6b42e9347f6a, f5c242b6-e2f6-45a3-8c61-c743f3ad794f, e4a2ef0c-3354-4c9b-a8d9-9e204e544d85, 7cf81ded-be48-4777-b83e-f8a2998c1ab5, d16be877-9422-4f2e-a6a1-e099be9e3b2b, 46fc51ff-66b9-4841-a953-ae0d4c2fc424, f97e62a4-45ab-46c6-b4b1-a674792a4493, d981f6b0-df0d-428f-8c0e-e220b1651fa1, 94677ed8-eaf6-46e2-bc71-7392fa0805bf, e879fe72-ec07-48cd-9902-2b158aaae726, 7a1e7b81-0967-4ed2-8a8a-c7153056836f, 3ce82f34-a4fc-4918-bb9b-65a0d81a6853, 178a232e-b51c-4122-a1a9-9e9ed6970748, 23f21671-e34c-44aa-8804-6163d975807f, 8b324fe0-621b-44d9-b7fe-f8e0ee15164e, 05141f49-d9d2-407c-b60c-ebb195a05864, a82db5b7-969c-44e9-9eec-876ead7099d3, 28b5837d-46ae-459e-ba4c-12265ef07ac1
id: 5b9170f9-a48e-4ddd-a7dc-73c3be1c2fb8
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approved=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, ledger=e18b82d8-5271-4385-bbab-2b89e5da278f, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, topic=292a10b8-c287-4d71-b2bd-840da0a6de61, topic file=08193e75-dd89-4857-8e9f-b19e1a9e75e6

Problem: the prose at the top of a topic file sets the scope of the whole topic; if nothing covers it an agent can rewrite it at will, and one hash over prose and headings together cannot say which of the two changed.
Standard: a log that hashes named parts separately says what changed; one hash over the whole needs a diff to say the same.

- A) One event of its own, over its own hash, apart from the event for the headings.
  Why: every change to a topic file is approved and named for what it was.
  Costs: a typo in the prose costs an approve.
- B) Nothing of its own: one hash and one event over prose and headings together.
  Why: one event per approve.
  Costs: the ledger cannot say whether the plan or the prose changed.
- C) Nothing: the prose is free text.
  Why: the agent edits it freely.
  Costs: the one place in a topic file where an agent changes governed text at will.

**Answer:** A

### Does ask run on a file with unapproved prose?
depends: 5b9170f9-a48e-4ddd-a7dc-73c3be1c2fb8
supersedes: 3ce82f34-a4fc-4918-bb9b-65a0d81a6853, fe14991d-9715-4ae0-9a23-d314a950d3b9, 069a6b4a-de35-45f3-8c6c-8e254bf40565, 184b5bcb-fa72-436b-92cb-4d4605366c59, de1c5329-e448-45eb-b14c-88b8654447a4, 7857d633-2055-47eb-857f-cb70da9fa7ba, b80e29dc-3f25-4aa8-8fc8-fa5ea57cd051, f3c9e736-157c-4197-b49e-19e3674e4e0c
unrelated: fcab4bf9-c02d-4094-b3cb-688c4ec312dc, d808917b-0717-45ad-ab83-9fa274b9a9d4, 4f04bae4-98e3-48eb-9403-3257268e2d87, 912f4f3b-1213-435a-af0d-7617017fcff4, bceceda8-133a-4c9b-b439-b5c1a4414a02, aa475aa3-05b2-429a-b33a-46b1dcb52049, 7d47885f-3a45-45f9-a092-4314301f0d7b, 506b3c6d-3d0a-4a02-98de-3b8a573d2fe9, 6b3d8e59-e145-49e1-860d-a79d753d745c, 11be073c-ce91-44d8-833a-ef0b5e0b1672, 21ae8ae0-6884-4d3c-8464-024a8a5aae2d, da59b448-1afb-4469-b40e-69eda8f253c2, 644b43ce-be10-4e9a-a7d5-71b27c51e365, b0554224-15e4-4e91-a2bb-9ae5667803f4
id: 1cdec741-98e1-4715-a7a5-94f7a73cd425
terms: answers=b36113a1-1384-4e4c-a798-8399f4181366, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approved=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, ask=3c8d4c9c-abca-4faa-b7c1-aae39951376c, asked=3c8d4c9c-abca-4faa-b7c1-aae39951376c, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, question=277a8338-c57a-43cc-8b28-6b42e9347f6a

Problem: a question is asked under prose the owner has not read, and the prose sets the scope the question is read in.
Standard: a change is reviewed whole; a part left unreviewed holds the rest.

- A) No.
  Why: the owner reads a question under prose approved with it.
  Costs: a prose edit holds every question of the file until approve.
- B) Yes.
  Why: a prose edit never holds a question.
  Costs: the owner answers a question under scope text nobody approved.

**Answer:** A

### Does approve withdraw an asked question struck from the plan?
depends: da59b448-1afb-4469-b40e-69eda8f253c2
id: 21ae8ae0-6884-4d3c-8464-024a8a5aae2d
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, answered=b36113a1-1384-4e4c-a798-8399f4181366, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approves=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approving=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, ask=3c8d4c9c-abca-4faa-b7c1-aae39951376c, asked=3c8d4c9c-abca-4faa-b7c1-aae39951376c, check=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, identifier=e877e4a9-2caf-4fe6-9f82-5476a2abb00b, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, topic file=08193e75-dd89-4857-8e9f-b19e1a9e75e6, withdraw=e4a2ef0c-3354-4c9b-a8d9-9e204e544d85, withdrawn=e4a2ef0c-3354-4c9b-a8d9-9e204e544d85, withdraws=e4a2ef0c-3354-4c9b-a8d9-9e204e544d85

Problem: a heading struck after its question was asked leaves an identifier with an asked event and no section; something has to write the event that closes it, and it has to be clear whose act that was.
Standard: issue trackers record a closed item as closed by the person who closed it and keep its history.

- A) Yes: when the owner approves a plan that no longer holds an asked question, approve writes a withdrawn event for it; approve stops when an answered question is missing from every topic file; a withdrawn identifier never returns.
  Why: the strike and the withdrawal are one act the owner performs by approving.
  Costs: an asked question struck from the plan closes only at the owner's next approve.
- B) No: the next ask writes the withdrawn event.
  Why: nothing new in approve.
  Costs: a command the agent runs closes the owner's question, and check fails between the strike and the next ask.
- C) No: a separate owner command withdraws a question before its heading may leave the file.
  Why: an explicit act.
  Costs: a second owner move for one change.

**Answer:** A

### What does ask put to the owner at one run?
depends: da59b448-1afb-4469-b40e-69eda8f253c2
supersedes: 7d47885f-3a45-45f9-a092-4314301f0d7b, 3ce82f34-a4fc-4918-bb9b-65a0d81a6853, 7327cd58-ac58-40a4-8ef2-00072fb552b2, eb2cde37-ebcb-4407-a5b0-9fcda4bd9a4e, 14180eab-60a4-48d3-8efc-c1b23a96ce3a, fe14991d-9715-4ae0-9a23-d314a950d3b9, 069a6b4a-de35-45f3-8c6c-8e254bf40565, 184b5bcb-fa72-436b-92cb-4d4605366c59, de1c5329-e448-45eb-b14c-88b8654447a4, 7857d633-2055-47eb-857f-cb70da9fa7ba, b80e29dc-3f25-4aa8-8fc8-fa5ea57cd051, f3c9e736-157c-4197-b49e-19e3674e4e0c
unrelated: da59b448-1afb-4469-b40e-69eda8f253c2, b782664f-7465-4e1e-99e0-13f6dd2de774, ef7ec04d-9cdd-40a1-8246-42a4a0200828, b36113a1-1384-4e4c-a798-8399f4181366, 43778946-d44c-4acf-a766-0a4915fce199, 3afef03f-9017-4638-9759-e010d44d536b, 506b3c6d-3d0a-4a02-98de-3b8a573d2fe9, 6b3d8e59-e145-49e1-860d-a79d753d745c, f8d92841-aef7-4cd7-bd94-0e07c03e4cb6, c3127af2-4c96-48d5-a164-bac49a9a09ec, 1fb71321-bb84-492f-b9d5-1444c9c444af, 7c0b9fe3-6038-4a23-93fe-88a31c7eaf40, 49a1c3a8-07ea-448a-8926-2362c0617758, da80931c-68cf-4c51-acce-060307bbd973, 9bf76db8-4821-4257-ac49-4c22c2a0e538, 86d5e944-ecfa-44bc-9819-83ee4b96890d, 010901e0-c02d-49eb-98bc-d584756d7f51, 0e38f001-0226-4927-9a78-2e9fc1ec18d4, 9afe335c-2a7a-4625-b115-f74d3f091cac
id: 1d7c758d-1fd5-4e0c-8559-517315b15aaa
terms: answer=b36113a1-1384-4e4c-a798-8399f4181366, answers=b36113a1-1384-4e4c-a798-8399f4181366, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, ask=3c8d4c9c-abca-4faa-b7c1-aae39951376c, asked=3c8d4c9c-abca-4faa-b7c1-aae39951376c, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, stands on=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, tier=f4819229-0bf1-4ca0-a2a7-bd2f318fbe8c, tiers=f4819229-0bf1-4ca0-a2a7-bd2f318fbe8c

Problem: a plan of four tiers reaches the owner in four runs, each waiting on a commit and an answer, though the owner read the plan whole at approve.
Standard: a code review puts the whole change before the reviewer at once, in the order the files stand.

- A) Every unanswered question of the file at once, whatever its tier.
  Why: one run, one commit and one reading put the whole plan before the owner.
  Costs: a higher question is asked before the answer it stands on, and a lower answer may remove it.
- B) The lowest tier of the file holding an unanswered question.
  Why: every question reaches the owner after the answers it stands on, so none is asked in vain.
  Costs: a plan of four tiers takes four runs, each waiting on a commit and the owner's answers.

**Answer:** A

### Does answer take a question standing on a question that has no decision?
depends: 1d7c758d-1fd5-4e0c-8559-517315b15aaa
supersedes: 7327cd58-ac58-40a4-8ef2-00072fb552b2
unrelated: 946263aa-519a-47aa-b743-5cdcf52f5d35, 506b3c6d-3d0a-4a02-98de-3b8a573d2fe9, 11be073c-ce91-44d8-833a-ef0b5e0b1672, 462e22c6-8b23-4061-9a2a-bbf8691fce60, e3200081-9995-4bbe-983f-2f430dc341e7, 83190b10-8060-47c1-8194-f6a5c4f0d703, b782664f-7465-4e1e-99e0-13f6dd2de774, 55a8abb2-0f6d-430b-99f9-a378f3f154e5, dad5273c-afe2-4ab1-a451-e2a5d4d9a26d, 6b3d8e59-e145-49e1-860d-a79d753d745c, f8d92841-aef7-4cd7-bd94-0e07c03e4cb6, 7c0b9fe3-6038-4a23-93fe-88a31c7eaf40, 49a1c3a8-07ea-448a-8926-2362c0617758, 9bf76db8-4821-4257-ac49-4c22c2a0e538, 86d5e944-ecfa-44bc-9819-83ee4b96890d, f1b4c4cc-97bd-446f-87b4-df5f1b6f4da2, 010901e0-c02d-49eb-98bc-d584756d7f51, 0e38f001-0226-4927-9a78-2e9fc1ec18d4, 9afe335c-2a7a-4625-b115-f74d3f091cac, 9ba58b6a-bc85-44a5-a720-d8e7a6ff7b31, 14180eab-60a4-48d3-8efc-c1b23a96ce3a, c3127af2-4c96-48d5-a164-bac49a9a09ec
id: da80931c-68cf-4c51-acce-060307bbd973
terms: answer=b36113a1-1384-4e4c-a798-8399f4181366, answer set=9d634996-475e-4ddc-8113-05c404ad9d5c, answered=b36113a1-1384-4e4c-a798-8399f4181366, answers=b36113a1-1384-4e4c-a798-8399f4181366, asked=3c8d4c9c-abca-4faa-b7c1-aae39951376c, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, refuses=0942e445-0163-423e-8ba7-84dd8ac07045, tier=f4819229-0bf1-4ca0-a2a7-bd2f318fbe8c

Problem: with the whole file asked at once, a higher question answered first may be removed by the lower answer, and the owner's answer is lost.
Standard: a dependency is resolved before what rests on it; a build never links against an object not yet built.

- A) No.
  Why: an answer is given only when every answer set it rests on is settled, so none is thrown away.
  Costs: answer refuses out of order, so the owner answers a file from its first tier up.
- B) Yes.
  Why: the owner answers in any order.
  Costs: a lower answer may remove an answered question, against the rule that an answered decision never changes.

**Answer:** A

### Does approve ask the questions of the file?
depends: 1d7c758d-1fd5-4e0c-8559-517315b15aaa
unrelated: 1cdec741-98e1-4715-a7a5-94f7a73cd425, 61e73795-63de-4669-b09f-48be96919325, aa475aa3-05b2-429a-b33a-46b1dcb52049, fcab4bf9-c02d-4094-b3cb-688c4ec312dc, 912f4f3b-1213-435a-af0d-7617017fcff4, 91f9652a-f053-4b32-9534-c9c39e7639a4, 21ae8ae0-6884-4d3c-8464-024a8a5aae2d, e879fe72-ec07-48cd-9902-2b158aaae726, 7cf81ded-be48-4777-b83e-f8a2998c1ab5, da0dc8b1-58cd-4a16-8e64-234e4bfd5320, 644b43ce-be10-4e9a-a7d5-71b27c51e365, da59b448-1afb-4469-b40e-69eda8f253c2, 6b3d8e59-e145-49e1-860d-a79d753d745c, 34e81f57-9b3c-4dc4-a2ba-ca227523177d, 711a7636-9f4d-402d-ae62-265208adf0ac
id: 3762e14b-6dfe-45ee-b407-d2718e817348
terms: approval=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approved=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, ask=3c8d4c9c-abca-4faa-b7c1-aae39951376c, asks=3c8d4c9c-abca-4faa-b7c1-aae39951376c, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, option=43778946-d44c-4acf-a766-0a4915fce199, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, questions=277a8338-c57a-43cc-8b28-6b42e9347f6a, refuses=0942e445-0163-423e-8ba7-84dd8ac07045, term=f590059d-b681-40ec-8a1c-c8916d71f6bb

Problem: approve and ask are two runs with nothing of the owner's between them: the owner reads the whole file at approve, then waits on an ask run and a commit before the same questions reach them.
Standard: a review tool puts a change up for decision at the step it accepts the change.

- A) Yes.
  Why: one owner step, one commit and one reading put the file's questions to the owner; no ask command remains.
  Costs: approve also refuses a missing body, a question with no term or a long option, and asks conflicts again.
- B) No.
  Why: approve accepts a plan and ask puts it to the owner; a file may be approved before the bodies exist.
  Costs: every approval is followed by an ask run and a commit that carry nothing of the owner's.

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

### What binds in an answered question?
depends: 43778946-d44c-4acf-a766-0a4915fce199, 41c41584-1ea3-4f15-b7ec-76a1dc99d32f, b36113a1-1384-4e4c-a798-8399f4181366
unrelated: 9d634996-475e-4ddc-8113-05c404ad9d5c, 277a8338-c57a-43cc-8b28-6b42e9347f6a, 946263aa-519a-47aa-b743-5cdcf52f5d35, 11be073c-ce91-44d8-833a-ef0b5e0b1672, 423065fc-6d9f-40c8-a0bf-8e1779e86b38, 462e22c6-8b23-4061-9a2a-bbf8691fce60, 7a1e7b81-0967-4ed2-8a8a-c7153056836f, f571a454-3e6c-46c1-b754-0822a5d1d667, 7327cd58-ac58-40a4-8ef2-00072fb552b2, 39b76886-98f9-4019-9194-db9ab51aea1e, 32a189a0-86e0-44d1-9392-a50c84570ada, c3127af2-4c96-48d5-a164-bac49a9a09ec, 055d303b-c286-4f6c-975a-d9d8090936d4, b782664f-7465-4e1e-99e0-13f6dd2de774, 0942e445-0163-423e-8ba7-84dd8ac07045, 711a7636-9f4d-402d-ae62-265208adf0ac, f8d92841-aef7-4cd7-bd94-0e07c03e4cb6, 8b324fe0-621b-44d9-b7fe-f8e0ee15164e, 05141f49-d9d2-407c-b60c-ebb195a05864, a82db5b7-969c-44e9-9eec-876ead7099d3, 3ce82f34-a4fc-4918-bb9b-65a0d81a6853, 5b9170f9-a48e-4ddd-a7dc-73c3be1c2fb8, 9913568f-6b85-4d26-946b-c6e108f9aa51, 23f21671-e34c-44aa-8804-6163d975807f
id: 28b5837d-46ae-459e-ba4c-12265ef07ac1
terms: answered=b36113a1-1384-4e4c-a798-8399f4181366, asks=3c8d4c9c-abca-4faa-b7c1-aae39951376c, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, option=43778946-d44c-4acf-a766-0a4915fce199, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, question=277a8338-c57a-43cc-8b28-6b42e9347f6a

Problem: a Why or Costs line that states a mechanism reads as a rule, and a builder cannot tell which line the owner's letter made law.
Standard: in a contract the operative clause binds and the recitals explain it; on a conflict the operative clause holds.

- A) The option sentence the owner picked; Why and Costs explain it, and on a clash the option holds.
  Why: one sentence per decision to build from, and a rule has no line left to hide in.
  Costs: a mechanism named only in Costs binds nothing, and the builder derives it or asks.
- B) The option sentence with its Why and Costs lines together.
  Why: nothing the owner read is lost to the builder.
  Costs: three lines of rule per letter, and a clash between them has no tiebreak.
- C) The option sentence and its Costs line; Why explains.
  Why: what the code has to keep is in Costs.
  Costs: two binding lines, and the Costs line turns into a second option.

**Answer:** A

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
depends: 9d443eeb-dcb9-4f67-b975-ebc70a48d187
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
depends: 1ae15839-2d24-49bd-9d32-ff7204b068f6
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
depends: 9d443eeb-dcb9-4f67-b975-ebc70a48d187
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

### What does leave a topic file by a plan change?
depends: f4f667ad-8714-4e65-897b-c7002e423c28, 6b3d8e59-e145-49e1-860d-a79d753d745c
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
depends: 6a85588b-7fb4-4a28-a94f-4498a8690966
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
