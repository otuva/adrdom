# Planning

The agent writes the first draft of a plan, and the owner strikes, adds, reorders and approves.
decisions: Does the agent write the plan?
To plan a topic file the agent writes headings, gets neighbours, writes lines, writes bodies, gets neighbours of the full questions and asks approval, and no step runs without the record of the step before.
decisions: What does the agent do to plan a topic file?, Does a planning step run without the record of the step before?
For a new heading the tool brings the ten nearest current decisions and term definitions by embedding, and planning stops without the embedding model.
decisions: What does the tool bring as neighbours for a new heading?, Does planning stop without the embedding model?
The agent writes no unrelated line.
decisions: Does the agent write an unrelated line?
The reader gives each neighbour of a question with its body one word, same, consistent, inconsistent, unrelated or closes with a letter, after one sentence of reason.
decisions: What word does the reader give a neighbour of a question with its body?
A reader's word stops no command, and planning stops when the reader is missing.
decisions: Does a reader's word stop a command?, Does planning stop when the reader is missing?
The tool keeps each word as a row in its own file under adrdom/state, and check lets no row be edited or added by hand.
decisions: What does the tool keep of a reader's word?, What does check hold of a reader's file?
The reader runs the program of the agent named at install.
decisions: What does the reader run?
The tool also reads each current decision against its neighbours and prints each pair the reader marks, and no commit runs that reading.
decisions: Does the tool read each current decision against its neighbours?, Does the tool print each pair the reader marks?, Does a commit run the reading of the whole set?

### Does the agent write the plan?
depends: f90dbd5b-8fbe-4899-8588-f8762795c2e2, 94677ed8-eaf6-46e2-bc71-7392fa0805bf
id: 23d53545-c238-48cc-ae5e-21a2c7aab83e
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approves=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approving=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, questions=277a8338-c57a-43cc-8b28-6b42e9347f6a, topic=292a10b8-c287-4d71-b2bd-840da0a6de61

Problem: someone writes the first list of headings for every topic; if nothing says who, each session settles it alone, and the owner ends up reading sources to write lists.
Standard: spec-driven tools have the agent draft the plan and the human sign it off.

- A) Yes: the agent writes the first draft, and the owner strikes, adds, reorders and approves; the owner may also write a plan and approve it the same way.
  Why: the owner designs by striking and approving, not by reading every source to write the list.
  Costs: the first draft leans toward the questions its source happened to raise.
- B) No: the owner writes the headings, and the agent writes only the bodies under them.
  Why: no agent frames the list at all.
  Costs: the owner does the reading.

**Answer:** A

### What does the agent do to plan a topic file?
depends: 23d53545-c238-48cc-ae5e-21a2c7aab83e
id: 46fc51ff-66b9-4841-a953-ae0d4c2fc424
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, approval=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, asks=3c8d4c9c-abca-4faa-b7c1-aae39951376c, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, neighbour=daec9ffd-676f-4111-a359-2827bfd4527c, neighbours=daec9ffd-676f-4111-a359-2827bfd4527c, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, questions=277a8338-c57a-43cc-8b28-6b42e9347f6a, topic file=08193e75-dd89-4857-8e9f-b19e1a9e75e6

Problem: an agent that writes headings, ties and bodies in one pass sees the ties it remembers and no other; nothing orders the work.
Standard: a pipeline with a fixed order of steps, each step's output the next step's input.

- A) Writes headings, gets neighbours, writes lines, writes bodies, gets neighbours of the full questions, asks approval.
  Why: ties are written with the neighbours in view, bodies with the ties, and the full questions are read again.
  Costs: six steps and two tool runs per plan; a heading reworded after its neighbours came is read again.
- B) Writes headings, gets neighbours, writes lines and bodies, asks approval.
  Why: one tool run; the bodies are written with the neighbours in view.
  Costs: the neighbours a body brings and a heading does not are never seen.
- C) Writes headings, lines and bodies, then gets neighbours of the full questions, asks approval.
  Why: one tool run, over the fullest text.
  Costs: lines are written with no neighbour in view, and a heading that repeats a decision gets a body first.

**Answer:** A

### Does a planning step run without the record of the step before?
depends: 46fc51ff-66b9-4841-a953-ae0d4c2fc424
id: d3be71e4-ce7b-43b0-86a8-e86868521f99
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, approval=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, checks=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, neighbours=daec9ffd-676f-4111-a359-2827bfd4527c, questions=277a8338-c57a-43cc-8b28-6b42e9347f6a, refused=0942e445-0163-423e-8ba7-84dd8ac07045, refuses=0942e445-0163-423e-8ba7-84dd8ac07045

Problem: the steps order the work only if the tool can see that each was done; an agent that writes everything at once and runs the tool last has skipped nothing the tool can name.
Standard: a pipeline stage refuses input that lacks the previous stage's output.

- A) No.
  Why: neighbours come for headings without bodies, lines are read before the full questions, approval reads records of the text.
  Costs: one command whose step follows the file's state; a file with bodies under some headings only is refused.
- B) Yes.
  Why: the agent runs the steps in any order; approval checks that every record exists.
  Costs: the order of thinking is not held; neighbours of a heading may come after its body was written.

**Answer:** A

### What does the tool bring as neighbours for a new heading?
depends: 46fc51ff-66b9-4841-a953-ae0d4c2fc424
id: de8ef568-3a8d-42ba-bef7-d7fd467b27be
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, answer=b36113a1-1384-4e4c-a798-8399f4181366, approval=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, current=e2533580-1486-4dc9-8697-e6c53605fe72, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, decisions=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, definition=607cb55f-c0fa-40af-b290-c17f3ba0f812, definitions=607cb55f-c0fa-40af-b290-c17f3ba0f812, embedding=fa0b0e24-b7cf-471b-94b6-6d167e8ad269, embedding model=a7b0b910-57f6-4c59-b904-b42f78db63f7, embeddings=fa0b0e24-b7cf-471b-94b6-6d167e8ad269, neighbour=daec9ffd-676f-4111-a359-2827bfd4527c, neighbours=daec9ffd-676f-4111-a359-2827bfd4527c, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, stands on=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, term=f590059d-b681-40ec-8a1c-c8916d71f6bb, terms file=528fe6f6-6d77-42d5-9086-017048d1448d

