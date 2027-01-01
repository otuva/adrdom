import { Box, Group, Paper, Radio, Stack } from '@mantine/core';
import type { ReactNode } from 'react';
import { Fold } from './fold';
import { Head } from './Head';
import { Picked } from './icons';
import { Entry, Lines, Words } from './lines';
import type { Choice, Near, Piece, Question as Asked, Row, State } from './record';
import { Body, Label, Name, Note } from './type';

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
  // Beside the one picked the others stand at the same edge.
  const answered = options.some((option) => option.picked);
  return (
    <Stack gap="sm">
      {options.map((option) => (
        <Paper key={option.letter} withBorder p="md">
          <Option
            option={option}
            mark={
              option.picked ? (
                <Picked />
              ) : (
                answered && <Box w={18} flex="none" />
              )
            }
          />
        </Paper>
      ))}
    </Stack>
  );
}

function Block({ label, rows, brief }: { label: string; rows: Row[]; brief?: boolean }) {
  return (
    rows.length > 0 && (
      <Stack gap="xs">
        <Label over={3}>{label}</Label>
        <Lines rows={rows} brief={brief} />
      </Stack>
    )
  );
}

/** The decisions a question replaces; one with an answer set stays current
    under those answers. Those in `apart` are told of elsewhere. */
export function Supersedes({
  question,
  apart = [],
  brief,
}: {
  question: Asked;
  apart?: string[];
  brief?: boolean;
}) {
  const rows = question.supersedes.filter(
    (row) => !('thing' in row && apart.includes(row.thing.key)),
  );
  return <Block label="Supersedes" rows={rows} brief={brief} />;
}

/** What is near a question, with the word of the reader on the pair. */
function Neighbours({ near, brief }: { near: Near[]; brief?: boolean }) {
  return (
    <Stack gap="sm">
      {near.map(({ thing, word, reason, on }) => (
        <div key={thing.key}>
          <Entry thing={thing} word={word ?? undefined} brief={brief} />
          {on && <Note>on the {on} line</Note>}
          {reason && <Note>{reason}</Note>}
        </div>
      ))}
    </Stack>
  );
}

/** What stands behind a question: what the reader marked, then the rest,
    folded. */
export function Behind({ question, brief }: { question: Asked; brief?: boolean }) {
  const marked = question.near.filter((n) => n.shown);
  const near = question.near.filter((n) => !n.shown);
  return (
    <>
      {marked.length > 0 && (
        <Stack gap="xs">
          <Label over={3}>Reader</Label>
          <Neighbours near={marked} brief={brief} />
        </Stack>
      )}
      {question.near_none && <Note>{question.near_none}</Note>}
      <div>
        <Fold label="Neighbours" count={near.length}>
          <Neighbours near={near} brief={brief} />
        </Fold>
        <Fold label="Words of no term" count={question.no_term.length}>
          <Body>{question.no_term.join(', ')}</Body>
        </Fold>
        <Fold label="Tests" count={question.tests.length}>
          {question.tests.map((test) => (
            <Body key={test}>{test}</Body>
          ))}
        </Fold>
      </div>
    </>
  );
}

/** A question whole: the one place it is drawn, read, signed or answered.
    `part` of a file that is signed, it says what the approval says of it, in
    place of its status. Where it is read and not acted on, what it names is
    `brief`. */
export function Question({
  question,
  place,
  part,
  apart,
  pick,
  brief,
}: {
  question: Asked;
  place?: string;
  part?: { state?: State };
  apart?: string[];
  pick?: Pick;
  brief?: boolean;
}) {
  // An answered question says so by its option.
  const own = question.status.name === 'answered' ? undefined : question.status;
  return (
    <Stack gap="lg">
      <Head
        level={2}
        part={part !== undefined}
        name={<Words pieces={question.heading} />}
        state={part ? part.state : own}
        place={place}
      />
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
      <Block label="Stands on" rows={question.stands_on} brief={brief} />
      <Supersedes question={question} apart={apart} brief={brief} />
      <Block label="Stands on it" rows={question.stands_on_it} brief={brief} />
      <Block label="Replaced by" rows={question.replaced_by} brief={brief} />
      <Behind question={question} brief={brief} />
    </Stack>
  );
}
