import { Anchor, Box, Group, Stack } from '@mantine/core';
import type { ReactNode } from 'react';
import { Link } from 'react-router';
import { WORK, WorkIcon } from './icons';
import { Lines } from './lines';
import { useRecords, workAddress } from './records';
import type { Row, Who, Work } from './record';
import { Name, Note } from './type';

/** Who makes a move, in the order the page lists them. */
export const MOVERS: [Who, string][] = [
  ['owner', 'You'],
  ['agent', 'Agent'],
  ['builder', 'Builder'],
  ['not_yet', 'Not yet'],
];

/** A move: what it does as its icon, and what else it says under `name`. */
export function Moved({ work, name }: { work: Work; name: ReactNode }) {
  return (
    <Group gap="xs" wrap="nowrap" align="flex-start">
      <Box flex="none" mt={2}>
        <WorkIcon does={work.does} />
      </Box>
      <div>
        <Name>{name}</Name>
        {work.note && <Note>{work.note}</Note>}
      </div>
    </Group>
  );
}

/** The findings and moves of the thing they stand on: a move by who makes
    it, the thing it is on being the one on the screen. */
export function Concerns({ rows }: { rows: Row[] }) {
  const { work } = useRecords().page.waiting;
  return (
    rows.length > 0 && (
      <Stack gap="xs">
        {rows.map((row) => {
          const move = work.find((w) => w.line.text === row.text);
          if (!move) {
            return <Lines key={row.text} rows={[row]} />;
          }
          const who = MOVERS.find(([mover]) => mover === move.mover)?.[1];
          const does = move.does === 'wait' ? who : `${who}: ${WORK[move.does].says.toLowerCase()}`;
          return (
            <Moved
              key={row.text}
              work={move}
              name={
                move.mover === 'owner' ? (
                  <Anchor component={Link} to={workAddress(move)} inherit>
                    {does}
                  </Anchor>
                ) : (
                  does
                )
              }
            />
          );
        })}
      </Stack>
    )
  );
}
