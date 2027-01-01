import {
  Accordion,
  Anchor,
  MantineProvider,
  NavLink,
  Tabs,
  createTheme,
  rem,
} from '@mantine/core';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';

const theme = createTheme({
  cursorType: 'pointer',
  fontFamily: "'Inter Variable', system-ui, sans-serif",
  fontSizes: { xs: rem(12), sm: rem(13), md: rem(15) },
  fontWeights: { medium: '550' },
  headings: { fontWeight: '600' },
  // Blue is left to the option picked and to the act of the view.
  components: {
    Accordion: Accordion.extend({ defaultProps: { chevronPosition: 'left', variant: 'filled' } }),
    Anchor: Anchor.extend({ defaultProps: { c: 'inherit', underline: 'hover' } }),
    Tabs: Tabs.extend({
      // The bar draws the one line under the tabs.
      vars: () => ({
        root: { '--tabs-color': 'var(--mantine-color-bright)', '--tab-border-color': 'transparent' },
      }),
    }),
    // The item picked in a list, as the tree marks it.
    NavLink: NavLink.extend({
      defaultProps: { variant: 'filled', bdrs: 'md' },
      vars: () => ({
        root: {
          '--nl-bg': 'light-dark(var(--mantine-color-gray-2), var(--mantine-color-dark-5))',
          '--nl-hover': 'light-dark(var(--mantine-color-gray-2), var(--mantine-color-dark-5))',
          '--nl-color': 'var(--mantine-color-bright)',
        },
        children: {},
      }),
    }),
  },
});

/** What the page and its tests stand in. */
export function Providers({ test, children }: { test?: boolean; children: ReactNode }) {
  // A server that is gone stays gone until the owner starts it again.
  const [client] = useState(() => new QueryClient({ defaultOptions: { queries: { retry: false } } }));
  return (
    <MantineProvider theme={theme} defaultColorScheme="auto" env={test ? 'test' : 'default'}>
      <QueryClientProvider client={client}>{children}</QueryClientProvider>
    </MantineProvider>
  );
}
