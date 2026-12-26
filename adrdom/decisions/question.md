# Question

A topic file is one first-level heading, its topic summary, then the questions as third-level headings.
decisions: What is the shape of a topic file?
No question heading stands in two topic files.
decisions: Does one question heading stand in two topic files?
Under a question's heading stand a one-line Problem and Standard, then two or three lettered options, each one sentence with Why and Costs lines.
decisions: What stands under a question's heading?
An option, its Why line and its Costs line hold twenty words at most, and under a heading that opens with Does an option holds one word.
decisions: Does ask refuse an option over a word limit?, What is the word limit of an option?, Does the word limit hold for an option's Why line?, Does the word limit hold for an option's Costs line?, Does an option under a heading that opens with Does hold one word?
A question carries no lean of the agent.
decisions: Does a question carry the agent's lean?
A topic summary holds two hundred words at most, and every sentence of it comes from a decision.
decisions: What is the word limit of a topic summary?, Does every sentence of a topic summary come from a decision?
A question keeps its identifier when its heading is reworded.
decisions: Does a question keep its identifier when its heading is reworded?
A depends line holds terms alone or questions of the same topic file alone, two questions at most, and every question carries one.
decisions: What does a depends entry name?, What does a depends line hold?, What bounds the questions a depends line names?, What stops a question that has no depends line?
A reference carries the identifier of its target: the agent writes the name and approve turns it.
decisions: What does a reference in a topic file carry?
A depends entry on a question carries an answer set, and answer removes a question whose answer set lacks the answer.
decisions: Does a depends entry on a question in its file carry an answer set?, Does answer remove a question whose answer set lacks the answer?
The tiers come from the depends lines alone, and four questions at most stand on one question or on terms alone.
decisions: What are the tiers derived from?, What bounds the questions standing on one question?

### What is the shape of a topic file?
depends: 08193e75-dd89-4857-8e9f-b19e1a9e75e6, 277a8338-c57a-43cc-8b28-6b42e9347f6a, 8d996338-4bd9-4362-9838-de3dd806be32
supersedes: 8e7a296f-0249-4930-8e33-7c2ee5ad0f18, 23f21671-e34c-44aa-8804-6163d975807f=A|B, 178a232e-b51c-4122-a1a9-9e9ed6970748=A|B, d808917b-0717-45ad-ab83-9fa274b9a9d4=A|B, 8f324216-80a3-4012-b689-e27b6eea7714=A|B, 0487a1cf-eb61-4bf8-bd16-eed899d22d2c=A|B, c96518bf-470d-45c0-8b86-eaf8f54cb490=A|B, 55a8abb2-0f6d-430b-99f9-a378f3f154e5=A|B, da2947b8-7bd9-401f-94dc-81ebeff9e7f7=A|B, b3cb190d-d6f1-4930-bdcd-7827e31ac62a=A|B, 149c9a73-16eb-46aa-9806-2950423ee1a2=A|B, 0a742360-83c2-479d-b858-4bea646c9b36=A|B, 11e89c94-826e-4820-883b-b49f1d0bccc2=A|B, dbed7677-d319-4b6a-926f-7a3b9dd4033e=A|B
id: 58483c6b-d339-4a6f-91ad-b76beedeff93
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, asks=3c8d4c9c-abca-4faa-b7c1-aae39951376c, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, decisions=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, planner=3aedf314-f25f-49cb-b7b3-d2302e4543ca, questions=277a8338-c57a-43cc-8b28-6b42e9347f6a, topic=292a10b8-c287-4d71-b2bd-840da0a6de61, topic file=08193e75-dd89-4857-8e9f-b19e1a9e75e6, topic summary=8d996338-4bd9-4362-9838-de3dd806be32

Problem: a topic file whose decisions no text tells together leaves an agent that looks the topic up with the parts and no whole.
Standard: structured document formats fix which elements may appear where and reject the rest.

- A) One first-level heading, its topic summary, then the questions as third-level headings ending in ?, nothing else.
  Why: every topic file that holds a decision tells its decisions together.
  Costs: a topic file with a decision and no topic summary is out of shape until one is written.
- B) One first-level heading, an optional topic summary, then the questions as third-level headings ending in ?, nothing else.
  Why: a planner writes a topic summary where the topic needs one.
  Costs: nothing asks for a topic summary, and a topic file with many decisions may hold none.

**Answer:** A

### What names a topic file?
depends: 08193e75-dd89-4857-8e9f-b19e1a9e75e6, 292a10b8-c287-4d71-b2bd-840da0a6de61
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
depends: 58483c6b-d339-4a6f-91ad-b76beedeff93=A|B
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

### What stands under a question's heading?
depends: 58483c6b-d339-4a6f-91ad-b76beedeff93=A|B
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

### Does ask refuse an option over a word limit?
depends: 178a232e-b51c-4122-a1a9-9e9ed6970748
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

### Does an option under a heading that opens with Does hold one word?
depends: d808917b-0717-45ad-ab83-9fa274b9a9d4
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

### Does every sentence of a topic summary come from a decision?
depends: 58483c6b-d339-4a6f-91ad-b76beedeff93=A|B
id: 11e89c94-826e-4820-883b-b49f1d0bccc2
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, decisions=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, topic=292a10b8-c287-4d71-b2bd-840da0a6de61, topic summary=8d996338-4bd9-4362-9838-de3dd806be32

