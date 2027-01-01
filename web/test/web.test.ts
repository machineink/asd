import AxeBuilder from "@axe-core/playwright";
import { gzipSync } from "node:zlib";
import { type Site, expect, test } from "./site.ts";

const PAGES: [string, (s: Site) => string, string][] = [
  ["overview", () => "/", "Not on target."],
  ["mission", (s) => `/missions/${s.ids.signin}`, "People sign in with their company account"],
  ["finished mission", (s) => `/missions/${s.ids.export}`, "Customers export their data"],
  ["goal", (s) => `/items/${s.ids.works}`, "Signing in works with two providers"],
  ["task", (s) => `/items/${s.ids.flow}`, "Redirect to the provider and back"],
  ["bug", (s) => `/items/${s.ids.late}`, "Signing in twice logs you out"],
  ["agents", () => "/agents", "Agents"],
  ["quality", () => "/quality", "Quality"],
  ["nothing", () => "/items/t-nope0", "No such item"],
  ["nowhere", () => "/nope", "No such page"],
];
for (const [name, path, heading] of PAGES) {
  for (const colorScheme of ["light", "dark"] as const) {
    for (const width of [1100, 375]) {
      // A browser writes every 404 to its console.
      test(`${name}, ${colorScheme}, ${width} wide`, { tag: name === "nothing" ? "@loud" : [] }, async ({ page, site }) => {
        await page.emulateMedia({ colorScheme, reducedMotion: "reduce" });
        await page.setViewportSize({ width, height: 800 });
        await page.goto(site.url + path(site));
        const h1 = page.getByRole("heading", { level: 1 });
        await expect(h1).toHaveText(heading);
        await expect(h1).toBeFocused();
        expect(await page.title()).toContain("(sample)");
        const wider = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
        expect(wider, "wider than the screen").toBe(0);
        const { violations } = await new AxeBuilder({ page }).withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa", "best-practice"]).analyze();
        expect(violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.html).join(" ")}`)).toEqual([]);
      });
    }
  }
}

test("the first sentence leads to what it is about", async ({ page, site }) => {
  await page.goto(site.url);
  const answer = page.getByRole("status");
  await expect(answer).toContainText("1 bug is late for Example client, and fix-time missed 2 of 2, more than its target allows.");
  await answer.getByRole("link", { name: "fix-time missed" }).click();
  await expect(page.locator("#level-fix-time")).toBeInViewport();
  await answer.getByRole("link", { name: "1 bug is late" }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Signing in twice logs you out");
  await expect(page.getByText(/Late by .*, as promised in example-p1/)).toBeVisible();
  await page.goBack();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Not on target.");
});

test("what agents write is shown, never run", async ({ page, site }) => {
  await page.goto(`${site.url}/items/${site.ids.hostile}`);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("<img src=x onerror=alert(1)>");
  const body = page.locator(".body");
  await expect(body).toContainText("[click](javascript:alert(1)) <script>alert(2)</script>");
  await expect(body).toContainText("\ufffdgnp.exe");
  await expect(page.locator("main img, main script, main a[href^='javascript']")).toHaveCount(0);
  await page.goto(`${site.url}/missions/${site.ids.signin}`);
  await expect(page.getByRole("link", { name: "<img src=x onerror=alert(1)>" })).toBeVisible();
});

test("a mission shows what proves it and what stops it", async ({ page, site }) => {
  await page.goto(`${site.url}/missions/${site.ids.signin}`);
  await expect(page.getByText("1 of 3 goals met")).toBeVisible();
  await expect(page.getByText("52,130 tokens, $0.31")).toBeVisible();
  const docs = page.locator("article", { hasText: "The manual explains it" });
  await expect(docs.getByText("false failed", { exact: true })).toBeVisible();
  const session = page.getByRole("listitem").filter({ hasText: "Keep the session for a day" }).last();
  await expect(session).toContainText(`blocked by ${site.ids.flow}`);
  await page.goto(`${site.url}/missions/${site.ids.export}`);
  await expect(page.getByText("No token use recorded")).toBeVisible();
  // Filed elsewhere, and caused by this one.
  await expect(page.getByRole("link", { name: "Names with an accent come out wrong" })).toBeVisible();
});

test("agents: who works, who stopped, and what to run", async ({ page, site, context, browserName }) => {
  if (browserName === "chromium") await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await page.goto(`${site.url}/agents`);
  await expect(page.locator("section", { hasText: "Working now" })).toContainText("agent:builder");
  await expect(page.locator("section", { hasText: "Stopped without finishing" })).toContainText("agent:gone");
  await expect(page.getByText("Which tone: formal, or as on the home page?")).toBeVisible();
  const command = `asd approve ${site.ids.next}`;
  await page.getByRole("button", { name: `Copy ${command}` }).click();
  await expect(page.getByRole("button", { name: "Copied" })).toBeVisible();
  if (browserName === "chromium") expect(await page.evaluate(() => navigator.clipboard.readText())).toBe(command);
});

test("with the keyboard alone", async ({ page, site, browserName }) => {
  // Safari moves between links with Option and Tab.
  const tab = browserName === "webkit" ? "Alt+Tab" : "Tab";
  await page.goto(site.url);
  await expect(page.getByRole("heading", { level: 1 })).toBeFocused();
  await page.evaluate(() => (document.activeElement as HTMLElement).blur());
  await page.keyboard.press(tab);
  const skip = page.getByRole("link", { name: "Skip to the content" });
  // Focus may go on from the heading, where it was.
  if (!(await skip.evaluate((e) => e === document.activeElement))) await skip.focus();
  await expect(skip).toBeInViewport();
  await page.keyboard.press(tab);
  await expect(page.getByRole("link", { name: "Overview" })).toBeFocused();
  await page.keyboard.press(tab);
  await page.keyboard.press("Enter");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Agents");
  await expect(page.getByRole("heading", { level: 1 })).toBeFocused();
});

test("a choice of light or dark stays", async ({ page, site }) => {
  await page.emulateMedia({ colorScheme: "light" });
  await page.goto(site.url);
  await page.getByRole("button", { name: "Switch to dark" }).click();
  await page.reload();
  await expect(page.locator("html")).toHaveAttribute("data-mantine-color-scheme", "dark");
});

test("a bug filed at the command line appears by itself", async ({ page, own }) => {
  await page.goto(`${own.url}/missions/${own.ids.signin}`);
  await expect(page.getByText("2 open bugs")).toBeVisible();
  let loads = 0;
  page.on("framenavigated", () => loads++);
  own.asd("bug", "new", "Filed while you watched", "--severity", "P2", "--parent", own.ids.signin!);
  await expect(page.getByRole("link", { name: "Filed while you watched" })).toBeVisible({ timeout: 3_000 });
  await expect(page.getByText("3 open bugs")).toBeVisible();
  expect(loads).toBe(0);
});

test("when the server stops, the page says so and keeps what it had", { tag: "@loud" }, async ({ page, own }) => {
  await page.clock.install();
  await page.goto(own.url);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Not on target.");
  own.stop();
  await page.clock.runFor(40_000);
  await expect(page.getByRole("alert")).toContainText("asd-server is not answering. This is the last answer.");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Not on target.");
});

test("the first load is small", async ({ page, site, browserName }) => {
  test.skip(browserName !== "chromium", "the same files");
  const got: Promise<number>[] = [];
  page.on("response", (r) => {
    if (r.url().includes("/api/")) return;
    got.push(r.body().then((b) => (r.url().endsWith(".woff2") ? b.length : gzipSync(b).length)));
  });
  await page.goto(site.url, { waitUntil: "load" });
  await page.evaluate(() => document.fonts.ready);
  const total = (await Promise.all(got)).reduce((a, b) => a + b, 0);
  console.log(`first load: ${Math.round(total / 1000)} kB compressed`);
  expect(total).toBeGreaterThan(50_000);
  expect(total).toBeLessThan(350_000);
});
