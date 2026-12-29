# Ban

A banned word is kept as a hash only: the repository holds one ban list of hashes, a line of which may carry the identifier of a term, and ban and unban write it sorted by hash.
decisions: fcc5b6fe-9072-42ea-a25b-2be72e094bac, 47ccb92f-169f-4282-9da9-e13e31c4cdcf, bf27b020-4e60-48e0-8d3b-5f818e6bf6d8
One scan reads the staged files and the commit message against that list before every commit, and every tracked file in CI on push; a banned word fails wherever it stands, quoted too, and a hit names the file and line, never the matched text.
decisions: 47ccb92f-169f-4282-9da9-e13e31c4cdcf, d8a9dfff-de89-442c-a08c-8276efab3f36, b2015069-81b4-4439-b139-cfb96b82d053
Ban scans every tracked file before it writes, and writes nothing while the repository holds the word.
decisions: b2980c57-a6de-4d3a-bc22-a55df97100aa
The owner lifts a ban with unban, an owner command that removes the hashes of the words it is given from the list and writes an unbanned event to the ledger.
decisions: ef7ec04d-9cdd-40a1-8246-42a4a0200828
The ledger says which hashes are banned: check fails a ban list that holds more or fewer, and a command any agent runs writes the list again from the ledger, with no ledger row.
decisions: 06b7e003-4d9f-427a-a798-c1af97865411, f422c5db-13d0-4ff7-9e43-b68ab44a7cb9

### Does the repository hold a banned word in plain text?
depends: ef83beae-6857-4200-b251-a0fcc3c72f9d
id: fcc5b6fe-9072-42ea-a25b-2be72e094bac
terms: agents=f90dbd5b-8fbe-4899-8588-f8762795c2e2, banned=ef83beae-6857-4200-b251-a0fcc3c72f9d, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d

Problem: a name that must never be public has to be listed somewhere for a scan to find it, and a plain list in a public repository publishes exactly what it guards.
Standard: secret scanners keep plaintext patterns out of the scanned repository or store only digests.

- A) No: the repository holds only the hashes of banned words, so the scan works on every clone.
  Why: a public clone holds nothing to read, and the scan needs no setup per machine.
  Costs: the hash of a short word can be guessed by trying words, so a short name is only lightly hidden.
- B) No: the list lives only on the owner's machine, and the repository holds nothing of it.
  Why: no clone holds even a hash.
  Costs: a fresh machine cannot scan until the owner puts the list there.
- C) Yes: the plaintext list is one file in the repository that agents never read.
  Why: the owner reviews the list by eye.
  Costs: the list is in every public clone.

**Answer:** A

### What does the repository hold of a banned phrase?
depends: ef83beae-6857-4200-b251-a0fcc3c72f9d
supersedes: fcc5b6fe-9072-42ea-a25b-2be72e094bac, 47ccb92f-169f-4282-9da9-e13e31c4cdcf=A, bf27b020-4e60-48e0-8d3b-5f818e6bf6d8=A
id: 375a51df-6817-40e5-afba-647a2147f3c2
terms: agents=f90dbd5b-8fbe-4899-8588-f8762795c2e2, banned=ef83beae-6857-4200-b251-a0fcc3c72f9d, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, phrase=3e7c1c10-c5d3-4b54-ab7a-636aecffd614, phrases=3e7c1c10-c5d3-4b54-ab7a-636aecffd614

Problem: a phrase that must never be public has to be listed somewhere for a scan to find it, and a plain list in a public repository publishes exactly what it guards.
Standard: secret scanners keep plaintext patterns out of the scanned repository or store only digests.

- A) Its hash alone, so the scan works on every clone.
  Why: a public clone holds nothing to read, and the scan needs no setup per machine.
  Costs: the hash of a short phrase can be guessed by trying phrases, so a short name is only lightly hidden.
- B) Nothing: the list lives only on the owner's machine.
  Why: no clone holds even a hash.
  Costs: a fresh machine cannot scan until the owner puts the list there.
- C) Its plain text, in one file that agents never read.
  Why: the owner reviews the list by eye.
  Costs: the list is in every public clone.

