import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import type { Done, Page, Row } from './record';

async function read<T>(path: string, init?: RequestInit): Promise<T> {
  const answer = await fetch(path, init);
  if (!answer.ok) {
    throw new Error((await answer.text()) || `${answer.status} ${answer.statusText}`);
  }
  return answer.json();
}

const RECORD = ['record'];

/** The whole record, asked again when the window takes the focus. */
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
