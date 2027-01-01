import { Box, Center, Dialog, Loader } from '@mantine/core';
import { createContext, useContext, useMemo, type ReactNode } from 'react';
import { usePage } from './api';
import { Marked } from './icons';
import { Notice } from './notices';
import type { Page, Question, Term, Topic, Work } from './record';

/** A thing of the records that has an address on the page. */
export type Held =
  | { kind: 'question'; topic: Topic; question: Question }
  | { kind: 'term'; term: Term };

type Records = { page: Page; held: Map<string, Held> };

const Context = createContext<Records | null>(null);

export function useRecords(): Records {
  const records = useContext(Context);
  if (!records) {
    throw new Error('no records above');
  }
  return records;
}

export function workAddress(work: Work) {
  return `/waiting?work=${encodeURIComponent(work.key)}`;
}

export function topicAddress(topic: Topic) {
  return `/topic/${encodeURIComponent(topic.key)}`;
}

export function addressOf(held: Held) {
  return held.kind === 'term'
    ? `/terms/${encodeURIComponent(held.term.key)}`
    : `${topicAddress(held.topic)}/${encodeURIComponent(held.question.key)}`;
}

function index(page: Page): Map<string, Held> {
  const held = new Map<string, Held>();
  for (const term of page.terms?.entries ?? []) {
    held.set(term.key, { kind: 'term', term });
  }
  for (const topic of page.topics) {
    for (const question of topic.questions) {
      held.set(question.key, { kind: 'question', topic, question });
    }
  }
  return held;
}

/** The records for everything under it, read before anything is drawn. */
export function RecordsProvider({ children }: { children: ReactNode }) {
  const { data, error } = usePage();
  const records = useMemo(() => data && { page: data, held: index(data) }, [data]);
  const fault = error && (
    <Notice title={records ? 'The page is not up to date' : 'The record did not load'}>
      <Marked kind="fault">{error.message}</Marked>
    </Notice>
  );
  if (!records) {
    return fault ? (
      <Box p="md">{fault}</Box>
    ) : (
      <Center h="100dvh">
        <Loader />
      </Center>
    );
  }
  return (
    <Context.Provider value={records}>
      {children}
      <Dialog
        opened={error !== null}
        // Clear of the acts at the foot of the page.
        position={{ bottom: 80, right: 16 }}
        size="lg"
        maw="calc(100vw - var(--mantine-spacing-md) * 2)"
        p={0}
        withBorder={false}
      >
        {fault}
      </Dialog>
    </Context.Provider>
  );
}
