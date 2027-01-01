import { Accordion, Paper, Stack } from '@mantine/core';
import { ChangeBadge, Lines } from './lines';
import { Behind, Question, Supersedes } from './Question';
import { useRecords } from './records';
import type { Act, Part, Row } from './record';
import { Label } from './type';

type Approve = Extract<Act, { kind: 'approve' }>;

/** One thing of the file: a new question whole, any other by what changed. */
function Changed({ part }: { part: Part }) {
  const { held } = useRecords();
  const at = part.question === null ? undefined : held.get(part.question);
  const question = at?.kind === 'question' ? at.question : undefined;
  // A thing new or gone carries its mark in its own line.
  const marked = part.head && 'change' in part.head && part.head.change !== 'none';
  return (
    <Paper withBorder p="lg">
      {question && part.change === 'added' ? (
        <Question question={question} change={part.change} />
      ) : (
        <Stack gap="md">
          <Stack gap="xs" align="flex-start">
            {!marked && <ChangeBadge change={part.change} />}
            {part.head && <Lines rows={[part.head]} />}
          </Stack>
          <Lines rows={question ? part.rows.filter((row) => row.kind !== 'word') : part.rows} gap={4} />
          {question && <Supersedes question={question} />}
          {question && <Behind question={question} />}
        </Stack>
      )}
    </Paper>
  );
}

function lines(parts: Part[]): Row[] {
  return parts.flatMap((part) => (part.head ? [part.head, ...part.rows] : part.rows));
}

/** What the approval of a file signs. */
export function Approval({ act }: { act: Approve }) {
  // What is said of no one thing of the file is never folded away.
  const same = act.parts.filter((part) => part.change === 'none' && part.head);
  const changed = act.parts.filter((part) => !same.includes(part));
  return (
    <Stack gap="xl">
      {changed.map((part, i) => (
        <Changed key={i} part={part} />
      ))}
      {act.stays_current.length > 0 && (
        <Stack gap="sm">
          <Label over={2}>Stays current</Label>
          <Paper withBorder p="lg">
            <Lines rows={act.stays_current} />
          </Paper>
        </Stack>
      )}
      {same.length > 0 && (
        <Accordion variant="separated">
          <Accordion.Item value="same">
            <Accordion.Control>
              <Label>Not changed</Label>
            </Accordion.Control>
            <Accordion.Panel>
              <Lines rows={lines(same)} />
            </Accordion.Panel>
          </Accordion.Item>
        </Accordion>
      )}
    </Stack>
  );
}
