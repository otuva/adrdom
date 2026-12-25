# Topic file

The shape of a topic file and of a question in it: what a file holds and is named by, what stands under a heading, what binds once the owner answers, and the word limits.

### What is the shape of a topic file?
depends: 08193e75-dd89-4857-8e9f-b19e1a9e75e6, 277a8338-c57a-43cc-8b28-6b42e9347f6a
unrelated: 94677ed8-eaf6-46e2-bc71-7392fa0805bf, 76bd7ef0-f5be-40d8-b5ba-0bd4bbd047e4, d981f6b0-df0d-428f-8c0e-e220b1651fa1, 292a10b8-c287-4d71-b2bd-840da0a6de61, f4819229-0bf1-4ca0-a2a7-bd2f318fbe8c, aef1b384-2b33-47a2-92a8-ec7f8fb258ef, 46fc51ff-66b9-4841-a953-ae0d4c2fc424, 08a1b488-32fc-4dc7-b4b3-93a6e768725f, 7a1e7b81-0967-4ed2-8a8a-c7153056836f, 75075c78-fe3c-4fd8-8a33-29a5913d9d34, 0a742360-83c2-479d-b858-4bea646c9b36, 6b3d8e59-e145-49e1-860d-a79d753d745c, 178a232e-b51c-4122-a1a9-9e9ed6970748, 5b9170f9-a48e-4ddd-a7dc-73c3be1c2fb8, 23f21671-e34c-44aa-8804-6163d975807f, 8b324fe0-621b-44d9-b7fe-f8e0ee15164e, 3ce82f34-a4fc-4918-bb9b-65a0d81a6853, a82db5b7-969c-44e9-9eec-876ead7099d3, 28b5837d-46ae-459e-ba4c-12265ef07ac1, 05141f49-d9d2-407c-b60c-ebb195a05864
supersedes: f97e62a4-45ab-46c6-b4b1-a674792a4493, b741b573-a2ee-498e-98fd-3a7e7d319470, 055d303b-c286-4f6c-975a-d9d8090936d4, 5892981c-f213-404f-b93f-551e4d081ebf, 923818a7-05c6-4977-bbaf-53ee8f3773ef, 39b76886-98f9-4019-9194-db9ab51aea1e, 32a189a0-86e0-44d1-9392-a50c84570ada, 423065fc-6d9f-40c8-a0bf-8e1779e86b38
id: 9913568f-6b85-4d26-946b-c6e108f9aa51
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, decisions=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, questions=277a8338-c57a-43cc-8b28-6b42e9347f6a, topic=292a10b8-c287-4d71-b2bd-840da0a6de61, topic file=08193e75-dd89-4857-8e9f-b19e1a9e75e6

Problem: when the parser skips text it does not recognise, sentences nobody picked sit between decisions in a governed file and read as if they had force.
Standard: structured document formats fix which elements may appear where and reject the rest.

- A) One first-level heading, optional prose, then the questions as third-level headings ending in ?, nothing else.
  Why: every sentence in the file is the topic's prose, the plan, or a question.
  Costs: nothing can be written between questions, not even a note.
- B) Anything: the parser reads what it recognises and skips the rest.
  Why: the agent writes freely.
  Costs: text nobody picked lives between decisions.
- C) The fixed shape, with the prose under the first heading required.
  Why: every topic is explained.
  Costs: writing when there is nothing to say.

**Answer:** A

