import {
  ActionIcon,
  AppShell,
  Badge,
  Burger,
  Button,
  Container,
  Group,
  Indicator,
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

/** What is read, on either screen: one column, as wide as a line is read. */
export function Reading({ children }: { children: ReactNode }) {
  return (
    <Container size="md" py="lg">
      <Stack gap="lg">{children}</Stack>
    </Container>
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
  const { pathname, search } = useLocation();
  // What is picked in the list shows in its place on a small screen.
  useEffect(() => {
    close();
  }, [pathname, search, close]);

  const owed = page.waiting.work.filter((w) => w.mover === 'owner').length;
  const failing = page.check.fails;
  return (
    <AppShell
      header={{ height: BAR }}
      navbar={{ width: 320, breakpoint: 'md', collapsed: { mobile: !listed } }}
      footer={acts ? { height: 64 } : undefined}
    >
      <AppShell.Header>
        <Group h="100%" px="md" gap="xs" wrap="nowrap" justify="space-between">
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
                  rightSection={owed > 0 && <Badge variant="default" size="sm">{owed}</Badge>}
                >
                  Waiting
                </Tabs.Tab>
                <Tabs.Tab value="record">Record</Tabs.Tab>
              </Tabs.List>
            </Tabs>
          </Group>
          <Group gap="xs" wrap="nowrap">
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
            <ActionIcon
              variant="default"
              size="input-sm"
              hiddenFrom="sm"
              aria-label="Search"
              onClick={spotlight.open}
            >
              <Search />
            </ActionIcon>
            <Indicator
              hiddenFrom="sm"
              color="red"
              label={failing}
              size={16}
              offset={4}
              disabled={failing === 0}
              autoContrast
            >
              <ActionIcon variant="default" size="input-sm" aria-label="Check" onClick={check.open}>
                <CheckIcon fails={failing > 0} />
              </ActionIcon>
            </Indicator>
            <Button
              variant="default"
              visibleFrom="sm"
              onClick={check.open}
              leftSection={<CheckIcon fails={failing > 0} />}
              rightSection={
                failing > 0 && (
                  <Badge size="sm" color="red" autoContrast>
                    {failing}
                  </Badge>
                )
              }
            >
              Check
            </Button>
            <ActionIcon
              variant="default"
              size="input-sm"
              hiddenFrom="sm"
              aria-label="Bans"
              onClick={bans.open}
            >
              <Banned />
            </ActionIcon>
            <Button
              variant="default"
              visibleFrom="sm"
              onClick={bans.open}
              leftSection={<Banned />}
            >
              Bans
            </Button>
          </Group>
        </Group>
      </AppShell.Header>
      <AppShell.Navbar>
        <ScrollArea h="100%" p="xs">
          {list}
        </ScrollArea>
      </AppShell.Navbar>
      <AppShell.Main>{children}</AppShell.Main>
      {acts && <AppShell.Footer>{acts}</AppShell.Footer>}
      <Check opened={checked} onClose={check.close} />
      <Bans opened={banned} onClose={bans.close} />
    </AppShell>
  );
}
