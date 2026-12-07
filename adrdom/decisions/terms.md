# Terms

What a term holds, what a question's pairing to terms freezes, and how the terms file changes.

### What does a term hold?
depends: f590059d-b681-40ec-8a1c-c8916d71f6bb
id: 7c306235-6243-4d79-b9aa-08ed19662779
terms: aliases=1929dc82-4128-4621-af0e-043ac181459f, definition=607cb55f-c0fa-40af-b290-c17f3ba0f812, identifier=e877e4a9-2caf-4fe6-9f82-5476a2abb00b, term=f590059d-b681-40ec-8a1c-c8916d71f6bb, topic=292a10b8-c287-4d71-b2bd-840da0a6de61, topic file=08193e75-dd89-4857-8e9f-b19e1a9e75e6

Problem: when a term is only a word with a gloss, renaming it breaks every place that used the old word, and nothing ties the meaning to anything that survives the rename.
Standard: ISO 704 and SKOS identify a concept apart from its label, keep former labels attached to it, and have documents reference the identifier.

- A) An identifier, a name, a definition and aliases; the identifier carries the meaning, so the name can change and former names stay as aliases.
  Why: matches the standards field by field, with nothing the tool does not read.
  Costs: nothing in the entry says which topic owns the term or how to test it.
- B) The same, plus a test sentence and an owning topic file for each term.
  Why: the predecessors' glossary showed both mattered to people.
  Costs: two fields the tool never reads, kept by hand.
- C) A name and a definition only; the name is the identity.
  Why: the smallest entry.
  Costs: a rename is a new term, and every pairing to the old name breaks.

**Answer:** A

### What does a definition say?
depends: 607cb55f-c0fa-40af-b290-c17f3ba0f812, f590059d-b681-40ec-8a1c-c8916d71f6bb
id: fcc1c1ec-d8e8-428e-9731-9817cdeb8e76
terms: answered=b36113a1-1384-4e4c-a798-8399f4181366, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, definition=607cb55f-c0fa-40af-b290-c17f3ba0f812, definitions=607cb55f-c0fa-40af-b290-c17f3ba0f812, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, questions=277a8338-c57a-43cc-8b28-6b42e9347f6a, terms=f590059d-b681-40ec-8a1c-c8916d71f6bb, terms file=528fe6f6-6d77-42d5-9086-017048d1448d

Problem: a definition that states behaviour is a decision nobody answered, hidden in the terms file where no question covers it.
Standard: ISO/IEC Directives Part 2 keep requirements out of terminological entries; ISO 704 defines by a broader concept plus distinguishing characteristics.

- A) What the thing is, never what it does, in one or two sentences; its words are paired to terms like a question's, and a definition that leads back to itself through other definitions is stopped.
  Why: behaviour lives only in answered questions, and a circle means an entry is not defined plainly enough.
  Costs: some entries need plainer words to break a circle.
- B) Anything that explains the word, behaviour included.
  Why: one place to read what a word means and does.
  Costs: behaviour enters the repository without a question.

**Answer:** A

### Does check read the words of an answered question again?
depends: f571a454-3e6c-46c1-b754-0822a5d1d667
id: 6108b8b2-911e-443b-abe0-4c6f8b407384
terms: answered=b36113a1-1384-4e4c-a798-8399f4181366, asked=3c8d4c9c-abca-4faa-b7c1-aae39951376c, check=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, identifier=e877e4a9-2caf-4fe6-9f82-5476a2abb00b, identifiers=e877e4a9-2caf-4fe6-9f82-5476a2abb00b, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, questions=277a8338-c57a-43cc-8b28-6b42e9347f6a, retired=c584a68d-e54a-4ad2-8a6b-9d64ed098ae5, stands on=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, terms=f590059d-b681-40ec-8a1c-c8916d71f6bb, terms file=528fe6f6-6d77-42d5-9086-017048d1448d

Problem: if the words of an answered question are matched against the terms file as it stands on every run, a later edit to the terms file changes what an old decision means without any byte of it changing.
Standard: frozen references; a record stores the identifiers it resolved when written, and later reads use those identifiers, not a fresh lookup.

