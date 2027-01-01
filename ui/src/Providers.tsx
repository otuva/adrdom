import {
  Accordion,
  Anchor,
  Badge,
  InputWrapper,
  MantineProvider,
  NavLink,
  Tabs,
  createTheme,
  rem,
  type CSSVariablesResolver,
} from '@mantine/core';
import { Spotlight } from '@mantine/spotlight';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';

/** The item picked in a list. */
const PICKED = 'light-dark(var(--mantine-color-gray-1), var(--mantine-color-dark-5))';

const theme = createTheme({
  cursorType: 'pointer',
  fontFamily: "'Inter Variable', system-ui, sans-serif",
  fontSizes: { xs: rem(12), sm: rem(13), md: rem(15) },
  fontWeights: { medium: '550' },
  headings: { fontWeight: '600' },
  // Blue is left to the option picked and to the act of the view.
  components: {
    Accordion: Accordion.extend({ defaultProps: { chevronPosition: 'left', variant: 'filled' } }),
    AccordionControl: Accordion.Control.extend({ defaultProps: { bdrs: 'md' } }),
    Anchor: Anchor.extend({ defaultProps: { c: 'inherit', underline: 'hover' } }),
    // A count, or a word the tool prints, which is in lower case.
    Badge: Badge.extend({
      defaultProps: {
        variant: 'default',
        size: 'md',
        tt: 'none',
        fw: 'var(--mantine-font-weight-medium)',
      },
    }),
    // What is said of a field is a note, as of anything else.
    InputWrapper: InputWrapper.extend({
      vars: () => ({
        label: {},
        error: {},
        success: {},
        description: { '--input-description-size': 'var(--mantine-font-size-xs)' },
      }),
    }),
    Tabs: Tabs.extend({
      // The bar draws the one line under the tabs.
      vars: () => ({
        root: { '--tabs-color': 'var(--mantine-color-bright)', '--tab-border-color': 'transparent' },
      }),
    }),
    NavLink: NavLink.extend({
      defaultProps: { variant: 'filled', bdrs: 'md', py: 6 },
      vars: () => ({
        root: {
          '--nl-bg': PICKED,
          '--nl-hover': PICKED,
          '--nl-color': 'var(--mantine-color-bright)',
        },
        children: {},
      }),
    }),
    // The search marks the row it is on as a list does: in Mantine it is filled
    // with the primary color.
    SpotlightAction: Spotlight.Action.extend({
      defaultProps: {
        __vars: {
          '--mantine-primary-color-filled': PICKED,
          '--mantine-primary-color-contrast': 'var(--mantine-color-bright)',
        },
      },
    }),
  },
});

/** What is read after the rest: a step back, and dark enough to read. */
const quiet: CSSVariablesResolver = () => ({
  variables: {},
  light: { '--mantine-color-dimmed': 'var(--mantine-color-gray-7)' },
  dark: { '--mantine-color-dimmed': 'var(--mantine-color-dark-1)' },
});

/** What the page and its tests stand in. */
export function Providers({ test, children }: { test?: boolean; children: ReactNode }) {
  // A server that is gone stays gone until the owner starts it again.
  const [client] = useState(() => new QueryClient({ defaultOptions: { queries: { retry: false } } }));
  return (
    <MantineProvider
      theme={theme}
      cssVariablesResolver={quiet}
      defaultColorScheme="auto"
      env={test ? 'test' : 'default'}
    >
      <QueryClientProvider client={client}>{children}</QueryClientProvider>
    </MantineProvider>
  );
}