Problem: a sentence written into a topic summary by hand tells more than the decisions say, and an agent reads it as theirs.
Standard: a derived text cites its source behind each statement.

- A) Yes.
  Why: each sentence is read against the decisions behind it, and one whose decision left force shows.
  Costs: what no decision of the file says stays out of the topic summary.
- B) No.
  Why: the topic summary tells the topic in connected paragraphs.
  Costs: nothing shows a sentence that no decision says.

**Answer:** A

### What is the word limit of a topic summary?
depends: 58483c6b-d339-4a6f-91ad-b76beedeff93=A|B
id: dbed7677-d319-4b6a-926f-7a3b9dd4033e
terms: decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, decisions=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, option=43778946-d44c-4acf-a766-0a4915fce199, topic=292a10b8-c287-4d71-b2bd-840da0a6de61, topic summary=8d996338-4bd9-4362-9838-de3dd806be32

Problem: a topic summary with no limit grows with its decisions, and tells the whole of a large topic no faster than the decisions do.
Standard: an abstract has one length whatever the length of the paper.

- A) Two hundred.
  Why: the topic summary of a large topic stays as short as that of a small one.
  Costs: a topic of many decisions leaves some untold.
- B) Twenty for each sentence, with no limit on the sentences.
  Why: the limit an option has.
  Costs: the topic summary grows with the decisions.
- C) Ten for each decision of the file.
  Why: the room grows with the topic.
  Costs: the topic summary of a large topic is as long as the decisions of a small one.

**Answer:** A

### Does a question keep its identifier when its heading is reworded?
depends: 277a8338-c57a-43cc-8b28-6b42e9347f6a, e877e4a9-2caf-4fe6-9f82-5476a2abb00b
id: 7a1e7b81-0967-4ed2-8a8a-c7153056836f
terms: identifier=e877e4a9-2caf-4fe6-9f82-5476a2abb00b, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, question=277a8338-c57a-43cc-8b28-6b42e9347f6a

Problem: a question known by a slug or by its heading loses its identity on every rename, and every reference to it breaks.
Standard: stable keys; a record's identity is a value assigned once, apart from its title and location.

- A) Yes: the identifier is assigned once, never reused, and independent of the file, the heading and the wording; the text is hashed separately, so an edit is still caught.
  Why: identity survives renames and moves, and the hash still catches an edit.
  Costs: the identifier is unreadable in conversation, so every mention needs the heading beside it.
- B) No: the owner picks a slug for each question, and a rename is an owner act.
  Why: readable names.
  Costs: a rename is a change of state, and a slug invites its meaning to drift.

**Answer:** A

### What does a depends entry name?
depends: aef1b384-2b33-47a2-92a8-ec7f8fb258ef, f590059d-b681-40ec-8a1c-c8916d71f6bb, 277a8338-c57a-43cc-8b28-6b42e9347f6a, 08193e75-dd89-4857-8e9f-b19e1a9e75e6
supersedes: ad9761e2-6d64-4b45-b0ba-5c5d8d2b38bf, 1fb71321-bb84-492f-b9d5-1444c9c444af, 7cad9922-9bd1-4c1a-aedc-df1f77c83e1f, 3b8da790-ea0c-4ca5-860a-980c7bc5f361, 672201dd-8f22-4dc3-8b21-a73eb7606e83, a82db5b7-969c-44e9-9eec-876ead7099d3, ee27fd4c-89b7-411f-a3e4-2535c49b6d1b, 7d47885f-3a45-45f9-a092-4314301f0d7b, eb2cde37-ebcb-4407-a5b0-9fcda4bd9a4e, 14180eab-60a4-48d3-8efc-c1b23a96ce3a, 3ce82f34-a4fc-4918-bb9b-65a0d81a6853, 7327cd58-ac58-40a4-8ef2-00072fb552b2, fe14991d-9715-4ae0-9a23-d314a950d3b9, 069a6b4a-de35-45f3-8c6c-8e254bf40565, 184b5bcb-fa72-436b-92cb-4d4605366c59, de1c5329-e448-45eb-b14c-88b8654447a4, 7857d633-2055-47eb-857f-cb70da9fa7ba, b80e29dc-3f25-4aa8-8fc8-fa5ea57cd051, f3c9e736-157c-4197-b49e-19e3674e4e0c
unrelated: 946263aa-519a-47aa-b743-5cdcf52f5d35, 4319a653-6901-446c-94ab-6420ef472134, 2bae531b-c4df-48a0-89a0-3d52726741ea, 796a2544-43e5-43db-b5d3-8a4e737ec9c6, c6da863d-5085-402f-815a-9bb832b4df7e, c3127af2-4c96-48d5-a164-bac49a9a09ec, 08a1b488-32fc-4dc7-b4b3-93a6e768725f, 7c0b9fe3-6038-4a23-93fe-88a31c7eaf40, 49a1c3a8-07ea-448a-8926-2362c0617758, da80931c-68cf-4c51-acce-060307bbd973, 9bf76db8-4821-4257-ac49-4c22c2a0e538, 86d5e944-ecfa-44bc-9819-83ee4b96890d, f1b4c4cc-97bd-446f-87b4-df5f1b6f4da2, 010901e0-c02d-49eb-98bc-d584756d7f51, 0e38f001-0226-4927-9a78-2e9fc1ec18d4, 1d7c758d-1fd5-4e0c-8559-517315b15aaa
id: 9afe335c-2a7a-4625-b115-f74d3f091cac
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, answer=b36113a1-1384-4e4c-a798-8399f4181366, checks=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, current=e2533580-1486-4dc9-8697-e6c53605fe72, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, depends=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, options=43778946-d44c-4acf-a766-0a4915fce199, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, reader=be0d6f5c-ae1b-4753-8ec7-0f4b03d84641, supersede=2bae531b-c4df-48a0-89a0-3d52726741ea, term=f590059d-b681-40ec-8a1c-c8916d71f6bb, topic file=08193e75-dd89-4857-8e9f-b19e1a9e75e6

