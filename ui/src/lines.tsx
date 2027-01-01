import {
  Anchor,
  Badge,
  Box,
  Group,
  HoverCard,
  NavLink,
  Stack,
  type MantineSpacing,
} from '@mantine/core';
import type { ReactNode } from 'react';
import { Link } from 'react-router';
import { Marked, Status, stateOf } from './icons';
import { addressOf, useRecords } from './records';
import type { Change, Piece, Row, Term, Thing } from './record';
import { Body, Name, Note } from './type';

/** A link in a running text: marked where it stands, as a list needs not. */
export function TextLink({ to, children, ...rest }: { to: string; children: ReactNode }) {
  return (
    <Anchor
      {...rest}
      component={Link}
      to={to}
      inherit
      td="underline dotted 1px light-dark(var(--mantine-color-gray-4), var(--mantine-color-dark-3))"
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

/** The name of a thing, a link to it when the page holds it. */
export function Linked({ thing, children }: { thing: Thing; children: ReactNode }) {
  const held = useRecords().held.get(thing.key);
  return held ? (
    <Anchor component={Link} to={addressOf(held)} inherit>
      {children}
    </Anchor>
  ) : (
    children
  );
}

/** What is said of a thing where it is named. */
type Told = Partial<Pick<Thing, 'says' | 'set' | 'status'>>;

/** A name over what the thing says, or over where it stands while it says
    nothing. */
function Named({
  name,
  thing: { says, set, status },
  change = 'none',
  word,
  cut,
}: {
  name: ReactNode;
  thing: Told;
  change?: Change;
  word?: string;
  cut?: boolean;
}) {
  const mark = stateOf(change);
  return (
    <div>
      <Group gap="xs">
        {name}
        {set && <Badge>{set}</Badge>}
        {word && <Badge>{word}</Badge>}
        {mark && <Status state={mark} />}
      </Group>
      {says && (cut ? <Note cut>{says}</Note> : <Body>{says}</Body>)}
      {status && <Status state={status} />}
    </div>
  );
}

/** A thing where a text names it: a link to it, and what it says whole, or one
    line of it where it is `brief`. `word` is the reader's on it. */
export function Entry({
  thing,
  change,
  word,
  brief,
}: {
  thing: Thing;
  change?: Change;
  word?: string;
  brief?: boolean;
}) {
  return (
    <Named
      name={
        <Name>
          <Linked thing={thing}>{thing.name}</Linked>
        </Name>
      }
      thing={thing}
      change={change}
      word={word}
      cut={brief}
    />
  );
}

/** A thing in a list, whose row is the link. */
export function Listed({ thing, word }: { thing: Told & { name: string }; word?: string }) {
  return <Named name={<Body>{thing.name}</Body>} thing={thing} word={word} cut />;
}

/** A row of a list, the whole of it the way to what it names. */
export function ListRow({
  to,
  picked,
  mark,
  px,
  children,
}: {
  to: string;
  picked: boolean;
  mark?: ReactNode;
  px?: MantineSpacing;
  children: ReactNode;
}) {
  return (
    <NavLink
      component={Link}
      to={to}
      label={children}
      active={picked}
      aria-current={picked ? 'page' : undefined}
      rightSection={mark}
      px={px}
    />
  );
}

/** One line a command prints, drawn by what it is. */
function Line({ row, brief }: { row: Row; brief?: boolean }) {
  switch (row.kind) {
    case 'entry':
      return <Entry thing={row.thing} change={row.change} brief={brief} />;
    case 'word':
      return <Entry thing={row.thing} word={row.word} brief={brief} />;
    case 'status': {
      const status = stateOf(row.change) ?? row.status;
      return <Named name={<Name>{row.subject}</Name>} thing={{ status }} />;
    }
    case 'change':
      return <Body change={row.change}>{row.text}</Body>;
    case 'finding':
    case 'stop':
    case 'event':
      return (
        <Marked kind={row.kind === 'event' ? 'done' : 'fault'}>
          <Words pieces={row.pieces} />
        </Marked>
      );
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