### What stands under a question's heading?
depends: 9913568f-6b85-4d26-946b-c6e108f9aa51
unrelated: 055d303b-c286-4f6c-975a-d9d8090936d4, aef1b384-2b33-47a2-92a8-ec7f8fb258ef, 9d634996-475e-4ddc-8113-05c404ad9d5c, f97e62a4-45ab-46c6-b4b1-a674792a4493, ad9761e2-6d64-4b45-b0ba-5c5d8d2b38bf, 946263aa-519a-47aa-b743-5cdcf52f5d35, da59b448-1afb-4469-b40e-69eda8f253c2, 76bd7ef0-f5be-40d8-b5ba-0bd4bbd047e4, 1fb71321-bb84-492f-b9d5-1444c9c444af, b741b573-a2ee-498e-98fd-3a7e7d319470, 38216d39-b064-4927-ab60-951a3c89e388, f5c242b6-e2f6-45a3-8c61-c743f3ad794f, 5b9170f9-a48e-4ddd-a7dc-73c3be1c2fb8, 23f21671-e34c-44aa-8804-6163d975807f, 3ce82f34-a4fc-4918-bb9b-65a0d81a6853, 8b324fe0-621b-44d9-b7fe-f8e0ee15164e, 28b5837d-46ae-459e-ba4c-12265ef07ac1, a82db5b7-969c-44e9-9eec-876ead7099d3, 05141f49-d9d2-407c-b60c-ebb195a05864
id: 178a232e-b51c-4122-a1a9-9e9ed6970748
terms: agents=f90dbd5b-8fbe-4899-8588-f8762795c2e2, options=43778946-d44c-4acf-a766-0a4915fce199, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, question=277a8338-c57a-43cc-8b28-6b42e9347f6a

Problem: when a question's body has no fixed parts, agents write long prose that hides the recommendation and invents alternatives, and the owner cannot tell the problem from the options.
Standard: MADR and Nygard templates fix the parts of an architecture record: the context, the options considered, their pros and cons, and the outcome.

- A) A one-line Problem and Standard, then two or three lettered options, each one sentence with Why and Costs lines.
  Why: every question reads the same way, and the options stay short enough to compare.
  Costs: a question that needs more context has nowhere to put it.
- B) The same parts, with free prose allowed between them.
  Why: room for context.
  Costs: prose between the parts is where recommendations and invented alternatives hide.
- C) Only the options; the problem and the standard move to the conversation.
  Why: the shortest question.
  Costs: the record loses why the question exists.

**Answer:** A

### What binds in an answered question?
depends: 178a232e-b51c-4122-a1a9-9e9ed6970748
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

### What holds the list of loaded phrases?
depends: 178a232e-b51c-4122-a1a9-9e9ed6970748
unrelated: a82db5b7-969c-44e9-9eec-876ead7099d3, 08a1b488-32fc-4dc7-b4b3-93a6e768725f, c6da863d-5085-402f-815a-9bb832b4df7e, 94677ed8-eaf6-46e2-bc71-7392fa0805bf, 946263aa-519a-47aa-b743-5cdcf52f5d35, b3cb190d-d6f1-4930-bdcd-7827e31ac62a, aef1b384-2b33-47a2-92a8-ec7f8fb258ef, 528fe6f6-6d77-42d5-9086-017048d1448d, f1294391-48b0-4ba3-82b4-c1d6b1c2c884, 7a1e7b81-0967-4ed2-8a8a-c7153056836f, fcc5b6fe-9072-42ea-a25b-2be72e094bac, 28b5837d-46ae-459e-ba4c-12265ef07ac1, 6108b8b2-911e-443b-abe0-4c6f8b407384, 6b3d8e59-e145-49e1-860d-a79d753d745c, 7d47885f-3a45-45f9-a092-4314301f0d7b, 1b181f10-97f4-4bbe-8939-d5842192126c
id: 149c9a73-16eb-46aa-9806-2950423ee1a2
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, answer=b36113a1-1384-4e4c-a798-8399f4181366, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, questions=277a8338-c57a-43cc-8b28-6b42e9347f6a

Problem: a question that names who spoke, describes the code of the moment, carries a date, opens by assuming an answer, or joins two questions reaches the owner loaded, and the owner is the costliest place to catch it.
Standard: style linters such as Vale run when text is written, with the phrase list kept in the tool.

- A) The tool: the list lives in its code and holds for every repository.
  Why: the same guard runs in every repository and for every agent, before a loaded question reaches the owner.
  Costs: a false hit costs the agent a reword, and changing the list is a code change and a release.
- B) This repository: a file of its own, read by a test over its records.
  Why: nothing is added to the tool.
  Costs: other repositories get no guard, and a loaded question there is caught only when the owner reads it.

**Answer:** A

