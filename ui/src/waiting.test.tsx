import { act as settled, fireEvent, screen, waitFor, within } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import type { Page, Row } from './record';
import { ban, entry, event, finding, open, page, part, question, record, term, thing, topic, work } from './test/page';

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
    const builds = work('Does a slice keep its peel?', { kind: 'none' }, { mover: 'agent' });
    const { at } = open('/', page({ topics: [fruit] }, [builds, ...answers]));
    await heading('Does the kitchen cut an apple?');
    expect(at()).toBe('/waiting');
    const text = moves().textContent ?? '';
    const at_ = (words: string) => text.indexOf(words);
    expect(at_('You')).toBeLessThan(at_('Does the customer pick a slice?'));
    expect(at_('Does the customer pick a slice?')).toBeLessThan(at_('Agent'));
    expect(at_('Agent')).toBeLessThan(at_('Does a slice keep its peel?'));
  });

  it('says what a move does by its icon, and under it what it waits for', async () => {
    const waits = work('Does a slice keep its peel?', { kind: 'none' }, {
      mover: 'not_yet',
      does: 'wait',
      note: 'waits for "Does the kitchen cut an apple?"',
    });
    open('/', page({ topics: [fruit] }, [...answers, waits]));
    await heading('Does the kitchen cut an apple?');
    expect(within(moves()).getAllByRole('img', { name: 'Answer' })).toHaveLength(2);
    expect(within(moves()).getByRole('img', { name: 'Wait' })).toBeDefined();
    expect(within(moves()).getByText('waits for "Does the kitchen cut an apple?"')).toBeDefined();
  });

  it('counts what waits for the owner in one place', async () => {
    open('/', both);
    await heading('Does the kitchen cut an apple?');
    expect(screen.getByRole('tab', { name: /^Waiting ?2$/ })).toBeDefined();
    expect(moves().textContent).not.toMatch(/\d/);
  });

  it('opens on the record when nothing waits for the owner', async () => {
    const { at } = open('/', page({ topics: [fruit] }));
    await screen.findByRole('heading', { name: 'Fruit' });
    expect(at()).toBe('/topic/fruit');
  });

  it('goes from a small screen once a move is picked, the one shown as well', async () => {
    const { user } = open('/', both);
    await heading('Does the kitchen cut an apple?');
    const list = () => screen.getByLabelText('List');
    const shown = () => list().querySelector('[data-opened]') !== null;
    for (const name of ['Does the customer pick a slice?', 'Does the customer pick a slice?']) {
      await user.click(list());
      expect(shown()).toBe(true);
      await user.click(within(moves()).getByText(name));
      expect(shown()).toBe(false);
    }
  });

  it('links a move of another to its question', async () => {
    const builds = work('Does the customer pick a slice?', { kind: 'none' }, { mover: 'agent', question: 'q2' });
    const { user, at } = open('/waiting', page({ topics: [fruit] }, [builds]));
    await user.click(await screen.findByRole('link', { name: /Does the customer pick a slice/ }));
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
    const send = screen.getByRole<HTMLButtonElement>('button', { name: 'Answer' });
    expect(send.disabled).toBe(true);
    await user.keyboard('b');
    expect(send.textContent).toBe('Answer B');
    expect(send.disabled).toBe(false);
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
    const { user, hold } = open('/', both, () => ({
      done: { wrote: false, rows: [finding('not a valid version')] },
    }));
    await heading('Does the kitchen cut an apple?');
    // Whoever reads the end of a long question is brought up to where the
    // finding begins, and once: the question written again leaves them be.
    const scroll = vi.spyOn(Element.prototype, 'scrollIntoView');
    await user.keyboard('a{Enter}');
    expect(await screen.findByText('not a valid version')).toBeDefined();
    await heading('Does the kitchen cut an apple?');
    const again = question('q1', 'Does the kitchen cut an apple at noon?', { version: '5678' });
    hold(page({ topics: [topic('fruit', 'Fruit', [[again, 0], [pick, 1]])] }, answers));
    fireEvent.focus(window);
    await heading('Does the kitchen cut an apple at noon?');
    expect(screen.getByText('not a valid version')).toBeDefined();
    const brought = scroll.mock.contexts as HTMLElement[];
    expect(brought.map((at) => at.textContent)).toEqual(['Refused, nothing written']);
    scroll.mockRestore();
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

  it('shows each neighbour once: with its reason where the reader marked it, else folded', async () => {
    const near = (key: string, name: string, word: string, shown: boolean) => ({
      thing: thing(key, name),
      word,
      reason: `why ${word}`,
      on: null,
      shown,
    });
    const marked = question('q1', 'Does the kitchen cut an apple?', {
      near: [
        near('q2', 'Does the customer pick a slice?', 'inconsistent', true),
        near('q3', 'Does a slice keep its peel?', 'unrelated', false),
      ],
    });
    const { user } = open('/', page({ topics: [topic('fruit', 'Fruit', [[marked, 0]])] }, answers.slice(0, 1)));
    await heading('Does the kitchen cut an apple?');
    expect(screen.getByText('inconsistent').closest('[role="region"]')).toBeNull();
    expect(screen.getByText('why inconsistent')).toBeDefined();
    const fold = screen.getByRole('button', { name: /Neighbours/ });
    expect(fold.textContent).toBe('Neighbours1');
    await user.click(fold);
    const region = await screen.findByRole('region', { name: /Neighbours/ });
    expect(within(region).getByText('unrelated')).toBeDefined();
    expect(within(region).queryByText('inconsistent')).toBeNull();
  });

  it('carries its version on the question alone, and not where it is named', async () => {
    const asked = { name: 'asked', text: 'asked @5678' };
    const stood = question('q1', 'Does the kitchen cut an apple?', {
      stands_on_it: [entry(thing('q2', 'Does the customer pick a slice?', { status: asked }), 1)],
    });
    open('/', page({ topics: [topic('fruit', 'Fruit', [[stood, 0]])] }, answers.slice(0, 1)));
    await heading('Does the kitchen cut an apple?');
    expect(screen.getByText('asked @1234')).toBeDefined();
    expect(screen.queryByText('asked @5678')).toBeNull();
    expect(screen.getByText('asked')).toBeDefined();
  });
});