Problem: the agent ties a new question only to the decisions it remembers; the ones it repeats or stands on stay out of view.
Standard: nearest-neighbour retrieval over embeddings of the records, a fixed count per query.

- A) The ten nearest current decisions and term definitions, by embedding of the heading.
  Why: a repeated decision, a missing tie or a definition that states the answer comes into view before approval.
  Costs: ten is a cut, what falls past it is not seen; the embedding model must be on the machine.
- B) The ten nearest current decisions, by embedding of the heading.
  Why: fewer texts to rule on; definitions stay a matter of the terms file.
  Costs: a question whose answer a definition states passes, and two rules live in two places.
- C) Every current decision within a fixed distance of the heading's embedding.
  Why: the count follows the data; a crowded subject brings more, a lone one fewer.
  Costs: a distance is harder to set than a count and can bring none or dozens.

**Answer:** A

### Does planning stop without the embedding model?
depends: de8ef568-3a8d-42ba-bef7-d7fd467b27be
id: 21cdad59-4f0c-42a5-b4f3-6af946637df3
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approved=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, embedding model=a7b0b910-57f6-4c59-b904-b42f78db63f7, neighbour=daec9ffd-676f-4111-a359-2827bfd4527c, neighbours=daec9ffd-676f-4111-a359-2827bfd4527c, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, plans=94677ed8-eaf6-46e2-bc71-7392fa0805bf

Problem: the model is a file outside git; a machine without it brings no neighbour, and a plan made without neighbours has the holes this work closes.
Standard: a step whose input is missing stops and names it; no degraded mode.

- A) Yes.
  Why: one shape of plan; a plan with no neighbour rows is never approved by mistake.
  Costs: the agent fetches the model or plans on another machine; every other command runs without it.
- B) No.
  Why: planning runs anywhere; the neighbour step is skipped with a note.
  Costs: two shapes of plan, and approve cannot tell a skipped step from a done one.

**Answer:** A

### Does the agent write an unrelated line?
depends: de8ef568-3a8d-42ba-bef7-d7fd467b27be
supersedes: c6451ecc-17a9-447e-a9c9-fe9b35ec789c
unrelated: b0554224-15e4-4e91-a2bb-9ae5667803f4, bd83aa22-94fc-49ac-b215-a82990ff8c65, 4f925b13-ad16-48b8-acd1-3e30d6e308b6, c3127af2-4c96-48d5-a164-bac49a9a09ec, 9ba58b6a-bc85-44a5-a720-d8e7a6ff7b31, f5eeaacf-1c9f-478b-8a97-2df1aaf39458, 23d53545-c238-48cc-ae5e-21a2c7aab83e, f422c5db-13d0-4ff7-9e43-b68ab44a7cb9, ec0b9293-916e-4ced-a3d7-3b862ab7b069, ae63df95-0643-4108-af65-1e7a0009d631, 796a2544-43e5-43db-b5d3-8a4e737ec9c6, 60341be0-fd05-4281-92d7-668584a8539a, 6e72f34e-d484-4c63-8332-d284857176fc, 9bf76db8-4821-4257-ac49-4c22c2a0e538, d10dab89-1d42-4764-9d72-22d6fd6a9260, 6108b8b2-911e-443b-abe0-4c6f8b407384, e1cbe055-5638-41ea-853e-13991b945ae1
id: a065dced-a3b3-467c-b299-17bb70742046
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, answered=b36113a1-1384-4e4c-a798-8399f4181366, approval=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, depends=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, finding=ce1bfaa9-0ae8-4065-b8f5-4dc8a67fa862, move=d904dc0d-231f-4e93-ac74-7babe888107d, neighbour=daec9ffd-676f-4111-a359-2827bfd4527c, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, questions=277a8338-c57a-43cc-8b28-6b42e9347f6a, reader=be0d6f5c-ae1b-4753-8ec7-0f4b03d84641, record=68536615-d17e-4399-ad6c-2a2cf8622b2b, supersedes=2bae531b-c4df-48a0-89a0-3d52726741ea

Problem: a line for every neighbour grows to thirty names under a question, no move reads them, and each new neighbour costs a run.
Standard: a record holds the rulings, not the list of what was looked at.

- A) No.
  Why: depends and supersedes are the rulings; a neighbour on neither is the reader's to dispute at approval.
  Costs: the line stays in answered questions, read and judged by nothing; a neighbour never looked at leaves no trace.
- B) Yes.
  Why: every neighbour the tool brings meets a written ruling, and a forgotten one is a finding.
  Costs: thirty names per question, a run for each new neighbour, and a word no move reads.

**Answer:** A

