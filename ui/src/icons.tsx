import { Group, ThemeIcon, Tooltip } from '@mantine/core';
import {
  IconArchive,
  IconArrowLeft,
  IconCheck,
  IconChevronDown,
  IconChevronRight,
  IconCircleCheck,
  IconCircleDashed,
  IconCircleMinus,
  IconCirclePlus,
  IconCircleX,
  IconExclamationMark,
  IconHelpCircle,
  IconPencil,
  IconSearch,
  IconShieldCheck,
  type Icon,
} from '@tabler/icons-react';
import type { State } from './record';
import { Label } from './type';

// Every icon of the page. One that stands without its word says it on hover
// and to a screen reader.

const SIZE = 16;

const draw = (Drawn: Icon) => () => <Drawn size={SIZE} aria-hidden />;
export const Back = draw(IconArrowLeft);
export const Closed = draw(IconChevronRight);
export const Opened = draw(IconChevronDown);
export const Search = draw(IconSearch);
export const Shield = draw(IconShieldCheck);

const GREEN = 'var(--mantine-color-green-text)';
const RED = 'var(--mantine-color-red-text)';
/** Yellow, in the orange that is read on white. */
const YELLOW = 'light-dark(var(--mantine-color-orange-text), var(--mantine-color-yellow-text))';

const STATUS: Record<string, { icon: Icon; color?: string }> = {
  approved: { icon: IconCircleCheck, color: GREEN },
  answered: { icon: IconCircleCheck, color: GREEN },
  asked: { icon: IconHelpCircle, color: YELLOW },
  'changed since asked': { icon: IconPencil, color: YELLOW },
  new: { icon: IconCirclePlus, color: YELLOW },
  changed: { icon: IconPencil, color: YELLOW },
  'not asked': { icon: IconCircleDashed },
  'no body': { icon: IconCircleDashed },
  refused: { icon: IconCircleX, color: RED },
  removed: { icon: IconCircleMinus, color: RED },
};

/** The status of a thing, its word beside the icon. */
export function Status({ state, version }: { state: State; version?: boolean }) {
  const { icon: Drawn, color } = STATUS[state.name] ?? { icon: IconArchive };
  return (
    <Group component="span" gap={4} wrap="nowrap" display="inline-flex">
      <Drawn size={SIZE} color={color} aria-hidden />
      <Label>{version ? state.text : state.name}</Label>
    </Group>
  );
}

/** The status of a thing where a list has room for the icon alone. */
export function StatusIcon({ state }: { state: State }) {
  const { icon, color } = STATUS[state.name] ?? { icon: IconArchive };
  return <Alone icon={icon} color={color} says={state.name} />;
}

function Alone({ icon: Drawn, color, says }: { icon: Icon; color?: string; says: string }) {
  return (
    <Tooltip label={says}>
      <Drawn size={SIZE} color={color} role="img" aria-label={says} />
    </Tooltip>
  );
}

const MARK = {
  done: { icon: IconCheck, color: 'green' },
  fault: { icon: IconExclamationMark, color: 'red' },
} as const;

/** A sign at the head of a line: what is picked or written, or a fault. */
export function Mark({ kind, says }: { kind: keyof typeof MARK; says?: string }) {
  const { icon: Drawn, color } = MARK[kind];
  return (
    <ThemeIcon color={color} size={18} radius="xl" mt={3} autoContrast aria-label={says}>
      <Drawn size={12} />
    </ThemeIcon>
  );
}