Problem: a question that assumes another question's answer carries that assumption nowhere the tool or the owner can see; it surfaces only when the owner reads the options.
Standard: dependency-ordered task lists carry a prerequisite field per item, and an item names items of its own list.

- A) A term, or a question of the same topic file.
  Why: the assumption sits beside the heading where the owner reads it, and the order it gives stays inside one file.
  Costs: a question standing on a decision of another file names it nowhere; only the reader ties that pair.
- B) A term, a question of the same topic file, or a current decision of another file.
  Why: every assumption has a name, wherever its decision lives.
  Costs: a supersede in one file reaches every file a line points at.
- C) Free text the owner reads and the tool never resolves.
  Why: the agent states the assumption in its own words.
  Costs: the tool checks nothing, and no order can be derived from it.

**Answer:** A

### What does a depends line hold?
depends: 9afe335c-2a7a-4625-b115-f74d3f091cac
id: b5be5e03-1a5b-4147-9909-b9296f7d3a05
terms: depends=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, questions=277a8338-c57a-43cc-8b28-6b42e9347f6a, stands on=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, term=f590059d-b681-40ec-8a1c-c8916d71f6bb, terms=f590059d-b681-40ec-8a1c-c8916d71f6bb

Problem: a line that names a term beside a question does not say which of the two the question stands on.
Standard: a node of a tree names its parent, and a root names none (a Git commit's parents, a path's directory).

- A) Terms alone, or questions alone.
  Why: a line of questions says where the question stands in its file, and a line of terms opens the tree.
  Costs: the terms of a question are read from its terms line, never from its depends line.
- B) Terms and questions in any mix.
  Why: one line names everything a question rests on.
  Costs: a term on the line hides whether the question opens the tree or stands on another.

**Answer:** A

### What bounds the questions a depends line names?
depends: b5be5e03-1a5b-4147-9909-b9296f7d3a05
unrelated: 946263aa-519a-47aa-b743-5cdcf52f5d35, a82db5b7-969c-44e9-9eec-876ead7099d3, d808917b-0717-45ad-ab83-9fa274b9a9d4, 83190b10-8060-47c1-8194-f6a5c4f0d703, 0487a1cf-eb61-4bf8-bd16-eed899d22d2c, 55a8abb2-0f6d-430b-99f9-a378f3f154e5, ad9761e2-6d64-4b45-b0ba-5c5d8d2b38bf, 1fb71321-bb84-492f-b9d5-1444c9c444af, 0a742360-83c2-479d-b858-4bea646c9b36, b0e865b4-9204-4c55-9f5b-dcb755b3a03b, 796a2544-43e5-43db-b5d3-8a4e737ec9c6, da59b448-1afb-4469-b40e-69eda8f253c2, c3127af2-4c96-48d5-a164-bac49a9a09ec, eb2cde37-ebcb-4407-a5b0-9fcda4bd9a4e, 7c0b9fe3-6038-4a23-93fe-88a31c7eaf40, 49a1c3a8-07ea-448a-8926-2362c0617758, da80931c-68cf-4c51-acce-060307bbd973, 9bf76db8-4821-4257-ac49-4c22c2a0e538, 86d5e944-ecfa-44bc-9819-83ee4b96890d, f1b4c4cc-97bd-446f-87b4-df5f1b6f4da2, 0e38f001-0226-4927-9a78-2e9fc1ec18d4, 1d7c758d-1fd5-4e0c-8559-517315b15aaa
id: 010901e0-c02d-49eb-98bc-d584756d7f51
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, ask=3c8d4c9c-abca-4faa-b7c1-aae39951376c, depends=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, ledger=e18b82d8-5271-4385-bbab-2b89e5da278f, moves=d904dc0d-231f-4e93-ac74-7babe888107d, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, questions=277a8338-c57a-43cc-8b28-6b42e9347f6a, reader=be0d6f5c-ae1b-4753-8ec7-0f4b03d84641, stands on=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, supersede=2bae531b-c4df-48a0-89a0-3d52726741ea

Problem: nothing bounds what a line names; a line naming every nearby question makes the question stand on everything, and one supersede reaches the whole file.
Standard: a dependency graph keeps its fan-in small, a few prerequisites per item, so a reader can follow it.

- A) A cap of two set in the tool; approve and ask stop a plan with a line over it.
  Why: the agent names what the question stands on and nothing nearby, and a supersede reaches few questions.
  Costs: a question standing on three others splits or drops one, and the dropped one is named nowhere.
