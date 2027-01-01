import { Accordion, Anchor, Badge, Box, Group, Paper, Radio, Stack } from '@mantine/core';
import type { ReactNode } from 'react';
import { Link } from 'react-router';
import { Mark, Status } from './icons';
import { ChangeBadge, Lines, Words } from './lines';
import { addressOf, useRecords } from './records';
import type { Change, Choice, Piece, Question as Asked, Row } from './record';
import { Body, Heading, Label, Name, Note } from './type';

/** A line of a question: what it is, in a column of its own, and the line. */
function Said({ label, pieces }: { label: string; pieces: Piece[] | null }) {
  return (
    pieces && (
      <Group gap="xs" wrap="nowrap" align="baseline">
        <Box w={64} flex="none">
          <Label>{label}</Label>
        </Box>
        <Body>
          <Words pieces={pieces} />
        </Body>
      </Group>
    )
  );
}

function Option({ option, mark }: { option: Choice; mark: ReactNode }) {
  return (
    <Group wrap="nowrap" align="flex-start" gap="sm">
      {mark}
      <Stack gap={4}>
        <Name>
          {option.letter}) <Words pieces={option.sentence} />
        </Name>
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
              option.picked && <Mark kind="done" says="Picked" />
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
        <Label over={3}>{label}</Label>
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
            <Label>{label}</Label>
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
              <Anchor component={Link} to={addressOf(thing)}>
                <Name>{thing.term.name}</Name>
              </Anchor>
              <Note>{forms.join(', ')}</Note>
              <Body>{thing.term.definition}</Body>
            </div>
          )
        );
      })}
    </Stack>
  );
}

/** The decisions a question replaces; one with an answer set stays current
    under those answers. */
export function Supersedes({ question }: { question: Asked }) {
  return <Block label="Supersedes" rows={question.supersedes} />;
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
        <Body>{question.no_term.join(', ')}</Body>
      </Fold>
      <Fold label="Tests" count={question.tests.length}>
        <Stack gap={4}>
          {question.tests.map((test) => (
            <Body key={test}>{test}</Body>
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
          <Status state={question.status} version />
          {question.tier !== null && (
            <Badge variant="default" size="sm">
              tier {question.tier}
            </Badge>
          )}
          <ChangeBadge change={change} />
        </Group>
        <Heading level={2}>
          <Words pieces={question.heading} />
        </Heading>
      </Stack>
      <Stack gap="xs">
        <Said label="Problem" pieces={question.problem} />
        <Said label="Standard" pieces={question.standard} />
        {question.rest.map((line, i) => (
          <Body key={i}>{line}</Body>
        ))}
      </Stack>
      <Stack gap="xs">
        <Options options={question.options} pick={pick} />
        {question.binds && <Note>{question.binds}</Note>}
      </Stack>
      <Block label="Stands on" rows={question.stands_on} />
      <Supersedes question={question} />
      <Block label="Stands on it" rows={question.stands_on_it} />
      <Block label="Replaced by" rows={question.replaced_by} />
      <Behind question={question} />
    </Stack>
  );
}
