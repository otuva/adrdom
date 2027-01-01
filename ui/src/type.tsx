import { Text, Title } from '@mantine/core';
import type { ReactNode } from 'react';
import type { Change } from './record';

// Every text of the page is one of the five below. A screen picks which of
// them a text is, never a size, a weight or a color. What is gone through, a
// list or the tree, is a Body over a Note; what is read holds the rest.

const MEDIUM = 'var(--mantine-font-weight-medium)';
const BRIGHT = 'var(--mantine-color-bright)';
/** What is read after the rest, in the color Mantine's own parts say it in. */
const QUIET = 'dimmed';

/** The color of a changed line, dark enough to read on either scheme. */
const CHANGED: Partial<Record<Change, string>> = {
  added: 'light-dark(var(--mantine-color-green-9), var(--mantine-color-green-4))',
  removed: 'light-dark(var(--mantine-color-red-9), var(--mantine-color-red-4))',
};

type Said = { children: ReactNode };

/** What the screen is on: a topic, a question, a term. A `part` of it, one
    question of a file, is a size under it. With no `level` it is the name of a
    panel, which Mantine puts in a heading. */
export function Heading({ level, part, children }: Said & { level?: 1 | 2; part?: boolean }) {
  return level ? (
    <Title order={level} size={part ? 'h4' : 'h3'} c={BRIGHT}>
      {children}
    </Title>
  ) : (
    <Text span fz="h4" lh="h4" fw="var(--mantine-h4-font-weight)" c={BRIGHT}>
      {children}
    </Text>
  );
}

/** What the owner picks or goes to: an option, a thing by its name. */
export function Name({ children }: Said) {
  return (
    <Text span size="md" fw={MEDIUM} c={BRIGHT}>
      {children}
    </Text>
  );
}

/** What is read: the lines of a question, a summary, a definition. */
export function Body({ change = 'none', children }: Said & { change?: Change }) {
  return (
    <Text size="md" c={CHANGED[change]}>
      {children}
    </Text>
  );
}

/** What the text beside or under it is; `over` a block it is its heading. */
export function Label({ over, children }: Said & { over?: 2 | 3 }) {
  const label = { size: 'sm', fw: MEDIUM, c: QUIET } as const;
  return over ? (
    <Title order={over} {...label}>
      {children}
    </Title>
  ) : (
    <Text span {...label}>
      {children}
    </Text>
  );
}

/** What is said beside a text: a file, a version, what binds; `cut` to one line
    it is what a thing says, where the whole of it is a step away. */
export function Note({ cut, children }: Said & { cut?: boolean }) {
  return (
    <Text size="xs" c={QUIET} lineClamp={cut ? 1 : undefined}>
      {children}
    </Text>
  );
}
