import { Drawer, Stack } from '@mantine/core';
import type { ReactNode } from 'react';
import { Heading } from './type';

/** What opens over the page from its right side. */
export function Panel({
  name,
  opened,
  onClose,
  children,
}: {
  name: string;
  opened: boolean;
  onClose: () => void;
  children: ReactNode;
}) {
  return (
    <Drawer
      opened={opened}
      onClose={onClose}
      position="right"
      size="lg"
      title={<Heading>{name}</Heading>}
    >
      <Stack gap="lg">{children}</Stack>
    </Drawer>
  );
}