- B) Nothing: a line names as many questions as the agent writes.
  Why: nothing new in the tool.
  Costs: a line that names every nearby question passes, and a supersede reaches the whole file.
- C) A cap of two the owner moves with an owner command the ledger records.
  Why: the value moves without a question or a release.
  Costs: one more owner command and ledger event to guard, for a value no plan has pushed against.

**Answer:** A

### What stops a question that has no depends line?
depends: b5be5e03-1a5b-4147-9909-b9296f7d3a05
supersedes: ad9761e2-6d64-4b45-b0ba-5c5d8d2b38bf, 1fb71321-bb84-492f-b9d5-1444c9c444af, 7cad9922-9bd1-4c1a-aedc-df1f77c83e1f, 3b8da790-ea0c-4ca5-860a-980c7bc5f361, 672201dd-8f22-4dc3-8b21-a73eb7606e83, a82db5b7-969c-44e9-9eec-876ead7099d3, ee27fd4c-89b7-411f-a3e4-2535c49b6d1b, 7d47885f-3a45-45f9-a092-4314301f0d7b, eb2cde37-ebcb-4407-a5b0-9fcda4bd9a4e, 14180eab-60a4-48d3-8efc-c1b23a96ce3a, 3ce82f34-a4fc-4918-bb9b-65a0d81a6853, 7327cd58-ac58-40a4-8ef2-00072fb552b2, fe14991d-9715-4ae0-9a23-d314a950d3b9, 069a6b4a-de35-45f3-8c6c-8e254bf40565, 184b5bcb-fa72-436b-92cb-4d4605366c59, de1c5329-e448-45eb-b14c-88b8654447a4, 7857d633-2055-47eb-857f-cb70da9fa7ba, b80e29dc-3f25-4aa8-8fc8-fa5ea57cd051, f3c9e736-157c-4197-b49e-19e3674e4e0c
unrelated: 946263aa-519a-47aa-b743-5cdcf52f5d35, f571a454-3e6c-46c1-b754-0822a5d1d667, 83190b10-8060-47c1-8194-f6a5c4f0d703, 62e50382-db1b-4649-9f26-7f44c379d6fe, c6e0b7d6-cdec-46da-b2bc-cda218673868, 0a742360-83c2-479d-b858-4bea646c9b36, 506b3c6d-3d0a-4a02-98de-3b8a573d2fe9, 796a2544-43e5-43db-b5d3-8a4e737ec9c6, 711a7636-9f4d-402d-ae62-265208adf0ac, e3200081-9995-4bbe-983f-2f430dc341e7, b782664f-7465-4e1e-99e0-13f6dd2de774, 7c0b9fe3-6038-4a23-93fe-88a31c7eaf40, 49a1c3a8-07ea-448a-8926-2362c0617758, da80931c-68cf-4c51-acce-060307bbd973, 86d5e944-ecfa-44bc-9819-83ee4b96890d, f1b4c4cc-97bd-446f-87b4-df5f1b6f4da2, 010901e0-c02d-49eb-98bc-d584756d7f51, 0e38f001-0226-4927-9a78-2e9fc1ec18d4, 1d7c758d-1fd5-4e0c-8559-517315b15aaa, 462e22c6-8b23-4061-9a2a-bbf8691fce60, d808917b-0717-45ad-ab83-9fa274b9a9d4, da59b448-1afb-4469-b40e-69eda8f253c2, 3fc35d4f-90f3-4425-9dac-951a89631fdf, 6b3d8e59-e145-49e1-860d-a79d753d745c, c3127af2-4c96-48d5-a164-bac49a9a09ec
id: 9bf76db8-4821-4257-ac49-4c22c2a0e538
terms: answered=b36113a1-1384-4e4c-a798-8399f4181366, answers=b36113a1-1384-4e4c-a798-8399f4181366, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approves=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, ask=3c8d4c9c-abca-4faa-b7c1-aae39951376c, check=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, depends=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, finding=ce1bfaa9-0ae8-4065-b8f5-4dc8a67fa862, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, refused=0942e445-0163-423e-8ba7-84dd8ac07045, stands on=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, terms=f590059d-b681-40ec-8a1c-c8916d71f6bb

Problem: a question with no line and a question whose assumption was forgotten look the same.
Standard: a required field: an item with the field empty is refused, not read as none.

- A) Approve and ask: the plan is refused until every question carries the line.
  Why: a forgotten assumption cannot pass as none.
  Costs: a question standing on terms alone still writes the terms it stands on.
- B) Nothing: a question with no line stands on nothing.
  Why: a question that stands on nothing costs no line.
  Costs: a missing line and a forgotten assumption look the same.
- C) Check: a finding on the question, and the plan goes on.
  Why: the owner approves and answers with the gap in view.
  Costs: a question is answered on an assumption nobody wrote.

**Answer:** A

