import { screen, waitFor, within } from '@testing-library/react';
import { expect, it, vi } from 'vitest';
import {
  entry,
  finding,
  open,
  page,
  part,
  question,
  record as said,
  term,
  thing,
  topic,
  work,
} from './test/page';

const apple = term('t1', 'apple', 'The fruit of the tree Malus domestica.');
const cut = question('q1', 'Does the kitchen cut an apple?', {
  heading: [
    { text: 'Does the kitchen cut an ', names: null },
    { text: 'apple', names: 't1' },
    { text: '?', names: null },
  ],
});
const pick = question('q2', 'Does the customer pick a slice?');
const bound = question('q3', 'What does bound the slices?');
const record = page({
  topics: [
    topic('fruit', 'Fruit', [
      [cut, 0],
      [pick, 1],
      [bound, 2],
    ]),
    topic('till', 'Till', [[question('q4', 'Does the till take coins?'), 0]]),
  ],
  terms: {
    file: 'adrdom/terms.md',
    status: { name: 'approved', text: 'approved' },
    parts: [],
    entries: [apple],
    concerns: [],
  },
});

const tree = () => screen.getByRole('tree', { name: 'Questions' });
const heading = (name: string) => screen.findByRole('heading', { name, level: 2 });

it('gives every question an address', async () => {
  const { user, at } = open('/topic/fruit', record);
  await screen.findByRole('tree');
  await user.click(within(tree()).getByRole('link', { name: 'Does the customer pick a slice?' }));
  await heading('Does the customer pick a slice?');
  expect(at()).toBe('/topic/fruit/q2');
});

it('opens the tree down to a question found by the search', async () => {
  const { user, at } = open('/topic/fruit/q1', record, undefined, [
    entry(thing('q3', 'What does bound the slices?')),
  ]);
  await screen.findByRole('tree');
  await user.click(within(tree()).getAllByRole('button', { name: 'Close' })[0]);
  expect(within(tree()).queryByText('What does bound the slices?')).toBeNull();

  await user.click(screen.getAllByRole('button', { name: /Search/ })[0]);
  await user.type(await screen.findByPlaceholderText(/Words/), 'slices');
  await user.click(await screen.findByRole('button', { name: /What does bound the slices/ }));
  await heading('What does bound the slices?');
  expect(at()).toBe('/topic/fruit/q3');
  await waitFor(() =>
    expect(within(tree()).getByText('What does bound the slices?')).toBeDefined(),
  );
});

it('marks a retired term, in the list and alone', async () => {
  const retired = {
    ...term('t2', 'pome', 'A fruit with a core.'),
    part: part({ rows: [said('retired: yes')] }),
  };
  open('/terms/t2', page({ ...record, terms: { ...record.terms!, entries: [apple, retired] } }));
  await heading('pome');
  expect(screen.getAllByText('retired: yes')).toHaveLength(2);
});

it('shows an entry gone from the terms file', async () => {
  const gone = part({
    head: entry(thing('t3', 'pear')),
    change: 'removed',
    rows: [{ kind: 'change', text: '- ## pear', change: 'removed' }],
  });
  open('/terms', page({ ...record, terms: { ...record.terms!, parts: [gone] } }));
  expect(await screen.findByText('pear')).toBeDefined();
  expect(screen.getByText('- ## pear')).toBeDefined();
});

it('defines a term where it stands', async () => {
  const { user } = open('/topic/fruit/q1', record);
  await user.hover(await screen.findByRole('link', { name: 'apple' }));
  expect(await screen.findByText('The fruit of the tree Malus domestica.')).toBeDefined();
});

it('goes to the record for an address it does not hold', async () => {
  const { at } = open('/topic/gone/q9', record);
  await screen.findByRole('tree');
  expect(at()).toBe('/topic/fruit');
});

it('says the status of what waits alone: an answered question has its option', async () => {
  const answered = question('q1', 'Does the kitchen cut an apple?', {
    status: { name: 'answered', text: 'answered A' },
    version: null,
    options: cut.options.map((o) => ({ ...o, picked: o.letter === 'A' })),
  });
  open('/topic/fruit/q1', page({ topics: [topic('fruit', 'Fruit', [[answered, 0]])] }));
  await heading('Does the kitchen cut an apple?');
  expect(screen.queryByText(/answered/)).toBeNull();
  expect(screen.getAllByLabelText('Picked')).toHaveLength(1);
});