- A) No: check reads only the question's terms line; every identifier on it must exist and not be retired, and the words off the line are never looked at again.
  Why: an answered question means what it meant when asked, whatever the terms file becomes.
  Costs: a word that should have paired and did not stays unpaired for good.
- B) Yes: the words are paired again against the terms file on every run, and any difference fails.
  Why: the records always agree with the terms file.
  Costs: every edit to the terms file can fail answered questions nobody may edit.

**Answer:** A

### Does a term word keep its plain sense in the records?
depends: f590059d-b681-40ec-8a1c-c8916d71f6bb, 1929dc82-4128-4621-af0e-043ac181459f
id: 521e6211-344a-4b56-a1aa-07be956b3b29
terms: aliases=1929dc82-4128-4621-af0e-043ac181459f, answered=b36113a1-1384-4e4c-a798-8399f4181366, answers=b36113a1-1384-4e4c-a798-8399f4181366, approved=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, term=f590059d-b681-40ec-8a1c-c8916d71f6bb

Problem: a word that is both a term and plain English lets a sentence slide between the two meanings, and a reader cannot tell which one the owner answered.
Standard: controlled languages such as ASD-STE100 give each approved word one meaning and list the senses it may not carry.

- A) No: a term word always means the term in the records; its plain sense leaves them, forms that mean the term are aliases, and plain use of the same form is caught at review.
  Why: one word, one meaning, in every sentence the owner answers.
  Costs: some plain words are lost to the records and need a synonym.
- B) Yes: context decides which sense a word carries.
  Why: sentences read naturally.
  Costs: the pairing says the term while the sentence may mean the plain word.

**Answer:** A

### Does ask pair the whole question to terms?
depends: 521e6211-344a-4b56-a1aa-07be956b3b29
id: f571a454-3e6c-46c1-b754-0822a5d1d667
terms: ask=3c8d4c9c-abca-4faa-b7c1-aae39951376c, option=43778946-d44c-4acf-a766-0a4915fce199, options=43778946-d44c-4acf-a766-0a4915fce199, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, terms=f590059d-b681-40ec-8a1c-c8916d71f6bb

Problem: pairing only the chosen sentence leaves the heading, the problem line and the other options free to use a word in another sense, and a question read as a whole can mean something its pairing does not show.
Standard: terminology tools scan the whole document, not one sentence of it.

- A) Yes: ask pairs every word of the question, the heading, the body and every option, to terms, and writes one terms line under it.
  Why: the owner reads the whole question, so the whole question is held to one vocabulary.
  Costs: a slip in a line the choice does not rest on is frozen with the rest.
- B) No: only the heading and the options are paired.
  Why: the lines that state the fork carry the meaning.
  Costs: the problem and standard lines can drift from the terms.

**Answer:** A

### Does approve stop a terms edit that moves a word an answered question pairs?
depends: 6108b8b2-911e-443b-abe0-4c6f8b407384=A, e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd
id: 7cf81ded-be48-4777-b83e-f8a2998c1ab5
terms: answered=b36113a1-1384-4e4c-a798-8399f4181366, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, check=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, current=e2533580-1486-4dc9-8697-e6c53605fe72, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, decisions=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, identifiers=e877e4a9-2caf-4fe6-9f82-5476a2abb00b, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, supersedes=2bae531b-c4df-48a0-89a0-3d52726741ea, term=f590059d-b681-40ec-8a1c-c8916d71f6bb, terms=f590059d-b681-40ec-8a1c-c8916d71f6bb, terms file=528fe6f6-6d77-42d5-9086-017048d1448d

Problem: check reads only frozen identifiers, so an edit that moves a word from one term to another passes check while every decision using that word now reads differently to anyone who looks the word up.
Standard: referential integrity; a change that would leave a stored reference meaning something else is rejected at the point of change.

- A) Yes: approve stops a terms edit that takes a word off an entry while a current decision pairs the word to it, and names those decisions; the owner supersedes them first or leaves the word where it is.
  Why: the terms file cannot quietly change what a current decision reads as.
  Costs: some renames wait for supersedes.