### What does a reference in a topic file carry?
depends: 9afe335c-2a7a-4625-b115-f74d3f091cac, 7a1e7b81-0967-4ed2-8a8a-c7153056836f
supersedes: 7cad9922-9bd1-4c1a-aedc-df1f77c83e1f, 3b8da790-ea0c-4ca5-860a-980c7bc5f361, 672201dd-8f22-4dc3-8b21-a73eb7606e83, a82db5b7-969c-44e9-9eec-876ead7099d3, ee27fd4c-89b7-411f-a3e4-2535c49b6d1b
unrelated: 946263aa-519a-47aa-b743-5cdcf52f5d35, de1c5329-e448-45eb-b14c-88b8654447a4, 7a1e7b81-0967-4ed2-8a8a-c7153056836f, 23f21671-e34c-44aa-8804-6163d975807f, 83190b10-8060-47c1-8194-f6a5c4f0d703, b0e865b4-9204-4c55-9f5b-dcb755b3a03b, 6b3d8e59-e145-49e1-860d-a79d753d745c, 796a2544-43e5-43db-b5d3-8a4e737ec9c6, c6da863d-5085-402f-815a-9bb832b4df7e, 6108b8b2-911e-443b-abe0-4c6f8b407384, 7c306235-6243-4d79-b9aa-08ed19662779, 49a1c3a8-07ea-448a-8926-2362c0617758, da80931c-68cf-4c51-acce-060307bbd973, 9bf76db8-4821-4257-ac49-4c22c2a0e538, 86d5e944-ecfa-44bc-9819-83ee4b96890d, f1b4c4cc-97bd-446f-87b4-df5f1b6f4da2, 010901e0-c02d-49eb-98bc-d584756d7f51, 0e38f001-0226-4927-9a78-2e9fc1ec18d4, 1d7c758d-1fd5-4e0c-8559-517315b15aaa, 79da6500-2246-4a80-baf1-0eaf7cad49ee, aef1b384-2b33-47a2-92a8-ec7f8fb258ef, 94677ed8-eaf6-46e2-bc71-7392fa0805bf, 292a10b8-c287-4d71-b2bd-840da0a6de61, adee66f2-c8ff-477f-8ac4-a497f694c912, 332ff0c7-0769-45ac-8f89-00aeff318467
id: 7c0b9fe3-6038-4a23-93fe-88a31c7eaf40
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, decisions=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, identifier=e877e4a9-2caf-4fe6-9f82-5476a2abb00b, questions=277a8338-c57a-43cc-8b28-6b42e9347f6a, term=f590059d-b681-40ec-8a1c-c8916d71f6bb, terms=f590059d-b681-40ec-8a1c-c8916d71f6bb, topic file=08193e75-dd89-4857-8e9f-b19e1a9e75e6

Problem: when a heading is reworded or a term renamed, every reference that names it by its text breaks, and each one is fixed by hand.
Standard: reference by a stable identifier; the name is only shown to people.

- A) The identifier of its target: the agent writes the name, approve turns it, show and the page turn it back.
  Why: a rename breaks no reference, and terms, decisions and questions follow one rule.
  Costs: the raw file does not say what a reference points at without show or the page.
- B) The text of its target; a rename breaks it and the agent fixes it by hand.
  Why: the raw file reads on its own.
  Costs: every rename is an edit on every line that points at the target.

**Answer:** A

### What stops a depends entry that resolves to nothing?
depends: 7c0b9fe3-6038-4a23-93fe-88a31c7eaf40
supersedes: ad9761e2-6d64-4b45-b0ba-5c5d8d2b38bf, 1fb71321-bb84-492f-b9d5-1444c9c444af, 7cad9922-9bd1-4c1a-aedc-df1f77c83e1f, 3b8da790-ea0c-4ca5-860a-980c7bc5f361, 672201dd-8f22-4dc3-8b21-a73eb7606e83, a82db5b7-969c-44e9-9eec-876ead7099d3, ee27fd4c-89b7-411f-a3e4-2535c49b6d1b, 7d47885f-3a45-45f9-a092-4314301f0d7b, eb2cde37-ebcb-4407-a5b0-9fcda4bd9a4e, 14180eab-60a4-48d3-8efc-c1b23a96ce3a, 3ce82f34-a4fc-4918-bb9b-65a0d81a6853, 7327cd58-ac58-40a4-8ef2-00072fb552b2, fe14991d-9715-4ae0-9a23-d314a950d3b9, 069a6b4a-de35-45f3-8c6c-8e254bf40565, 184b5bcb-fa72-436b-92cb-4d4605366c59, de1c5329-e448-45eb-b14c-88b8654447a4, 7857d633-2055-47eb-857f-cb70da9fa7ba, b80e29dc-3f25-4aa8-8fc8-fa5ea57cd051, f3c9e736-157c-4197-b49e-19e3674e4e0c
unrelated: 946263aa-519a-47aa-b743-5cdcf52f5d35, d3be71e4-ce7b-43b0-86a8-e86868521f99, 506b3c6d-3d0a-4a02-98de-3b8a573d2fe9, da59b448-1afb-4469-b40e-69eda8f253c2, db07a54d-4d80-4035-a9ef-eabcc0c872b3, 3dba486c-a399-4ce3-a794-e38c4f733403, c3127af2-4c96-48d5-a164-bac49a9a09ec, c96518bf-470d-45c0-8b86-eaf8f54cb490, 0487a1cf-eb61-4bf8-bd16-eed899d22d2c, 0c3d498a-c540-47f3-8384-050fc044c109, 796a2544-43e5-43db-b5d3-8a4e737ec9c6, 711a7636-9f4d-402d-ae62-265208adf0ac, 4f04bae4-98e3-48eb-9403-3257268e2d87, 3fc35d4f-90f3-4425-9dac-951a89631fdf, 48f4647d-8c81-4e8a-a936-6b32f5fb0699, aa475aa3-05b2-429a-b33a-46b1dcb52049, da80931c-68cf-4c51-acce-060307bbd973, 9bf76db8-4821-4257-ac49-4c22c2a0e538, 86d5e944-ecfa-44bc-9819-83ee4b96890d, f1b4c4cc-97bd-446f-87b4-df5f1b6f4da2, 010901e0-c02d-49eb-98bc-d584756d7f51, 0e38f001-0226-4927-9a78-2e9fc1ec18d4, 1d7c758d-1fd5-4e0c-8559-517315b15aaa, 8081c82d-e5c6-485b-a302-07d586f1a01b, bf6697e3-8832-4b90-b036-8fecedb55406, 912f4f3b-1213-435a-af0d-7617017fcff4, 05141f49-d9d2-407c-b60c-ebb195a05864, 7cf81ded-be48-4777-b83e-f8a2998c1ab5
id: 49a1c3a8-07ea-448a-8926-2362c0617758
terms: approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approves=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, ask=3c8d4c9c-abca-4faa-b7c1-aae39951376c, check=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, checked=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, depends=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, finding=ce1bfaa9-0ae8-4065-b8f5-4dc8a67fa862, moves=d904dc0d-231f-4e93-ac74-7babe888107d, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, refused=0942e445-0163-423e-8ba7-84dd8ac07045, term=f590059d-b681-40ec-8a1c-c8916d71f6bb