const answer = 'Yes: a slice is eaten whole, and nothing of the apple comes back.';
const told = page({
  topics: [
    {
      ...topic('fruit', 'Fruit', [[question('q1', 'Does the kitchen cut an apple?'), 0]]),
      summary: [said('explains the decisions', true), said('The kitchen cuts.'), said('It cuts apples.')],
      tree: [entry(thing('q1', 'Does the kitchen cut an apple?', { says: answer }))],
    },
  ],
});
/** A screen with no room for the list beside what is read. */
function narrow() {
  const wide = window.matchMedia;
  vi.stubGlobal('matchMedia', (media: string) => ({ ...wide(media), matches: false }));
}
const tells = ['approved', 'explains the decisions', 'The kitchen cuts.', 'It cuts apples.'];

it('reads the topic beside its questions until one is picked', async () => {
  const { user } = open('/topic/fruit', told);
  await screen.findByRole('heading', { name: 'Fruit', level: 1 });
  for (const text of tells) {
    expect(screen.getByText(text)).toBeDefined();
  }
  await user.click(within(tree()).getByRole('link', { name: /^Does the kitchen cut an apple/ }));
  await heading('Does the kitchen cut an apple?');
  for (const text of tells) {
    expect(screen.queryByText(text)).toBeNull();
  }
  // The way back to it is the topic in the list.
  await user.click(screen.getByRole('link', { name: 'Fruit' }));
  expect(await screen.findByText('The kitchen cuts.')).toBeDefined();
});

it('opens a question by any part of its row', async () => {
  const { user, at } = open('/topic/fruit', told);
  await screen.findByRole('tree');
  await user.click(within(tree()).getByText(answer));
  await heading('Does the kitchen cut an apple?');
  expect(at()).toBe('/topic/fruit/q1');
  const row = within(tree()).getByRole('link', { name: /^Does the kitchen cut an apple/ });
  expect(row.getAttribute('aria-current')).toBe('page');
  expect(within(tree()).getByRole('treeitem', { selected: true }).contains(row)).toBe(true);
});

it('brings a question into view in the tree by its row, not by all that stands on it', async () => {
  const scroll = vi.spyOn(Element.prototype, 'scrollIntoView');
  open('/topic/fruit/q2', record);
  await heading('Does the customer pick a slice?');
  const rows = scroll.mock.contexts as HTMLElement[];
  expect(rows.map((row) => row.textContent)).toEqual(['Does the customer pick a slice?']);
  scroll.mockRestore();
});

it('says in a list what a question waits for, in place of an answer', async () => {
  const asked = entry(
    thing('q1', 'Does the kitchen cut an apple?', { status: { name: 'asked', text: 'asked @1234' } }),
  );
  open('/topic/fruit', page({ topics: [{ ...told.topics[0], tree: [asked] }] }));
  await screen.findByRole('tree');
  expect(within(tree()).getByText('asked')).toBeDefined();
});

it('marks a file and a term that wait, by the same word in the list and alone', async () => {
  const added = { ...term('t2', 'pome', 'A fruit with a core.'), part: part({ change: 'added' }) };
  const terms = { ...record.terms!, status: { name: 'changed', text: 'changed' }, entries: [apple, added] };
  const { user } = open('/terms', page({ ...record, terms }));
  await screen.findByRole('heading', { name: 'Terms file' });
  // The file in the list and in its own head; an approved one has no mark.
  expect(screen.getAllByText('changed')).toHaveLength(2);
  expect(within(screen.getByRole('navigation', { name: 'Topics' })).queryByText('approved')).toBeNull();
  expect(screen.getAllByText('added')).toHaveLength(1);
  await user.click(screen.getByRole('link', { name: /^pome/ }));
  await heading('pome');
  expect(screen.getAllByText('added')).toHaveLength(2);
});

it('folds the summary where the questions stand under it', async () => {
  narrow();
  const till = { ...told.topics[0], key: 'till', name: 'Till' };
  const { user } = open('/topic/fruit', page({ topics: [told.topics[0], till] }));
  const fold = await screen.findByRole('button', { name: 'Topic summary' });
  expect(fold.getAttribute('aria-expanded')).toBe('false');
  expect(tree()).toBeDefined();
  await user.click(fold);
  expect(fold.getAttribute('aria-expanded')).toBe('true');
  expect(screen.getByText('The kitchen cuts.')).toBeDefined();
  // Opened on one topic, it is not open on the next.
  await user.click(screen.getByRole('link', { name: 'Till' }));
  await screen.findByRole('heading', { name: 'Till', level: 1 });
  const next = screen.getByRole('button', { name: 'Topic summary' });
  expect(next.getAttribute('aria-expanded')).toBe('false');
});

