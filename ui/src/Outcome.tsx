import { Alert, Stack } from '@mantine/core';
import type { useAct } from './api';
import { Lines } from './lines';
import { Note } from './type';

/** The lines drawn of one act: a common word given to ban stands on thousands,
    which stop the browser. */
const DRAWN = 100;

/** What the last act printed: what it wrote, or what stopped it. `nothing`
    says what an act that printed nothing found. */
export function Outcome({
  act,
  nothing = 'Nothing new to write',
}: {
  act: ReturnType<typeof useAct>;
  nothing?: string;
}) {
  if (act.error) {
    return (
      <Alert variant="default" color="red" title="The act did not reach the tool">
        {act.error.message}
      </Alert>
    );
  }
  if (!act.data) {
    return null;
  }
  const { wrote, rows } = act.data;
  // A command that had nothing left to do prints nothing: no refusal.
  const title = wrote
    ? 'Written'
    : rows.length > 0
      ? 'Refused, nothing written'
      : nothing;
  return (
    <Alert
      variant="default"
      color={wrote || rows.length === 0 ? 'green' : 'red'}
      title={title}
      withCloseButton
      closeButtonLabel="Close"
      onClose={act.reset}
    >
      {rows.length > 0 && (
        <Stack gap="sm">
          <Lines rows={rows.slice(0, DRAWN)} />
          {rows.length > DRAWN && <Note>{rows.length - DRAWN} more lines</Note>}
        </Stack>
      )}
    </Alert>
  );
}
