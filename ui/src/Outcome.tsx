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
  return (
    <Alert
      variant="default"
      color={act.data.wrote ? 'green' : 'red'}
      title={act.data.wrote ? 'Written' : 'Refused, nothing written'}
      withCloseButton
      closeButtonLabel="Close"
      onClose={act.reset}
    >
      <Lines rows={act.data.rows} />
    </Alert>
  );
}
