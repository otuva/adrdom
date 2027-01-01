import {
  Anchor,
  Box,
  EmptyState,
  Group,
  NavLink,
  ScrollArea,
  Splitter,
  Stack,
} from '@mantine/core';
import { useMediaQuery } from '@mantine/hooks';
import { useEffect, type ReactNode } from 'react';
import { Link, Navigate, useParams } from 'react-router';
import { PartLines } from './Approval';
import { Fold } from './fold';
import { Back, Status, StatusIcon } from './icons';
import { ChangeBadge, Lines } from './lines';
import { Concerns } from './moves';
import { Question } from './Question';
import { addressOf, topicAddress, useRecords } from './records';
import type { Row, State, Term, Terms, Topic } from './record';
import { BAR, Reading, Shell } from './Shell';
import { TopicTree } from './TopicTree';
import { Body, Heading, Label, Note } from './type';

function fileAddress(file: string) {
  return `/file/${encodeURIComponent(file)}`;
}

function List({ at }: { at: string }) {
  const { page } = useRecords();
  const link = (to: string, label: string, state?: State) => (
    <NavLink
      key={to}
      component={Link}
      to={to}
      label={<Body>{label}</Body>}
      active={to === at}
      rightSection={state && <StatusIcon state={state} />}
    />
  );
  return (
    <nav aria-label="Topics">
      {page.terms && link('/terms', 'Terms file', page.terms.status)}
      {page.topics.map((topic) => link(topicAddress(topic), topic.name, topic.status))}
      {page.others.map((other) => link(fileAddress(other.file), other.file))}
    </nav>
  );
}

/** Whether the screen has room for the list beside what it holds. */
function useWide() {
  return useMediaQuery('(min-width: 75em)', true, { getInitialValueInEffect: false });
}

/** The list beside what is read: the thing picked in it, or the file `whole`.
    Without the room for both, the thing picked alone, or the file over its
    list. */
function Panes({
  name,
  back,
  whole,
  list,
  picked,
}: {
  name: string;
  back: string;
  whole: ReactNode;
  list: ReactNode;
  picked: { key: string; whole: ReactNode } | null;
}) {
  const wide = useWide();
  const shown = picked?.key ?? back;
  // One column takes the place of another: it is read from its top.
  useEffect(() => {
    window.scrollTo(0, 0);
  }, [shown]);
  if (!wide) {
    return (
      <Reading>
        {picked ? (
          <>
            <Anchor component={Link} to={back}>
              <Group gap={6}>
                <Back />
                <Label>{name}</Label>
              </Group>
            </Anchor>
            {picked.whole}
          </>
        ) : (
          <>
            {whole}
            {list}
          </>
        )}
      </Reading>
    );
  }
  return (
    <Splitter
      h={`calc(100dvh - ${BAR}px)`}
      lineSize={1}
      // The line the frame draws beside its list.
      handleColor="light-dark(var(--mantine-color-gray-3), var(--mantine-color-dark-4))"
    >
      <Splitter.Pane defaultSize={40} min={25}>
        <ScrollArea h="100%" key={back}>
          <Box p="xs">{list}</Box>
        </ScrollArea>
      </Splitter.Pane>
      <Splitter.Pane defaultSize={60} min={25}>
        <ScrollArea h="100%" key={shown}>
          <Reading>{picked?.whole ?? whole}</Reading>
        </ScrollArea>
      </Splitter.Pane>
    </Splitter>
  );
}

function Head({ name, file, status }: { name: string; file: string; status: State }) {
  return (
    <Stack gap={4}>
      <Group gap="xs">
        <Heading level={1}>{name}</Heading>
        <Status state={status} />
      </Group>
      <Note>{file}</Note>
    </Stack>
  );
}

/** The summary, a sentence a line: the first line says what it is. */
function Summary({ rows }: { rows: Row[] }) {
  const wide = useWide();
  const [head, ...sentences] = rows;
  if (!head) {
    return null;
  }
  const summary = (
    <Stack gap="sm">
      {sentences.map((row, i) => (
        <Body key={i}>{row.text}</Body>
      ))}
      <Note>{head.text}</Note>
    </Stack>
  );
  // Over the questions it would keep them off a small screen.
  return wide ? summary : <Fold label="Topic summary">{summary}</Fold>;
}

function TopicWhole({ topic }: { topic: Topic }) {
  return (
    <>
      <Head name={topic.name} file={topic.file} status={topic.status} />
      <Concerns rows={topic.concerns} on={topic.name} />
      <Summary rows={topic.summary} />
    </>
  );
}