- B) No: approve accepts the move, and the frozen identifiers keep the old meaning.
  Why: vocabulary moves freely.
  Costs: a decision's word and its paired meaning part ways, and only the terms line shows it.

**Answer:** A

### Does ask refuse a question with no term?
depends: f571a454-3e6c-46c1-b754-0822a5d1d667, 3c8d4c9c-abca-4faa-b7c1-aae39951376c, 277a8338-c57a-43cc-8b28-6b42e9347f6a, f590059d-b681-40ec-8a1c-c8916d71f6bb
id: 711a7636-9f4d-402d-ae62-265208adf0ac
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, answer=b36113a1-1384-4e4c-a798-8399f4181366, answered=b36113a1-1384-4e4c-a798-8399f4181366, approves=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, ask=3c8d4c9c-abca-4faa-b7c1-aae39951376c, asked=3c8d4c9c-abca-4faa-b7c1-aae39951376c, asks=3c8d4c9c-abca-4faa-b7c1-aae39951376c, check=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, refuse=0942e445-0163-423e-8ba7-84dd8ac07045, refuses=0942e445-0163-423e-8ba7-84dd8ac07045, stands on=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, term=f590059d-b681-40ec-8a1c-c8916d71f6bb, terms=f590059d-b681-40ec-8a1c-c8916d71f6bb

Problem: a question whose words pair to no term gets an empty terms line, so nothing fixes what its words mean and check has nothing to hold after the answer.
Standard: controlled vocabulary indexing gives every indexed record at least one term from the vocabulary.

- A) Yes: ask refuses a question none of whose words pair to a term, and the agent rewords it or adds a term the owner approves.
  Why: every answered question carries at least one term, so its meaning is fixed and check can hold it.
  Costs: a question on a new subject waits for its term.
- B) No: ask asks the question with an empty terms line.
  Why: a new subject is asked without waiting for a term.
  Costs: the answer stands on words whose meaning nothing fixes.

**Answer:** A

### Does the tool stop while the terms file waits for approval?
depends: 528fe6f6-6d77-42d5-9086-017048d1448d, 78f2f2d0-cbef-40ef-ae75-cc2ff3f953de
id: aa475aa3-05b2-429a-b33a-46b1dcb52049
terms: answer=b36113a1-1384-4e4c-a798-8399f4181366, approval=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approved=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approves=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, ask=3c8d4c9c-abca-4faa-b7c1-aae39951376c, check=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, depends=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, ledger=e18b82d8-5271-4385-bbab-2b89e5da278f, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, terms=f590059d-b681-40ec-8a1c-c8916d71f6bb, terms file=528fe6f6-6d77-42d5-9086-017048d1448d
supersedes: 03b2853b-4379-4f4b-9cbf-ec6e06aad7fd, cd450764-bacd-4378-82ba-19edfc5a9edb

Problem: while a terms edit waits for approval, any command that reads terms needs a second copy of the approved text to work from.
Standard: a single source of truth; a pending change is either approved or blocks what depends on it.

- A) Yes: ask, answer and check stop while the terms file differs from its latest approval, and the owner approves it first.
  Why: the terms file is the one source, and nothing keeps or looks up an older copy of it.
  Costs: an unrelated terms edit holds every answer and every commit until the owner approves it.
- B) No: the tool keeps the approved text beside the ledger and works from it while the edit waits.
  Why: an unrelated terms edit never holds an answer or a commit.
  Costs: a second copy of the terms file, and the code that keeps it in step with the ledger.

**Answer:** A

