import { act as settled, fireEvent, screen, waitFor, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import type { Page, Row } from './record';
import { entry, event, finding, open, page, question, thing, topic, work } from './test/page';

const cut = question('q1', 'Does the kitchen cut an apple?');
const pick = question('q2', 'Does the customer pick a slice?');
const fruit = topic('fruit', 'Fruit', [
  [cut, 0],
  [pick, 1],
]);
const answers = [
  work('Does the kitchen cut an apple?', { kind: 'answer' }, { question: 'q1' }),
  work('Does the customer pick a slice?', { kind: 'answer' }, { question: 'q2' }),
];
const both = page({ topics: [fruit] }, answers);
const onlySecond = page({ topics: [fruit] }, answers.slice(1));

const heading = (name: string) => screen.findByRole('heading', { name, level: 2 });
const moves = () => screen.getByRole('navigation', { name: 'Moves' });

/** Answers the first question, and leaves the second waiting. */
const answered = () => ({
  done: { wrote: true, rows: [event('answered: the first')] },
  then: onlySecond,
});

describe('the list', () => {
  it('opens on what waits for the owner, over the moves of the others', async () => {
    const agent = work('agent builds "Does a slice keep its peel?"', { kind: 'none' }, { mover: 'agent' });
    const { at } = open('/', page({ topics: [fruit] }, [agent, ...answers]));
    await heading('Does the kitchen cut an apple?');
    expect(at()).toBe('/waiting');
    const list = moves();
    expect(within(list).getByText('Waiting for you: 2')).toBeDefined();
    const text = list.textContent ?? '';
    expect(text.indexOf('Does the customer pick a slice?')).toBeLessThan(text.indexOf('agent builds'));
  });

  it('opens on the record when nothing waits for the owner', async () => {
    const { at } = open('/', page({ topics: [fruit] }));
    await screen.findByRole('heading', { name: 'Fruit' });
    expect(at()).toBe('/topic/fruit');
  });

  it('links a move of another to its question', async () => {
    const builds = work('agent builds it', { kind: 'none' }, { mover: 'agent', question: 'q2' });
    const { user, at } = open('/waiting', page({ topics: [fruit] }, [builds]));
    await user.click(await screen.findByRole('link', { name: 'agent builds it' }));
    expect(at()).toBe('/topic/fruit/q2');
  });
});

describe('an answer', () => {
  it('is picked by its letter, sent by Enter, and the next question opens', async () => {
    const { user, sent } = open('/', both, answered);
    await heading('Does the kitchen cut an apple?');
    await user.keyboard('b');
    expect(screen.getByRole('radio', { name: /No\./ }).getAttribute('aria-checked')).toBe('true');
    await user.keyboard('{Enter}');
    await heading('Does the customer pick a slice?');
    expect(sent).toEqual([
      { path: '/api/answer', token: 'token', body: { id: 'q1', version: '1234', answer: 'B' } },
    ]);
    expect(screen.getByText('answered: the first')).toBeDefined();
  });

  it('is never sent by Enter before an option is picked', async () => {
    const { user, sent } = open('/', both);
    await heading('Does the kitchen cut an apple?');
    for (const radio of screen.getAllByRole('radio')) {
      expect(radio.getAttribute('aria-checked')).toBe('false');
    }
    await user.keyboard('{Enter}');
    expect(sent).toEqual([]);
  });

  it('is not the picked letter when Enter falls on another option', async () => {
    const { user, sent } = open('/', both);
    await heading('Does the kitchen cut an apple?');
    await user.keyboard('a');
    screen.getByRole('radio', { name: /No\./ }).focus();
    await user.keyboard('{Enter}');
    expect(sent).toEqual([]);
    expect(screen.getByRole('radio', { name: /No\./ }).getAttribute('aria-checked')).toBe('true');
  });

  it('starts with no option picked on the next question', async () => {
    const { user } = open('/', both, answered);
    await heading('Does the kitchen cut an apple?');
    await user.keyboard('a{Enter}');
    await heading('Does the customer pick a slice?');
    for (const radio of screen.getAllByRole('radio')) {
      expect(radio.getAttribute('aria-checked')).toBe('false');
    }
  });

  it('may be a refusal', async () => {
    const { user, sent } = open('/', both, answered);
    await user.click(await screen.findByRole('button', { name: 'Refuse' }));
    await heading('Does the customer pick a slice?');
    expect(sent[0].body).toEqual({ id: 'q1', version: '1234', answer: 'refuse' });
  });

  it('that is refused shows the finding over the same question', async () => {
    const { user } = open('/', both, () => ({
      done: { wrote: false, rows: [finding('not a valid version')] },
    }));
    await heading('Does the kitchen cut an apple?');
    await user.keyboard('a{Enter}');
    expect(await screen.findByText('not a valid version')).toBeDefined();
    await heading('Does the kitchen cut an apple?');
  });

  it('is skipped by S, round to the first again', async () => {
    const { user, sent } = open('/', both);
    await heading('Does the kitchen cut an apple?');
    await user.keyboard('s');
    await heading('Does the customer pick a slice?');
    await user.keyboard('s');
    await heading('Does the kitchen cut an apple?');
    expect(sent).toEqual([]);
  });

  it('takes no key while the check panel is over it', async () => {
    const { user } = open('/', both);
    await heading('Does the kitchen cut an apple?');
    await user.click(screen.getAllByRole('button', { name: /Check/ })[0]);
    await screen.findByRole('dialog');
    await user.keyboard('s');
    expect(screen.getByText('Does the kitchen cut an apple?', { selector: 'h2 *' })).toBeDefined();
  });

  it('leaves the owner on the move picked while it is written', async () => {
    let write = () => {};
    const written = new Promise<void>((done) => {
      write = done;
    });
    const third = work('Does a slice keep its peel?', { kind: 'answer' }, { question: 'q3' });
    const topics = [
      topic('fruit', 'Fruit', [
        [cut, 0],
        [pick, 1],
        [question('q3', 'Does a slice keep its peel?'), 1],
      ]),
    ];
    const { user } = open('/', page({ topics }, [...answers, third]), async () => {
      await written;
      return {
        done: { wrote: true, rows: [event('answered: the first')] },
        then: page({ topics }, [answers[1], third]),
      };
    });
    await heading('Does the kitchen cut an apple?');
    await user.keyboard('a{Enter}');
    await user.click(within(moves()).getByText('Does a slice keep its peel?'));
    await heading('Does a slice keep its peel?');
    await settled(async () => write());
    await screen.findByText('answered: the first');
    await heading('Does a slice keep its peel?');
  });

  it('shows the word of the reader on each thing it marked', async () => {
    const marked = question('q1', 'Does the kitchen cut an apple?', {
      reader: [
        { kind: 'word', text: '', word: 'inconsistent', thing: thing('q2', 'Does the customer pick a slice?') },
      ],
    });
    const { user } = open('/', page({ topics: [topic('fruit', 'Fruit', [[marked, 0]])] }, answers.slice(0, 1)));
    await user.click(await screen.findByRole('button', { name: /Reader/ }));
    expect(await screen.findByText('inconsistent')).toBeDefined();
  });
});

describe('an approval', () => {
  const fresh = question('What does cut an apple?', 'What does cut an apple?', {
    status: { name: 'not asked', text: 'not asked' },
    version: null,
    supersedes: [entry(thing('q1', 'Does the kitchen cut an apple?'), 1)],
  });
  const approve: Page = page({ topics: [topic('fruit', 'Fruit', [[cut, 0], [fresh, 0]])] }, [
    work('Fruit', {
      kind: 'approve',
      file: 'adrdom/decisions/fruit.md',
      status: { name: 'changed', text: 'changed' },
      parts: [
        { head: null, question: fresh.key, change: 'added', rows: [] },
        {
          head: entry(thing('q1', 'Does the kitchen cut an apple?')),
          question: 'q1',
          change: 'changed',
          rows: [
            { kind: 'change', text: '- depends: fruit', change: 'removed' },
            { kind: 'change', text: '+ depends: apple', change: 'added' },
          ],
        },
      ],
      stays_current: [event('stays current, off it')],
    }),
  ]);

  it('shows a new question whole, a changed one by its lines, and what stays current apart', async () => {
    open('/', approve);
    await heading('What does cut an apple?');
    expect(screen.getByText('Supersedes')).toBeDefined();
    expect(screen.getByText('- depends: fruit')).toBeDefined();
    expect(screen.getByText('+ depends: apple')).toBeDefined();
    await heading('Stays current');
  });

  it('of a file gone says so, with everything that goes with it', async () => {
    const gone = work('adrdom/decisions/fruit.md', {
      kind: 'approve',
      file: 'adrdom/decisions/fruit.md',
      status: { name: 'removed', text: 'removed' },
      parts: [
        {
          head: entry(thing('q1', 'Does the kitchen cut an apple?')),
          question: null,
          change: 'removed',
          rows: [],
        },
      ],
      stays_current: [],
    });
    open('/', page({}, [gone]));
    await screen.findByText('Does the kitchen cut an apple?');
    expect(screen.getByText('removed')).toBeDefined();
    expect(screen.getByText('Removed')).toBeDefined();
    expect(screen.queryByText('Not changed')).toBeNull();
  });

  it('keeps the word of the reader under a question not changed', async () => {
    const plan = work('Fruit', {
      kind: 'approve',
      file: 'adrdom/decisions/fruit.md',
      status: { name: 'changed', text: 'changed' },
      parts: [
        {
          head: entry(thing('q1', 'Does the kitchen cut an apple?')),
          question: 'q1',
          change: 'none',
          rows: [{ kind: 'word', text: '', word: 'inconsistent', thing: thing('q2', 'Does the customer pick a slice?') }],
        },
      ],
      stays_current: [],
    });
    const { user } = open('/', page({ topics: [fruit] }, [plan]));
    await user.click(await screen.findByRole('button', { name: 'Not changed' }));
    expect(await screen.findByText('inconsistent')).toBeDefined();
  });

  it('stays on the screen when another comes to wait before it', async () => {
    const { hold } = open('/', approve);
    await heading('What does cut an apple?');
    const before = work('pear', { kind: 'approve_entry', file: 'adrdom/terms.md', name: 'pear', part: null });
    hold({ ...approve, waiting: { ...approve.waiting, work: [before, ...approve.waiting.work] } });
    fireEvent.focus(window);
    await within(moves()).findByText('pear');
    await heading('What does cut an apple?');
  });

  it('leaves the screen to no finished move that comes to wait again', async () => {
    const term = (name: string) =>
      work(name, { kind: 'approve_entry', file: 'adrdom/terms.md', name, part: null });
    const { user, hold } = open('/', page({}, [term('apple')]), () => ({
      done: { wrote: true, rows: [event('approved: term apple')] },
      then: page({}, [term('pear')]),
    }));
    const title = (name: string) => screen.findByRole('heading', { name, level: 1 });
    await title('apple');
    await user.click(screen.getByRole('button', { name: 'Approve' }));
    await title('pear');
    hold(page({}, [term('apple'), term('pear')]));
    fireEvent.focus(window);
    const again = await within(moves()).findByText('apple');
    await title('pear');
    await user.click(again);
    await title('apple');
  });

  it('of a term gone says so', async () => {
    const gone = work('pear', {
      kind: 'approve_entry',
      file: 'adrdom/terms.md',
      name: 'pear',
      part: { head: null, question: null, change: 'removed', rows: [] },
    });
    open('/', page({}, [gone]));
    await screen.findByRole('heading', { name: 'pear' });
    expect(screen.getByText('Removed')).toBeDefined();
  });

  it('marks a question struck from the plan once', async () => {
    const head: Row = { kind: 'entry', text: '', depth: 0, thing: thing('q9', 'Does the peel go?'), change: 'removed' };
    const plan = work('Fruit', {
      kind: 'approve',
      file: 'adrdom/decisions/fruit.md',
      status: { name: 'changed', text: 'changed' },
      parts: [{ head, question: null, change: 'removed', rows: [] }],
      stays_current: [],
    });
    open('/', page({ topics: [fruit] }, [plan]));
    await screen.findByText('Does the peel go?');
    expect(screen.getAllByText('Removed')).toHaveLength(1);
  });

  it('folds no line said of the file as a whole', async () => {
    const said: Row = { kind: 'record', text: 'x', depth: 0, pieces: [{ text: 'in no commit', names: null }] };
    const plan = work('Fruit', {
      kind: 'approve',
      file: 'adrdom/decisions/fruit.md',
      status: { name: 'changed', text: 'changed' },
      parts: [
        { head: entry(thing('q1', 'Does the kitchen cut an apple?')), question: 'q1', change: 'none', rows: [] },
        { head: null, question: null, change: 'none', rows: [said] },
      ],
      stays_current: [],
    });
    open('/', page({ topics: [fruit] }, [plan]));
    const line = await screen.findByText('in no commit');
    expect(line.closest('[role="region"]')).toBeNull();
    expect(screen.getByText('Not changed')).toBeDefined();
  });

  it('shows the text the file holds when the owner comes back to the page', async () => {
    const { hold } = open('/', approve);
    await heading('What does cut an apple?');
    const other = question('What does wash an apple?', 'What does wash an apple?', { version: null });
    const { act } = approve.waiting.work[0];
    if (act.kind !== 'approve') throw new Error('an approval waits');
    hold(
      page({ topics: [topic('fruit', 'Fruit', [[cut, 0], [other, 0]])] }, [
        work('Fruit', { ...act, parts: [{ ...act.parts[0], question: other.key }] }),
      ]),
    );
    fireEvent.focus(window);
    await heading('What does wash an apple?');
  });

  it('signs the file', async () => {
    const { user, sent } = open('/', approve, () => ({
      done: { wrote: true, rows: [event('approved: the file')] },
      then: page(),
    }));
    await user.click(await screen.findByRole('button', { name: 'Approve' }));
    expect(await screen.findByText('approved: the file')).toBeDefined();
    expect(screen.getByText('Nothing waits for you')).toBeDefined();
    expect(sent[0].body).toEqual({ file: 'adrdom/decisions/fruit.md' });
  });

  it('signs one term and opens the next', async () => {
    const entryOf = (name: string) =>
      work(name, { kind: 'approve_entry', file: 'adrdom/terms.md', name, part: null });
    const { user, sent } = open('/', page({}, [entryOf('apple'), entryOf('slice')]), () => ({
      done: { wrote: true, rows: [event('approved: term apple')] },
      then: page({}, [entryOf('slice')]),
    }));
    await screen.findByRole('heading', { name: 'apple' });
    await user.click(screen.getByRole('button', { name: 'Approve' }));
    await screen.findByRole('heading', { name: 'slice' });
    expect(sent.map((s) => s.body)).toEqual([{ file: 'adrdom/terms.md', entry: 'apple' }]);
  });
});

it('passes the check when its lines are notes, and counts what fails it alone', async () => {
  const note = finding('a file waits for its approval');
  const { user, hold } = open('/waiting', page({ check: { fails: 0, rows: [note] } }));
  const button = async () => (await screen.findAllByRole('button', { name: /^Check/ })).at(-1)!;
  expect((await button()).textContent).toBe('Checkok');
  await user.click(await button());
  const panel = await screen.findByRole('dialog');
  expect(within(panel).getByText('Check passes.')).toBeDefined();
  expect(within(panel).getByText('a file waits for its approval')).toBeDefined();

  hold(page({ check: { fails: 1, rows: [finding('a broken file'), note] } }));
  fireEvent.focus(window);
  await within(panel).findByText('a broken file');
  expect(within(panel).queryByText('Check passes.')).toBeNull();
  await user.keyboard('{Escape}');
  await waitFor(async () => expect((await button()).textContent).toBe('Check1'));
});

it('unbans the phrases typed in the check panel', async () => {
  const { user, sent } = open('/waiting', page(), () => ({
    done: { wrote: true, rows: [event('unbanned: 1 phrase')] },
  }));
  await user.click((await screen.findAllByRole('button', { name: /Check/ }))[0]);
  await user.type(await screen.findByLabelText('Unban'), 'purple walrus');
  await user.click(screen.getByRole('button', { name: 'Unban' }));
  expect(await screen.findByText('unbanned: 1 phrase')).toBeDefined();
  await waitFor(() => expect(sent[0].body).toEqual({ phrases: 'purple walrus' }));
});
