# Terms

A term's entry holds an identifier that carries the meaning, a name, a definition that says what the thing is, and aliases that are forms of the name.
decisions: What does a term's entry hold?, What does a definition say?
In the records a term word always means the term: ask pairs every word of a question to terms, writes one terms line under it and refuses a question with no term.
decisions: Does a term word keep its plain sense in the records?, Does ask pair the whole question to terms?, Does ask refuse a question with no term?
A word leaves a term while a decision pairs it by lines of the entry, each holding the text with the word and the text for its place; the tool writes the new word, in a decision that keeps the section, the letter and the place of the one it supersedes.
decisions: What does let a word leave a term while a decision pairs it?, What does a line of a term's entry hold?, What does write the word a line of a term's entry names?, What does the decision written in another word keep of the one it supersedes?
The reader reads what the tool wrote, and the topic file then waits for its own approval.
decisions: What does write the word a line of a term's entry names?, What does a topic file wait for once the tool writes a word of a term into it?
A retired term keeps no words, and every question that names a term holds back its retire.
decisions: Does a retired term keep its words?, What does hold back a retire of a term?
Ask, answer and check stop while the terms file differs from its latest approval, and approve takes one entry a run.
decisions: Does the tool stop while the terms file waits for approval?, What does approve take for a terms file holding several entries that wait?
The tool writes the terms brief from the terms file, one line per term that is not retired, and check fails when it is missing or differs.
decisions: Does the tool write a terms brief for the agent?, What does the terms brief hold?, Does check hold the terms brief to the terms file?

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

**Answer:** A

### What does a definition say?
depends: c0677721-1d13-4b83-bdce-7e9c64b65e8c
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

### Does a retired term keep its words?
depends: c0677721-1d13-4b83-bdce-7e9c64b65e8c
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

**Answer:** A

### What does hold back a retire of a term?
depends: 80275cd3-13f2-4d22-a130-212525ec3608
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

**Answer:** A

### What does let a word leave a term while a decision pairs it?
depends: c0677721-1d13-4b83-bdce-7e9c64b65e8c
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

**Answer:** A

### What does bound the decisions a line of a term's entry reaches?
depends: a45bcd34-1d7e-45c9-8a2e-ac9a3f4ca9cc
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

**Answer:** A

### Does a line of a term's entry reach a decision it names that holds its word unpaired?
depends: 5742d0d1-8c34-4787-b334-5c0c4ba9f83d
id: 8fe9ed40-551a-4ccb-b0d9-3f9e7b7b9a0f
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, alias=1929dc82-4128-4621-af0e-043ac181459f, answer=b36113a1-1384-4e4c-a798-8399f4181366, answers=b36113a1-1384-4e4c-a798-8399f4181366, asked=3c8d4c9c-abca-4faa-b7c1-aae39951376c, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, record=68536615-d17e-4399-ad6c-2a2cf8622b2b, refused=0942e445-0163-423e-8ba7-84dd8ac07045, term=f590059d-b681-40ec-8a1c-c8916d71f6bb

Problem: a decision holds a form in a term's sense that was no word of the term at its answer, and no line reaches it.
Standard: a rename applied to chosen sites takes each site the author lists, whatever the index holds of it (a refactoring preview).

- A) Yes.
  Why: a form made an alias after the answers is replaced in each decision the agent names.
  Costs: the agent names each such decision, and one whose text does not hold the word is refused.
- B) No.
  Why: a line changes only a word the record paired at the answer.
  Costs: each decision holding the form is asked again, and every decision standing on it falls.

**Answer:** A

### What does write the word a line of a term's entry names?
depends: a45bcd34-1d7e-45c9-8a2e-ac9a3f4ca9cc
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

**Answer:** A

### What does a topic file wait for once the tool writes a word of a term into it?
depends: b23d52fe-5300-4097-a043-c8837cb32a0a
id: e109f056-2d70-4922-a848-9109221c8a11
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, approval=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approved=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, current=e2533580-1486-4dc9-8697-e6c53605fe72, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, depends=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, stands on=aef1b384-2b33-47a2-92a8-ec7f8fb258ef, term=f590059d-b681-40ec-8a1c-c8916d71f6bb, topic file=08193e75-dd89-4857-8e9f-b19e1a9e75e6

Problem: the tool writes a decision in another word into a topic file the owner approved, and only a file whose depends line changes with it waits for an approval.
Standard: a rename applied across files is previewed file by file before it lands (a refactoring preview).

- A) Its own approval, after the approval of the term's entry.
  Why: one rule for every topic file, and the owner sees each written decision in its file.
  Costs: one approval for each topic file a word reaches, on text no agent wrote.
- B) Its own approval where a depends line in it changed; the approval of the term's entry takes every other.
  Why: a topic file where nothing stands on a written decision costs no approval.
  Costs: two paths for one act, and a written decision is current in one file before another.