### What word does the reader give a neighbour of a question with its body?
depends: 46fc51ff-66b9-4841-a953-ae0d4c2fc424
supersedes: c6e0b7d6-cdec-46da-b2bc-cda218673868, 08a1b488-32fc-4dc7-b4b3-93a6e768725f, 332ff0c7-0769-45ac-8f89-00aeff318467, 62e50382-db1b-4649-9f26-7f44c379d6fe, 902bd279-e6c1-4a21-9637-a3a43f360bae, 908bddc6-5d30-4bcc-be8d-4c470c6bff11, 2db33118-82b4-4edf-a9cb-e92ac62738b9, 4b407ee1-1e64-4ca1-842b-69773fc0e48a, 36dfbeaa-698d-4a57-b3b0-d425348e14a5, 848e1b76-9cfe-483b-94dd-094eb9b2f995, 3fc35d4f-90f3-4425-9dac-951a89631fdf, bceceda8-133a-4c9b-b439-b5c1a4414a02, c84a4bd9-fc2d-44f0-b333-172978f61544, 8f81dee1-9c19-447d-baa8-d7d0af691db8, a6f41dee-2381-421a-bcc4-b14af243209b, 83190b10-8060-47c1-8194-f6a5c4f0d703, 3dba486c-a399-4ce3-a794-e38c4f733403, 4838baa4-a5df-49e7-929c-ed63b5adaf4e, 1ab6d6c3-7e44-42de-bc2f-2e5849114aef, 90714223-52e3-4bb9-b0b4-2a8b87d74145, abb6faed-96f7-406d-8384-002ee81bb157, bc4291c8-98f1-499d-8e02-46e371035e70
unrelated: 11be073c-ce91-44d8-833a-ef0b5e0b1672, c6451ecc-17a9-447e-a9c9-fe9b35ec789c, 55a8abb2-0f6d-430b-99f9-a378f3f154e5, 9d634996-475e-4ddc-8113-05c404ad9d5c, 6108b8b2-911e-443b-abe0-4c6f8b407384, c3127af2-4c96-48d5-a164-bac49a9a09ec, b782664f-7465-4e1e-99e0-13f6dd2de774, 28b5837d-46ae-459e-ba4c-12265ef07ac1, e78b8297-fd89-4e09-9c3e-9eeb0fd0f654, bd94a89f-7142-4dab-b757-6482a718a0a0, 60341be0-fd05-4281-92d7-668584a8539a, a8034401-420c-45d7-8f43-60c1b9f3baf9, d984e425-3e88-4756-88fb-18241f9f62a7, 30ca5d13-e68b-465f-aa84-ea4000c9330a, 55a6a2d8-03af-4db9-a4c7-e2790e38357e, b36113a1-1384-4e4c-a798-8399f4181366
id: d10dab89-1d42-4764-9d72-22d6fd6a9260
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, depends=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, neighbour=daec9ffd-676f-4111-a359-2827bfd4527c, option=43778946-d44c-4acf-a766-0a4915fce199, options=43778946-d44c-4acf-a766-0a4915fce199, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, reader=be0d6f5c-ae1b-4753-8ec7-0f4b03d84641

Problem: with the options in view the relation to a decision can be read, and a free sentence cannot be acted on; a word from a closed set can.
Standard: classification into a closed set with an explicit none-of-these, so the reader is never forced.

- A) One of same, consistent, inconsistent, unrelated, or closes with the letter it leaves standing, after one sentence of reason.
  Why: each word is read off the two texts; closes names the option the record forces, and unrelated is the exit.
  Costs: a bundled decision gets one word for several rules; the reason sentence names the clause it matched.
- B) One of same, consistent, inconsistent, depends, unrelated, after one sentence of reason.
  Why: a missing tie is named by the reader beside the agent's line.
  Costs: depends is a claim about order two texts do not show, and the word gets copied into the lines.
- C) A free sentence on how the two relate, no word.
  Why: nothing is forced into a set; every nuance of a bundled decision survives.
  Costs: nothing in the record can be compared or counted; the agent reads a sentence per neighbour and rules alone.

**Answer:** A

### Does a reader's word stop a command?
depends: d10dab89-1d42-4764-9d72-22d6fd6a9260
supersedes: 902bd279-e6c1-4a21-9637-a3a43f360bae
unrelated: f53ac3b9-efde-427c-8027-19988aa8fda7, 80b89c24-7d65-43f4-bb03-55e9d85c327d, 8081c82d-e5c6-485b-a302-07d586f1a01b, 7cf81ded-be48-4777-b83e-f8a2998c1ab5, ef7ec04d-9cdd-40a1-8246-42a4a0200828, aa475aa3-05b2-429a-b33a-46b1dcb52049, 3cf56867-3918-4ce6-a296-2cc62a91b154, 55a8abb2-0f6d-430b-99f9-a378f3f154e5, 8846f6d1-cd8c-4b87-b6f2-35bc8adf6763, 735a32bd-db0c-428e-b65e-2acc750671b0, b0e865b4-9204-4c55-9f5b-dcb755b3a03b, 4f04bae4-98e3-48eb-9403-3257268e2d87, 6108b8b2-911e-443b-abe0-4c6f8b407384, c3127af2-4c96-48d5-a164-bac49a9a09ec, 98d5d389-8315-41da-9970-666e31f3a94d, bd94a89f-7142-4dab-b757-6482a718a0a0, 60341be0-fd05-4281-92d7-668584a8539a, a8034401-420c-45d7-8f43-60c1b9f3baf9, d984e425-3e88-4756-88fb-18241f9f62a7, 30ca5d13-e68b-465f-aa84-ea4000c9330a, 55a6a2d8-03af-4db9-a4c7-e2790e38357e
id: e78b8297-fd89-4e09-9c3e-9eeb0fd0f654
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, checked=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, checks=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, reader=be0d6f5c-ae1b-4753-8ec7-0f4b03d84641

Problem: a reader is a model; a wrong word that stops a command has no exit but rewording the text, and a word that is only a line leaves a trace.
Standard: advisory checks inform; blocking checks are deterministic.

- A) No.
  Why: the agent's line is the ruling; the reader's word beside it shows the owner where they disagree.
  Costs: a wrong line of the agent passes approve; it is seen, not stopped.
- B) Yes.
  Why: a same from the reader stops the heading until it is reworded or dropped.
  Costs: a wrong same has no exit but rewording; the model's word becomes a rule that cannot be checked again.

**Answer:** A

### Does the body step read the neighbours brought for the heading?
depends: d10dab89-1d42-4764-9d72-22d6fd6a9260
supersedes: 60341be0-fd05-4281-92d7-668584a8539a, bd94a89f-7142-4dab-b757-6482a718a0a0, d984e425-3e88-4756-88fb-18241f9f62a7
unrelated: c6451ecc-17a9-447e-a9c9-fe9b35ec789c, 277a8338-c57a-43cc-8b28-6b42e9347f6a, 48c47c42-6720-44ca-b47d-12a61ba8ee9f, f5eeaacf-1c9f-478b-8a97-2df1aaf39458, 6e72f34e-d484-4c63-8332-d284857176fc, de8ef568-3a8d-42ba-bef7-d7fd467b27be, 55a8abb2-0f6d-430b-99f9-a378f3f154e5, f571a454-3e6c-46c1-b754-0822a5d1d667, 6108b8b2-911e-443b-abe0-4c6f8b407384, 46fc51ff-66b9-4841-a953-ae0d4c2fc424, a065dced-a3b3-467c-b299-17bb70742046, d3be71e4-ce7b-43b0-86a8-e86868521f99, 27bd0855-a6c8-4cda-a82b-bf95022a14b0, d904dc0d-231f-4e93-ac74-7babe888107d
id: e1cbe055-5638-41ea-853e-13991b945ae1
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, neighbour=daec9ffd-676f-4111-a359-2827bfd4527c, neighbours=daec9ffd-676f-4111-a359-2827bfd4527c, options=43778946-d44c-4acf-a766-0a4915fce199, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, questions=277a8338-c57a-43cc-8b28-6b42e9347f6a, reader=be0d6f5c-ae1b-4753-8ec7-0f4b03d84641

