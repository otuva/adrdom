import {
  Accordion,
  Anchor,
  Badge,
  Group,
  Paper,
  Radio,
  Stack,
  Text,
  ThemeIcon,
  Title,
} from '@mantine/core';
import { IconCheck } from '@tabler/icons-react';
import type { ReactNode } from 'react';
import { Link } from 'react-router';
import { ChangeBadge, Lines, Status, Words } from './lines';
import { addressOf, useRecords } from './records';
import type { Change, Choice, Piece, Question as Asked, Row } from './record';

const MEDIUM = 'var(--mantine-font-weight-medium)';

function Said({ label, pieces }: { label: string; pieces: Piece[] | null }) {
  return (
    pieces && (
      <Text size="sm">
        <Text span inherit fw={MEDIUM}>
          {label}:{' '}
        </Text>
        <Words pieces={pieces} />
      </Text>
    )
  );
}

function Option({ option, mark }: { option: Choice; mark: ReactNode }) {
  return (
    <Group wrap="nowrap" align="flex-start" gap="sm">
      {mark}
      <Stack gap={4}>
        <Text fw={MEDIUM}>
          {option.letter}) <Words pieces={option.sentence} />
        </Text>
        <Said label="Why" pieces={option.why} />
        <Said label="Costs" pieces={option.costs} />
      </Stack>
    </Group>
  );
}

/** What picks an option: the letter picked, and the act of picking one. */
export type Pick = { letter: string | null; onPick: (letter: string) => void };

function Options({ options, pick }: { options: Choice[]; pick?: Pick }) {
  if (pick) {
    return (
      <Radio.Group value={pick.letter} onChange={pick.onPick} aria-label="Options">
        <Stack gap="sm">
          {options.map((option) => (
            <Radio.Card key={option.letter} value={option.letter} p="md">
              <Option option={option} mark={<Radio.Indicator mt={2} />} />
            </Radio.Card>
          ))}
        </Stack>
      </Radio.Group>
    );
  }
  return (
    <Stack gap="sm">
      {options.map((option) => (
        <Paper key={option.letter} withBorder p="md">
          <Option
            option={option}
            mark={
              option.picked && (
                <ThemeIcon color="green" size="sm" radius="xl" mt={2} autoContrast aria-label="Picked">
                  <IconCheck size={14} />
                </ThemeIcon>
              )
            }
          />
        </Paper>
      ))}
    </Stack>
  );
}

function Block({ label, rows }: { label: string; rows: Row[] }) {
  return (
    rows.length > 0 && (
      <Stack gap="xs">
        <Title order={4}>{label}</Title>
        <Lines rows={rows} />
      </Stack>
    )
  );
}

function Fold({ label, count, children }: { label: string; count: number; children: ReactNode }) {
  return (
    count > 0 && (
      <Accordion.Item value={label}>
        <Accordion.Control>
          <Group gap="xs">
            {label}
            <Badge variant="default" size="sm">
              {count}
            </Badge>
          </Group>
        </Accordion.Control>
        <Accordion.Panel>{children}</Accordion.Panel>
      </Accordion.Item>
    )
  );
}

function Terms({ question }: { question: Asked }) {
  const { held } = useRecords();
  return (
    <Stack gap="xs">
      {question.terms.map(({ term: key, forms }) => {
        const thing = held.get(key);
        return (
          thing?.kind === 'term' && (
            <div key={key}>
              <Text size="sm">
                <Anchor component={Link} to={addressOf(thing)} inherit>
                  {thing.term.name}
                </Anchor>{' '}
                ({forms.join(', ')})
              </Text>
              <Text size="sm">{thing.term.definition}</Text>
            </div>
          )
        );
      })}
    </Stack>
  );
}

/** The decisions a question replaces: with its answer, while it is open. */
export function Supersedes({ question, open }: { question: Asked; open: boolean }) {
  return (
    <Block
      label={open ? 'Leaves force once it is answered' : 'Supersedes'}
      rows={question.supersedes}
    />
  );
}

/** What stands behind a question, folded. */
export function Behind({ question }: { question: Asked }) {
  return (
    <Accordion multiple variant="separated">
      <Fold label="Reader" count={question.reader.length}>
        <Lines rows={question.reader} />
      </Fold>
      <Fold label="Neighbours" count={question.neighbours.length}>
        <Lines rows={question.neighbours} />
      </Fold>
      <Fold label="Terms" count={question.terms.length}>
        <Terms question={question} />
      </Fold>
      <Fold label="Words of no term" count={question.no_term.length}>
        <Text size="sm">{question.no_term.join(', ')}</Text>
      </Fold>
      <Fold label="Tests" count={question.tests.length}>
        <Stack gap={4}>
          {question.tests.map((test) => (
            <Text key={test} size="sm">
              {test}
            </Text>
          ))}
        </Stack>
      </Fold>
    </Accordion>
  );
}

/** A question whole: the one place it is drawn, read, signed or answered. */
export function Question({
  question,
  change = 'none',
  pick,
}: {
  question: Asked;
  change?: Change;
  pick?: Pick;
}) {
  return (
    <Stack gap="lg">
      <Stack gap="xs">
        <Group gap="xs">
          <Status state={question.status} />
          {question.tier !== null && (
            <Badge variant="default" size="sm">
              tier {question.tier}
            </Badge>
          )}
          <ChangeBadge change={change} />
        </Group>
        <Title order={2} size="h3" c="var(--mantine-color-bright)">
          <Words pieces={question.heading} />
        </Title>
      </Stack>
      <Stack gap="xs">
        <Said label="Problem" pieces={question.problem} />
        <Said label="Standard" pieces={question.standard} />
        {question.rest.map((line, i) => (
          <Text key={i} size="sm">
            {line}
          </Text>
        ))}
      </Stack>
      <Stack gap="xs">
        <Options options={question.options} pick={pick} />
        {question.binds && <Text size="xs">{question.binds}</Text>}
      </Stack>
      <Block label="Stands on" rows={question.stands_on} />
      <Supersedes question={question} open={pick !== undefined || change !== 'none'} />
      <Block label="Stands on it" rows={question.stands_on_it} />
      <Block label="Replaced by" rows={question.replaced_by} />
      <Behind question={question} />
    </Stack>
  );
}