### Does a retired term hold its words?
depends: c584a68d-e54a-4ad2-8a6b-9d64ed098ae5, f590059d-b681-40ec-8a1c-c8916d71f6bb, 7c306235-6243-4d79-b9aa-08ed19662779
supersedes: 05af74a6-36be-4923-b66f-1467b323816a, db58d4b8-9e64-44b0-99a2-acb7f05d5b4e
unrelated: f1294391-48b0-4ba3-82b4-c1d6b1c2c884, 521e6211-344a-4b56-a1aa-07be956b3b29, c96518bf-470d-45c0-8b86-eaf8f54cb490, b3cb190d-d6f1-4930-bdcd-7827e31ac62a, 0487a1cf-eb61-4bf8-bd16-eed899d22d2c, 7d44030a-3589-4f29-aaa6-12fa09908ab8, 735a32bd-db0c-428e-b65e-2acc750671b0, 1b181f10-97f4-4bbe-8939-d5842192126c, 6108b8b2-911e-443b-abe0-4c6f8b407384, 7cf81ded-be48-4777-b83e-f8a2998c1ab5, ec3f875c-a0f8-4085-8da1-fec9dcb14377, fcf9d2c6-009e-4d6a-a3e4-14274bd1ee94
id: 5577f646-a9d4-4785-9193-2317b9aa502d
terms: identifier=e877e4a9-2caf-4fe6-9f82-5476a2abb00b, questions=277a8338-c57a-43cc-8b28-6b42e9347f6a, retired=c584a68d-e54a-4ad2-8a6b-9d64ed098ae5, term=f590059d-b681-40ec-8a1c-c8916d71f6bb, terms=f590059d-b681-40ec-8a1c-c8916d71f6bb

Problem: splitting a term or merging two needs the old one retired; if it holds its words, the new terms cannot take them and new questions cannot use them.
Standard: terminology systems let a deprecated term's label pass to a new concept while old records still point at the old identifier.

- A) No.
  Why: the right word passes to the new term on a split or merge.
  Costs: one word may mean one thing in git history and another in the records.
- B) Yes.
  Why: a word never carries two meanings anywhere in the records.
  Costs: a split or merge loses the word.

**Answer:** A

### What holds a retire of a term?
depends: c584a68d-e54a-4ad2-8a6b-9d64ed098ae5, f590059d-b681-40ec-8a1c-c8916d71f6bb, 277a8338-c57a-43cc-8b28-6b42e9347f6a, e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, 5577f646-a9d4-4785-9193-2317b9aa502d=A
unrelated: 05af74a6-36be-4923-b66f-1467b323816a, f1294391-48b0-4ba3-82b4-c1d6b1c2c884, db58d4b8-9e64-44b0-99a2-acb7f05d5b4e, 7d44030a-3589-4f29-aaa6-12fa09908ab8, 7c306235-6243-4d79-b9aa-08ed19662779, 521e6211-344a-4b56-a1aa-07be956b3b29, 0487a1cf-eb61-4bf8-bd16-eed899d22d2c, ec3f875c-a0f8-4085-8da1-fec9dcb14377, c96518bf-470d-45c0-8b86-eaf8f54cb490, 711a7636-9f4d-402d-ae62-265208adf0ac, b0e865b4-9204-4c55-9f5b-dcb755b3a03b, 6b3d8e59-e145-49e1-860d-a79d753d745c, 1b181f10-97f4-4bbe-8939-d5842192126c, 6108b8b2-911e-443b-abe0-4c6f8b407384, aef1b384-2b33-47a2-92a8-ec7f8fb258ef
id: fcf9d2c6-009e-4d6a-a3e4-14274bd1ee94
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, answer=b36113a1-1384-4e4c-a798-8399f4181366, answered=b36113a1-1384-4e4c-a798-8399f4181366, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approved=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, ask=3c8d4c9c-abca-4faa-b7c1-aae39951376c, asked=3c8d4c9c-abca-4faa-b7c1-aae39951376c, check=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, current=e2533580-1486-4dc9-8697-e6c53605fe72, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, decisions=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, questions=277a8338-c57a-43cc-8b28-6b42e9347f6a, refuses=0942e445-0163-423e-8ba7-84dd8ac07045, retire=c584a68d-e54a-4ad2-8a6b-9d64ed098ae5, retired=c584a68d-e54a-4ad2-8a6b-9d64ed098ae5, supersede=2bae531b-c4df-48a0-89a0-3d52726741ea, superseded=2bae531b-c4df-48a0-89a0-3d52726741ea, term=f590059d-b681-40ec-8a1c-c8916d71f6bb

