// Telas do Eng Launcher. `pnpm build` gera `dist/`, que o Tauri (apps/desktop) embute no executável.
import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';

export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  server: { port: 5174, strictPort: true },
  build: { target: 'es2021', outDir: 'dist', emptyOutDir: true },
  test: { environment: 'node' },
});