### Does a reference line keep its list on one line?
depends: 178a232e-b51c-4122-a1a9-9e9ed6970748
supersedes: a82db5b7-969c-44e9-9eec-876ead7099d3
unrelated: 7cad9922-9bd1-4c1a-aedc-df1f77c83e1f, 796a2544-43e5-43db-b5d3-8a4e737ec9c6, 3fc35d4f-90f3-4425-9dac-951a89631fdf, 83190b10-8060-47c1-8194-f6a5c4f0d703, 90714223-52e3-4bb9-b0b4-2a8b87d74145, c96518bf-470d-45c0-8b86-eaf8f54cb490, 0487a1cf-eb61-4bf8-bd16-eed899d22d2c, f1294391-48b0-4ba3-82b4-c1d6b1c2c884, 149c9a73-16eb-46aa-9806-2950423ee1a2, c6da863d-5085-402f-815a-9bb832b4df7e, 3b8da790-ea0c-4ca5-860a-980c7bc5f361, f4f667ad-8714-4e65-897b-c7002e423c28, 23f21671-e34c-44aa-8804-6163d975807f, ad9761e2-6d64-4b45-b0ba-5c5d8d2b38bf, 1cdec741-98e1-4715-a7a5-94f7a73cd425, 277a8338-c57a-43cc-8b28-6b42e9347f6a
id: b0554224-15e4-4e91-a2bb-9ae5667803f4
terms: depends=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, supersedes=2bae531b-c4df-48a0-89a0-3d52726741ea, terms=f590059d-b681-40ec-8a1c-c8916d71f6bb

Problem: a depends, terms or supersedes line spread over several lines, one entry per line, is a second layout for the same job, and each new kind of list invites another.
Standard: one field, one line, entries separated by commas, as in email and HTTP headers.

- A) Yes.
  Why: one rule for every list, and one line per field keeps diffs readable.
  Costs: a long list makes a long line.
- B) No.
  Why: each entry diffs on its own.
  Costs: two layouts to parse, and a list's end is found only by what follows it.

**Answer:** A

### Does a question carry the agent's lean?
depends: 178a232e-b51c-4122-a1a9-9e9ed6970748
id: 0a742360-83c2-479d-b858-4bea646c9b36
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, answer=b36113a1-1384-4e4c-a798-8399f4181366, ask=3c8d4c9c-abca-4faa-b7c1-aae39951376c, asked=3c8d4c9c-abca-4faa-b7c1-aae39951376c, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, ledger=e18b82d8-5271-4385-bbab-2b89e5da278f, options=43778946-d44c-4acf-a766-0a4915fce199, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, topic file=08193e75-dd89-4857-8e9f-b19e1a9e75e6

Problem: options with no recommendation make the owner do the synthesis, but a recommendation written into the record sits beside the decision after the answer and reads as part of it.
Standard: decision records hold the options and the choice; the reviewers' discussion lives in the review thread.

- A) No: the lean lives in the conversation where the question is presented; the topic file, the ledger and the page hold none.
  Why: the tool holds only what the owner picked, never what an agent argued.
  Costs: the owner reads the page and the conversation side by side.
- B) Yes: a lean line in the question, outside the hash.
  Why: the recommendation sits next to the options.
  Costs: an agent can edit it after the ask, and it reads as part of the record.
- C) The agent writes the lean into the asked event, and the page shows it beside the question.
  Why: the page carries the recommendation.
  Costs: the ledger holds an agent's argument.

**Answer:** A

### What names a topic file?
depends: 9913568f-6b85-4d26-946b-c6e108f9aa51
unrelated: 94677ed8-eaf6-46e2-bc71-7392fa0805bf, d981f6b0-df0d-428f-8c0e-e220b1651fa1, 23f21671-e34c-44aa-8804-6163d975807f, aef1b384-2b33-47a2-92a8-ec7f8fb258ef, 7cad9922-9bd1-4c1a-aedc-df1f77c83e1f, 912f4f3b-1213-435a-af0d-7617017fcff4, f4819229-0bf1-4ca0-a2a7-bd2f318fbe8c, 1b181f10-97f4-4bbe-8939-d5842192126c, 796a2544-43e5-43db-b5d3-8a4e737ec9c6, 38216d39-b064-4927-ab60-951a3c89e388
id: 625dea67-13a7-4e8e-913f-e997081a120c
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, topic=292a10b8-c287-4d71-b2bd-840da0a6de61, topic file=08193e75-dd89-4857-8e9f-b19e1a9e75e6, topics=292a10b8-c287-4d71-b2bd-840da0a6de61