Problem: a term is retired while questions name it; check then fails them, ask has nothing to ask, answer refuses, and no command stops the retire itself.
Standard: a record that others reference is not removed while the references stand.

- A) Every question that names it: answered, asked, or a heading of an approved plan; approve refuses and names them.
  Why: no question loses a word under it; the move is a supersede or a plan change first.
  Costs: a term in wide use is retired only once every question naming it is superseded or struck.
- B) A current decision that names it alone; an asked question or plan heading is reworded and asked again.
  Why: the guard covers current decisions, and an open question is the agent's to reword.
  Costs: the owner's retire lands the agent with rework, a version moves, a plan is approved again.
- C) Nothing: retire is free, and check reports every question that names a retired term.
  Why: the owner's word on a term is not held by questions.
  Costs: the records fail after an owner command, and the move to clear them is a supersede of each named decision.

**Answer:** A

### What does approve take for a terms file holding several entries that wait?
depends: e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, 528fe6f6-6d77-42d5-9086-017048d1448d, aa475aa3-05b2-429a-b33a-46b1dcb52049
supersedes: d16be877-9422-4f2e-a6a1-e099be9e3b2b
unrelated: fcab4bf9-c02d-4094-b3cb-688c4ec312dc, 7cf81ded-be48-4777-b83e-f8a2998c1ab5, 912f4f3b-1213-435a-af0d-7617017fcff4, ec3f875c-a0f8-4085-8da1-fec9dcb14377, 91f9652a-f053-4b32-9534-c9c39e7639a4, 1cdec741-98e1-4715-a7a5-94f7a73cd425, 0487a1cf-eb61-4bf8-bd16-eed899d22d2c, 4f04bae4-98e3-48eb-9403-3257268e2d87, e879fe72-ec07-48cd-9902-2b158aaae726, ec0b9293-916e-4ced-a3d7-3b862ab7b069, 05141f49-d9d2-407c-b60c-ebb195a05864
id: da0dc8b1-58cd-4a16-8e64-234e4bfd5320
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, approval=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approves=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, definition=607cb55f-c0fa-40af-b290-c17f3ba0f812, definitions=607cb55f-c0fa-40af-b290-c17f3ba0f812, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, refused=0942e445-0163-423e-8ba7-84dd8ac07045, terms=f590059d-b681-40ec-8a1c-c8916d71f6bb, terms file=528fe6f6-6d77-42d5-9086-017048d1448d

Problem: a repository's first terms file needs several entries, and one approve per agent round makes the agent drop terms.
Standard: a change set is reviewed item by item from one submission, as a review tool lists each file for its own approval.

- A) The name of one entry; each run approves that entry, new or changed, in any order.
  Why: the owner reads one definition per approve, and the agent writes every entry once.
  Costs: approve takes an argument for the terms file, and show prints one line per waiting entry.
- B) The file; each run approves the first waiting entry in file order.
  Why: the command keeps its shape, no argument.
  Costs: the owner cannot pick an entry, and one refused entry blocks the ones after it.
- C) The file; one run approves every waiting entry.
  Why: one approve, one commit, like a plan.
  Costs: ten definitions read as one, and a definition that states a rule passes in the batch.

**Answer:** A

### What does a term's entry hold?
depends: f590059d-b681-40ec-8a1c-c8916d71f6bb
supersedes: 7c306235-6243-4d79-b9aa-08ed19662779, 5577f646-a9d4-4785-9193-2317b9aa502d, fcf9d2c6-009e-4d6a-a3e4-14274bd1ee94
id: c0677721-1d13-4b83-bdce-7e9c64b65e8c
terms: alias=1929dc82-4128-4621-af0e-043ac181459f, aliases=1929dc82-4128-4621-af0e-043ac181459f, definition=607cb55f-c0fa-40af-b290-c17f3ba0f812, identifier=e877e4a9-2caf-4fe6-9f82-5476a2abb00b, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, record=68536615-d17e-4399-ad6c-2a2cf8622b2b, term=f590059d-b681-40ec-8a1c-c8916d71f6bb

