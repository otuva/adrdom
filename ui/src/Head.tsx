import { Group, Stack } from '@mantine/core';
import type { ReactNode } from 'react';
import { Status } from './icons';
import type { State } from './record';
import { Heading, Note } from './type';

/** What is read, by its name, over where it stands and the place it is in. */
export function Head({
  level,
  part,
  name,
  state,
  place,
}: {
  level: 1 | 2;
  part?: boolean;
  name: ReactNode;
  state?: State;
  place?: string;
}) {
  return (
    <Stack gap={4}>
      <Heading level={level} part={part}>
        {name}
      </Heading>
      {(state || place) && (
        <Group gap="xs">
          {state && <Status state={state} version />}
          {place && <Note>{place}</Note>}
        </Group>
      )}
    </Stack>
  );
}
