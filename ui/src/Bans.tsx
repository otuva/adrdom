import { Button, Divider, Group, Select, Stack, Textarea } from '@mantine/core';
import { useState } from 'react';
import { useAct, type Act } from './api';
import { Words } from './lines';
import { Nothing } from './notices';
import { Outcome } from './Outcome';
import { Panel } from './Panel';
import { useRecords } from './records';
import { Body, Label, Note } from './type';

/** The phrases typed, and the act on them. */
function Phrases({ act }: { act: ReturnType<typeof useAct> }) {
  const { page } = useRecords();
  const [phrases, setPhrases] = useState('');
  const [term, setTerm] = useState<string | null>(null);
  const terms = page.terms?.entries.filter((entry) => entry.takes_ban) ?? [];
  const empty = phrases.trim() === '';

  const run = async (one: Act) => {
    const done = await act.mutateAsync(one);
    // A line that did nothing is named by its number, and a phrase in use by
    // where it stands: the text typed stays to be read beside it.
    if (done.rows.every((row) => row.kind === 'event')) {
      setPhrases('');
      setTerm(null);
    }
  };

  return (
    <Stack gap="sm">
      <Textarea
        label={<Label>Phrases</Label>}
        description="One phrase a line"
        placeholder="A phrase to ban"
        autosize
        minRows={2}
        maxRows={8}
        value={phrases}
        onChange={(event) => setPhrases(event.currentTarget.value)}
      />
      {terms.length > 0 && (
        <Select
          label={<Label>Related term (optional)</Label>}
          description="Shown beside the ban in the list"
          placeholder="No term"
          data={terms.map((entry) => entry.name)}
          value={term}
          onChange={setTerm}
          searchable
          clearable
          nothingFoundMessage="No such term"
        />
      )}
      <Group justify="flex-end">
        <Button
          loading={act.isPending}
          disabled={empty}
          onClick={() => run({ path: '/api/ban', phrases, term: term ?? undefined })}
        >
          Ban
        </Button>
      </Group>
    </Stack>
  );
}

/** What `adr show --bans` prints, each ban with the act that lifts it, and the
    act that bans. */
export function Bans({ opened, onClose }: { opened: boolean; onClose: () => void }) {
  const { bans, token } = useRecords().page;
  const act = useAct(token);
  return (
    <Panel name="Bans" opened={opened} onClose={onClose}>
      <Outcome act={act} nothing="Already banned" />
      {bans.nothing && <Nothing says={bans.nothing.text} />}
      {bans.banned.length > 0 && (
        <Stack gap="sm">
          {bans.banned.map((ban) => (
            <Group key={ban.key} justify="space-between" wrap="nowrap">
              <div>
                <Body>
                  <Words pieces={ban.says} />
                </Body>
                <Note>{ban.name}</Note>
              </div>
              <Button
                variant="default"
                flex="none"
                disabled={act.isPending}
                onClick={() => act.mutate({ path: '/api/unban', hash: ban.key })}
              >
                Unban
              </Button>
            </Group>
          ))}
        </Stack>
      )}
      <Divider />
      <Phrases act={act} />
    </Panel>
  );
}