Problem: a former name kept as an alias stays a word any new question may use, so no word a term gave up ever leaves the record.
Standard: ISO 704 and SKOS identify a concept apart from its label, and documents reference the identifier.

- A) An identifier that carries the meaning, a name, a definition, and aliases that are forms of the name.
  Why: the name changes under one identifier, and a word the term gives up is gone from the record.
  Costs: a former name is found only in git history.
- B) The same, with every former name kept as an alias.
  Why: text written under a former name still pairs to the term.
  Costs: a word the owner dropped stays in use for good.
- C) A name and a definition only; the name is the identity.
  Why: the smallest entry.
  Costs: a rename is a new term, and every pairing to the old name breaks.

### Does a retired term keep its words?
depends: c0677721-1d13-4b83-bdce-7e9c64b65e8c=*
supersedes: 5577f646-a9d4-4785-9193-2317b9aa502d, fcf9d2c6-009e-4d6a-a3e4-14274bd1ee94
id: 80275cd3-13f2-4d22-a130-212525ec3608
terms: identifier=e877e4a9-2caf-4fe6-9f82-5476a2abb00b, questions=277a8338-c57a-43cc-8b28-6b42e9347f6a, records=68536615-d17e-4399-ad6c-2a2cf8622b2b, retired=c584a68d-e54a-4ad2-8a6b-9d64ed098ae5, term=f590059d-b681-40ec-8a1c-c8916d71f6bb, terms=f590059d-b681-40ec-8a1c-c8916d71f6bb

Problem: splitting a term or merging two needs the old one retired; if it keeps its words, the new terms cannot take them and new questions cannot use them.
Standard: terminology systems let a deprecated term's label pass to a new concept while old records still point at the old identifier.

- A) No.
  Why: the right word passes to the new term on a split or merge.
  Costs: one word may mean one thing in git history and another in the records.
- B) Yes.
  Why: a word never carries two meanings anywhere in the records.
  Costs: a split or merge loses the word.

### What does hold back a retire of a term?
depends: 80275cd3-13f2-4d22-a130-212525ec3608=A
supersedes: fcf9d2c6-009e-4d6a-a3e4-14274bd1ee94
id: 0bf93fd0-f147-4fc8-a55f-18cf92e36aa3
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, answer=b36113a1-1384-4e4c-a798-8399f4181366, answered=b36113a1-1384-4e4c-a798-8399f4181366, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approved=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, ask=3c8d4c9c-abca-4faa-b7c1-aae39951376c, asked=3c8d4c9c-abca-4faa-b7c1-aae39951376c, check=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, current=e2533580-1486-4dc9-8697-e6c53605fe72, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, decisions=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, moves=d904dc0d-231f-4e93-ac74-7babe888107d, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, questions=277a8338-c57a-43cc-8b28-6b42e9347f6a, record=68536615-d17e-4399-ad6c-2a2cf8622b2b, records=68536615-d17e-4399-ad6c-2a2cf8622b2b, refuses=0942e445-0163-423e-8ba7-84dd8ac07045, retire=c584a68d-e54a-4ad2-8a6b-9d64ed098ae5, retired=c584a68d-e54a-4ad2-8a6b-9d64ed098ae5, term=f590059d-b681-40ec-8a1c-c8916d71f6bb

Problem: a term is retired while questions name it; check then fails them, ask has nothing to ask, answer refuses, and no command stops the retire itself.
Standard: a record that others reference is not removed while the references stand.

- A) Every question that names it: answered, asked, or a heading of an approved plan; approve refuses and names them.
  Why: no question loses a word under it; its words are replaced in each question first.
  Costs: a term in wide use is retired only once no question names it.
- B) A current decision that names it alone; an asked question or plan heading is reworded and asked again.
  Why: the guard covers current decisions, and an open question is the agent's to reword.
  Costs: the owner's retire lands the agent with rework, a version moves, a plan is approved again.
