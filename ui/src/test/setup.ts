import { cleanup } from '@testing-library/react';
import { afterEach, vi } from 'vitest';

// What jsdom lacks and the components ask for. Every width matches: the
// tests see the wide screen.
window.matchMedia = (query) =>
  ({
    matches: query.includes('min-width'),
    media: query,
    onchange: null,
    addEventListener: () => {},
    removeEventListener: () => {},
    addListener: () => {},
    removeListener: () => {},
    dispatchEvent: () => false,
  }) as MediaQueryList;
window.ResizeObserver = class {
  observe() {}
  unobserve() {}
  disconnect() {}
};
// A browser answers a scroll with a promise.
window.scrollTo = (() => Promise.resolve()) as typeof window.scrollTo;
Element.prototype.scrollIntoView = (() =>
  Promise.resolve()) as typeof Element.prototype.scrollIntoView;
Object.defineProperty(document, 'fonts', {
  value: { addEventListener: () => {}, removeEventListener: () => {} },
});

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});
