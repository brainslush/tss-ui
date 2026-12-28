import { defineConfig } from "@playwright/test";

const port = Number(process.env.E2E_PORT ?? 3210);

export default defineConfig({
  testDir: ".",
  testMatch: "*.spec.ts",
  outputDir: "../target/e2e-results",
  reporter: "list",
  use: { baseURL: `http://127.0.0.1:${port}`, trace: "retain-on-failure" },
  projects: [{ name: "chromium", use: { browserName: "chromium" } }],
  webServer: {
    // Built by `mise run e2e`.
    command: "node serve.mjs ../target/gallery",
    url: `http://127.0.0.1:${port}/static.html`,
    env: { E2E_PORT: String(port) },
    reuseExistingServer: false,
  },
});