Problem: the neighbours brought for a heading get no word from the reader, so a decision among them that the body meets is seen by the agent alone.
Standard: a reviewer reads every item on the list with the full text in hand.

- A) Yes.
  Why: the same prompt and word set, options in view; a heading's neighbour the body meets gets its word.
  Costs: up to ten more pairs per question, each a reader call, most of them unrelated.
- B) No.
  Why: the reader reads the ten nearest of the body and the own questions; the heading has the agent.
  Costs: a decision near the heading and far from the body gets no word.

**Answer:** A

### Does the body step bring the plan's own questions as neighbours?
depends: e1cbe055-5638-41ea-853e-13991b945ae1
unrelated: aac5c313-dedd-466b-a0c3-ead5e99ce913, d3be71e4-ce7b-43b0-86a8-e86868521f99, c6451ecc-17a9-447e-a9c9-fe9b35ec789c, 9ba58b6a-bc85-44a5-a720-d8e7a6ff7b31, f5eeaacf-1c9f-478b-8a97-2df1aaf39458, 60341be0-fd05-4281-92d7-668584a8539a, d984e425-3e88-4756-88fb-18241f9f62a7, 48c47c42-6720-44ca-b47d-12a61ba8ee9f, d10dab89-1d42-4764-9d72-22d6fd6a9260, d904dc0d-231f-4e93-ac74-7babe888107d, 7a1e7b81-0967-4ed2-8a8a-c7153056836f, f571a454-3e6c-46c1-b754-0822a5d1d667, 23f21671-e34c-44aa-8804-6163d975807f, f8d92841-aef7-4cd7-bd94-0e07c03e4cb6, 46fc51ff-66b9-4841-a953-ae0d4c2fc424, 623bb06f-1762-4a25-9f1b-90cb0923dbc8, a065dced-a3b3-467c-b299-17bb70742046
id: aae3f502-1395-4812-96ef-71510a1df4db
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, neighbour=daec9ffd-676f-4111-a359-2827bfd4527c, neighbours=daec9ffd-676f-4111-a359-2827bfd4527c, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, questions=277a8338-c57a-43cc-8b28-6b42e9347f6a, reader=be0d6f5c-ae1b-4753-8ec7-0f4b03d84641, records=68536615-d17e-4399-ad6c-2a2cf8622b2b, tier=f4819229-0bf1-4ca0-a2a7-bd2f318fbe8c

Problem: two new headings in one plan are never each other's neighbour when the pool is the records; the line between them is written by hand and forgotten.
Standard: deduplicate a batch against itself as well as against the store.

- A) Yes.
  Why: at the body step each question is read against the plan's nearest questions with the heading set.
  Costs: a few more reader calls per question; two unanswered questions give no consistent or inconsistent.
- B) No.
  Why: the pool is the records; the agent wrote both headings and knows their line.
  Costs: two headings on one rule in one plan pass; the tier cap is the only net.

**Answer:** A

### Does planning stop when the reader is missing?
depends: d10dab89-1d42-4764-9d72-22d6fd6a9260
unrelated: d3be71e4-ce7b-43b0-86a8-e86868521f99, e78b8297-fd89-4e09-9c3e-9eeb0fd0f654, da59b448-1afb-4469-b40e-69eda8f253c2, db07a54d-4d80-4035-a9ef-eabcc0c872b3, bd94a89f-7142-4dab-b757-6482a718a0a0, 21cdad59-4f0c-42a5-b4f3-6af946637df3, 1cec44fc-2685-42f8-9742-7facabb52251, 60341be0-fd05-4281-92d7-668584a8539a, 6c406624-b874-4697-9a44-91941019b7d1, 3aedf314-f25f-49cb-b7b3-d2302e4543ca, c3127af2-4c96-48d5-a164-bac49a9a09ec, a8034401-420c-45d7-8f43-60c1b9f3baf9, 30ca5d13-e68b-465f-aa84-ea4000c9330a, 55a6a2d8-03af-4db9-a4c7-e2790e38357e, 9a2ff21b-c20b-4c63-95f2-a7a3cbe236b8, a065dced-a3b3-467c-b299-17bb70742046, aae3f502-1395-4812-96ef-71510a1df4db
id: 623bb06f-1762-4a25-9f1b-90cb0923dbc8
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, neighbour=daec9ffd-676f-4111-a359-2827bfd4527c, neighbours=daec9ffd-676f-4111-a359-2827bfd4527c, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, reader=be0d6f5c-ae1b-4753-8ec7-0f4b03d84641

Problem: the reader is a program apart from the tool; a machine without it brings neighbours with no word, and a plan with wordless rows is a plan with a hole.
Standard: a step whose input is missing stops and names it; no degraded mode.

- A) Yes.
  Why: one shape of row; every neighbour read with a body carries a word.
  Costs: planning needs the reader on the machine; every other command runs without it.
- B) No.
  Why: the agent reads the neighbours itself; the word is a line, not a gate, so its absence stops nothing.
  Costs: two shapes of row, and the owner sees agent lines with nothing against them.

**Answer:** A

