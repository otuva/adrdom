import { Accordion, Paper, Stack, Title } from '@mantine/core';
import { ChangeBadge, Lines } from './lines';
import { Behind, Question, Supersedes } from './Question';
import { useRecords } from './records';
import type { Act, Part, Row } from './record';

type Approve = Extract<Act, { kind: 'approve' }>;

/** One thing of the file: a new question whole, any other by what changed. */
function Changed({ part }: { part: Part }) {
  const { held } = useRecords();
  const at = part.question === null ? undefined : held.get(part.question);
  const question = at?.kind === 'question' ? at.question : undefined;
  return (
    <Paper withBorder p="lg">
      {question && part.change === 'added' ? (
        <Question question={question} change={part.change} />
      ) : (
        <Stack gap="md">
          <Stack gap="xs" align="flex-start">
            <ChangeBadge change={part.change} />
            {part.head && <Lines rows={[part.head]} />}
          </Stack>
          <Lines rows={part.rows} gap={4} />
          {question && <Supersedes question={question} open />}
          {question && <Behind question={question} />}
        </Stack>
      )}
    </Paper>
  );
}

function entries(parts: Part[]): Row[] {
  return parts.flatMap((part) => (part.head ? [part.head] : []));
}

/** What the approval of a file signs. */
export function Approval({ act }: { act: Approve }) {
  const changed = act.parts.filter((part) => part.change !== 'none');
  const same = act.parts.filter((part) => part.change === 'none');
  return (
    <Stack gap="xl">
      {changed.map((part, i) => (
        <Changed key={i} part={part} />
      ))}
      {act.stays_current.length > 0 && (
        <Stack gap="sm">
          <Title order={2} size="h4">
            Stays current
          </Title>
          <Paper withBorder p="lg">
            <Lines rows={act.stays_current} />
          </Paper>
        </Stack>
      )}
      {same.length > 0 && (
        <Accordion variant="separated">
          <Accordion.Item value="same">
            <Accordion.Control>Not changed</Accordion.Control>
            <Accordion.Panel>
              <Lines rows={entries(same)} />
            </Accordion.Panel>
          </Accordion.Item>
        </Accordion>
      )}
    </Stack>
  );
}
