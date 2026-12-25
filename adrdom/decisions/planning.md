# Planning

How an agent plans a topic file: who writes the plan, the steps of planning, the neighbours the tool brings, and the files planning needs.

### What does the tool bring as neighbours for a new heading?
depends: daec9ffd-676f-4111-a359-2827bfd4527c, 41c41584-1ea3-4f15-b7ec-76a1dc99d32f, 607cb55f-c0fa-40af-b290-c17f3ba0f812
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

### What does the agent do to plan a topic file?
depends: de8ef568-3a8d-42ba-bef7-d7fd467b27be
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

### Does the agent write an unrelated line?
depends: 46fc51ff-66b9-4841-a953-ae0d4c2fc424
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

### Does git track a file the tool can get again without the owner?
depends: bf7da2dd-d8a7-41b8-9898-11cf68d0e833, a7b0b910-57f6-4c59-b904-b42f78db63f7
id: 0d977e39-a657-4596-8eca-8ceb335f3081
terms: check=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, embedding index=bf7da2dd-d8a7-41b8-9898-11cf68d0e833, embedding model=a7b0b910-57f6-4c59-b904-b42f78db63f7, install=1b98cdea-dc1b-4789-8f67-68d130d7a49d, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, plans=94677ed8-eaf6-46e2-bc71-7392fa0805bf

Problem: the embedding index and the embedding model are large, derived, and change with the records and the model.
Standard: generated and downloaded files stay out of version control and are rebuilt on each machine.

- A) No.
  Why: the repository holds records only; a clone rebuilds the index and fetches the model on first use.
  Costs: planning on a fresh clone starts with a download and a rebuild; install writes the ignore file, check holds it.
- B) Yes.
  Why: a clone plans at once, with no download and no rebuild.
  Costs: a hundred megabytes in git and an index that changes at every plan; merges of a binary file.

**Answer:** A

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