### What does the tool keep of a reader's word?
depends: d10dab89-1d42-4764-9d72-22d6fd6a9260
supersedes: 08a1b488-32fc-4dc7-b4b3-93a6e768725f, 1ab6d6c3-7e44-42de-bc2f-2e5849114aef, 2db33118-82b4-4edf-a9cb-e92ac62738b9, 332ff0c7-0769-45ac-8f89-00aeff318467, 90714223-52e3-4bb9-b0b4-2a8b87d74145, abb6faed-96f7-406d-8384-002ee81bb157, 36dfbeaa-698d-4a57-b3b0-d425348e14a5, 848e1b76-9cfe-483b-94dd-094eb9b2f995, 3fc35d4f-90f3-4425-9dac-951a89631fdf, bceceda8-133a-4c9b-b439-b5c1a4414a02, c84a4bd9-fc2d-44f0-b333-172978f61544, 8f81dee1-9c19-447d-baa8-d7d0af691db8, a6f41dee-2381-421a-bcc4-b14af243209b, 83190b10-8060-47c1-8194-f6a5c4f0d703, 4b407ee1-1e64-4ca1-842b-69773fc0e48a, 908bddc6-5d30-4bcc-be8d-4c470c6bff11, bc4291c8-98f1-499d-8e02-46e371035e70
unrelated: 902bd279-e6c1-4a21-9637-a3a43f360bae, ec0b9293-916e-4ced-a3d7-3b862ab7b069, 149c9a73-16eb-46aa-9806-2950423ee1a2, bf7da2dd-d8a7-41b8-9898-11cf68d0e833, 209081f4-864f-4ef6-8909-65da87f135e5, 7a1e7b81-0967-4ed2-8a8a-c7153056836f, c6da863d-5085-402f-815a-9bb832b4df7e, 6108b8b2-911e-443b-abe0-4c6f8b407384, ef7ec04d-9cdd-40a1-8246-42a4a0200828, 16a71892-b348-4b9b-82c5-a9d375187bd3, f422c5db-13d0-4ff7-9e43-b68ab44a7cb9, aa475aa3-05b2-429a-b33a-46b1dcb52049, e78b8297-fd89-4e09-9c3e-9eeb0fd0f654, bd94a89f-7142-4dab-b757-6482a718a0a0, 60341be0-fd05-4281-92d7-668584a8539a, a8034401-420c-45d7-8f43-60c1b9f3baf9, d984e425-3e88-4756-88fb-18241f9f62a7, 30ca5d13-e68b-465f-aa84-ea4000c9330a
id: 55a6a2d8-03af-4db9-a4c7-e2790e38357e
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, approval=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, identifier=e877e4a9-2caf-4fe6-9f82-5476a2abb00b, ledger=e18b82d8-5271-4385-bbab-2b89e5da278f, neighbour=daec9ffd-676f-4111-a359-2827bfd4527c, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, reader=be0d6f5c-ae1b-4753-8ec7-0f4b03d84641

Problem: a word that stays in the terminal is gone at approval; the owner sees the agent's line with nothing against it, and a pair whose texts did not change is read again.
Standard: expensive judgments are stored keyed by their inputs, in a file the tool owns.

- A) A row in its own file under adrdom/state: text hash, neighbour identifier, word, reason, prompt hash, model.
  Why: the neighbour list is the same rows, so approve reads them anywhere; word and reason meet the agent's line.
  Costs: a second append-only file beside the ledger, hundreds of rows per plan, held like the ledger.
- B) A row in the ledger: the same fields in the ledger's columns.
  Why: one log, one set of rules, nothing new to hold.
  Costs: hundreds of reader rows around tens of owner events, and two keys forced into one identifier column.
- C) Only the word, in its own file, no reason.
  Why: short rows; the reason is read once in the terminal.
  Costs: the owner sees a word against the agent's line, no reason; a bundled decision's clause is not named.

**Answer:** A

### Does the reader's file keep a row whose text left the records?
depends: 55a6a2d8-03af-4db9-a4c7-e2790e38357e
supersedes: 90714223-52e3-4bb9-b0b4-2a8b87d74145, abb6faed-96f7-406d-8384-002ee81bb157
unrelated: b0554224-15e4-4e91-a2bb-9ae5667803f4, bf6697e3-8832-4b90-b036-8fecedb55406, c10c3a49-e993-4c9f-a46b-4a1ba3646dcf, bceceda8-133a-4c9b-b439-b5c1a4414a02, 385a57d5-5f76-454a-ae5d-9b0d6f5c1492, 55a8abb2-0f6d-430b-99f9-a378f3f154e5, 08a1b488-32fc-4dc7-b4b3-93a6e768725f, 1c27f2d6-ab62-4c5a-91b2-1488722f3c48, cd83e277-ebf0-4458-a77a-c526ab4cfeca, 99619e27-19b6-47ef-83b9-c79ac30ee2f0, f3e64c4e-21ab-442f-8c40-6060591e2b77, e78b8297-fd89-4e09-9c3e-9eeb0fd0f654, bd94a89f-7142-4dab-b757-6482a718a0a0, 60341be0-fd05-4281-92d7-668584a8539a, d984e425-3e88-4756-88fb-18241f9f62a7, 30ca5d13-e68b-465f-aa84-ea4000c9330a, d10dab89-1d42-4764-9d72-22d6fd6a9260
id: a8034401-420c-45d7-8f43-60c1b9f3baf9
terms: ledger=e18b82d8-5271-4385-bbab-2b89e5da278f, neighbour=daec9ffd-676f-4111-a359-2827bfd4527c, reader=be0d6f5c-ae1b-4753-8ec7-0f4b03d84641

Problem: the file grows by a row for every reading of a text since edited away, and a row nothing can look up again is weight on every read.
Standard: a cache keyed by content hash is pruned of entries whose key no longer resolves; the record of events is kept elsewhere.

- A) No.
  Why: when it appends, the tool drops each row whose text or neighbour is gone from the records; git keeps them.
  Costs: a merge brings a dropped row back from the other branch until the next append drops it again.
- B) Yes.
  Why: every reading ever made stays; the file is a record like the ledger.
  Costs: a row per edited draft text for ever, read on every command.

**Answer:** A

