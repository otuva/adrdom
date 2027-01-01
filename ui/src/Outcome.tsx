import { Alert } from '@mantine/core';
import type { useAct } from './api';
import { Lines } from './lines';

/** What the last act printed: what it wrote, or what stopped it. */
export function Outcome({ act }: { act: ReturnType<typeof useAct> }) {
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
      : 'Nothing new to write';
  return (
    <Alert
      variant="default"
      color={wrote || rows.length === 0 ? 'green' : 'red'}
      title={title}
      withCloseButton
      closeButtonLabel="Close"
      onClose={act.reset}
    >
      {rows.length > 0 && <Lines rows={rows} />}
    </Alert>
  );
}