function TopicList({ topic, picked }: { topic: Topic; picked?: string }) {
  return (
    <Stack gap="lg">
      <TopicTree key={topic.key} topic={topic} picked={picked} />
      {topic.out_of_plan.length > 0 && (
        <Stack gap="xs" px="sm">
          <Label over={2}>Out of the plan</Label>
          <Lines rows={topic.out_of_plan} brief />
        </Stack>
      )}
    </Stack>
  );
}

/** How an entry differs from its approval, else what its line adds to it:
    that it is retired. */
function TermMark({ term }: { term: Term }) {
  const { change, rows } = term.part;
  return change !== 'none' ? (
    <ChangeBadge change={change} />
  ) : (
    rows.map((row) => <Note key={row.text}>{row.text}</Note>)
  );
}

function TermsWhole({ terms }: { terms: Terms }) {
  return (
    <>
      <Head name="Terms file" file={terms.file} status={terms.status} />
      <Concerns rows={terms.concerns} on={terms.file} />
      {terms.parts.map((part, i) => (
        <Stack key={i} gap={4}>
          {part.head && <Lines rows={[part.head]} />}
          <PartLines part={part} />
        </Stack>
      ))}
    </>
  );
}

function TermsList({ terms, picked }: { terms: Terms; picked?: string }) {
  return (
    <nav aria-label="Terms">
      {terms.entries.map((term) => (
        <NavLink
          key={term.key}
          component={Link}
          to={addressOf({ kind: 'term', term })}
          label={
            <>
              <Body>{term.name}</Body>
              <Note cut>{term.definition}</Note>
            </>
          }
          active={term.key === picked}
          rightSection={<TermMark term={term} />}
        />
      ))}
    </nav>
  );
}

function TermWhole({ term }: { term: Term }) {
  return (
    <Stack gap="lg">
      <Heading level={2}>{term.name}</Heading>
      <Body>{term.definition}</Body>
      {term.aliases.length > 0 && (
        <Stack gap={4}>
          <Label over={3}>Aliases</Label>
          <Body>{term.aliases.join(', ')}</Body>
        </Stack>
      )}
      <PartLines part={term.part} />
      {term.stands_on_it.length > 0 && (
        <Stack gap="xs">
          <Label over={3}>Stands on it</Label>
          <Lines rows={term.stands_on_it} brief />
        </Stack>
      )}
    </Stack>
  );
}

export function TopicScreen() {
  const { page, held } = useRecords();
  const params = useParams();
  const topic = page.topics.find((t) => t.key === params.topic);
  const at = params.question === undefined ? undefined : held.get(params.question);
  if (!topic) {
    return <Navigate to="/record" replace />;
  }
  const question = at?.kind === 'question' ? at.question : undefined;
  return (
    <Shell screen="record" list={<List at={topicAddress(topic)} />}>
      <Panes
        name={topic.name}
        back={topicAddress(topic)}
        whole={<TopicWhole key={topic.key} topic={topic} />}
        list={<TopicList topic={topic} picked={question?.key} />}
        picked={
          question
            ? {
                key: question.key,
                whole: (
                  <Stack gap="lg">
                    <Concerns rows={question.concerns} on={question.key} />
                    <Question question={question} brief />
                  </Stack>
                ),
              }
            : null
        }
      />
    </Shell>
  );
}

export function TermsScreen() {
  const { terms } = useRecords().page;
  const params = useParams();
  if (!terms) {
    return <Navigate to="/record" replace />;
  }
  const term = terms.entries.find((t) => t.key === params.term);
  return (
    <Shell screen="record" list={<List at="/terms" />}>
      <Panes
        name="Terms file"
        back="/terms"
        whole={<TermsWhole terms={terms} />}
        list={<TermsList terms={terms} picked={term?.key} />}
        picked={term ? { key: term.key, whole: <TermWhole term={term} /> } : null}
      />
    </Shell>
  );
}

export function FileScreen() {
  const { others } = useRecords().page;
  const params = useParams();
  const other = others.find((o) => o.file === params.file);
  return other ? (
    <Shell screen="record" list={<List at={fileAddress(other.file)} />}>
      <Reading>
        <Heading level={1}>{other.file}</Heading>
        <Lines rows={other.rows} />
      </Reading>
    </Shell>
  ) : (
    <Navigate to="/record" replace />
  );
}

/** The record opens on its first topic. */
export function RecordHome() {
  const { page } = useRecords();
  if (page.topics.length > 0) {
    return <Navigate to={topicAddress(page.topics[0])} replace />;
  }
  if (page.terms) {
    return <Navigate to="/terms" replace />;
  }
  return (
    <Shell screen="record" list={<List at="" />}>
      <EmptyState title={<Label>No topic in the record</Label>} p="xl" />
    </Shell>
  );
}
