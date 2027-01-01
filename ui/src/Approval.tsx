import { Divider, Stack } from '@mantine/core';
import type { ReactNode } from 'react';
import { Fold } from './fold';
import { Head } from './Head';
import { stateOf } from './icons';
import { Entry, Lines, Linked } from './lines';
import { Behind, Question, Supersedes } from './Question';
import { useRecords } from './records';
import type { Act, Part, Row, State, Stay } from './record';
import { Body, Label, Note } from './type';

type Approve = Extract<Act, { kind: 'approve' }>;

/** What came or went says so; what changed is told by its lines. */
export function cameOrWent(state?: State) {
  return state?.name === 'changed' ? undefined : state;
}

/** The changed lines of a part, and the rest of it folded. */
export function PartLines({ part }: { part: Part }) {
  return (
    <>
      {part.rows.length > 0 && <Lines rows={part.rows} gap={4} />}
      <Fold label="Not changed" count={part.same.length}>
        <Lines rows={part.same} gap={4} />
      </Fold>
    </>
  );
}

/** The thing a part is of, over what it says. */
function PartHead({ head, state }: { head: Row; state?: State }) {
  if (head.kind === 'status') {
    return <Head level={2} part name={head.subject} state={state} />;
  }
  if (head.kind !== 'entry') {
    return <Lines rows={[head]} />;
  }
  const { thing } = head;
  return (
    <Stack gap={4}>
      <Head
        level={2}
        part
        name={<Linked thing={thing}>{thing.name}</Linked>}
        state={state ?? thing.status ?? undefined}
      />
      {thing.says && <Body>{thing.says}</Body>}
    </Stack>
  );
}

/** A thing of a file by what changed in it. `mark` is left out where the file
    says it of everything in it. */
export function PartWhole({
  part,
  mark = true,
  children,
}: {
  part: Part;
  mark?: boolean;
  children?: ReactNode;
}) {
  const state = mark ? cameOrWent(stateOf(part.change)) : undefined;
  return (
    <Stack gap="md">
      {part.head && <PartHead head={part.head} state={state} />}
      <PartLines part={part} />
      {children}
    </Stack>
  );
}

/** One thing of the file: a new question whole, any other by what changed. */
function Changed({ part, mark, apart }: { part: Part; mark: boolean; apart: string[] }) {
  const { held } = useRecords();
  const at = part.question === null ? undefined : held.get(part.question);
  const question = at?.kind === 'question' ? at.question : undefined;
  if (!question) {
    return <PartWhole part={part} mark={mark} />;
  }
  if (part.change === 'added') {
    const state = mark ? stateOf(part.change) : undefined;
    return <Question question={question} part={{ state }} apart={apart} />;
  }
  // The reader's word is drawn with the neighbours of the question.
  const rows = part.rows.filter((row) => row.kind !== 'word');
  return (
    <PartWhole part={{ ...part, rows }} mark={mark}>
      <Supersedes question={question} apart={apart} />
      <Behind question={question} />
    </PartWhole>
  );
}

function lines(parts: Part[]): Row[] {
  return parts.flatMap((part) => (part.head ? [part.head, ...part.rows] : part.rows));
}

/** A decision that stays current, and why it is told of. */
function Stays({ stay }: { stay: Stay }) {
  const quoted = (names: string[]) => names.map((name) => `"${name}"`).join(', ');
  return (
    <div>
      <Entry thing={stay.thing} />
      <Note>
        {stay.by !== null && `carried by ${quoted([stay.by])}, `}off {quoted(stay.off)}
      </Note>
    </div>
  );
}

/** What the approval of a file signs. */
export function Approval({ act }: { act: Approve }) {
  // What is said of no one thing of the file is never folded away.
  const same = act.parts.filter((part) => part.change === 'none' && part.head);
  const changed = act.parts.filter((part) => !same.includes(part));
  const mark = act.status.name === 'changed';
  const apart = act.stays_current.map((stay) => stay.thing.key);
  return (
    <>
      {changed.map((part, i) => (
        <Stack key={i} gap="xl">
          <Divider />
          <Changed part={part} mark={mark} apart={apart} />
        </Stack>
      ))}
      {act.stays_current.length > 0 && (
        <Stack gap="xl">
          <Divider />
          <Stack gap="xs">
            <Label over={2}>Stays current</Label>
            <Stack gap="sm">
              {act.stays_current.map((stay) => (
                <Stays key={stay.thing.key} stay={stay} />
              ))}
            </Stack>
          </Stack>
        </Stack>
      )}
      <Fold label="Not changed" count={same.length}>
        <Lines rows={lines(same)} />
      </Fold>
    </>
  );
}