Problem: an entry that names nothing the records hold gives the tool nothing to order by and the owner nothing to read.
Standard: a prerequisite that does not resolve stops the item, as a build stops on a missing input.

- A) Approve and ask: the plan is refused and the entry named.
  Why: every line in the record points at something.
  Costs: a renamed term or heading stops the plan until the entry is rewritten.
- B) Nothing: the entry stays as text.
  Why: a bad entry costs no stop.
  Costs: a line nothing resolves orders nothing and reads as an assumption that was checked.
- C) Check: a finding on the entry, and the plan goes on.
  Why: the plan moves while the entry is fixed.
  Costs: the owner approves a line that points nowhere.

**Answer:** A

### Does a reference line keep its list on one line?
depends: 7c0b9fe3-6038-4a23-93fe-88a31c7eaf40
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

### Does a depends entry on a question in its file carry an answer set?
depends: 9afe335c-2a7a-4625-b115-f74d3f091cac
id: 946263aa-519a-47aa-b743-5cdcf52f5d35
terms: answer=b36113a1-1384-4e4c-a798-8399f4181366, answer set=9d634996-475e-4ddc-8113-05c404ad9d5c, answered=b36113a1-1384-4e4c-a798-8399f4181366, answers=b36113a1-1384-4e4c-a798-8399f4181366, approval=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, asked=3c8d4c9c-abca-4faa-b7c1-aae39951376c, depends=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, tier=f4819229-0bf1-4ca0-a2a7-bd2f318fbe8c

Problem: an upper-tier question is written before the question under it is answered; without the letters it holds under, a moot question looks like a live one.
Standard: a conditional item names its condition.

- A) Yes.
  Why: the letters are written with the body, before approval; answer tells a moot question by them.
  Costs: approve stops a plan where a depends entry on a question in its file lacks its set.
- B) No.
  Why: nothing to write; every question in the plan is asked whatever the answers below it.
  Costs: a question built on an answer the owner did not give is asked and answered anyway.

**Answer:** A

### Does answer remove a question whose answer set lacks the answer?
depends: 946263aa-519a-47aa-b743-5cdcf52f5d35
supersedes: fa90692a-150e-4a89-91e2-1d575cb59d0f
id: 462e22c6-8b23-4061-9a2a-bbf8691fce60
terms: answer=b36113a1-1384-4e4c-a798-8399f4181366, answer set=9d634996-475e-4ddc-8113-05c404ad9d5c, approval=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approves=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, ask=3c8d4c9c-abca-4faa-b7c1-aae39951376c, check=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, topic file=08193e75-dd89-4857-8e9f-b19e1a9e75e6

Problem: a question whose set lacks the answer is dead, and it sits in the file until a new approval removes it; the owner approves twice for one answer.
Standard: a conditional item leaves with its condition; no second confirmation.

- A) Yes.
  Why: the owner's answer is the ruling; the question and those standing on it leave at once, no second approval.
  Costs: answer edits the topic file past its answer line; removed text stays in git history, its hash in a row.
- B) No.
  Why: answer writes only its answer line; the plan leaves the file to approve.
  Costs: a dead question waits in the file until the owner approves a plan without it; ask and check report it.

**Answer:** A

### What does answer write for a removed question?
depends: 462e22c6-8b23-4061-9a2a-bbf8691fce60
id: f5c242b6-e2f6-45a3-8c61-c743f3ad794f
terms: answer=b36113a1-1384-4e4c-a798-8399f4181366, approval=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approved=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, check=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, identifier=e877e4a9-2caf-4fe6-9f82-5476a2abb00b, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, question=277a8338-c57a-43cc-8b28-6b42e9347f6a

