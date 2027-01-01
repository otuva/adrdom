import { Box, Group, Stack } from '@mantine/core';
import type { ReactNode } from 'react';
import { WORK, WorkIcon } from './icons';
import { Lines, TextLink } from './lines';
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

/** A move: what it does as its icon, and what else there is to say of it. */
export function Moved({
  work,
  name = work.title,
  note = work.note,
}: {
  work: Work;
  name?: ReactNode;
  note?: string | null;
}) {
  return (
    <Group gap="xs" wrap="nowrap" align="flex-start">
      <Box flex="none" mt={2}>
        <WorkIcon does={work.does} />
      </Box>
      <div>
        <Name>{name}</Name>
        {note && <Note>{note}</Note>}
      </div>
    </Group>
  );
}

/** A move where the thing `on` is on the screen: by who makes it, and by what
    it is on when that is another thing. */
function MoveOn({ work, on }: { work: Work; on: string }) {
  const who = MOVERS.find(([mover]) => mover === work.mover)?.[1];
  const act = work.does === 'wait' ? who : `${who}: ${WORK[work.does].says.toLowerCase()}`;
  const own = work.question === on || work.title === on;
  const name = own ? act : work.title;
  // The place of a move is on the screen already.
  const rest = work.note === work.place ? null : work.note;
  return (
    <Moved
      work={work}
      name={work.mover === 'owner' ? <TextLink to={workAddress(work)}>{name}</TextLink> : name}
      note={own ? rest : [act, rest].filter(Boolean).join(', ')}
    />
  );
}

/** The findings and moves of the thing `on`: a question by its key, a topic by
    its name, the terms file by its path. */
export function Concerns({ rows, on }: { rows: Row[]; on: string }) {
  const { work } = useRecords().page.waiting;
  return (
    rows.length > 0 && (
      <Stack gap="xs">
        {rows.map((row) => {
          const move = work.find((w) => w.line.text === row.text);
          return move ? (
            <MoveOn key={row.text} work={move} on={on} />
          ) : (
            <Lines key={row.text} rows={[row]} />
          );
        })}
      </Stack>
    )
  );
}
