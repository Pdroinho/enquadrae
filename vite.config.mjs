import { cpSync, copyFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { defineConfig } from 'vite';

const output = resolve('web-dist');

export default defineConfig({
  root: 'frontend',
  base: './',
  publicDir: false,
  build: { outDir: output, emptyOutDir: true },
  plugins: [{
    name: 'native-overlay-assets',
    closeBundle() {
      for (const file of ['demo.html', 'style.css']) {
        copyFileSync(resolve('ui', file), resolve(output, file));
      }
      cpSync(resolve('ui/assets'), resolve(output, 'assets'), { recursive: true });
    },
  }],
});
