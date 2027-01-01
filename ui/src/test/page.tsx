import { render } from '@testing-library/react';
import { userEvent } from '@testing-library/user-event';
import { MemoryRouter, useLocation } from 'react-router';
import { vi } from 'vitest';
import { App } from '../App';
import { Providers } from '../Providers';
import type {
  Act,
  Ban,
  Does,
  Done,
  Page,
  Part,
  Piece,
  Question,
  Row,
  Term,
  Thing,
  Topic,
  Who,
  Work,
} from '../record';

const words = (text: string): Piece[] => [{ text, names: null }];

export function thing(key: string, name: string, more: Partial<Thing> = {}): Thing {
  return { key, name, file: 'f.md', is_term: false, status: null, says: null, set: null, ...more };
}

export function entry(of: Thing, depth = 0): Row {
  return { kind: 'entry', text: of.name, depth, thing: of, change: 'none' };
}

export function event(text: string): Row {
  return { kind: 'event', text, pieces: words(text) };
}

export function finding(text: string): Row {
  return { kind: 'finding', text, pieces: words(text) };
}

export function question(key: string, heading: string, more: Partial<Question> = {}): Question {
  const option = (letter: string, sentence: string) => ({
    letter,
    sentence: words(sentence),
    why: words(`why ${letter}`),
    costs: words(`costs ${letter}`),
    picked: false,
  });
  return {
    key,
    heading: words(heading),
    status: { name: 'asked', text: 'asked @1234' },
    binds: null,
    problem: words('a problem'),
    standard: words('a standard'),
    options: [option('A', 'Yes.'), option('B', 'No.')],
    rest: [],
    stands_on: [],
    supersedes: [],
    stands_on_it: [],
    replaced_by: [],
    near: [],
    near_none: null,
    no_term: [],
    concerns: [],
    version: '1234',
    tests: [],
    ...more,
  };
}

/** A topic whose tree holds its questions at the depths given. */
export function topic(key: string, name: string, held: [Question, number][]): Topic {
  return {
    key,
    name,
    file: `adrdom/decisions/${key}.md`,
    status: { name: 'approved', text: 'approved' },
    summary: [],
    tree: held.map(([q, depth]) =>
      entry(thing(q.key, q.heading.map((p) => p.text).join('')), depth),
    ),
    out_of_plan: [],
    concerns: [],
    questions: held.map(([q]) => q),
  };
}

export function record(text: string, note = false): Row {
  return { kind: 'record', text, depth: 0, pieces: words(text), note };
}

/** A ban by its hash, of which the first twelve letters name it. */
export function ban(key: string, says: string): Ban {
  const name = key.slice(0, 12);
  return { key, name, says: words(says), line: record(`${name} ${says}`) };
}

export function part(more: Partial<Part> = {}): Part {
  return { head: null, question: null, change: 'none', rows: [], same: [], ...more };
}

export function term(key: string, name: string, definition: string): Term {
  return {
    key,
    name,
    definition,
    aliases: [],
    takes_ban: true,
    part: part(),
    stands_on_it: [],
  };
}

export function work(
  title: string,
  act: Act,
  more: { mover?: Who; does?: Does; note?: string; question?: string; place?: string } = {},
): Work {
  const mover = more.mover ?? 'owner';
  return {
    key: title,
    mover,
    does: more.does ?? (act.kind === 'answer' ? 'answer' : act.kind === 'none' ? 'build' : 'approve'),
    place: more.place ?? 'Fruit',
    title,
    note: more.note ?? null,
    question: more.question ?? null,
    line: { kind: 'move', text: title, pieces: words(title), mover },
    act,
  };
}

export function page(more: Partial<Page> = {}, moves: Work[] = [], findings: Row[] = []): Page {
  return {
    token: 'token',
    waiting: { findings, work: moves, nothing: 'nothing has a move' },
    topics: [],
    terms: null,
    others: [],
    check: { fails: 0, rows: [] },
    bans: { banned: [], nothing: record('nothing is banned') },
    ...more,
  };
}

export type Sent = { path: string; token: string | null; body: unknown };
type Answer = { done: Done; then?: Page };

/** The page at `path` over a server that holds `first`, or what `hold` gives
    it after: each act is kept in `sent` and answered by `act`, which may leave
    another record. */
export function open(
  path: string,
  first: Page,
  act: (sent: Sent) => Answer | Promise<Answer> = () => {
    throw new Error('no act is expected');
  },
  show: Row[] = [],
) {
  let held = first;
  const sent: Sent[] = [];
  vi.stubGlobal('fetch', async (to: string, init?: RequestInit) => {
    if (init?.method === 'POST') {
      const one = {
        path: to,
        token: new Headers(init.headers).get('X-Adr-Token'),
        body: JSON.parse(String(init.body)),
      };
      sent.push(one);
      const { done, then } = await act(one);
      held = then ?? held;
      return Response.json(done);
    }
    return Response.json(to.startsWith('/api/show') ? show : held);
  });
  let at = '';
  function At() {
    const { pathname, search } = useLocation();
    at = pathname + search;
    return null;
  }
  render(
    <Providers test>
      <MemoryRouter initialEntries={[path]}>
        <App />
        <At />
      </MemoryRouter>
    </Providers>,
  );
  const hold = (next: Page) => {
    held = next;
  };
  return { user: userEvent.setup(), sent, at: () => at, hold };
}