it('opens a question at its top where it takes the place of the list', async () => {
  narrow();
  const { user } = open('/topic/fruit', told);
  const link = await screen.findByRole('link', { name: /^Does the kitchen cut an apple/ });
  const scroll = vi.spyOn(window, 'scrollTo');
  await user.click(link);
  await heading('Does the kitchen cut an apple?');
  expect(screen.queryByRole('tree')).toBeNull();
  expect(scroll).toHaveBeenCalledWith(0, 0);
  scroll.mockRestore();
});

it('cuts what a thing says to a line where the whole of it is a step away', async () => {
  const says = (key: string, name: string) => entry(thing(key, name, { says: `${name} says` }));
  const named = question('q1', 'Does the kitchen cut an apple?', {
    stands_on: [says('q2', 'above')],
    stands_on_it: [says('q3', 'under')],
    supersedes: [says('q4', 'before')],
    replaced_by: [says('q5', 'after')],
  });
  const fruit = { ...told.topics[0], questions: [named] };
  const names = ['above', 'under', 'before', 'after'];
  const isCut = (text: string) => screen.getByText(text).hasAttribute('data-line-clamp');
  const answers = work('cut?', { kind: 'answer' }, { question: 'q1' });
  const { user } = open('/topic/fruit/q1', page({ topics: [fruit] }, [answers]));
  await heading('Does the kitchen cut an apple?');
  expect(names.map((name) => isCut(`${name} says`))).toEqual([true, true, true, true]);
  expect(isCut(answer)).toBe(true);
  // What the owner acts on is read whole.
  await user.click(screen.getByRole('tab', { name: /Waiting/ }));
  await screen.findByRole('radiogroup');
  expect(names.map((name) => isCut(`${name} says`))).toEqual([false, false, false, false]);
});

it('says a move of the question by who makes it, and a finding whole', async () => {
  const builds = work('Does the kitchen cut an apple?', { kind: 'none' }, { mover: 'agent', question: 'q1' });
  const concerned = question('q1', 'Does the kitchen cut an apple?', {
    concerns: [finding('a fault in it'), builds.line],
  });
  open('/topic/fruit/q1', page({ topics: [topic('fruit', 'Fruit', [[concerned, 0]])] }, [builds]));
  await heading('Does the kitchen cut an apple?');
  expect(screen.getByText('a fault in it')).toBeDefined();
  expect(screen.getByRole('img', { name: 'Build' })).toBeDefined();
  expect(screen.getByText('Agent: build')).toBeDefined();
});

it('names what a move is on where that is not the thing on the screen', async () => {
  const file = 'adrdom/terms.md';
  const approve = (name: string) =>
    work(name, { kind: 'approve_entry', file, name, part: null }, { note: file, place: file });
  const commit = work('commit, after the owner approves adrdom/terms.md', { kind: 'none' }, {
    mover: 'not_yet',
    does: 'wait',
  });
  const moves = [approve('apple'), approve('slice'), commit];
  const terms = { ...record.terms!, entries: [], concerns: moves.map((w) => w.line) };
  const { user, at } = open('/terms', page({ terms }, moves));
  await screen.findByRole('heading', { name: 'Terms file' });
  expect(screen.getAllByText('You: approve')).toHaveLength(2);
  expect(screen.getByText(commit.title)).toBeDefined();
  const link = screen.getByRole('link', { name: 'slice' });
  // Marked where it stands: a touch screen has no hover to show it by.
  expect(link.getAttribute('style')).toContain('underline');
  await user.click(link);
  expect(at()).toBe('/waiting?work=slice');
});

it('keeps the lines of a changed term that did not change', async () => {
  const changed = {
    ...apple,
    part: part({
      change: 'changed',
      rows: [{ kind: 'change', text: '+ definition: A fruit.', change: 'added' }],
      same: [said('replaced: pome = apple')],
    }),
  };
  open('/terms/t1', page({ ...record, terms: { ...record.terms!, entries: [changed] } }));
  await heading('apple');
  expect(screen.getByText('+ definition: A fruit.')).toBeDefined();
  expect(screen.getByText('replaced: pome = apple')).toBeDefined();
});

it('says of a question whose neighbours are not read that none is on record', async () => {
  const unread = question('q1', 'Does the kitchen cut an apple?', { near_none: 'none on record yet' });
  open('/topic/fruit/q1', page({ topics: [topic('fruit', 'Fruit', [[unread, 0]])] }));
  await heading('Does the kitchen cut an apple?');
  expect(screen.getByText('none on record yet')).toBeDefined();
});
