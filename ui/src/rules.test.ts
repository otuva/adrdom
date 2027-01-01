import mantine from '@mantine/core/styles.css?raw';
import { expect, it } from 'vitest';

// The page writes no style and no component Mantine has, and leaves out the
// parts of Mantine that compute what the tool computes: a difference between
// texts, the words a search found.
const styles = import.meta.glob('./**/*.{css,scss,less}');
const sources = import.meta.glob<string>(['./**/*.{ts,tsx}', '!./**/*.test.*'], {
  query: '?raw',
  import: 'default',
  eager: true,
});

it('holds no style of its own', () => {
  expect(Object.keys(styles)).toEqual([]);
  for (const [file, text] of Object.entries(sources)) {
    expect(text, file).not.toMatch(/\b(style|styles|className|classNames)=/);
  }
});

it('leaves the computing to the tool', () => {
  for (const [file, text] of Object.entries(sources)) {
    expect(text, file).not.toMatch(/<(Diff|Highlight)\b|highlightQuery|<Spotlight\s/);
  }
});

it('takes every text from type.tsx and every icon from icons.tsx', () => {
  for (const [file, text] of Object.entries(sources)) {
    if (file !== './type.tsx') {
      expect(text, file).not.toMatch(/<(Text|Title)\b/);
      expect(text, file).not.toMatch(/\b(size="h\d"|fz=|fw=)/);
    }
    if (file !== './icons.tsx') {
      expect(text, file).not.toMatch(/@tabler\/icons-react/);
    }
  }
});

it('names no variable Mantine does not have', () => {
  for (const [file, text] of Object.entries(sources)) {
    for (const [name] of text.matchAll(/--mantine-[a-z0-9-]+/g)) {
      expect(mantine.includes(`${name}:`), `${file} ${name}`).toBe(true);
    }
  }
});
