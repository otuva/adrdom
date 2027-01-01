import {
  Anchor,
  Badge,
  Box,
  Group,
  HoverCard,
  Stack,
  Text,
  ThemeIcon,
  type MantineSpacing,
} from '@mantine/core';
import { IconCheck, IconExclamationMark } from '@tabler/icons-react';
import type { ReactNode } from 'react';
import { Link } from 'react-router';
import { addressOf, useRecords } from './records';
import type { Change, Piece, Row, State, Term, Thing, Who } from './record';

const STATUS_COLOR: Record<string, string> = {
  approved: 'green',
  answered: 'green',
  asked: 'blue',
  'not asked': 'yellow',
  'no body': 'yellow',
  'changed since asked': 'yellow',
  new: 'yellow',
  changed: 'yellow',
  refused: 'red',
  removed: 'red',
};

export function Status({ state }: { state: State }) {
  return (
    <Badge variant="dot" size="sm" color={STATUS_COLOR[state.name] ?? 'gray'}>
      {state.text}
    </Badge>
  );
}

const CHANGE = {
  added: { label: 'Added', color: 'green' },
  removed: { label: 'Removed', color: 'red' },
  changed: { label: 'Changed', color: 'yellow' },
} as const;

/** The color of a changed line, dark enough to read on either scheme. */
const LINE: Partial<Record<Change, string>> = {
  added: 'light-dark(var(--mantine-color-green-9), var(--mantine-color-green-4))',
  removed: 'light-dark(var(--mantine-color-red-9), var(--mantine-color-red-4))',
};

export function ChangeBadge({ change }: { change: Change }) {
  return change === 'none' ? null : (
    <Badge size="sm" color={CHANGE[change].color} autoContrast>
      {CHANGE[change].label}
    </Badge>
  );
}

export const MOVER: Record<Who, string> = {
  owner: 'Owner',
  agent: 'Agent',
  builder: 'Builder',
  not_yet: 'Not yet',
};

function TermWord({ term, children }: { term: Term; children: ReactNode }) {
  return (
    <HoverCard width={320} openDelay={250} withArrow>
      <HoverCard.Target>
        <Anchor
          component={Link}
          to={addressOf({ kind: 'term', term })}
          inherit
          c="inherit"
          td="underline dotted 1px var(--mantine-color-gray-5)"
        >
          {children}
        </Anchor>
      </HoverCard.Target>
      <HoverCard.Dropdown>
        <Text size="sm" fw="var(--mantine-font-weight-medium)">
          {term.name}
        </Text>
        <Text size="sm">{term.definition}</Text>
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
      <Anchor key={i} component={Link} to={addressOf(thing)} inherit>
        {piece.text}
      </Anchor>
    );
  });
}

/** A thing by its name, a link when the page holds it, and what it says;
    `word` is the reader's on it. */
function Entry({ thing, change, word }: { thing: Thing; change?: Change; word?: string }) {
  const held = useRecords().held.get(thing.key);
  return (
    <div>
      <Group gap="xs">
        {held ? (
          <Anchor component={Link} to={addressOf(held)} size="sm">
            {thing.name}
          </Anchor>
        ) : (
          <Text size="sm">{thing.name}</Text>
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
      {thing.says && <Text size="sm">{thing.says}</Text>}
    </div>
  );
}

function Marked({ color, icon, pieces }: { color: string; icon: ReactNode; pieces: Piece[] }) {
  return (
    <Group gap="xs" wrap="nowrap" align="flex-start">
      <ThemeIcon color={color} size="xs" radius="xl" mt={3} autoContrast>
        {icon}
      </ThemeIcon>
      <Text size="sm">
        <Words pieces={pieces} />
      </Text>
    </Group>
  );
}

/** One line a command prints, drawn by what it is. */
function Line({ row }: { row: Row }) {
  switch (row.kind) {
    case 'entry':
      return <Entry thing={row.thing} change={row.change} />;
    case 'word':
      return <Entry thing={row.thing} word={row.word} />;
    case 'status':
      return (
        <Group gap="xs">
          <Text size="sm">{row.subject}</Text>
          <Status state={row.status} />
          <ChangeBadge change={row.change} />
        </Group>
      );
    case 'change':
      return (
        <Text size="sm" c={LINE[row.change]}>
          {row.text}
        </Text>
      );
    case 'finding':
    case 'stop':
      return <Marked color="red" icon={<IconExclamationMark size={12} />} pieces={row.pieces} />;
    case 'event':
      return <Marked color="green" icon={<IconCheck size={12} />} pieces={row.pieces} />;
    case 'move':
    case 'record':
      return (
        <Text size="sm">
          <Words pieces={row.pieces} />
        </Text>
      );
  }
}

/** The lines of a command, each under the one it stands on. */
export function Lines({ rows, gap = 'xs' }: { rows: Row[]; gap?: MantineSpacing }) {
  return (
    <Stack gap={gap}>
      {rows.map((row, i) => (
        <Box key={i} ps={`calc(var(--mantine-spacing-md) * ${depthOf(row, rows)})`}>
          <Line row={row} />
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