### What does check hold of a reader's file?
depends: a8034401-420c-45d7-8f43-60c1b9f3baf9
supersedes: abb6faed-96f7-406d-8384-002ee81bb157
unrelated: 34e81f57-9b3c-4dc4-a2ba-ca227523177d, 6ef9eca6-fd8b-4211-aae7-00b37a2a9245, ec3f875c-a0f8-4085-8da1-fec9dcb14377, 6108b8b2-911e-443b-abe0-4c6f8b407384, bceceda8-133a-4c9b-b439-b5c1a4414a02, 90714223-52e3-4bb9-b0b4-2a8b87d74145, 05141f49-d9d2-407c-b60c-ebb195a05864, a6f41dee-2381-421a-bcc4-b14af243209b, 08a1b488-32fc-4dc7-b4b3-93a6e768725f, 7a1e7b81-0967-4ed2-8a8a-c7153056836f, bf6697e3-8832-4b90-b036-8fecedb55406, c10c3a49-e993-4c9f-a46b-4a1ba3646dcf, d2851ea1-fcb6-476a-b321-c813a594d5e5, f3e64c4e-21ab-442f-8c40-6060591e2b77, e78b8297-fd89-4e09-9c3e-9eeb0fd0f654, bd94a89f-7142-4dab-b757-6482a718a0a0, 60341be0-fd05-4281-92d7-668584a8539a, d984e425-3e88-4756-88fb-18241f9f62a7, d10dab89-1d42-4764-9d72-22d6fd6a9260
id: 30ca5d13-e68b-465f-aa84-ea4000c9330a
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, check=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, ledger=e18b82d8-5271-4385-bbab-2b89e5da278f, reader=be0d6f5c-ae1b-4753-8ec7-0f4b03d84641

Problem: a file the tool writes and the agent may edit is a file the agent will edit; a rule that holds every row at HEAD byte for byte holds a row the tool itself drops.
Standard: a machine-written cache is verified for shape and against edits; removal is the writer's act.

- A) Every row at HEAD stays byte for byte or is gone whole; no row is edited or added by hand.
  Why: a hand-edited row never passes as the reader's word; the tool's own drop passes.
  Costs: a row deleted by hand passes as a drop; a hand-written row is caught by its shape alone.
- B) Every row at HEAD stays byte for byte.
  Why: the file is held like the ledger.
  Costs: the tool cannot drop a row, so the file keeps every reading ever made.
- C) The shape of each row alone.
  Why: nothing to compare with history.
  Costs: a row edited by hand passes as the reader's word.

**Answer:** A

### What does the reader run?
depends: be0d6f5c-ae1b-4753-8ec7-0f4b03d84641
unrelated: bd94a89f-7142-4dab-b757-6482a718a0a0, e78b8297-fd89-4e09-9c3e-9eeb0fd0f654, 60341be0-fd05-4281-92d7-668584a8539a, a8034401-420c-45d7-8f43-60c1b9f3baf9, 27bd0855-a6c8-4cda-a82b-bf95022a14b0, a9e9e370-7768-4a79-b67b-7fe0926b5670, 1af76f91-5644-42ef-97ea-8f70f934c26c, 30ca5d13-e68b-465f-aa84-ea4000c9330a, 55a6a2d8-03af-4db9-a4c7-e2790e38357e, f90dbd5b-8fbe-4899-8588-f8762795c2e2, e53b805c-9272-4b89-985d-61426fb5fa48, 98d5d389-8315-41da-9970-666e31f3a94d, c3127af2-4c96-48d5-a164-bac49a9a09ec, 9a2ff21b-c20b-4c63-95f2-a7a3cbe236b8, 4f925b13-ad16-48b8-acd1-3e30d6e308b6, 6ef9eca6-fd8b-4211-aae7-00b37a2a9245, e1c305af-af94-494a-9fdb-3faffafa0e06, 459c1b77-82dd-469f-a60c-784b6f3d7b81
id: 5418b256-dfae-439a-96c1-57d82380cd1e
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, agents=f90dbd5b-8fbe-4899-8588-f8762795c2e2, install=1b98cdea-dc1b-4789-8f67-68d130d7a49d, installed=1b98cdea-dc1b-4789-8f67-68d130d7a49d, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, reader=be0d6f5c-ae1b-4753-8ec7-0f4b03d84641

Problem: the reader is a program on the machine; a reader fixed to one program stops planning on a machine that runs another agent.
Standard: a tool that integrates with several agents calls the one configured for the repository.

- A) The program of the agent named at install, found by the files install wrote for it.
  Why: the agent flag at install names the reader too; a new agent is one flag and one program.
  Costs: a repository installed for no agent has no reader; two agents installed means the tool picks one.
- B) One fixed program the tool names.
  Why: one reader everywhere, one prompt tuned once.
  Costs: a machine without that program cannot plan, whatever agent it runs.
- C) A program named in a setting the owner writes.
  Why: any program the owner picks.
  Costs: one more file to read, and a setting the agent can edit.

**Answer:** A

