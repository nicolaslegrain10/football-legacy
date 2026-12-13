import { defineConfig, devices } from '@playwright/test';

// Ports are configurable so that several worktrees can run their E2E at the
// same time (tools/e2e.sh picks free ports). Servers are never reused: an
// already running bridge or Vite may serve another branch's code, so a busy
// port makes Playwright fail with an explicit message instead.
const bridgePort = Number(process.env.FL_E2E_BRIDGE_PORT ?? 7878);
const vitePort = Number(process.env.FL_E2E_VITE_PORT ?? 5173);

// E2E tests of the web UI against the real Rust engine through the dev bridge.
// They do NOT exercise the Tauri runtime (see docs/quality/TEST_STRATEGY.md).
export default defineConfig({
  testDir: './tests',
  timeout: 90_000,
  fullyParallel: false,
  workers: 1,
  reporter: [['list']],
  use: {
    baseURL: `http://localhost:${vitePort}`,
    viewport: { width: 1280, height: 720 },
    screenshot: 'only-on-failure',
    launchOptions: process.env.PW_CHROMIUM_PATH ? { executablePath: process.env.PW_CHROMIUM_PATH } : {},
  },
  projects: [
    {
      name: 'chromium',
      testIgnore: /mobile\.spec\.ts/,
      use: { ...devices['Desktop Chrome'], viewport: { width: 1280, height: 720 } },
    },
    // Touch phone (FOO-13): Chromium with touch events, coarse pointer and a
    // mobile viewport. Not a real Android WebView (see docs/quality/TEST_STRATEGY.md).
    { name: 'mobile', testMatch: /mobile\.spec\.ts/, use: { ...devices['Pixel 7'] } },
  ],
  webServer: [
    {
      command: `cargo run -q --release -p fl-simulation-cli -- serve --port ${bridgePort} --db target/e2e-saves.sqlite`,
      cwd: '../..',
      url: `http://127.0.0.1:${bridgePort}/api/health`,
      reuseExistingServer: false,
      timeout: 600_000,
    },
    {
      command: `pnpm exec vite --port ${vitePort} --strictPort`,
      url: `http://localhost:${vitePort}`,
      env: { FL_BRIDGE_PORT: String(bridgePort) },
      reuseExistingServer: false,
      timeout: 60_000,
    },
  ],
});
