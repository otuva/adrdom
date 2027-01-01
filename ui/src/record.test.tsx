import { screen, waitFor, within } from '@testing-library/react';
import { expect, it } from 'vitest';
import { entry, open, page, question, term, thing, topic } from './test/page';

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
  const said = { kind: 'record' as const, text: 'retired: yes', depth: 1, pieces: [{ text: 'retired: yes', names: null }] };
  const retired = {
    ...term('t2', 'pome', 'A fruit with a core.'),
    part: { head: null, question: null, change: 'none' as const, rows: [said] },
  };
  open('/terms/t2', page({ ...record, terms: { ...record.terms!, entries: [apple, retired] } }));
  await heading('pome');
  expect(screen.getAllByText('retired: yes')).toHaveLength(2);
});

it('shows an entry gone from the terms file', async () => {
  const gone = {
    head: entry(thing('t3', 'pear')),
    question: null,
    change: 'removed' as const,
    rows: [{ kind: 'change' as const, text: '- ## pear', change: 'removed' as const }],
  };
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
