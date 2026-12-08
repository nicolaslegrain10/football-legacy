import { defineConfig } from '@playwright/test';
import base from './playwright.config';

// Acceptance captures only (FOO-14). Same servers as the E2E suite.
export default defineConfig({ ...base, testDir: './recette', reporter: [['list']] });