- C) Nothing: retire is free, and check reports every question that names a retired term.
  Why: the owner's word on a term is not held by questions.
  Costs: the records fail after an owner command, until each named decision is put right.

### What does let a word leave a term while a decision pairs it?
depends: c0677721-1d13-4b83-bdce-7e9c64b65e8c=*
supersedes: 7cf81ded-be48-4777-b83e-f8a2998c1ab5
id: a45bcd34-1d7e-45c9-8a2e-ac9a3f4ca9cc
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, answer=b36113a1-1384-4e4c-a798-8399f4181366, answers=b36113a1-1384-4e4c-a798-8399f4181366, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approved=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, asked=3c8d4c9c-abca-4faa-b7c1-aae39951376c, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, records=68536615-d17e-4399-ad6c-2a2cf8622b2b, retired=c584a68d-e54a-4ad2-8a6b-9d64ed098ae5, supersedes=2bae531b-c4df-48a0-89a0-3d52726741ea, term=f590059d-b681-40ec-8a1c-c8916d71f6bb, topic file=08193e75-dd89-4857-8e9f-b19e1a9e75e6

Problem: a word leaves its term only once each decision pairing it is asked again, and every decision standing on those falls.
Standard: a retired label points to the one that replaces it, and records using it follow (SKOS practice: dcterms:isReplacedBy; a thesaurus USE reference).

- A) Lines of its entry naming another word for every decision pairing it; approve stops the entry otherwise.
  Why: the tool writes each decision anew in the named word, and the owner answers none of them again.
  Costs: the entry holds one line more, and each topic file pairing the word is approved after it.
- B) Nothing: approve stops the entry until a question the agent writes supersedes each decision pairing the word.
  Why: the owner answers each decision again in the new word.
  Costs: one question and one answer per decision for each word a term gives up.

### What does a line of a term's entry put in the place of a word?
depends: a45bcd34-1d7e-45c9-8a2e-ac9a3f4ca9cc=A
id: c0ad4052-99c4-49cf-8545-5c27a6963592
terms: answered=b36113a1-1384-4e4c-a798-8399f4181366, asking=3c8d4c9c-abca-4faa-b7c1-aae39951376c, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, decisions=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, moves=d904dc0d-231f-4e93-ac74-7babe888107d, term=f590059d-b681-40ec-8a1c-c8916d71f6bb

Problem: a term taken up by another, or split in two, moves its decisions to a term they were not answered under.
Standard: a merge of two concepts redirects each use of the one to the other (a thesaurus USE reference).

- A) A word of the same term or of another term.
  Why: one line renames a term, hands it to another, or splits it.
  Costs: a word of another term changes what each decision pairing it covers.
- B) A word of the same term alone.
  Why: no line changes the term a decision pairs.
  Costs: a term taken up by another is done by asking each of its decisions again.

### What does bound the decisions a line of a term's entry reaches?
depends: a45bcd34-1d7e-45c9-8a2e-ac9a3f4ca9cc=A
id: 5742d0d1-8c34-4787-b334-5c0c4ba9f83d
terms: decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, decisions=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, superseded=2bae531b-c4df-48a0-89a0-3d52726741ea, term=f590059d-b681-40ec-8a1c-c8916d71f6bb

Problem: a decision paired to a term it never meant follows that term wherever its word goes.
Standard: a rename applied to chosen sites leaves the rest, each site listed before it is applied (a refactoring preview).

- A) The line: it names decisions, and with none named it reaches every decision pairing the word.
  Why: one wrong pairing is put right alone, and a term splits in two.
  Costs: the line lists decisions, and the owner reads which decision goes where.
- B) Nothing: the line reaches every decision pairing the word.
  Why: one word, one place; the line is short.
  Costs: a decision paired wrongly is superseded to be put right.

