import { defineConfig, devices } from '@playwright/test';

// E2E tests of the web UI against the real Rust engine through the dev bridge.
// They do NOT exercise the Tauri runtime (see docs/quality/TEST_STRATEGY.md).
export default defineConfig({
  testDir: './tests',
  timeout: 90_000,
  fullyParallel: false,
  workers: 1,
  reporter: [['list']],
  use: {
    baseURL: 'http://localhost:5173',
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
      command:
        'cargo run -q --release -p fl-simulation-cli -- serve --port 7878 --db target/e2e-saves.sqlite',
      cwd: '../..',
      url: 'http://127.0.0.1:7878/api/health',
      reuseExistingServer: true,
      timeout: 600_000,
    },
    {
      command: 'pnpm exec vite --port 5173',
      url: 'http://localhost:5173',
      reuseExistingServer: true,
      timeout: 60_000,
    },
  ],
});
