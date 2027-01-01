import { Group, ThemeIcon, Tooltip } from '@mantine/core';
import {
  IconAlertCircle,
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
  IconClock,
  IconExclamationMark,
  IconHammer,
  IconHelpCircle,
  IconListTree,
  IconPencil,
  IconRubberStamp,
  IconSearch,
  IconTool,
  type Icon,
} from '@tabler/icons-react';
import type { Does, State } from './record';
import { Label } from './type';

// Every icon of the page. One that stands without its word says it on hover
// and to a screen reader.

const SIZE = 16;

const draw = (Drawn: Icon) => () => <Drawn size={SIZE} aria-hidden />;
export const Back = draw(IconArrowLeft);
export const Closed = draw(IconChevronRight);
export const Opened = draw(IconChevronDown);
export const Search = draw(IconSearch);

const GREEN = 'var(--mantine-color-green-text)';
const RED = 'var(--mantine-color-red-text)';
/** Yellow, in the orange that is read on white. */
const YELLOW = 'light-dark(var(--mantine-color-orange-text), var(--mantine-color-yellow-text))';

const STATUS: Record<string, { icon: Icon; color?: string }> = {
  asked: { icon: IconHelpCircle, color: YELLOW },
  'changed since asked': { icon: IconPencil, color: YELLOW },
  new: { icon: IconCirclePlus, color: YELLOW },
  changed: { icon: IconPencil, color: YELLOW },
  'not asked': { icon: IconCircleDashed },
  'no body': { icon: IconCircleDashed },
  refused: { icon: IconCircleX, color: RED },
  removed: { icon: IconCircleMinus, color: RED },
};

/** What waits for nothing says nothing: a file approved, and a question
    answered, whose option says it. */
const atRest = (state: State) => state.name === 'approved' || state.name === 'answered';

/** The status of a thing, its word beside the icon; `version` is for the
    thing itself, never for what names it. */
export function Status({ state, version }: { state: State; version?: boolean }) {
  const { icon: Drawn, color } = STATUS[state.name] ?? { icon: IconArchive };
  return atRest(state) ? null : (
    <Group component="span" gap={4} wrap="nowrap" display="inline-flex">
      <Drawn size={SIZE} color={color} aria-hidden />
      <Label>{version ? state.text : state.name}</Label>
    </Group>
  );
}

/** The status of a thing where a list has room for the icon alone. */
export function StatusIcon({ state }: { state: State }) {
  const { icon, color } = STATUS[state.name] ?? { icon: IconArchive };
  return atRest(state) ? null : <Alone icon={icon} color={color} says={state.name} />;
}

export const WORK: Record<Does, { icon: Icon; says: string }> = {
  approve: { icon: IconRubberStamp, says: 'Approve' },
  answer: { icon: IconHelpCircle, says: 'Answer' },
  build: { icon: IconHammer, says: 'Build' },
  plan: { icon: IconListTree, says: 'Plan' },
  fix: { icon: IconTool, says: 'Fix' },
  wait: { icon: IconClock, says: 'Wait' },
};

/** What a move does. */
export function WorkIcon({ does }: { does: Does }) {
  return <Alone icon={WORK[does].icon} says={WORK[does].says} />;
}

/** Whether check passes. */
export function CheckIcon({ fails }: { fails: boolean }) {
  return fails ? (
    <Alone icon={IconAlertCircle} color={RED} says="Check fails" />
  ) : (
    <Alone icon={IconCircleCheck} color={GREEN} says="Check passes" />
  );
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
