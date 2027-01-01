// Written from src/commands/serve/page.rs: ADR_WRITE_TYPES=1 cargo test the_page_types

export type Page = { 
/**
 * What an act carries beside the cookie.
 */
token: string, waiting: Waiting, topics: Array<Topic>, terms: Terms | null, 
/**
 * The blame files, and the topic files gone from disk whose removal
 * waits, each in its file form.
 */
others: Array<Other>, check: Check, bans: Bans, };

export type Bans = { banned: Array<Ban>, 
/**
 * The line it prints with no phrase banned.
 */
nothing: Row | null, };

export type Ban = { 
/**
 * The hash, by which the page lifts it.
 */
key: string, 
/**
 * The opening of the hash, which names it: the phrase is held nowhere.
 */
name: string, 
/**
 * The day, the number of words and the term.
 */
says: Array<Piece>, 
/**
 * The line as printed.
 */
line: Row, };

export type Check = { 
/**
 * How many of its lines fail it: none when it passes, whatever it notes.
 */
fails: number, rows: Array<Row>, };

export type Waiting = { 
/**
 * The findings check does not print: the others are in its rows.
 */
findings: Array<Row>, work: Array<Work>, 
/**
 * What `adr show` prints when nothing has a move.
 */
nothing: string, };

export type Work = { key: string, mover: Who, does: Does, 
/**
 * The topic the move is filed under, its path when it has none.
 */
place: string, 
/**
 * What the act is on; of a move on no one thing, the move itself.
 */
title: string, 
/**
 * What the move says beside what it does and what it is on: what it
 * waits for, each thing by its name alone.
 */
note: string | null, 
/**
 * The key of the question the move is for.
 */
question: string | null, 
/**
 * The move as printed.
 */
line: Row, act: Act, };

export type Who = "owner" | "agent" | "builder" | "not_yet";

export type Does = "approve" | "answer" | "build" | "plan" | "fix" | "wait";

export type Act = { "kind": "approve", file: string, 
/**
 * Of the file: a removed one is signed as gone.
 */
status: State, parts: Array<Part>, 
/**
 * The decisions that stay current through a changed depends line,
 * apart from every other change.
 */
stays_current: Array<Stay>, } | { "kind": "approve_entry", file: string, name: string, part: Part | null, } | { "kind": "answer", } | { "kind": "none", };

export type Part = { head: Row | null, 
/**
 * The key of the question the part is, when the file holds it.
 */
question: string | null, change: Change, rows: Array<Row>, 
/**
 * Of a part that changed, the lines that did not and that no line of
 * `rows` is read under.
 */
same: Array<Row>, };

export type Stay = { 
/**
 * The decision, with the answers it stays current under.
 */
thing: Thing, 
/**
 * The superseded questions it stands on no more, by name.
 */
off: Array<string>, 
/**
 * The question the answers are of, by name.
 */
by: string | null, 
/**
 * The line as printed.
 */
line: Row, };

export type Change = "added" | "removed" | "changed" | "none";

export type Topic = { 
/**
 * The name of its file without the extension: its address on the page.
 */
key: string, name: string, file: string, status: State, summary: Array<Row>, 
/**
 * Each question under the question it stands on.
 */
tree: Array<Row>, 
/**
 * The questions the tree leaves out: refused, superseded, withdrawn.
 */
out_of_plan: Array<Row>, 
/**
 * The findings and moves of the file, those of its questions left to
 * them.
 */
concerns: Array<Row>, questions: Array<Question>, };

export type Question = { 
/**
 * Its identifier, its heading while it has none: its address in the
 * topic.
 */
key: string, heading: Array<Piece>, status: State, 
/**
 * The line on what binds, of an answered question.
 */
binds: string | null, problem: Array<Piece> | null, standard: Array<Piece> | null, options: Array<Choice>, 
/**
 * Every other line of its text, as the file holds it.
 */
rest: Array<string>, stands_on: Array<Row>, supersedes: Array<Row>, stands_on_it: Array<Row>, replaced_by: Array<Row>, 
/**
 * The questions and terms near it, each once, those the reader's word is
 * printed of first.
 */
near: Array<Near>, 
/**
 * What `show --neighbours` prints of a question with none on record.
 */
near_none: string | null, 
/**
 * Its words that pair no term.
 */
no_term: Array<string>, 
/**
 * The findings and moves of the question.
 */
concerns: Array<Row>, 
/**
 * The version `adr answer` takes now; absent while it takes none.
 */
version: string | null, 
/**
 * The tests that name the decision.
 */
tests: Array<string>, };

export type Choice = { letter: string, sentence: Array<Piece>, why: Array<Piece> | null, costs: Array<Piece> | null, picked: boolean, };

export type Piece = { text: string, names: string | null, };

export type Near = { thing: Thing, 
/**
 * The reader's word on the pair, and its reason.
 */
word: string | null, reason: string | null, 
/**
 * The line of the question that names it.
 */
on: string | null, 
/**
 * Whether `adr show` prints the word under the question.
 */
shown: boolean, };

export type Terms = { file: string, status: State, 
/**
 * The change of the file as a whole, then the entries gone from it.
 */
parts: Array<Part>, entries: Array<Term>, concerns: Array<Row>, };

export type Term = { key: string, name: string, definition: string, aliases: Array<string>, 
/**
 * Whether `adr ban --term` takes it: it is approved and not retired.
 */
takes_ban: boolean, 
/**
 * The entry and the lines printed under it.
 */
part: Part, stands_on_it: Array<Row>, };

export type Other = { file: string, rows: Array<Row>, };

export type State = { 
/**
 * The name alone: one of a closed list.
 */
name: string, text: string, };

export type Thing = { 
/**
 * Its identifier, its name while it has none.
 */
key: string, name: string, file: string, is_term: boolean, status: State | null, 
/**
 * The option picked, or the definition.
 */
says: string | null, 
/**
 * The answer set the line names it with.
 */
set: string | null, };

export type Row = { "kind": "record", text: string, depth: number, pieces: Array<Piece>, note: boolean, } | { "kind": "change", text: string, change: Change, } | { "kind": "status", text: string, subject: string, status: State, change: Change, } | { "kind": "word", text: string, word: string, thing: Thing, } | { "kind": "entry", text: string, depth: number, thing: Thing, change: Change, } | { "kind": "finding", text: string, pieces: Array<Piece>, } | { "kind": "stop", text: string, pieces: Array<Piece>, } | { "kind": "move", text: string, pieces: Array<Piece>, mover: Who, } | { "kind": "event", text: string, pieces: Array<Piece>, };

export type Done = { wrote: boolean, rows: Array<Row>, };