### Does a term carry its own banned phrases?
depends: fcc5b6fe-9072-42ea-a25b-2be72e094bac
supersedes: c6da863d-5085-402f-815a-9bb832b4df7e
id: 47ccb92f-169f-4282-9da9-e13e31c4cdcf
terms: ban=ef83beae-6857-4200-b251-a0fcc3c72f9d, banned=ef83beae-6857-4200-b251-a0fcc3c72f9d, identifier=e877e4a9-2caf-4fe6-9f82-5476a2abb00b, phrases=3e7c1c10-c5d3-4b54-ab7a-636aecffd614, term=f590059d-b681-40ec-8a1c-c8916d71f6bb, terms file=528fe6f6-6d77-42d5-9086-017048d1448d

Problem: with banned phrases kept per term and a separate list for names, two mechanisms scan for the same thing and can disagree.
Standard: one deny list and one scanner.

- A) No: one hashed ban list, each line optionally carrying the identifier of a term, and one scan over it.
  Why: one list, one scanner, one place to lift a ban.
  Costs: the terms file no longer shows which words each term rules out.
- B) Yes: each term lists the words it rules out, beside the hashed list for names.
  Why: the words a term rules out sit next to it.
  Costs: two mechanisms to keep in step.

**Answer:** A

### Does a line of the ban list hold the number of words of its phrase?
depends: 375a51df-6817-40e5-afba-647a2147f3c2=A
id: 85605a04-d003-4826-b9a3-64295cae47fb
terms: ban=ef83beae-6857-4200-b251-a0fcc3c72f9d, banned=ef83beae-6857-4200-b251-a0fcc3c72f9d, phrase=3e7c1c10-c5d3-4b54-ab7a-636aecffd614

Problem: a hash says nothing of how many words its phrase holds, so a scan cannot tell which runs of words to hash.
Standard: multi-pattern hash matching (Rabin-Karp) hashes one window per pattern length, so the lengths are kept with the hashes.

- A) Yes.
  Why: the scan hashes only runs of the lengths the list holds.
  Costs: the list shows how many words each banned phrase holds.
- B) No.
  Why: the list shows nothing of a phrase but its hash.
  Costs: the scan hashes every run of words up to a length fixed in the tool.

### Does the tool write the ban list in one fixed order?
depends: 47ccb92f-169f-4282-9da9-e13e31c4cdcf
id: bf27b020-4e60-48e0-8d3b-5f818e6bf6d8
terms: ban=ef83beae-6857-4200-b251-a0fcc3c72f9d, banned=ef83beae-6857-4200-b251-a0fcc3c72f9d, ledger=e18b82d8-5271-4385-bbab-2b89e5da278f

Problem: ban adds a hash at the end of the ban list and unban rewrites the whole list, so two branches that touch it conflict at every merge.
Standard: list files under version control are kept sorted, so that lines added and removed on two branches fall in different places and merge cleanly.

- A) Yes: ban and unban both write the ban list sorted by hash.
  Why: most changes from two branches to the ban list merge with no conflict.
  Costs: the ban list no longer shows the order in which words were banned; the ledger still does.
- B) No: ban adds at the end and unban rewrites the list.
  Why: ban writes one line and touches nothing else.
  Costs: every merge of two branches that ban or unban conflicts.

**Answer:** A

### What does the ban scan read?
depends: ef83beae-6857-4200-b251-a0fcc3c72f9d
id: d8a9dfff-de89-442c-a08c-8276efab3f36
terms: ban=ef83beae-6857-4200-b251-a0fcc3c72f9d, banned=ef83beae-6857-4200-b251-a0fcc3c72f9d

Problem: a banned word that reaches a commit is in history, and removing it means rewriting history; a scan that runs only after a push is late, and one that runs only on one machine misses the others.
Standard: secret scanners run a pre-commit hook for speed and a CI job that does not depend on local setup.

- A) The staged files and the commit message before every commit, and every tracked file in CI on push; a hit stops and names the file and line, never the matched text.
  Why: the word stops where it enters git, and CI catches a machine without the hook.
  Costs: two places run the scan, and CI sees a word only after it is pushed.
- B) The staged files and the commit message before every commit only.
  Why: one place, the earliest one.
  Costs: a machine without the hook lets the word through unseen.
- C) Every tracked file in CI on push only.
  Why: nothing to set up per machine.
  Costs: the word is in history before anything sees it.