Problem: a question leaves the file at the owner's answer; without a row the approved set and the file disagree and nothing says why.
Standard: an append-only log records every removal with its cause.

- A) A dropped row: the question's identifier, its hash from approval, the identifier and letter of the dropping answer.
  Why: check verifies the drop from the row: that answer was given and the set lacked that letter.
  Costs: one row per removed question, dependents included, each naming the question it stood on.
- B) A dropped row with the question's identifier and its hash from approval, no cause.
  Why: the shortest row that keeps the approved set whole.
  Costs: check sees the removal but cannot verify it was legal; the cause lives in git history only.

**Answer:** A

### What are the tiers derived from?
depends: 9afe335c-2a7a-4625-b115-f74d3f091cac
supersedes: 1fb71321-bb84-492f-b9d5-1444c9c444af, 7d47885f-3a45-45f9-a092-4314301f0d7b, eb2cde37-ebcb-4407-a5b0-9fcda4bd9a4e, 14180eab-60a4-48d3-8efc-c1b23a96ce3a, 3ce82f34-a4fc-4918-bb9b-65a0d81a6853, 7327cd58-ac58-40a4-8ef2-00072fb552b2, fe14991d-9715-4ae0-9a23-d314a950d3b9, 069a6b4a-de35-45f3-8c6c-8e254bf40565, 184b5bcb-fa72-436b-92cb-4d4605366c59, de1c5329-e448-45eb-b14c-88b8654447a4, 7857d633-2055-47eb-857f-cb70da9fa7ba, b80e29dc-3f25-4aa8-8fc8-fa5ea57cd051, f3c9e736-157c-4197-b49e-19e3674e4e0c
unrelated: 506b3c6d-3d0a-4a02-98de-3b8a573d2fe9, 99619e27-19b6-47ef-83b9-c79ac30ee2f0, f8d92841-aef7-4cd7-bd94-0e07c03e4cb6, 672201dd-8f22-4dc3-8b21-a73eb7606e83, 108053a8-c2c3-4561-874c-2f573a5409f2, 1d7e59ea-99e3-4d4b-9928-5dabca62723d, 2bae531b-c4df-48a0-89a0-3d52726741ea, 946263aa-519a-47aa-b743-5cdcf52f5d35, c3127af2-4c96-48d5-a164-bac49a9a09ec, 385a57d5-5f76-454a-ae5d-9b0d6f5c1492, ad9761e2-6d64-4b45-b0ba-5c5d8d2b38bf, 7c0b9fe3-6038-4a23-93fe-88a31c7eaf40, 49a1c3a8-07ea-448a-8926-2362c0617758, da80931c-68cf-4c51-acce-060307bbd973, 86d5e944-ecfa-44bc-9819-83ee4b96890d, 010901e0-c02d-49eb-98bc-d584756d7f51, 0e38f001-0226-4927-9a78-2e9fc1ec18d4, 1d7c758d-1fd5-4e0c-8559-517315b15aaa
id: f1b4c4cc-97bd-446f-87b4-df5f1b6f4da2
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, answers=b36113a1-1384-4e4c-a798-8399f4181366, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, checked=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, depends=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, questions=277a8338-c57a-43cc-8b28-6b42e9347f6a, stands on=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, tier=f4819229-0bf1-4ca0-a2a7-bd2f318fbe8c, tiers=f4819229-0bf1-4ca0-a2a7-bd2f318fbe8c

Problem: questions that assume each other's answers reach the owner side by side when nothing in the file orders them.
Standard: build systems derive execution order from declared dependencies and stop on a cycle; nobody writes the order by hand.

- A) The depends lines alone: a question is one tier above the highest question of its file it stands on.
  Why: nothing in the file states an order, so a question cannot sit beside one it stands on.
  Costs: the raw file shows no order without show, and a cycle in the lines stops approve.
- B) Tier headings the agent writes, checked against the depends lines.
  Why: the raw file shows the order.
  Costs: two sources for one order, and every mismatch is a failure the agent fixes by hand.

**Answer:** A

### What bounds the questions standing on one question?
depends: f1b4c4cc-97bd-446f-87b4-df5f1b6f4da2
supersedes: 0e38f001-0226-4927-9a78-2e9fc1ec18d4, 86d5e944-ecfa-44bc-9819-83ee4b96890d
unrelated: da80931c-68cf-4c51-acce-060307bbd973, 23f21671-e34c-44aa-8804-6163d975807f, f1b4c4cc-97bd-446f-87b4-df5f1b6f4da2, 1d7c758d-1fd5-4e0c-8559-517315b15aaa, da59b448-1afb-4469-b40e-69eda8f253c2, 506b3c6d-3d0a-4a02-98de-3b8a573d2fe9, 9bf76db8-4821-4257-ac49-4c22c2a0e538, 178a232e-b51c-4122-a1a9-9e9ed6970748, 9c1b476c-9296-444b-a51c-e2957ad40ff5, 4555583f-3499-4963-993b-34556fe519f7, 9d634996-475e-4ddc-8113-05c404ad9d5c, f4819229-0bf1-4ca0-a2a7-bd2f318fbe8c, 292a10b8-c287-4d71-b2bd-840da0a6de61
id: b30c29aa-f2b4-4792-9c9f-acc645a29d4e
terms: answered=b36113a1-1384-4e4c-a798-8399f4181366, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, ask=3c8d4c9c-abca-4faa-b7c1-aae39951376c, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, questions=277a8338-c57a-43cc-8b28-6b42e9347f6a, refused=0942e445-0163-423e-8ba7-84dd8ac07045, stands on=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, supersede=2bae531b-c4df-48a0-89a0-3d52726741ea, terms=f590059d-b681-40ec-8a1c-c8916d71f6bb, tier=f4819229-0bf1-4ca0-a2a7-bd2f318fbe8c, tiers=f4819229-0bf1-4ca0-a2a7-bd2f318fbe8c