**Answer:** A

### What does the decision written in another word keep of the one it supersedes?
depends: a45bcd34-1d7e-45c9-8a2e-ac9a3f4ca9cc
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

**Answer:** A

### What does a line of a term's entry hold?
depends: a45bcd34-1d7e-45c9-8a2e-ac9a3f4ca9cc
supersedes: c0ad4052-99c4-49cf-8545-5c27a6963592, 8f2855b6-a6f7-418c-9b7a-e6d7f2d299a3=A|B
id: 2aeb2a98-90d9-4c53-a6c4-7c0ad45cdf84
terms: asked=3c8d4c9c-abca-4faa-b7c1-aae39951376c, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, term=f590059d-b681-40ec-8a1c-c8916d71f6bb

Problem: a line that holds one word puts it in wherever it stands, so a verb of the same form changes with the noun, and the article before it stays.
Standard: a search and replace takes a phrase, not a word alone (a thesaurus USE reference for a compound).

- A) A text holding a word of the term, and the text for its place, holding a word of a term.
  Why: "a run" changes and "to run" stays; the article and the ending change with the word.
  Costs: an entry holds a line for each form of words, and the owner reads more lines.
- B) A word of the term, and a word of a term for its place.
  Why: one line for a word; the tool finds every place.
  Costs: a decision holding the word in two senses is asked again, and an article stays wrong.

**Answer:** A

### What does pass a decision to a word of another term?
depends: 2aeb2a98-90d9-4c53-a6c4-7c0ad45cdf84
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

**Answer:** A

### What does a line take where two texts of one entry meet in a decision?
depends: 2aeb2a98-90d9-4c53-a6c4-7c0ad45cdf84
id: d6a58d0f-ed15-4faa-9300-038d149e9203
terms: approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f

Problem: "the run" and "the run's" stand in one decision, and each line would take the same place.
Standard: where two patterns match at one place, the longer wins (leftmost-longest matching).

- A) The longer text.
  Why: a line for the longer form is written beside the line for the shorter.
  Costs: the order of the lines in an entry says nothing.
- B) Nothing: approve stops an entry whose lines meet in one decision.
  Why: no place is read two ways.
  Costs: a form that opens another has no line of its own.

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

### Does ask refuse a question with no term?
depends: f571a454-3e6c-46c1-b754-0822a5d1d667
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

### What does approve take for a terms file holding several entries that wait?
depends: aa475aa3-05b2-429a-b33a-46b1dcb52049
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

### Does the tool write a terms brief for the agent?
depends: 7d44030a-3589-4f29-aaa6-12fa09908ab8, f90dbd5b-8fbe-4899-8588-f8762795c2e2
id: ec0b9293-916e-4ced-a3d7-3b862ab7b069
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, aliases=1929dc82-4128-4621-af0e-043ac181459f, definition=607cb55f-c0fa-40af-b290-c17f3ba0f812, definitions=607cb55f-c0fa-40af-b290-c17f3ba0f812, identifiers=e877e4a9-2caf-4fe6-9f82-5476a2abb00b, questions=277a8338-c57a-43cc-8b28-6b42e9347f6a, retired=c584a68d-e54a-4ad2-8a6b-9d64ed098ae5, term=f590059d-b681-40ec-8a1c-c8916d71f6bb, terms=f590059d-b681-40ec-8a1c-c8916d71f6bb, terms brief=7d44030a-3589-4f29-aaa6-12fa09908ab8, terms file=528fe6f6-6d77-42d5-9086-017048d1448d

Problem: an agent writes questions, code and chat with term words whose definitions it has never read, because nothing puts them in front of it.
Standard: a shared vocabulary is put in front of every contributor before they write, from one source.

- A) Yes: the tool writes a terms brief from the terms file, a file made for the agent to read.
  Why: the definitions reach the agent as one short file with nothing in it the agent has no use for.
  Costs: one more file, which the tool has to keep equal to the terms file.
- B) No: show prints the name, the aliases and the definition of every term that is not retired.
  Why: no new file, and the brief tells the agent to run show before it builds.
  Costs: the definitions reach the agent only once it runs show, after it has written chat and drafts.
- C) No: the brief tells the agent to read the terms file.
  Why: no new file and no new output.
  Costs: the agent reads identifiers and terms lines it has no use for, and only when it follows the sentence.

**Answer:** A

### What does the terms brief hold?
depends: ec0b9293-916e-4ced-a3d7-3b862ab7b069
id: f1294391-48b0-4ba3-82b4-c1d6b1c2c884
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, alias=1929dc82-4128-4621-af0e-043ac181459f, aliases=1929dc82-4128-4621-af0e-043ac181459f, definition=607cb55f-c0fa-40af-b290-c17f3ba0f812, identifiers=e877e4a9-2caf-4fe6-9f82-5476a2abb00b, retired=c584a68d-e54a-4ad2-8a6b-9d64ed098ae5, term=f590059d-b681-40ec-8a1c-c8916d71f6bb, terms=f590059d-b681-40ec-8a1c-c8916d71f6bb, terms brief=7d44030a-3589-4f29-aaa6-12fa09908ab8, terms file=528fe6f6-6d77-42d5-9086-017048d1448d

