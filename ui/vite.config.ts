import react from '@vitejs/plugin-react';
import { defineConfig } from 'vitest/config';

// The page is three files of fixed names: the binary holds them
// (src/commands/serve/mod.rs).
export default defineConfig({
  plugins: [react()],
  build: {
    outDir: '../assets/page',
    emptyOutDir: true,
    cssCodeSplit: false,
    // The fonts go into app.css.
    assetsInlineLimit: Number.MAX_SAFE_INTEGER,
    modulePreload: false,
    license: { fileName: 'licenses.md' },
    chunkSizeWarningLimit: 1000,
    rolldownOptions: {
      output: {
        codeSplitting: false,
        entryFileNames: 'app.js',
        assetFileNames: 'app[extname]',
      },
    },
  },
  test: {
    environment: 'jsdom',
    setupFiles: './src/test/setup.ts',
    // A style sheet is read as it is: rules.test.ts looks names up in it.
    css: true,
  },
});