### Does the tool read each current decision against its neighbours?
depends: 41c41584-1ea3-4f15-b7ec-76a1dc99d32f, e2533580-1486-4dc9-8697-e6c53605fe72, daec9ffd-676f-4111-a359-2827bfd4527c, be0d6f5c-ae1b-4753-8ec7-0f4b03d84641
supersedes: 1ab6d6c3-7e44-42de-bc2f-2e5849114aef, 2db33118-82b4-4edf-a9cb-e92ac62738b9, 4b407ee1-1e64-4ca1-842b-69773fc0e48a, 908bddc6-5d30-4bcc-be8d-4c470c6bff11, bc4291c8-98f1-499d-8e02-46e371035e70, 332ff0c7-0769-45ac-8f89-00aeff318467, 36dfbeaa-698d-4a57-b3b0-d425348e14a5, 848e1b76-9cfe-483b-94dd-094eb9b2f995, 3fc35d4f-90f3-4425-9dac-951a89631fdf, bceceda8-133a-4c9b-b439-b5c1a4414a02, c84a4bd9-fc2d-44f0-b333-172978f61544, 8f81dee1-9c19-447d-baa8-d7d0af691db8, a6f41dee-2381-421a-bcc4-b14af243209b, 83190b10-8060-47c1-8194-f6a5c4f0d703
unrelated: 24bdcbde-d9f4-45a0-8c3d-37e53569e950, 796a2544-43e5-43db-b5d3-8a4e737ec9c6, c3127af2-4c96-48d5-a164-bac49a9a09ec, 4838baa4-a5df-49e7-929c-ed63b5adaf4e, 385a57d5-5f76-454a-ae5d-9b0d6f5c1492, 3cf56867-3918-4ce6-a296-2cc62a91b154, 2381d759-f85f-484e-9031-fadbe6ea045a, 6108b8b2-911e-443b-abe0-4c6f8b407384, 8cba4463-6ee3-4590-a819-94462ef80224, 27bd0855-a6c8-4cda-a82b-bf95022a14b0, ed372cc6-c161-4b90-85bd-c73a6e788c5e, a116a1c5-d6ea-4123-be25-3a222ac661e0
id: 48c47c42-6720-44ca-b47d-12a61ba8ee9f
terms: current=e2533580-1486-4dc9-8697-e6c53605fe72, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, decisions=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, identifier=e877e4a9-2caf-4fe6-9f82-5476a2abb00b, neighbour=daec9ffd-676f-4111-a359-2827bfd4527c, neighbours=daec9ffd-676f-4111-a359-2827bfd4527c, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, reader=be0d6f5c-ae1b-4753-8ec7-0f4b03d84641

Problem: the set holds decisions that repeat or contradict each other and nothing reads them together; a new question meets them, two old ones never meet.
Standard: periodic deduplication of a store with the same comparator used at insert.

- A) Yes.
  Why: the pairs planning never sees, old against old, get the same word and reason as a new question's neighbours.
  Costs: ten reader calls per current decision; rows in the reader's file keyed by text hash and neighbour identifier.
- B) No.
  Why: the set is read only where a new question touches it; no cost beyond planning.
  Costs: known duplicates and contradictions in the set stay until a new question lands beside them.

**Answer:** A

### What word does the reader give two current decisions?
depends: 48c47c42-6720-44ca-b47d-12a61ba8ee9f
supersedes: 908bddc6-5d30-4bcc-be8d-4c470c6bff11, 2db33118-82b4-4edf-a9cb-e92ac62738b9, 4b407ee1-1e64-4ca1-842b-69773fc0e48a, 332ff0c7-0769-45ac-8f89-00aeff318467, 36dfbeaa-698d-4a57-b3b0-d425348e14a5, 848e1b76-9cfe-483b-94dd-094eb9b2f995, 3fc35d4f-90f3-4425-9dac-951a89631fdf, bceceda8-133a-4c9b-b439-b5c1a4414a02, c84a4bd9-fc2d-44f0-b333-172978f61544, 8f81dee1-9c19-447d-baa8-d7d0af691db8, a6f41dee-2381-421a-bcc4-b14af243209b, 83190b10-8060-47c1-8194-f6a5c4f0d703
unrelated: 28b5837d-46ae-459e-ba4c-12265ef07ac1, b36113a1-1384-4e4c-a798-8399f4181366, aef1b384-2b33-47a2-92a8-ec7f8fb258ef, 43778946-d44c-4acf-a766-0a4915fce199, 277a8338-c57a-43cc-8b28-6b42e9347f6a, 2bae531b-c4df-48a0-89a0-3d52726741ea, e3200081-9995-4bbe-983f-2f430dc341e7, f4f667ad-8714-4e65-897b-c7002e423c28, 62e50382-db1b-4649-9f26-7f44c379d6fe, c6e0b7d6-cdec-46da-b2bc-cda218673868, 8cba4463-6ee3-4590-a819-94462ef80224, 27bd0855-a6c8-4cda-a82b-bf95022a14b0, ed372cc6-c161-4b90-85bd-c73a6e788c5e
id: a116a1c5-d6ea-4123-be25-3a222ac661e0
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, answered=b36113a1-1384-4e4c-a798-8399f4181366, current=e2533580-1486-4dc9-8697-e6c53605fe72, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, decisions=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, depends=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, finding=ce1bfaa9-0ae8-4065-b8f5-4dc8a67fa862, move=d904dc0d-231f-4e93-ac74-7babe888107d, moves=d904dc0d-231f-4e93-ac74-7babe888107d, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, reader=be0d6f5c-ae1b-4753-8ec7-0f4b03d84641, supersede=2bae531b-c4df-48a0-89a0-3d52726741ea

Problem: both sides are answered, so the whole relation can be read; the words must be ones the agent can act on, and the pair has no new side.
Standard: the same closed set as for a question with its body, applied to two settled texts.

- A) One of same, consistent, inconsistent, unrelated, after one sentence of reason.
  Why: one set for the reader, one file of rows, the same moves: same and inconsistent become a supersede question.
  Costs: a bundled decision gets one word for several rules; the reason names the clause.
- B) One of same, inconsistent, unrelated, after one sentence of reason.
  Why: only the words that lead to a move; fewer wrong words to read.
  Costs: consistent is never recorded, so a pair read as fine and a pair unread look the same.
- C) One of same, consistent, inconsistent, depends, unrelated, after one sentence of reason.
  Why: a missing tie between two old decisions is named.
  Costs: depends between two decisions is a finding with no line to write, on an order two texts do not show.

**Answer:** A