Problem: the terms file carries identifiers and terms lines for the tool, and an agent that loads them at every start pays for text it has no use for.
Standard: a glossary lists each word once, with its other forms and its meaning.

- A) One line per term that is not retired, with its name, its aliases and its definition.
  Why: the agent sees every word bound to a term, and the file has as many lines as there are terms.
  Costs: most aliases are inflections the agent would infer.
- B) One line per term that is not retired, with its name and its definition and no aliases.
  Why: the shortest file.
  Costs: a term whose alias is a different word loses that link.
- C) The entries of the terms file as they stand, identifiers and terms lines included.
  Why: nothing is stripped.
  Costs: the same text is held twice, and the agent loads lines it has no use for.

**Answer:** A

### Does approve write the terms brief?
depends: ec0b9293-916e-4ced-a3d7-3b862ab7b069
id: fcab4bf9-c02d-4094-b3cb-688c4ec312dc
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, approval=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approve=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, approved=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, definitions=607cb55f-c0fa-40af-b290-c17f3ba0f812, install=1b98cdea-dc1b-4789-8f67-68d130d7a49d, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, terms brief=7d44030a-3589-4f29-aaa6-12fa09908ab8, terms file=528fe6f6-6d77-42d5-9086-017048d1448d

Problem: a terms brief written at the wrong time shows definitions the owner has not approved, or misses ones the owner has.
Standard: a generated file is written by the step that changes its source.

- A) Yes: approve writes the terms brief every time it runs on the terms file, whether or not the terms file changed.
  Why: the terms brief equals the terms file from the moment of approval, and one run gives a repository its first terms brief.
  Costs: an owner command writes one more file.
- B) No: install writes the terms brief, and the agent runs install after every approval of the terms file.
  Why: the agent writes the file again without the owner.
  Costs: between the approval and the run of install, a new session loads definitions that are out of date.

**Answer:** A

### Does check hold the terms brief to the terms file?
depends: ec0b9293-916e-4ced-a3d7-3b862ab7b069
id: ec3f875c-a0f8-4085-8da1-fec9dcb14377
terms: check=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, terms brief=7d44030a-3589-4f29-aaa6-12fa09908ab8, terms file=528fe6f6-6d77-42d5-9086-017048d1448d

Problem: a terms brief edited by hand or left behind says something the terms file does not.
Standard: a generated file is verified by generating it again and comparing.

- A) Yes: check builds the terms brief from the terms file again and fails when the file on disk is missing or differs.
  Why: no commit carries a terms brief that differs from the terms file.
  Costs: a commit stops until the terms brief is written again.
- B) Yes, as a note: check reports a terms brief that is missing or differs, and passes.
  Why: no commit stops over a file the tool can write again.
  Costs: a terms brief that is out of date reaches the repository.
- C) No: check never reads the terms brief.
  Why: nothing new in check.
  Costs: a hand edit of the terms brief goes unseen.

**Answer:** A

### Does the brief name the terms brief?
depends: ec0b9293-916e-4ced-a3d7-3b862ab7b069
id: adee66f2-c8ff-477f-8ac4-a497f694c912
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, agents=f90dbd5b-8fbe-4899-8588-f8762795c2e2, approval=e9a1ecc6-f300-4b04-ae85-f4b88c1ba9bd, definitions=607cb55f-c0fa-40af-b290-c17f3ba0f812, terms=f590059d-b681-40ec-8a1c-c8916d71f6bb, terms brief=7d44030a-3589-4f29-aaa6-12fa09908ab8, terms file=528fe6f6-6d77-42d5-9086-017048d1448d

Problem: a terms brief that nothing points to is never read.
Standard: an instruction file names the files an agent reads at the start of a session.

- A) Yes: the brief holds a line with @ and the path of the terms brief, which some agents load at the start of a session, and a sentence telling the agent to read that file.
  Why: an agent that follows such a line has the definitions with no step of its own, the sentence reaches the others, and the brief never changes with the terms.
  Costs: on an agent that does not follow the line, the reading rests on the agent following the sentence.
- B) Yes: the brief holds a sentence telling the agent to read the terms brief, with no @ line.
  Why: the same on every agent.
  Costs: no agent has the definitions without a step of its own.
- C) No: the brief section of AGENTS.md holds the text of the terms brief itself.
  Why: every agent that reads AGENTS.md has the definitions.
  Costs: every approval of the terms file changes AGENTS.md.

**Answer:** A
