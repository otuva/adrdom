import { Stack } from '@mantine/core';
import { useDidUpdate } from '@mantine/hooks';
import { useRef } from 'react';
import type { useAct } from './api';
import { Marked } from './icons';
import { Lines } from './lines';
import { Notice } from './notices';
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
  const { data, error, reset } = act;
  // It stands over what was read: whoever acts at the end of that is brought up
  // to where it begins, and by an act alone, not by one drawn again.
  const head = useRef<HTMLSpanElement>(null);
  useDidUpdate(() => {
    head.current?.scrollIntoView({ block: 'center' });
  }, [data, error]);
  if (error) {
    return (
      <Notice head={head} title="The act did not reach the tool" onClose={reset}>
        <Marked kind="fault">{error.message}</Marked>
      </Notice>
    );
  }
  if (!data) {
    return null;
  }
  const { wrote, rows } = data;
  // A command that had nothing left to do prints nothing: no refusal.
  const title = wrote
    ? 'Written'
    : rows.length > 0
      ? 'Refused, nothing written'
      : nothing;
  return (
    <Notice head={head} title={title} onClose={reset}>
      {rows.length > 0 && (
        <Stack gap="sm">
          <Lines rows={rows.slice(0, DRAWN)} />
          {rows.length > DRAWN && <Note>{rows.length - DRAWN} more lines</Note>}
        </Stack>
      )}
    </Notice>
  );
}
