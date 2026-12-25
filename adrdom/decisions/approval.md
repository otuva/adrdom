# Approval

How a question reaches the owner: what the owner approves of a plan, what approve hashes and writes, what is asked at one run, and what check does with a file that waits.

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

### What does ask put to the owner at one run?
depends: 3c8d4c9c-abca-4faa-b7c1-aae39951376c, 1d7e59ea-99e3-4d4b-9928-5dabca62723d, 94677ed8-eaf6-46e2-bc71-7392fa0805bf, f4819229-0bf1-4ca0-a2a7-bd2f318fbe8c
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

### Does approve hash each question on its own?
depends: e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, 277a8338-c57a-43cc-8b28-6b42e9347f6a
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