### Does the tool print each pair the reader marks?
depends: a116a1c5-d6ea-4123-be25-3a222ac661e0
supersedes: 2db33118-82b4-4edf-a9cb-e92ac62738b9, 332ff0c7-0769-45ac-8f89-00aeff318467, 36dfbeaa-698d-4a57-b3b0-d425348e14a5, 848e1b76-9cfe-483b-94dd-094eb9b2f995, 3fc35d4f-90f3-4425-9dac-951a89631fdf, bceceda8-133a-4c9b-b439-b5c1a4414a02, c84a4bd9-fc2d-44f0-b333-172978f61544, 8f81dee1-9c19-447d-baa8-d7d0af691db8, a6f41dee-2381-421a-bcc4-b14af243209b, 83190b10-8060-47c1-8194-f6a5c4f0d703
unrelated: 44d02e7a-c902-4b89-973c-cf9d5c67c70e, 8d3337b9-6fb3-4756-80f1-b388fe81d856, 4b407ee1-1e64-4ca1-842b-69773fc0e48a, 3cf56867-3918-4ce6-a296-2cc62a91b154, 08a1b488-32fc-4dc7-b4b3-93a6e768725f, bf6697e3-8832-4b90-b036-8fecedb55406, 6108b8b2-911e-443b-abe0-4c6f8b407384, 90714223-52e3-4bb9-b0b4-2a8b87d74145, 05141f49-d9d2-407c-b60c-ebb195a05864, abb6faed-96f7-406d-8384-002ee81bb157, 8cba4463-6ee3-4590-a819-94462ef80224, ed372cc6-c161-4b90-85bd-c73a6e788c5e, 48c47c42-6720-44ca-b47d-12a61ba8ee9f
id: 27bd0855-a6c8-4cda-a82b-bf95022a14b0
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, decisions=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, findings=ce1bfaa9-0ae8-4065-b8f5-4dc8a67fa862, move=d904dc0d-231f-4e93-ac74-7babe888107d, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, reader=be0d6f5c-ae1b-4753-8ec7-0f4b03d84641, supersede=2bae531b-c4df-48a0-89a0-3d52726741ea

Problem: the rows go to a file nobody opens; a pair the reader marks, same or inconsistent, has to reach the agent as a list it can act on.
Standard: a scan prints its findings and the move for each; the store is for the record.

- A) Yes.
  Why: one line per marked pair: both headings, the word, the reason; the move is a supersede question.
  Costs: a long list on a set with many ties.
- B) No.
  Why: the rows are the record; show prints them under each decision.
  Costs: the agent reads show for a hundred decisions to find three findings.

**Answer:** A

### Does the tool read a pair of decisions in each direction?
depends: a116a1c5-d6ea-4123-be25-3a222ac661e0
supersedes: 4b407ee1-1e64-4ca1-842b-69773fc0e48a
unrelated: dad5273c-afe2-4ab1-a451-e2a5d4d9a26d, 24bdcbde-d9f4-45a0-8c3d-37e53569e950, f4f667ad-8714-4e65-897b-c7002e423c28, 4838baa4-a5df-49e7-929c-ed63b5adaf4e, 2db33118-82b4-4edf-a9cb-e92ac62738b9, 1ab6d6c3-7e44-42de-bc2f-2e5849114aef, 3cf56867-3918-4ce6-a296-2cc62a91b154, 908bddc6-5d30-4bcc-be8d-4c470c6bff11, c49997ee-10e7-48e0-b66b-43f8b09758a6, 796a2544-43e5-43db-b5d3-8a4e737ec9c6, 1c27f2d6-ab62-4c5a-91b2-1488722f3c48, e3200081-9995-4bbe-983f-2f430dc341e7, ce19c883-c61d-477b-a6d4-fee5134c6e9a, 6108b8b2-911e-443b-abe0-4c6f8b407384, 385a57d5-5f76-454a-ae5d-9b0d6f5c1492, 8cba4463-6ee3-4590-a819-94462ef80224, 27bd0855-a6c8-4cda-a82b-bf95022a14b0, 48c47c42-6720-44ca-b47d-12a61ba8ee9f
id: ed372cc6-c161-4b90-85bd-c73a6e788c5e
terms: decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, decisions=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, reader=be0d6f5c-ae1b-4753-8ec7-0f4b03d84641

Problem: two decisions have no new side; one reading gives one row, two readings double the cost and may disagree.
Standard: read a symmetric relation once.

- A) No.
  Why: each pair is read once in one fixed order; the reader's sentence names what it compared.
  Costs: the row sits under the pair's first text only.
- B) Yes.
  Why: each decision has its own row for the pair, as in planning.
  Costs: twice the reader calls, and two words that may disagree for one pair.

**Answer:** A

### Does a commit run the reading of the whole set?
depends: 48c47c42-6720-44ca-b47d-12a61ba8ee9f
supersedes: bc4291c8-98f1-499d-8e02-46e371035e70
unrelated: dfd32ef6-c2ac-40ef-b8b3-9c58732516b1, 34e81f57-9b3c-4dc4-a2ba-ca227523177d, 1c27f2d6-ab62-4c5a-91b2-1488722f3c48, bf6697e3-8832-4b90-b036-8fecedb55406, db07a54d-4d80-4035-a9ef-eabcc0c872b3, 76c6adc6-c018-4df4-b49a-ddcd0a03a48c, a26876ba-5789-4d05-965e-853d00d9edd2, 19e1c023-a678-4842-a414-bb0e45c41601, 05141f49-d9d2-407c-b60c-ebb195a05864, db56a285-946f-48b1-b073-bb1e90192185, 4f925b13-ad16-48b8-acd1-3e30d6e308b6, c3127af2-4c96-48d5-a164-bac49a9a09ec, f422c5db-13d0-4ff7-9e43-b68ab44a7cb9, d8a9dfff-de89-442c-a08c-8276efab3f36, 27bd0855-a6c8-4cda-a82b-bf95022a14b0, ed372cc6-c161-4b90-85bd-c73a6e788c5e, a116a1c5-d6ea-4123-be25-3a222ac661e0
id: 8cba4463-6ee3-4590-a819-94462ef80224
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, answers=b36113a1-1384-4e4c-a798-8399f4181366, reader=be0d6f5c-ae1b-4753-8ec7-0f4b03d84641

Problem: the reading needs the model and the reader and takes minutes; a commit runs on every machine, with neither, in seconds.
Standard: expensive advisory analyses run on demand, not in a commit hook.

- A) No.
  Why: the agent runs it at its own call, after a merge or a round of answers; hooks stay model-free.
  Costs: a set nobody reads stays unread; nothing reminds the agent.
- B) Yes.
  Why: the set is never stale; every commit reads what changed.
  Costs: every commit needs the model and the reader and waits minutes; a hook without them fails.

**Answer:** A
