import {
  ActionIcon,
  AppShell,
  Badge,
  Box,
  Burger,
  Button,
  Container,
  Flex,
  Group,
  Input,
  Kbd,
  ScrollArea,
  Stack,
  Tabs,
} from '@mantine/core';
import { useDisclosure } from '@mantine/hooks';
import { spotlight } from '@mantine/spotlight';
import { useEffect, type ReactNode } from 'react';
import { useLocation, useNavigate } from 'react-router';
import { Bans } from './Bans';
import { Check } from './Check';
import { Banned, CheckIcon, Search } from './icons';
import { useRecords } from './records';

/** The height of the bar at the top, which a screen of panes leaves out. */
export const BAR = 56;

/** The sides of a tab: as a row of the list under it has them, and less on a
    small screen, where the whole of the bar has to fit. */
const TAB = { base: 'xs', sm: 'sm' };

/** What is read, on either screen: one column, as wide as a line is read. */
export function Reading({ children }: { children: ReactNode }) {
  return (
    <Container size="md" py="lg">
      <Stack gap="lg">{children}</Stack>
    </Container>
  );
}

type Opens = { icon: ReactNode; says: string; onClick: () => void };

/** What opens from the bar, by its icon where the bar has no room for more. */
function BarIcon({ icon, says, onClick }: Opens) {
  return (
    <ActionIcon
      variant="default"
      size="input-sm"
      hiddenFrom="sm"
      aria-label={says}
      onClick={onClick}
    >
      {icon}
    </ActionIcon>
  );
}

function BarButton({ icon, says, count = 0, onClick }: Opens & { count?: number }) {
  return (
    <>
      <BarIcon icon={icon} says={says} onClick={onClick} />
      <Button
        variant="default"
        visibleFrom="sm"
        leftSection={icon}
        rightSection={count > 0 && <Badge>{count}</Badge>}
        onClick={onClick}
      >
        {says}
      </Button>
    </>
  );
}

/** The frame of both screens: the bar, the list on the left, the acts below. */
export function Shell({
  screen,
  list,
  acts,
  children,
}: {
  screen: 'waiting' | 'record';
  list: ReactNode;
  acts?: ReactNode;
  children: ReactNode;
}) {
  const { page } = useRecords();
  const [listed, { toggle, close }] = useDisclosure();
  const [checked, check] = useDisclosure();
  const [banned, bans] = useDisclosure();
  const navigate = useNavigate();
  const { key: visit } = useLocation();
  // What is picked in the list shows in its place on a small screen, the one
  // that was there as well.
  useEffect(() => {
    close();
  }, [visit, close]);

  const owed = page.waiting.work.filter((w) => w.mover === 'owner').length;
  const failing = page.check.fails;
  return (
    <AppShell
      header={{ height: BAR }}
      navbar={{ width: 320, breakpoint: 'md', collapsed: { mobile: !listed } }}
      footer={acts ? { height: 64 } : undefined}
    >
      <AppShell.Header>
        <Group h="100%" ps="xs" pe="md" gap="xs" wrap="nowrap" justify="space-between">
          <Group h="100%" gap="xs" wrap="nowrap">
            <Burger opened={listed} onClick={toggle} hiddenFrom="md" size="sm" aria-label="List" />
            <Tabs
              h="100%"
              value={screen}
              onChange={(to) => navigate(to === 'waiting' ? '/waiting' : '/record')}
            >
              <Tabs.List h="100%" miw="max-content">
                <Tabs.Tab
                  value="waiting"
                  px={TAB}
                  rightSection={owed > 0 && <Badge>{owed}</Badge>}
                >
                  Waiting
                </Tabs.Tab>
                <Tabs.Tab value="record" px={TAB}>
                  Record
                </Tabs.Tab>
              </Tabs.List>
            </Tabs>
          </Group>
          <Flex gap={{ base: 6, sm: 'xs' }}>
            <Input
              component="button"
              pointer
              visibleFrom="sm"
              w={260}
              leftSection={<Search />}
              rightSection={<Kbd size="xs">Ctrl K</Kbd>}
              rightSectionWidth={64}
              onClick={spotlight.open}
            >
              Search
            </Input>
            <BarIcon icon={<Search />} says="Search" onClick={spotlight.open} />
            <BarButton
              icon={<CheckIcon fails={failing > 0} />}
              says="Check"
              count={failing}
              onClick={check.open}
            />
            <BarButton icon={<Banned />} says="Bans" onClick={bans.open} />
          </Flex>
        </Group>
      </AppShell.Header>
      <AppShell.Navbar>
        <ScrollArea h="100%">
          <Box p="xs">{list}</Box>
        </ScrollArea>
      </AppShell.Navbar>
      <AppShell.Main>{children}</AppShell.Main>
      {acts && <AppShell.Footer>{acts}</AppShell.Footer>}
      <Check opened={checked} onClose={check.close} />
      <Bans opened={banned} onClose={bans.close} />
    </AppShell>
  );
}
