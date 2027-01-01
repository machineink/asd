import { defineConfig, devices } from "@playwright/test";

// CHROMIUM names a browser that is already there, for machines that cannot download one.
const launchOptions = process.env.CHROMIUM ? { executablePath: process.env.CHROMIUM } : {};

export default defineConfig({
  testDir: "test",
  fullyParallel: true,
  forbidOnly: !!process.env.CI,
  retries: 0,
  reporter: process.env.CI ? [["list"], ["html", { open: "never" }]] : "list",
  use: { trace: "retain-on-failure", locale: "en-GB", timezoneId: "Europe/Dublin" },
  projects: [
    { name: "chromium", use: { ...devices["Desktop Chrome"], launchOptions } },
    { name: "webkit", use: devices["Desktop Safari"] },
  ],
});
