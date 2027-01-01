import { MantineProvider, NavLink, createTheme } from '@mantine/core';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';

const theme = createTheme({
  cursorType: 'pointer',
  components: {
    // The item picked in a list, as the tree marks it: the filled color is
    // left to the act of the view.
    NavLink: NavLink.extend({
      defaultProps: { variant: 'filled', fz: 'sm', lh: 'sm', bdrs: 'md' },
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