Problem: a file named by a number or a prefix breaks every citation when topics are reordered, and two spellings of one topic make two files.
Standard: ADR collections name each file by a slug of its subject.

- A) Its topic, in lowercase words joined by hyphens, with no number or prefix.
  Why: a name without a number survives reordering, and one spelling per topic.
  Costs: the directory listing shows no order.
- B) A number prefix for order, then its topic.
  Why: the directory listing shows the order topics were opened.
  Costs: renumbering breaks every citation.
- C) Anything the agent picks.
  Why: nothing new in the tool.
  Costs: two spellings of one topic make two files.

**Answer:** A

### Does one question heading stand in two topic files?
depends: 08193e75-dd89-4857-8e9f-b19e1a9e75e6, 277a8338-c57a-43cc-8b28-6b42e9347f6a
supersedes: 76bd7ef0-f5be-40d8-b5ba-0bd4bbd047e4
unrelated: 292a10b8-c287-4d71-b2bd-840da0a6de61, f97e62a4-45ab-46c6-b4b1-a674792a4493, aef1b384-2b33-47a2-92a8-ec7f8fb258ef, 94677ed8-eaf6-46e2-bc71-7392fa0805bf, d981f6b0-df0d-428f-8c0e-e220b1651fa1, b3cb190d-d6f1-4930-bdcd-7827e31ac62a, f4819229-0bf1-4ca0-a2a7-bd2f318fbe8c, 7a1e7b81-0967-4ed2-8a8a-c7153056836f, 055d303b-c286-4f6c-975a-d9d8090936d4, 75075c78-fe3c-4fd8-8a33-29a5913d9d34, f571a454-3e6c-46c1-b754-0822a5d1d667, a82db5b7-969c-44e9-9eec-876ead7099d3, 178a232e-b51c-4122-a1a9-9e9ed6970748, 9913568f-6b85-4d26-946b-c6e108f9aa51, 5b9170f9-a48e-4ddd-a7dc-73c3be1c2fb8, 8b324fe0-621b-44d9-b7fe-f8e0ee15164e, 3ce82f34-a4fc-4918-bb9b-65a0d81a6853, 28b5837d-46ae-459e-ba4c-12265ef07ac1, 05141f49-d9d2-407c-b60c-ebb195a05864
id: 23f21671-e34c-44aa-8804-6163d975807f
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, answers=b36113a1-1384-4e4c-a798-8399f4181366, asked=3c8d4c9c-abca-4faa-b7c1-aae39951376c, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, topic=292a10b8-c287-4d71-b2bd-840da0a6de61, topic files=08193e75-dd89-4857-8e9f-b19e1a9e75e6

Problem: the same question asked in two files gets two answers, and an agent cannot tell from the files which one holds.
Standard: ADR collections keep one record per subject.

- A) No.
  Why: one topic per file, and a heading found twice is its exact, cheap sign.
  Costs: the same question worded two ways in two files passes.
- B) Yes.
  Why: nothing compares headings across files.
  Costs: two answers to one question, and the files do not say which holds.

**Answer:** A

### Does an option under a heading that opens with Does hold one word?
depends: 43778946-d44c-4acf-a766-0a4915fce199, 277a8338-c57a-43cc-8b28-6b42e9347f6a
id: b3cb190d-d6f1-4930-bdcd-7827e31ac62a
terms: answer=b36113a1-1384-4e4c-a798-8399f4181366, approves=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, asked=3c8d4c9c-abca-4faa-b7c1-aae39951376c, option=43778946-d44c-4acf-a766-0a4915fce199, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, refuses=0942e445-0163-423e-8ba7-84dd8ac07045

Problem: an option that opens with Yes and goes on carries rules the heading never asked, and one letter approves them all.
Standard: a closed question takes a closed answer; a yes/no item in a form has no free text under the choice.

- A) Yes.
  Why: the rule lives in the heading, where the tool refuses "and", "or" and a loaded opening.
  Costs: a rule with a condition needs a second heading, and a plan grows by the count of rules.
- B) No.
  Why: an option can state the rule in full under the heading.
  Costs: one letter carries every clause of the sentence, read or not.

