import { Box, Group, ThemeIcon, Tooltip } from '@mantine/core';
import {
  IconAlertCircle,
  IconArchive,
  IconArrowLeft,
  IconBan,
  IconCheck,
  IconChevronDown,
  IconChevronRight,
  IconCircleCheck,
  IconCircleDashed,
  IconCircleMinus,
  IconCirclePlus,
  IconCircleX,
  IconClock,
  IconHammer,
  IconHelpCircle,
  IconListTree,
  IconPencil,
  IconRubberStamp,
  IconSearch,
  IconTool,
  type Icon,
} from '@tabler/icons-react';
import type { ReactNode } from 'react';
import type { Change, Does, State } from './record';
import { Body, Label } from './type';

// Every icon of the page. One that stands without its word says it on hover
// and to a screen reader.

const SIZE = 16;

const draw = (Drawn: Icon) => () => <Drawn size={SIZE} aria-hidden />;
export const Back = draw(IconArrowLeft);
export const Banned = draw(IconBan);
export const Closed = draw(IconChevronRight);
export const Opened = draw(IconChevronDown);
export const Search = draw(IconSearch);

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
  added: { icon: IconCirclePlus, color: YELLOW },
  changed: { icon: IconPencil, color: YELLOW },
  'not asked': { icon: IconCircleDashed },
  'no body': { icon: IconCircleDashed },
  refused: { icon: IconCircleX, color: RED },
  removed: { icon: IconCircleMinus, color: RED },
};

/** Where a thing stands, its word beside the icon; `version` is for the thing
    itself, never for what names it. */
export function Status({ state, version }: { state: State; version?: boolean }) {
  const { icon: Drawn, color } = STATUS[state.name] ?? { icon: IconArchive };
  return (
    <Group component="span" gap={4} wrap="nowrap">
      <Drawn size={SIZE} color={color} aria-hidden />
      <Label>{version ? state.text : state.name}</Label>
    </Group>
  );
}

/** A change, as where it leaves the thing. */
export function stateOf(change: Change): State | undefined {
  return change === 'none' ? undefined : { name: change, text: change };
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

const LINE = {
  done: { icon: IconCircleCheck, color: GREEN },
  fault: { icon: IconAlertCircle, color: RED },
} as const;

/** Whether check passes. */
export function CheckIcon({ fails }: { fails: boolean }) {
  return fails ? (
    <Alone {...LINE.fault} says="Check fails" />
  ) : (
    <Alone {...LINE.done} says="Check passes" />
  );
}

function Alone({ icon: Drawn, color, says }: { icon: Icon; color?: string; says: string }) {
  return (
    <Tooltip label={says}>
      <Drawn size={SIZE} color={color} role="img" aria-label={says} />
    </Tooltip>
  );
}

/** A text beside its icon, which stands at the height of the first line. */
export function Beside({ icon, children }: { icon: ReactNode; children: ReactNode }) {
  return (
    <Group gap="xs" wrap="nowrap" align="flex-start">
      <Box flex="none" lh={0} mt={4}>
        {icon}
      </Box>
      <div>{children}</div>
    </Group>
  );
}

/** A line that says what is done, or a fault. */
export function Marked({ kind, children }: { kind: keyof typeof LINE; children: ReactNode }) {
  const { icon: Drawn, color } = LINE[kind];
  return (
    <Beside icon={<Drawn size={SIZE} color={color} aria-hidden />}>
      <Body>{children}</Body>
    </Beside>
  );
}

/** The option picked, as the one chosen of several is marked: filled. */
export function Picked() {
  return (
    <ThemeIcon
      color="green"
      size={18}
      radius="xl"
      mt={3}
      autoContrast
      role="img"
      aria-label="Picked"
    >
      <IconCheck size={12} aria-hidden />
    </ThemeIcon>
  );
}
