import { Alert, Center, Dialog, Loader } from '@mantine/core';
import { createContext, useContext, useMemo, type ReactNode } from 'react';
import { usePage } from './api';
import type { Page, Question, Term, Topic, Work } from './record';
import { Body } from './type';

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
  if (!records) {
    return error ? (
      <Alert variant="default" color="red" title="The record did not load" m="md">
        {error.message}
      </Alert>
    ) : (
      <Center h="100dvh">
        <Loader />
      </Center>
    );
  }
  return (
    <Context.Provider value={records}>
      {children}
      <Dialog opened={error !== null}>
        <Body>The page is not up to date: {error?.message}</Body>
      </Dialog>
    </Context.Provider>
  );
}
