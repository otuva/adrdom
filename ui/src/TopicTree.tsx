import { ActionIcon, Box, Group, Tree, useTree, type TreeNodeData } from '@mantine/core';
import { useEffect, useMemo, useRef, useState } from 'react';
import { Closed, Opened } from './icons';
import { Listed, ListRow } from './lines';
import { topicAddress } from './records';
import type { Row, Topic } from './record';

type Entry = Extract<Row, { kind: 'entry' }>;

/** The rows of the tree, each under the row it stands on. A question that
    stands on two is there twice, so a node goes by its place. */
function nest(rows: Entry[]) {
  const roots: TreeNodeData[] = [];
  const above: (TreeNodeData & { children: TreeNodeData[] })[] = [];
  rows.forEach((row, i) => {
    const node = { value: String(i), label: row.thing.name, children: [] };
    (above[row.depth - 1]?.children ?? roots).push(node);
    above.length = row.depth;
    above[row.depth] = node;
  });
  return roots;
}

/** The places of the rows above the row at `place`. */
function over(rows: Entry[], place: number) {
  const above: number[] = [];
  let depth = rows[place]?.depth ?? 0;
  for (let i = place - 1; i >= 0 && depth > 0; i--) {
    if (rows[i].depth < depth) {
      depth = rows[i].depth;
      above.push(i);
    }
  }
  return above;
}

/** The questions of a topic, each under what it stands on, every one open;
    a question reached from elsewhere opens what was closed over it. */
export function TopicTree({ topic, picked }: { topic: Topic; picked?: string }) {
  const rows = useMemo(() => topic.tree.filter((row) => row.kind === 'entry'), [topic]);
  const data = useMemo(() => nest(rows), [rows]);
  const first = rows.findIndex((row) => row.thing.key === picked);
  const [closed, setClosed] = useState<string[]>([]);
  const tree = useTree({
    expandedState: Object.fromEntries(rows.map((_, i) => [i, !closed.includes(String(i))])),
    onExpandedStateChange: (now) => setClosed(Object.keys(now).filter((place) => !now[place])),
  });
  const root = useRef<HTMLUListElement>(null);
  useEffect(() => {
    const above = over(rows, first);
    setClosed((now) => now.filter((place) => !above.includes(Number(place))));
  }, [first, rows]);
  useEffect(() => {
    root.current?.querySelector(`[data-value="${first}"]`)?.scrollIntoView({ block: 'nearest' });
  }, [first]);

  return (
    <Tree
      ref={root}
      aria-label="Questions"
      data={data}
      tree={tree}
      withLines
      expandOnClick={false}
      renderNode={({ node, expanded, hasChildren, elementProps }) => {
        const { thing } = rows[Number(node.value)];
        return (
          <Group {...elementProps} gap={0} wrap="nowrap" align="flex-start">
            {hasChildren ? (
              <ActionIcon
                variant="transparent"
                c="inherit"
                size="sm"
                mt={6}
                tabIndex={-1}
                aria-label={expanded ? 'Close' : 'Open'}
                onClick={() => tree.toggleExpanded(node.value)}
              >
                {expanded ? <Opened /> : <Closed />}
              </ActionIcon>
            ) : (
              <Box w={22} flex="none" />
            )}
            <ListRow
              to={`${topicAddress(topic)}/${encodeURIComponent(thing.key)}`}
              picked={thing.key === picked}
              px={6}
            >
              <Listed thing={thing} />
            </ListRow>
          </Group>
        );
      }}
    />
  );
}