**Answer:** A

### Does a banned phrase pass when it is only quoted?
depends: d8a9dfff-de89-442c-a08c-8276efab3f36
supersedes: 735a32bd-db0c-428e-b65e-2acc750671b0
id: b2015069-81b4-4439-b139-cfb96b82d053
terms: ban=ef83beae-6857-4200-b251-a0fcc3c72f9d, banned=ef83beae-6857-4200-b251-a0fcc3c72f9d, bans=ef83beae-6857-4200-b251-a0fcc3c72f9d, phrase=3e7c1c10-c5d3-4b54-ab7a-636aecffd614

Problem: a ban with a quotation exception lets the phrase in wherever someone frames it as a mention, and the scan cannot tell a quotation from a use.
Standard: secret scanners have no mention form; a hit is a hit, and allowing one is an explicit edit.

- A) No: a banned phrase fails wherever it appears, quoted or not; the sentence is reworded or the phrase dropped from the quote.
  Why: the scan stays exact, and the phrase never reaches the repository in any form.
  Costs: a record cannot quote the phrase it discusses.
- B) Yes: a phrase inside quotation marks or a code span passes.
  Why: a record can name what it bans.
  Costs: any sentence can carry the phrase by quoting it.

**Answer:** A

### Does ban refuse a phrase that appears in the repository?
depends: d8a9dfff-de89-442c-a08c-8276efab3f36
supersedes: 4f04bae4-98e3-48eb-9403-3257268e2d87
id: b2980c57-a6de-4d3a-bc22-a55df97100aa
terms: answered=b36113a1-1384-4e4c-a798-8399f4181366, ban=ef83beae-6857-4200-b251-a0fcc3c72f9d, banned=ef83beae-6857-4200-b251-a0fcc3c72f9d, decision=41c41584-1ea3-4f15-b7ec-76a1dc99d32f, installed=1b98cdea-dc1b-4789-8f67-68d130d7a49d, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, phrase=3e7c1c10-c5d3-4b54-ab7a-636aecffd614, question=277a8338-c57a-43cc-8b28-6b42e9347f6a, refuse=0942e445-0163-423e-8ba7-84dd8ac07045, refused=0942e445-0163-423e-8ba7-84dd8ac07045, superseding=2bae531b-c4df-48a0-89a0-3d52726741ea

Problem: a ban on a phrase the repository holds fails the CI scan on every tracked file that holds it, and a hit in text nobody can edit, such as the installed brief or an answered question, keeps CI failing until the ban is lifted.
Standard: a new lint rule lands on a clean tree, with every violation fixed before or in the same change.

- A) Yes: ban scans every tracked file first and, on a hit, names the file and line and writes nothing.
  Why: the repository never holds a ban it breaks, and a phrase it cannot drop is refused before it is banned.
  Costs: every use is cleaned before the ban, and a phrase in an answered question needs a superseding decision first.
- B) No: ban writes the hash at once and lists the files and lines that hold the phrase.
  Why: the ban takes effect at once.
  Costs: CI fails until every hit is cleaned, and a hit nobody can clean keeps it failing until the owner lifts the ban.

**Answer:** A

### Does the owner lift a ban?
depends: ef83beae-6857-4200-b251-a0fcc3c72f9d, 1d7e59ea-99e3-4d4b-9928-5dabca62723d
id: ef7ec04d-9cdd-40a1-8246-42a4a0200828
terms: ban=ef83beae-6857-4200-b251-a0fcc3c72f9d, ledger=e18b82d8-5271-4385-bbab-2b89e5da278f, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d

Problem: a ban with no way back leaves a hit the owner intends with no legal move.
Standard: deny lists in secret scanners are edited under the same review as additions, and a removal is logged like an addition.

- A) Yes: unban, an owner command, reads words from standard input, removes their hashes from the list and writes an unbanned event to the ledger.
  Why: the mirror of ban, with the same input and the same kind of event.
  Costs: one more owner command.
- B) Yes, by editing the hash file by hand, with nothing in the ledger.
  Why: nothing new in the tool.
  Costs: a ban lifts with no record of who lifted it.
- C) No: a ban lasts for good.
  Why: nothing to guard.
  Costs: the owner is walled in.

**Answer:** A