### What does write the word a line of a term's entry names?
depends: a45bcd34-1d7e-45c9-8a2e-ac9a3f4ca9cc=A
id: b23d52fe-5300-4097-a043-c8837cb32a0a
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, approval=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approved=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, plan=94677ed8-eaf6-46e2-bc71-7392fa0805bf, reader=be0d6f5c-ae1b-4753-8ec7-0f4b03d84641, refuses=0942e445-0163-423e-8ba7-84dd8ac07045, term=f590059d-b681-40ec-8a1c-c8916d71f6bb

Problem: an agent that rewrites a decision's text by hand may change more than the word, and the hash of the text cannot tell.
Standard: a rename refactoring is applied by the tool from the symbol table, not typed at each site.

- A) The tool, from the line, before the approval; the reader reads it and the owner sees each at the approval.
  Why: every changed word traces to a line the owner approved, and no hand touches a decision's text.
  Costs: the tool writes the form of the word the line names, and a wrong form lands in each decision.
- B) The agent, as a plan change; approve refuses text that differs by more than the named words.
  Why: the agent fits the grammar of each sentence.
  Costs: a hand writes a decision's text, and approve compares every changed sentence word by word.

### What does the decision written in another word keep of the one it supersedes?
depends: a45bcd34-1d7e-45c9-8a2e-ac9a3f4ca9cc=A
id: e4a046f8-7dbd-4595-8dea-0b69706c0e91
terms: answer=b36113a1-1384-4e4c-a798-8399f4181366, answered=b36113a1-1384-4e4c-a798-8399f4181366, answers=b36113a1-1384-4e4c-a798-8399f4181366, approval=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, asked=3c8d4c9c-abca-4faa-b7c1-aae39951376c, blame line=108053a8-c2c3-4561-874c-2f573a5409f2, check=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, current=e2533580-1486-4dc9-8697-e6c53605fe72, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, identifier=e877e4a9-2caf-4fe6-9f82-5476a2abb00b, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, stands on=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, supersedes=2bae531b-c4df-48a0-89a0-3d52726741ea, term=f590059d-b681-40ec-8a1c-c8916d71f6bb

Problem: an answered decision never changes, so a decision in another word is a new one; asked again, it repeats an answer the owner gave, and each decision standing on the old one falls.
Standard: a requirement that changes is a new version, and its verification is tied again (requirements baselines).

- A) Its section, its letter and its place; each decision standing on the old one stands on it from the approval.
  Why: the owner answers nothing again, and check reports the new decision untested until a test names it.
  Costs: every test names the new identifier, and the new decision holds no blame line.
- B) Its section and its place; the owner answers it again, and each decision standing on the old one falls.
  Why: no decision is current under a word the owner did not answer it in.
  Costs: one answer per decision for each word a term gives up, most of them the letter given before.

### What does pass a decision to a word of another term?
depends: c0ad4052-99c4-49cf-8545-5c27a6963592=A
id: 8f2855b6-a6f7-418c-9b7a-e6d7f2d299a3
terms: answer=b36113a1-1384-4e4c-a798-8399f4181366, answers=b36113a1-1384-4e4c-a798-8399f4181366, approval=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, check=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, current=e2533580-1486-4dc9-8697-e6c53605fe72, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, decisions=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, moves=d904dc0d-231f-4e93-ac74-7babe888107d, neighbour=daec9ffd-676f-4111-a359-2827bfd4527c, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, reader=be0d6f5c-ae1b-4753-8ec7-0f4b03d84641, supersedes=2bae531b-c4df-48a0-89a0-3d52726741ea, term=f590059d-b681-40ec-8a1c-c8916d71f6bb

Problem: a decision under another term may say what the owner never picked, and the answer it carries was given under the old term.
Standard: a bulk change passes review as one, and a reviewer's flag pulls a single item out for its own ruling.

- A) The reader's word, consistent or unrelated on every neighbour; check reports any other until a question supersedes it.
  Why: the owner answers again only where a second reading differs, by a question as any other.
  Costs: a model's word picks which decisions pass; one it misreads passes with the approval.
- B) The approval alone; the reader's word shows beside each decision.
  Why: one act of the owner moves a term.
  Costs: a decision that reads wrong under the other term stays current unless the owner catches it.