**Answer:** A

### Does ask refuse an option over a word limit?
depends: 3c8d4c9c-abca-4faa-b7c1-aae39951376c, 43778946-d44c-4acf-a766-0a4915fce199
id: d808917b-0717-45ad-ab83-9fa274b9a9d4
terms: ask=3c8d4c9c-abca-4faa-b7c1-aae39951376c, checked=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, option=43778946-d44c-4acf-a766-0a4915fce199, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, questions=277a8338-c57a-43cc-8b28-6b42e9347f6a, refuse=0942e445-0163-423e-8ba7-84dd8ac07045

Problem: a long option holds several rules, and the owner picks one letter and gives them all.
Standard: style linters cap sentence length and fail the build on a line over the cap.

- A) Yes.
  Why: the limit is a count, the same in every repository, checked before the owner reads.
  Costs: a rule that needs more words becomes two questions.
- B) No.
  Why: nothing is added to the tool, and the owner reads the length.
  Costs: the owner is the only guard, and a long option is where a rule hides.

**Answer:** A

### What is the word limit of an option?
depends: d808917b-0717-45ad-ab83-9fa274b9a9d4
id: 8f324216-80a3-4012-b689-e27b6eea7714
terms: option=43778946-d44c-4acf-a766-0a4915fce199, refused=0942e445-0163-423e-8ba7-84dd8ac07045

Problem: a limit too low cuts a one-rule sentence, and a limit too high lets two rules through.
Standard: plain-language guides cap a sentence at twenty to twenty-five words, and readability tools flag longer ones.

- A) Twenty.
  Why: a rule with its condition fits in twenty words, and a third rule does not.
  Costs: two short rules fit in twenty words.
- B) Fifteen.
  Why: two rules seldom fit in fifteen words.
  Costs: a one-rule sentence with a condition is refused and split.
- C) Twenty-five.
  Why: room for a rule, its condition and an example.
  Costs: three rules fit in twenty-five words.

**Answer:** A

### Does the word limit hold for an option's Why line?
depends: 8f324216-80a3-4012-b689-e27b6eea7714
unrelated: b3cb190d-d6f1-4930-bdcd-7827e31ac62a, 28b5837d-46ae-459e-ba4c-12265ef07ac1, 277a8338-c57a-43cc-8b28-6b42e9347f6a, a82db5b7-969c-44e9-9eec-876ead7099d3, b36113a1-1384-4e4c-a798-8399f4181366, 902bd279-e6c1-4a21-9637-a3a43f360bae, 9d634996-475e-4ddc-8113-05c404ad9d5c, 05af74a6-36be-4923-b66f-1467b323816a, 796a2544-43e5-43db-b5d3-8a4e737ec9c6, 5c399a14-1e5c-48eb-b502-b57524c01c24, ad9761e2-6d64-4b45-b0ba-5c5d8d2b38bf, 908bddc6-5d30-4bcc-be8d-4c470c6bff11, c96518bf-470d-45c0-8b86-eaf8f54cb490, 55a8abb2-0f6d-430b-99f9-a378f3f154e5
id: 0487a1cf-eb61-4bf8-bd16-eed899d22d2c
terms: checks=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, option=43778946-d44c-4acf-a766-0a4915fce199

Problem: a Why line that runs on argues for its letter with claims nobody checks.
Standard: a rationale line in a decision record is one sentence.

- A) Yes.
  Why: one number for every line, one count in the tool.
  Costs: a gain with two parts is cut to one.
- B) No.
  Why: the Why line binds nothing, and its length harms no one.
  Costs: the long line comes back under Why.

**Answer:** A