### What does lift a ban?
depends: ef83beae-6857-4200-b251-a0fcc3c72f9d, 1d7e59ea-99e3-4d4b-9928-5dabca62723d
supersedes: ef7ec04d-9cdd-40a1-8246-42a4a0200828, 06b7e003-4d9f-427a-a798-c1af97865411=A, f422c5db-13d0-4ff7-9e43-b68ab44a7cb9=A
id: 947584e3-f15f-461a-b5d6-9bc6babf5936
terms: ban=ef83beae-6857-4200-b251-a0fcc3c72f9d, ledger=e18b82d8-5271-4385-bbab-2b89e5da278f, move=d904dc0d-231f-4e93-ac74-7babe888107d, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d, phrases=3e7c1c10-c5d3-4b54-ab7a-636aecffd614, record=68536615-d17e-4399-ad6c-2a2cf8622b2b

Problem: a ban with no way back leaves a hit the owner intends with no legal move.
Standard: deny lists in secret scanners are edited under the same review as additions, and a removal is logged like an addition.

- A) Unban, an owner command: reads phrases from standard input, removes their hashes, writes an unbanned event to the ledger.
  Why: the mirror of ban, with the same input and the same kind of event.
  Costs: one more owner command.
- B) The owner's edit of the ban list by hand, with nothing written to the ledger.
  Why: nothing new in the tool.
  Costs: a ban lifts with no record of who lifted it.
- C) Nothing: a ban lasts for good.
  Why: nothing to guard.
  Costs: the owner is walled in.

### Does check hold the ban list equal to the ledger?
depends: ef7ec04d-9cdd-40a1-8246-42a4a0200828
id: 06b7e003-4d9f-427a-a798-c1af97865411
terms: ban=ef83beae-6857-4200-b251-a0fcc3c72f9d, banned=ef83beae-6857-4200-b251-a0fcc3c72f9d, check=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, ledger=e18b82d8-5271-4385-bbab-2b89e5da278f, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d

Problem: after a merge the ban list can hold the hash of a word whose ban the owner lifted, and check passes.
Standard: a file derived from a log is compared with the log in both directions, and any difference fails.

- A) Yes: check fails unless the ban list holds exactly the hashes the ledger says are banned now, no more and no fewer.
  Why: a lifted ban cannot come back without a ledger row.
  Costs: a ban list merged wrongly stops every commit until it is put right.
- B) No: check looks only for a banned hash missing from the ban list and for a hash the ledger never banned.
  Why: check has one rule fewer.
  Costs: a lifted ban that returns in a merge is enforced again and nothing reports it.

**Answer:** A

### Does the tool rewrite the ban list from the ledger?
depends: 06b7e003-4d9f-427a-a798-c1af97865411
id: f422c5db-13d0-4ff7-9e43-b68ab44a7cb9
terms: agent=f90dbd5b-8fbe-4899-8588-f8762795c2e2, ban=ef83beae-6857-4200-b251-a0fcc3c72f9d, banned=ef83beae-6857-4200-b251-a0fcc3c72f9d, check=78f2f2d0-cbef-40ef-ae75-cc2ff3f953de, ledger=e18b82d8-5271-4385-bbab-2b89e5da278f, owner=1d7e59ea-99e3-4d4b-9928-5dabca62723d

Problem: a merge of two branches leaves the ban list in conflict or holding a hash whose ban the owner lifted, and putting it right is a hand edit of a file under adrdom/state.
Standard: a state file that a log fully determines is rebuilt from the log by the tool and never edited by hand.

- A) Yes: a command any agent runs writes the ban list as the hashes the ledger says are banned, sorted, and writes no ledger row.
  Why: a conflict in the ban list is cleared by one command, whichever way the merge ran.
  Costs: the ban list changes with no act of the owner at that moment; it follows the acts the ledger holds.
- B) Yes: an owner command writes the ban list as the hashes the ledger says are banned, sorted, and writes no ledger row.
  Why: what is enforced changes only when the owner runs a command.
  Costs: every merge that touches the ban list waits for the owner.
- C) No: whoever merges edits the ban list by hand, and check fails until it equals the ledger.
  Why: the tool has one command fewer.
  Costs: a file under adrdom/state is edited by hand at every such merge.

**Answer:** A