Problem: a cap on the questions at one height makes unrelated questions share its places, so a question hangs on whichever question leaves a place free.
Standard: an issue tree bounds the branches under each node, a handful per node, and grows by depth where a node fills.

- A) Four at most, answered or not, stand on one question or on terms alone; approve and ask stop a fifth.
  Why: a question names the question it stands on, and only a question gathering a fifth is refused.
  Costs: the cap no longer bounds how many questions sit at one height of a file.
- B) Four at most, answered or not, sit at one tier; approve and ask stop a fifth.
  Why: one count per height, read off the tiers.
  Costs: unrelated questions share the places of a tier, so a question hangs on whichever question leaves a place free.
- C) Nothing: as many questions stand on one question as the plan writes.
  Why: nothing to count, and the owner reads the plan whole at approve.
  Costs: thirty questions standing on one decision pass, and one supersede drops all of them.

**Answer:** A

### Does the cap count a decision an open question supersedes?
depends: b30c29aa-f2b4-4792-9c9f-acc645a29d4e
supersedes: 86d5e944-ecfa-44bc-9819-83ee4b96890d
unrelated: 24bdcbde-d9f4-45a0-8c3d-37e53569e950, 506b3c6d-3d0a-4a02-98de-3b8a573d2fe9, da80931c-68cf-4c51-acce-060307bbd973, d808917b-0717-45ad-ab83-9fa274b9a9d4, da59b448-1afb-4469-b40e-69eda8f253c2, 9ba58b6a-bc85-44a5-a720-d8e7a6ff7b31, 0e38f001-0226-4927-9a78-2e9fc1ec18d4, a469ecb9-a4f1-4a2a-89c5-7378cc1138b4, f4f667ad-8714-4e65-897b-c7002e423c28, 796a2544-43e5-43db-b5d3-8a4e737ec9c6, dad5273c-afe2-4ab1-a451-e2a5d4d9a26d, b782664f-7465-4e1e-99e0-13f6dd2de774, 48f4647d-8c81-4e8a-a936-6b32f5fb0699, 4555583f-3499-4963-993b-34556fe519f7
id: 9c1b476c-9296-444b-a51c-e2957ad40ff5
terms: approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, ask=3c8d4c9c-abca-4faa-b7c1-aae39951376c, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, move=d904dc0d-231f-4e93-ac74-7babe888107d, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, refused=0942e445-0163-423e-8ba7-84dd8ac07045, supersedes=2bae531b-c4df-48a0-89a0-3d52726741ea

Problem: when old and new count together, a decision among four standing on one question cannot be replaced where it stands.
Standard: a limit on a set is judged on the set as the change leaves it.

- A) No.
  Why: a replacement in a full place is a legal move, and the file holding a subject keeps holding it.
  Costs: approve and ask count from open supersedes lines, and a refused replacement puts the old back in the count.
- B) Yes.
  Why: one count, read straight off the file.
  Costs: a full place takes no replacement, so the replacement lands away from its subject.

**Answer:** A

### What does a bound on a count judge in the record?
depends: b30c29aa-f2b4-4792-9c9f-acc645a29d4e
supersedes: 4555583f-3499-4963-993b-34556fe519f7
id: 45dde93e-9b20-4c87-a111-f41ece03a44a
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, answered=b36113a1-1384-4e4c-a798-8399f4181366, approval=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approved=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, asked=3c8d4c9c-abca-4faa-b7c1-aae39951376c, asks=3c8d4c9c-abca-4faa-b7c1-aae39951376c, depends=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, moves=d904dc0d-231f-4e93-ac74-7babe888107d, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, questions=277a8338-c57a-43cc-8b28-6b42e9347f6a, record=68536615-d17e-4399-ad6c-2a2cf8622b2b

Problem: the cap on questions standing on one question, the cap on a depends line and the word limit each bound a count; one that asks whether a question is answered lets through what an agent moved, and one that reads everything stops on what stood before.
Standard: a linter run on a change reports what the change touches, not every old line of the file.

- A) Each place and text an agent wrote since its last approval; nothing the tool wrote, nothing that stood before.
  Why: one rule for each cap and the word limit; no plan stops on what the owner approved.
  Costs: what stood over a bound before stays over it until an agent writes it again.
- B) Everything in the record at every run.
  Why: one reading of the whole record, with nothing let through for its age.
  Costs: a record that stood before a bound stops every plan until each old line is asked again.
- C) What is unanswered alone; an answered question passes wherever it stands.
  Why: no plan stops on questions the owner answered.
  Costs: an agent moves any number of answered questions onto one question.

**Answer:** A