describe('an approval', () => {
  const fresh = question('What does cut an apple?', 'What does cut an apple?', {
    status: { name: 'not asked', text: 'not asked' },
    version: null,
    supersedes: [
      entry(thing('q1', 'Does the kitchen cut an apple?'), 1),
      entry(thing('q2', 'Does the customer pick a slice?', { set: '=A' }), 2),
    ],
  });
  const approve: Page = page({ topics: [topic('fruit', 'Fruit', [[cut, 0], [fresh, 0]])] }, [
    work('Fruit', {
      kind: 'approve',
      file: 'adrdom/decisions/fruit.md',
      status: { name: 'changed', text: 'changed' },
      parts: [
        part({ question: fresh.key, change: 'added' }),
        part({
          head: entry(thing('q1', 'Does the kitchen cut an apple?')),
          question: 'q1',
          change: 'changed',
          same: [record('Problem: the same')],
          rows: [
            { kind: 'change', text: '- depends: fruit', change: 'removed' },
            { kind: 'change', text: '+ depends: apple', change: 'added' },
          ],
        }),
      ],
      stays_current: [
        {
          thing: thing('q2', 'Does the customer pick a slice?', { set: '=A' }),
          off: ['Does the kitchen cut an apple?'],
          by: 'What does cut an apple?',
          line: record('stays current'),
        },
      ],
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

  it('marks once what is new, and says no status of it', async () => {
    open('/', approve);
    await heading('What does cut an apple?');
    expect(screen.getAllByText('added')).toHaveLength(1);
    expect(screen.queryByText('changed')).toBeNull();
    expect(screen.queryByText('not asked')).toBeNull();
  });

  it('marks no part of a file that is new itself', async () => {
    const { act } = approve.waiting.work[0];
    if (act.kind !== 'approve') throw new Error('an approval waits');
    const whole = { ...act, status: { name: 'new', text: 'new' }, parts: act.parts.slice(0, 1) };
    open('/', page({ topics: approve.topics }, [work('Fruit', whole)]));
    await heading('What does cut an apple?');
    expect(screen.getByText('new')).toBeDefined();
    expect(screen.queryByText('added')).toBeNull();
  });

  it('tells of a decision that stays current there alone, with its answers', async () => {
    open('/', approve);
    await heading('Stays current');
    expect(screen.getAllByText('Does the customer pick a slice?')).toHaveLength(1);
    expect(screen.getByText('=A')).toBeDefined();
    expect(
      screen.getByText('carried by "What does cut an apple?", off "Does the kitchen cut an apple?"'),
    ).toBeDefined();
  });

  it('folds the lines of a changed question that did not change', async () => {
    const { user } = open('/', approve);
    await screen.findByText('+ depends: apple');
    const fold = screen.getByRole('button', { name: /Not changed/ });
    expect(screen.getByText('Problem: the same').closest('[role="region"]')).not.toBeNull();
    await user.click(fold);
    expect(screen.getByText('Problem: the same')).toBeDefined();
  });

  it('of a file gone says so, with everything that goes with it', async () => {
    const gone = work('adrdom/decisions/fruit.md', {
      kind: 'approve',
      file: 'adrdom/decisions/fruit.md',
      status: { name: 'removed', text: 'removed' },
      parts: [
        part({
          head: entry(thing('q1', 'Does the kitchen cut an apple?')),
          change: 'removed',
        }),
      ],
      stays_current: [],
    });
    open('/', page({}, [gone]));
    await screen.findByText('Does the kitchen cut an apple?');
    expect(screen.getAllByText('removed')).toHaveLength(1);
    expect(screen.queryByText('Not changed')).toBeNull();
  });

  it('keeps the word of the reader under a question not changed', async () => {
    const plan = work('Fruit', {
      kind: 'approve',
      file: 'adrdom/decisions/fruit.md',
      status: { name: 'changed', text: 'changed' },
      parts: [
        part({
          head: entry(thing('q1', 'Does the kitchen cut an apple?')),
          question: 'q1',
          rows: [{ kind: 'word', text: '', word: 'inconsistent', thing: thing('q2', 'Does the customer pick a slice?') }],
        }),
      ],
      stays_current: [],
    });
    const { user } = open('/', page({ topics: [fruit] }, [plan]));
    await user.click(await screen.findByRole('button', { name: /Not changed/ }));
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
      part: part({ change: 'removed' }),
    });
    open('/', page({}, [gone]));
    await screen.findByRole('heading', { name: 'pear' });
    expect(screen.getByText('removed')).toBeDefined();
  });

  it('marks a question struck from the plan once', async () => {
    const head: Row = { kind: 'entry', text: '', depth: 0, thing: thing('q9', 'Does the peel go?'), change: 'removed' };
    const plan = work('Fruit', {
      kind: 'approve',
      file: 'adrdom/decisions/fruit.md',
      status: { name: 'changed', text: 'changed' },
      parts: [part({ head, change: 'removed' })],
      stays_current: [],
    });
    open('/', page({ topics: [fruit] }, [plan]));
    await screen.findByText('Does the peel go?');
    expect(screen.getAllByText('removed')).toHaveLength(1);
  });

  it('folds no line said of the file as a whole', async () => {
    const plan = work('Fruit', {
      kind: 'approve',
      file: 'adrdom/decisions/fruit.md',
      status: { name: 'changed', text: 'changed' },
      parts: [
        part({ head: entry(thing('q1', 'Does the kitchen cut an apple?')), question: 'q1' }),
        part({ rows: [record('in no commit')] }),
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

  it('is skipped by S as an answer is', async () => {
    const entryOf = (name: string) =>
      work(name, { kind: 'approve_entry', file: 'adrdom/terms.md', name, part: null });
    const { user, sent } = open('/', page({}, [entryOf('apple'), entryOf('slice')]));
    await screen.findByRole('heading', { name: 'apple' });
    await user.keyboard('s');
    await screen.findByRole('heading', { name: 'slice' });
    expect(sent).toEqual([]);
  });

  it('signs the file', async () => {
    const { user, sent } = open('/', approve, () => ({
      done: { wrote: true, rows: [event('approved: the file')] },
      then: page(),
    }));
    await user.click(await screen.findByRole('button', { name: 'Approve' }));
    expect(await screen.findByText('approved: the file')).toBeDefined();
    expect(screen.getByText('Nothing has a move')).toBeDefined();
    expect(screen.queryByText('Nothing waits for you')).toBeNull();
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
  expect((await button()).textContent).toBe('Check');
  expect(within(await button()).getByRole('img', { name: 'Check passes' })).toBeDefined();
  await user.click(await button());
  const panel = await screen.findByRole('dialog');
  expect(within(panel).getByText('Check passes')).toBeDefined();
  expect(within(panel).getByText('a file waits for its approval')).toBeDefined();

  hold(page({ check: { fails: 1, rows: [finding('a broken file'), note] } }));
  fireEvent.focus(window);
  await within(panel).findByText('a broken file');
  expect(within(panel).queryByText('Check passes')).toBeNull();
  await user.keyboard('{Escape}');
  await waitFor(async () => expect((await button()).textContent).toBe('Check1'));
});

describe('the bans panel', () => {
  const bansPanel = async (user: ReturnType<typeof open>['user']) => {
    await user.click((await screen.findAllByRole('button', { name: 'Bans' }))[0]);
    return within(await screen.findByRole('dialog'));
  };

  it('lifts the ban picked in the list, with nothing typed', async () => {
    const one = ban('1111aaaa2222bbbb', 'banned 2026-03-01: a phrase of 1 word');
    const two = ban('3333cccc4444dddd', 'banned 2026-03-02: a phrase of 2 words');
    const { user, sent } = open(
      '/waiting',
      page({ bans: { banned: [one, two], nothing: null } }),
      () => ({
        done: { wrote: true, rows: [event('unbanned: a phrase')] },
        then: page({ bans: { banned: [one], nothing: null } }),
      }),
    );
    const panel = await bansPanel(user);
    expect(panel.getByText('3333cccc4444')).toBeDefined();
    await user.click(panel.getAllByRole('button', { name: 'Unban' })[1]);
    expect(await panel.findByText('unbanned: a phrase')).toBeDefined();
    expect(sent.map((s) => [s.path, s.body])).toEqual([['/api/unban', { hash: two.key }]]);
    expect(panel.queryByText(/2026-03-02/)).toBeNull();
    expect(panel.getByText(/2026-03-01/)).toBeDefined();
  });

  it('bans the phrases typed, under the term picked', async () => {
    const one = ban('1111aaaa2222bbbb', 'banned 2026-03-01: a phrase of 2 words, term "apple"');
    const retired = { ...term('t2', 'pear', 'A fruit.'), takes_ban: false };
    const terms = {
      file: 'adrdom/terms.md',
      status: { name: 'approved', text: 'approved' },
      parts: [],
      entries: [term('t1', 'apple', 'The fruit.'), retired],
      concerns: [],
    };
    const { user, sent } = open('/waiting', page({ terms }), () => ({
      done: { wrote: true, rows: [event('banned: a phrase')] },
      then: page({ terms, bans: { banned: [one], nothing: null } }),
    }));
    const panel = await bansPanel(user);
    const field = panel.getByLabelText<HTMLTextAreaElement>('Phrases');
    await user.type(field, 'purple walrus');
    await user.click(panel.getByRole('combobox', { name: 'Related term (optional)' }));
    expect((await screen.findAllByRole('option')).map((o) => o.textContent)).toEqual(['apple']);
    await user.click(screen.getByRole('option', { name: 'apple' }));
    await user.click(panel.getByRole('button', { name: 'Ban' }));
    expect(await panel.findByText('banned: a phrase')).toBeDefined();
    expect(sent.map((s) => [s.path, s.body])).toEqual([
      ['/api/ban', { phrases: 'purple walrus', term: 'apple' }],
    ]);
    expect(panel.getByText(/2026-03-01/)).toBeDefined();
    await waitFor(() => expect(field.value).toBe(''));
  });

  it('says where a phrase in use stands and keeps it', async () => {
    const { user, sent } = open('/waiting', page(), () => ({
      done: { wrote: false, rows: [finding('docs/a.md:3: holds a phrase given')] },
    }));
    const panel = await bansPanel(user);
    const field = panel.getByLabelText<HTMLTextAreaElement>('Phrases');
    await user.type(field, 'walrus');
    await user.click(panel.getByRole('button', { name: 'Ban' }));
    expect(await panel.findByText('docs/a.md:3: holds a phrase given')).toBeDefined();
    expect(panel.getByText('Refused, nothing written')).toBeDefined();
    expect(field.value).toBe('walrus');
    expect(sent.map((s) => s.body)).toEqual([{ phrases: 'walrus' }]);
  });

  it('draws the first lines of a common word and counts the rest', async () => {
    const rows = Array.from({ length: 250 }, (_, i) => finding(`a.md:${i + 1}: in use`));
    const { user } = open('/waiting', page(), () => ({ done: { wrote: false, rows } }));
    const panel = await bansPanel(user);
    await user.type(panel.getByLabelText('Phrases'), 'the');
    await user.click(panel.getByRole('button', { name: 'Ban' }));
    expect(await panel.findByText('150 more lines')).toBeDefined();
    expect(panel.getAllByText(/in use$/)).toHaveLength(100);
  });

  it('calls a phrase banned before no refusal', async () => {
    const { user } = open('/waiting', page(), () => ({ done: { wrote: false, rows: [] } }));
    const panel = await bansPanel(user);
    await user.type(panel.getByLabelText('Phrases'), 'walrus');
    await user.click(panel.getByRole('button', { name: 'Ban' }));
    expect(await panel.findByText('Already banned')).toBeDefined();
    expect(panel.queryByText('Refused, nothing written')).toBeNull();
  });

  it('sends nothing while no phrase is typed', async () => {
    const { user } = open('/waiting', page());
    const panel = await bansPanel(user);
    expect(panel.getByText('Nothing is banned')).toBeDefined();
    const closed = () => panel.getByRole<HTMLButtonElement>('button', { name: 'Ban' }).disabled;
    expect(closed()).toBe(true);
    await user.type(panel.getByLabelText('Phrases'), '  {enter}');
    expect(closed()).toBe(true);
    await user.type(panel.getByLabelText('Phrases'), 'walrus');
    expect(closed()).toBe(false);
  });
});
