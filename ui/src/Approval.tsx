import { Divider, Group, Stack } from '@mantine/core';
import { Fold } from './fold';
import { ChangeBadge, Entry, Lines } from './lines';
import { Behind, Question, Supersedes } from './Question';
import { useRecords } from './records';
import type { Act, Part, Row, Stay } from './record';
import { Label, Name, Note } from './type';

type Approve = Extract<Act, { kind: 'approve' }>;

/** What came or went says so; what changed is told by its lines. */
export function PartMark({ part }: { part: Part }) {
  return part.change === 'changed' ? null : <ChangeBadge change={part.change} />;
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

function Head({ head, mark }: { head: Row; mark: boolean }) {
  return head.kind === 'status' ? (
    <Group gap="xs">
      <Name>{head.subject}</Name>
      {mark && <ChangeBadge change={head.change} />}
    </Group>
  ) : (
    <Lines rows={[mark || !('change' in head) ? head : { ...head, change: 'none' }]} />
  );
}

/** One thing of the file: a new question whole, any other by what changed.
    `mark` is left out where the file says it of everything in it. */
function Changed({ part, mark, apart }: { part: Part; mark: boolean; apart: string[] }) {
  const { held } = useRecords();
  const at = part.question === null ? undefined : held.get(part.question);
  const question = at?.kind === 'question' ? at.question : undefined;
  if (question && part.change === 'added') {
    return (
      <Question question={question} mark={mark && <PartMark part={part} />} apart={apart} />
    );
  }
  // The reader's word is drawn with the neighbours of the question.
  const rows = question ? part.rows.filter((row) => row.kind !== 'word') : part.rows;
  // A thing new or gone carries its mark in its own line.
  const marked = part.head && 'change' in part.head && part.head.change !== 'none';
  return (
    <Stack gap="md">
      {mark && !marked && <PartMark part={part} />}
      {part.head && <Head head={part.head} mark={mark} />}
      <PartLines part={{ ...part, rows }} />
      {question && <Supersedes question={question} apart={apart} />}
      {question && <Behind question={question} />}
    </Stack>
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
