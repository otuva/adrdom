import { Box, Loader } from '@mantine/core';
import { useDebouncedValue } from '@mantine/hooks';
import { Spotlight } from '@mantine/spotlight';
import { useState } from 'react';
import { useNavigate } from 'react-router';
import { useShow } from './api';
import { Search as Glass } from './icons';
import { addressOf, useRecords } from './records';
import type { Row } from './record';
import { Body } from './type';

function Found({ row }: { row: Row }) {
  const { held } = useRecords();
  const navigate = useNavigate();
  const at = 'thing' in row ? held.get(row.thing.key) : undefined;
  if ('thing' in row && at) {
    return (
      <Spotlight.Action
        label={row.thing.name}
        description={[row.kind === 'word' && row.word, row.thing.says ?? row.thing.status?.text]
          .filter(Boolean)
          .join(' · ')}
        onClick={() => navigate(addressOf(at))}
      />
    );
  }
  return (
    <Box px="md" py={4}>
      <Body>{row.text}</Body>
    </Box>
  );
}

/** The search of the page: what `adr show` prints for the words. */
export function Search() {
  const [query, setQuery] = useState('');
  const [words] = useDebouncedValue(query.trim(), 200);
  const { data, error, isFetching } = useShow(words);
  return (
    <Spotlight.Root
      query={query}
      onQueryChange={setQuery}
      tagsToIgnore={[]}
      scrollable
      maxHeight="70dvh"
      size="lg"
    >
      <Spotlight.Search
        placeholder="Words, a heading, a term or an identifier"
        leftSection={<Glass />}
        rightSection={isFetching && <Loader size="xs" />}
      />
      <Spotlight.ActionsList>
        {words !== '' && data?.map((row, i) => <Found key={i} row={row} />)}
        {error && <Spotlight.Empty>{error.message}</Spotlight.Empty>}
      </Spotlight.ActionsList>
    </Spotlight.Root>
  );
}
