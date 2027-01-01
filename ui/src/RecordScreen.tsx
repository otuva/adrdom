import {
  Anchor,
  Badge,
  Box,
  EmptyState,
  Group,
  NavLink,
  Paper,
  ScrollArea,
  Splitter,
  Stack,
  Text,
  Title,
} from '@mantine/core';
import { useMediaQuery } from '@mantine/hooks';
import { IconArrowLeft } from '@tabler/icons-react';
import type { ReactNode } from 'react';
import { Link, Navigate, useParams } from 'react-router';
import { ChangeBadge, Lines, Status } from './lines';
import { Question } from './Question';
import { addressOf, topicAddress, useRecords } from './records';
import type { Row, State, Term, Terms, Topic } from './record';
import { BAR, Shell } from './Shell';
import { TopicTree } from './TopicTree';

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
      label={label}
      active={to === at}
      rightSection={state && state.name !== 'approved' && <Status state={state} />}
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

/** The list beside what it holds: two panes, or one over the other where the
    screen has no room for both. */
function Panes({
  name,
  none,
  back,
  list,
  picked,
}: {
  name: string;
  none: string;
  back: string;
  list: ReactNode;
  picked: { key: string; whole: ReactNode } | null;
}) {
  const wide = useMediaQuery('(min-width: 75em)', true, { getInitialValueInEffect: false });
  if (!wide) {
    return (
      <Box p="md">
        {picked ? (
          <Stack gap="md">
            <Anchor component={Link} to={back} size="sm">
              <Group gap={6}>
                <IconArrowLeft size={16} />
                {name}
              </Group>
            </Anchor>
            {picked.whole}
          </Stack>
        ) : (
          list
        )}
      </Box>
    );
  }
  return (
    <Splitter h={`calc(100dvh - ${BAR}px)`} lineSize={1} handleColor="var(--mantine-color-border)">
      <Splitter.Pane defaultSize={45} min={25}>
        <ScrollArea h="100%" key={back}>
          <Box p="lg">{list}</Box>
        </ScrollArea>
      </Splitter.Pane>
      <Splitter.Pane defaultSize={55} min={25}>
        <ScrollArea h="100%" key={picked?.key}>
          <Box p="lg">{picked?.whole ?? <EmptyState title={none} />}</Box>
        </ScrollArea>
      </Splitter.Pane>
    </Splitter>
  );
}

function Head({ name, file, status }: { name: string; file: string; status: State }) {
  return (
    <Stack gap={4}>
      <Group gap="xs">
        <Title order={1} size="h2" c="var(--mantine-color-bright)">
          {name}
        </Title>
        <Status state={status} />
      </Group>
      <Text size="xs">{file}</Text>
    </Stack>
  );
}

function Concerns({ rows }: { rows: Row[] }) {
  return (
    rows.length > 0 && (
      <Paper withBorder p="md">
        <Lines rows={rows} />
      </Paper>
    )
  );
}

/** The summary as the prose it is: its first line says what it is. */
function Summary({ rows }: { rows: Row[] }) {
  const [head, ...sentences] = rows;
  return (
    head && (
      <Stack gap={4}>
        <Text>{sentences.map((row) => row.text).join(' ')}</Text>
        <Text size="xs">{head.text}</Text>
      </Stack>
    )
  );
}

function TopicWhole({ topic, picked }: { topic: Topic; picked?: string }) {
  return (
    <Stack gap="lg">
      <Head name={topic.name} file={topic.file} status={topic.status} />
      <Concerns rows={topic.concerns} />
      <Summary rows={topic.summary} />
      <TopicTree key={topic.key} topic={topic} picked={picked} />
      {topic.out_of_plan.length > 0 && (
        <Stack gap="xs">
          <Title order={2} size="h4">
            Out of the plan
          </Title>
          <Lines rows={topic.out_of_plan} />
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
    rows.map((row) => (
      <Badge key={row.text} variant="default" size="sm">
        {row.text}
      </Badge>
    ))
  );
}

function TermsWhole({ terms, picked }: { terms: Terms; picked?: string }) {
  return (
    <Stack gap="lg">
      <Head name="Terms file" file={terms.file} status={terms.status} />
      <Concerns rows={terms.concerns} />
      <div>
        {terms.entries.map((term) => (
          <NavLink
            key={term.key}
            component={Link}
            to={addressOf({ kind: 'term', term })}
            label={term.name}
            description={term.definition}
            active={term.key === picked}
            rightSection={<TermMark term={term} />}
          />
        ))}
      </div>
      {terms.parts.map((part, i) => (
        <Lines key={i} rows={part.head ? [part.head, ...part.rows] : part.rows} gap={4} />
      ))}
    </Stack>
  );
}

function TermWhole({ term }: { term: Term }) {
  return (
    <Stack gap="lg">
      <Title order={2} size="h3" c="var(--mantine-color-bright)">
        {term.name}
      </Title>
      <Text>{term.definition}</Text>
      {term.aliases.length > 0 && <Text size="sm">Aliases: {term.aliases.join(', ')}</Text>}
      {term.part.rows.length > 0 && <Lines rows={term.part.rows} gap={4} />}
      {term.stands_on_it.length > 0 && (
        <Stack gap="xs">
          <Title order={3} size="h4">
            Stands on it
          </Title>
          <Lines rows={term.stands_on_it} />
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
        none="No question picked"
        back={topicAddress(topic)}
        list={<TopicWhole topic={topic} picked={question?.key} />}
        picked={
          question
            ? {
                key: question.key,
                whole: (
                  <Stack gap="lg">
                    <Concerns rows={question.concerns} />
                    <Question question={question} />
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
        none="No term picked"
        back="/terms"
        list={<TermsWhole terms={terms} picked={term?.key} />}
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
      <Stack gap="lg" p="lg">
        <Title order={1} size="h2" c="var(--mantine-color-bright)">
          {other.file}
        </Title>
        <Lines rows={other.rows} />
      </Stack>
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
      <EmptyState title="No topic in the record" p="xl" />
    </Shell>
  );
}
