import { defineConfig } from '@playwright/test';

const port = 4328;
export default defineConfig({
  testDir: 'tests',
  workers: 1,
  use: {
    baseURL: `http://127.0.0.1:${port}/`,
    launchOptions: {
      executablePath: process.env.CHROMIUM_PATH,
      args: ['--enable-unsafe-swiftshader', '--disable-features=Vulkan'],
    },
  },
  webServer: {
    command: `npm run preview -- --ignore-lock --host 127.0.0.1 --port ${port}`,
    port,
  },
});
