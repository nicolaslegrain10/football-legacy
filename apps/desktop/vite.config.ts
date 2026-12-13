import { defineConfig } from 'vitest/config';
import react from '@vitejs/plugin-react';

// In the browser the UI talks to `football-legacy-sim serve` through /api.
// Inside Tauri it uses IPC instead (see src/engine/client.ts).
export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: {
    port: 5173,
    strictPort: true,
    // FL_BRIDGE_PORT lets the E2E of several worktrees run side by side.
    proxy: { '/api': `http://127.0.0.1:${process.env.FL_BRIDGE_PORT ?? 7878}` },
  },
  build: { target: 'es2022', chunkSizeWarningLimit: 2000 },
  test: { environment: 'jsdom', include: ['src/**/*.test.{ts,tsx}'] },
});
