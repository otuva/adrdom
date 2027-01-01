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
others: Array<Other>, 
/**
 * What `adr check` prints.
 */
check: Array<Row>, };

export type Waiting = { findings: Array<Row>, work: Array<Work>, 
/**
 * What `adr show` prints when nothing has a move.
 */
nothing: string, };

export type Work = { key: string, mover: Who, 
/**
 * The topic the move is filed under, its path when it has none.
 */
place: string, title: string, 
/**
 * The move as printed.
 */
text: string, act: Act, };

export type Who = "owner" | "agent" | "builder" | "not_yet";

export type Act = { "kind": "approve", file: string, parts: Array<Part>, 
/**
 * The open questions of the file that supersede, each with the
 * decisions that leave force with its answer.
 */
leaves_force: Array<Part>, 
/**
 * The decisions that stay current through a changed depends line,
 * apart from every other change.
 */
stays_current: Array<Row>, } | { "kind": "approve_entry", file: string, name: string, part: Part | null, } | { "kind": "answer", topic: string, question: string, } | { "kind": "none", };

export type Part = { head: Row | null, 
/**
 * The key of the question the part is, when the file holds it.
 */
question: string | null, change: Change, rows: Array<Row>, };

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
 * The findings and moves of the file.
 */
concerns: Array<Row>, questions: Array<Question>, };

export type Question = { 
/**
 * Its identifier, its heading while it has none: its address in the
 * topic.
 */
key: string, heading: Array<Piece>, status: State, tier: number | null, 
/**
 * The line on what binds, of an answered question.
 */
binds: string | null, problem: Array<Piece> | null, standard: Array<Piece> | null, options: Array<Choice>, 
/**
 * Every other line of its text, as the file holds it.
 */
rest: Array<string>, stands_on: Array<Row>, supersedes: Array<Row>, stands_on_it: Array<Row>, replaced_by: Array<Row>, reader: Array<Row>, neighbours: Array<string>, 
/**
 * The terms its words pair, each with the forms it uses.
 */
terms: Array<Used>, 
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

export type Piece = { text: string, term: string | null, };

export type Used = { term: string, forms: Array<string>, };

export type Terms = { file: string, status: State, 
/**
 * The change of the file as a whole, then the entries gone from it.
 */
parts: Array<Part>, entries: Array<Term>, concerns: Array<Row>, };

export type Term = { key: string, name: string, definition: string, aliases: Array<string>, 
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

export type Row = { "kind": "record", text: string, depth: number, } | { "kind": "change", text: string, change: Change, } | { "kind": "status", text: string, subject: string, status: State, change: Change, } | { "kind": "word", text: string, word: string, thing: Thing, } | { "kind": "entry", text: string, depth: number, thing: Thing, change: Change, } | { "kind": "finding", text: string, } | { "kind": "stop", text: string, } | { "kind": "move", text: string, mover: Who, } | { "kind": "event", text: string, };

export type Done = { wrote: boolean, rows: Array<Row>, };