### Does the word limit hold for an option's Costs line?
depends: 8f324216-80a3-4012-b689-e27b6eea7714
unrelated: b3cb190d-d6f1-4930-bdcd-7827e31ac62a, a82db5b7-969c-44e9-9eec-876ead7099d3, 28b5837d-46ae-459e-ba4c-12265ef07ac1, 05af74a6-36be-4923-b66f-1467b323816a, 796a2544-43e5-43db-b5d3-8a4e737ec9c6, b36113a1-1384-4e4c-a798-8399f4181366, f1294391-48b0-4ba3-82b4-c1d6b1c2c884, c584a68d-e54a-4ad2-8a6b-9d64ed098ae5, c3127af2-4c96-48d5-a164-bac49a9a09ec, aef1b384-2b33-47a2-92a8-ec7f8fb258ef, ad9761e2-6d64-4b45-b0ba-5c5d8d2b38bf, f4f667ad-8714-4e65-897b-c7002e423c28, 0487a1cf-eb61-4bf8-bd16-eed899d22d2c, 55a8abb2-0f6d-430b-99f9-a378f3f154e5
id: c96518bf-470d-45c0-8b86-eaf8f54cb490
terms: decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, option=43778946-d44c-4acf-a766-0a4915fce199

Problem: a Costs line that states mechanics is a rule by another name, and a builder reads it as one.
Standard: a consequences line in a decision record is one sentence.

- A) Yes.
  Why: a second rule has no line left to hide in.
  Costs: a cost with its consequence is cut to the cost.
- B) No.
  Why: the Costs line needs room to say what the code has to keep.
  Costs: the rule moves from the option to its Costs line.

**Answer:** A

### Does the word limit read the text of an answered question?
depends: 8f324216-80a3-4012-b689-e27b6eea7714
unrelated: 6108b8b2-911e-443b-abe0-4c6f8b407384, 902bd279-e6c1-4a21-9637-a3a43f360bae, 11be073c-ce91-44d8-833a-ef0b5e0b1672, 97c679f6-e8e6-4970-b547-940477753d7d, 946263aa-519a-47aa-b743-5cdcf52f5d35, 735a32bd-db0c-428e-b65e-2acc750671b0, f571a454-3e6c-46c1-b754-0822a5d1d667, e3200081-9995-4bbe-983f-2f430dc341e7, b782664f-7465-4e1e-99e0-13f6dd2de774, da59b448-1afb-4469-b40e-69eda8f253c2, 711a7636-9f4d-402d-ae62-265208adf0ac, db58d4b8-9e64-44b0-99a2-acb7f05d5b4e, c96518bf-470d-45c0-8b86-eaf8f54cb490, 0487a1cf-eb61-4bf8-bd16-eed899d22d2c
id: 55a8abb2-0f6d-430b-99f9-a378f3f154e5
terms: answer=b36113a1-1384-4e4c-a798-8399f4181366, answered=b36113a1-1384-4e4c-a798-8399f4181366, ask=3c8d4c9c-abca-4faa-b7c1-aae39951376c, asks=3c8d4c9c-abca-4faa-b7c1-aae39951376c, check=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, option=43778946-d44c-4acf-a766-0a4915fce199, options=43778946-d44c-4acf-a766-0a4915fce199, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, supersede=2bae531b-c4df-48a0-89a0-3d52726741ea, superseded=2bae531b-c4df-48a0-89a0-3d52726741ea

Problem: a limit that reads answered options fails every decision written before it, and only a supersede of each clears them.
Standard: a new lint rule runs on changed lines, and old text is left alone.

- A) No.
  Why: ask reads the limit on the question it asks, and an answered option is frozen with its answer.
  Costs: long answered options are left alone.
- B) Yes.
  Why: one shape for every option in the records.
  Costs: every decision over the limit is superseded before check passes.

**Answer:** A

### Does approve refuse a definition over the word limit?
depends: 8f324216-80a3-4012-b689-e27b6eea7714
id: da2947b8-7bd9-401f-94dc-81ebeff9e7f7
terms: approval=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, definition=607cb55f-c0fa-40af-b290-c17f3ba0f812, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, refuse=0942e445-0163-423e-8ba7-84dd8ac07045, term=f590059d-b681-40ec-8a1c-c8916d71f6bb, terms=f590059d-b681-40ec-8a1c-c8916d71f6bb

Problem: a definition with room in it takes in behaviour and lists, and the owner reads it as one line at the approval of its entry.
Standard: a glossary entry is one short sentence.

- A) Yes.
  Why: the owner reads a short line, and a definition that needs more is two terms.
  Costs: a term with two sides to it is cut to one sentence.
- B) No.
  Why: a definition takes the words it needs.
  Costs: behaviour hides in a long definition, and the owner reads past it.

**Answer:** A
