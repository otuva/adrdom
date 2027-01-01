import { focusManager, useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import type { Done, Page, Row } from './record';

async function read<T>(path: string, init?: RequestInit): Promise<T> {
  const answer = await fetch(path, init);
  if (!answer.ok) {
    throw new Error((await answer.text()) || `${answer.status} ${answer.statusText}`);
  }
  return answer.json();
}

const RECORD = ['record'];

// The query library asks again when the tab is shown. A window beside the
// terminal never hides, so the focus counts as well.
focusManager.setEventListener((back) => {
  const on = () => back();
  window.addEventListener('visibilitychange', on);
  window.addEventListener('focus', on);
  return () => {
    window.removeEventListener('visibilitychange', on);
    window.removeEventListener('focus', on);
  };
});

/** The whole record, asked again when the owner comes back to the page. */
export function usePage() {
  return useQuery({ queryKey: RECORD, queryFn: () => read<Page>('/api/record') });
}

/** What `adr show '<words>'` prints. */
export function useShow(words: string) {
  return useQuery({
    queryKey: ['show', words],
    queryFn: () => read<Row[]>(`/api/show?q=${encodeURIComponent(words)}`),
    enabled: words !== '',
  });
}

export type Act =
  | { path: '/api/approve'; file: string; entry?: string }
  | { path: '/api/answer'; id: string; version: string; answer: string }
  | { path: '/api/ban'; phrases: string; term?: string }
  | { path: '/api/unban'; phrases: string };

/** An owner's act. It settles once the page holds the record the act left. */
export function useAct(token: string) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: async ({ path, ...act }: Act) => {
      const done = await read<Done>(path, {
        method: 'POST',
        headers: { 'X-Adr-Token': token },
        body: JSON.stringify(act),
      });
      await client.refetchQueries({ queryKey: RECORD });
      return done;
    },
  });
}
