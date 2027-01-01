import { Accordion, Badge, Group } from '@mantine/core';
import type { ReactNode } from 'react';
import { Label } from './type';

/** What is there to read and is not what is read first. */
export function Fold({
  label,
  count,
  children,
}: {
  label: string;
  count?: number;
  children: ReactNode;
}) {
  return (
    count !== 0 && (
      // The sign that opens it stands at the edge of the text.
      <Accordion mx="calc(-1 * var(--mantine-spacing-md))">
        <Accordion.Item value={label}>
          <Accordion.Control>
            <Group gap="xs">
              <Label>{label}</Label>
              {count !== undefined && (
                <Badge variant="default" size="sm">
                  {count}
                </Badge>
              )}
            </Group>
          </Accordion.Control>
          <Accordion.Panel>{children}</Accordion.Panel>
        </Accordion.Item>
      </Accordion>
    )
  );
}
