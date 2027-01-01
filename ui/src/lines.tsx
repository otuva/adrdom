import { Anchor, Badge, Box, Group, HoverCard, Stack, type MantineSpacing } from '@mantine/core';
import type { ReactNode } from 'react';
import { Link } from 'react-router';
import { Mark, Status } from './icons';
import { addressOf, useRecords } from './records';
import type { Change, Piece, Row, Term, Thing } from './record';
import { Body, Name, Note } from './type';

const CHANGE = {
  added: { label: 'Added', color: 'green' },
  removed: { label: 'Removed', color: 'red' },
  changed: { label: 'Changed', color: 'yellow' },
} as const;

export function ChangeBadge({ change }: { change: Change }) {
  return change === 'none' ? null : (
    <Badge size="sm" color={CHANGE[change].color} autoContrast>
      {CHANGE[change].label}
    </Badge>
  );
}

/** A link in a running text: marked where it stands, as a list needs not. */
export function TextLink({ to, children, ...rest }: { to: string; children: ReactNode }) {
  return (
    <Anchor
      {...rest}
      component={Link}
      to={to}
      inherit
      td="underline dotted 1px var(--mantine-color-gray-5)"
    >
      {children}
    </Anchor>
  );
}

function TermWord({ term, children }: { term: Term; children: ReactNode }) {
  return (
    <HoverCard width={320} openDelay={250} withArrow>
      <HoverCard.Target>
        <TextLink to={addressOf({ kind: 'term', term })}>{children}</TextLink>
      </HoverCard.Target>
      <HoverCard.Dropdown>
        <Name>{term.name}</Name>
        <Body>{term.definition}</Body>
      </HoverCard.Dropdown>
    </HoverCard>
  );
}

/** A text with its terms defined where they stand and each thing it names a
    link to it. */
export function Words({ pieces }: { pieces: Piece[] }) {
  const { held } = useRecords();
  return pieces.map((piece, i) => {
    const thing = piece.names === null ? undefined : held.get(piece.names);
    if (!thing) {
      return <span key={i}>{piece.text}</span>;
    }
    return thing.kind === 'term' ? (
      <TermWord key={i} term={thing.term}>
        {piece.text}
      </TermWord>
    ) : (
      <TextLink key={i} to={addressOf(thing)}>
        {piece.text}
      </TextLink>
    );
  });
}

/** A thing by its name, a link when the page holds it, and what it says: whole,
    or one line of it where it is `brief`. `listed` it is a row of a list, which
    is the link itself. `word` is the reader's on it. */
export function Entry({
  thing,
  change,
  word,
  brief,
  listed,
}: {
  thing: Thing;
  change?: Change;
  word?: string;
  brief?: boolean;
  listed?: boolean;
}) {
  const held = useRecords().held.get(thing.key);
  const name = listed ? <Body>{thing.name}</Body> : <Name>{thing.name}</Name>;
  return (
    <div>
      <Group gap="xs">
        {held && !listed ? (
          <Anchor component={Link} to={addressOf(held)}>
            {name}
          </Anchor>
        ) : (
          name
        )}
        {thing.set && (
          <Badge variant="default" size="sm">
            {thing.set}
          </Badge>
        )}
        {word && (
          <Badge variant="default" size="sm">
            {word}
          </Badge>
        )}
        {thing.status && <Status state={thing.status} />}
        {change && <ChangeBadge change={change} />}
      </Group>
      {thing.says &&
        (brief || listed ? <Note cut>{thing.says}</Note> : <Body>{thing.says}</Body>)}
    </div>
  );
}

function Marked({ kind, pieces }: { kind: 'done' | 'fault'; pieces: Piece[] }) {
  return (
    <Group gap="xs" wrap="nowrap" align="flex-start">
      <Mark kind={kind} />
      <Body>
        <Words pieces={pieces} />
      </Body>
    </Group>
  );
}

/** One line a command prints, drawn by what it is. */
function Line({ row, brief }: { row: Row; brief?: boolean }) {
  switch (row.kind) {
    case 'entry':
      return <Entry thing={row.thing} change={row.change} brief={brief} />;
    case 'word':
      return <Entry thing={row.thing} word={row.word} brief={brief} />;
    case 'status':
      return (
        <Group gap="xs">
          <Name>{row.subject}</Name>
          {row.change === 'none' ? (
            <Status state={row.status} />
          ) : (
            <ChangeBadge change={row.change} />
          )}
        </Group>
      );
    case 'change':
      return <Body change={row.change}>{row.text}</Body>;
    case 'finding':
    case 'stop':
      return <Marked kind="fault" pieces={row.pieces} />;
    case 'event':
      return <Marked kind="done" pieces={row.pieces} />;
    case 'move':
    case 'record': {
      const Said = row.kind === 'record' && row.note ? Note : Body;
      return (
        <Said>
          <Words pieces={row.pieces} />
        </Said>
      );
    }
  }
}

/** The lines of a command, each under the one it stands on. */
export function Lines({
  rows,
  gap = 'sm',
  brief,
}: {
  rows: Row[];
  gap?: MantineSpacing;
  brief?: boolean;
}) {
  return (
    <Stack gap={gap}>
      {rows.map((row, i) => (
        <Box key={i} ps={`calc(var(--mantine-spacing-md) * ${depthOf(row, rows)})`}>
          <Line row={row} brief={brief} />
        </Box>
      ))}
    </Stack>
  );
}

/** A block may open at any depth: the first line of it stands at the edge. */
function depthOf(row: Row, rows: Row[]) {
  const depth = (r: Row) => ('depth' in r ? r.depth : r.kind === 'word' ? 1 : 0);
  return depth(row) - Math.min(...rows.map(depth));
}
