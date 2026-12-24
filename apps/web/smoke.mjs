// Browser smoke test of the built web app. Run tools/build-web.sh first, then
// `node apps/web/smoke.mjs [screenshot-folder]` with Playwright installed.
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { extname, join, normalize, sep } from "node:path";
import { fileURLToPath } from "node:url";

// `require` also finds a globally installed Playwright through NODE_PATH.
const { chromium, devices } = createRequire(import.meta.url)("playwright");

const dist = fileURLToPath(new URL("dist", import.meta.url));
const cases = await readFile(new URL("../../tests/behavior/reader_steps.tsv", import.meta.url), "utf8");
const shots = process.argv[2];
const types = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".wasm": "application/wasm" };

const server = createServer(async (request, response) => {
  const path = new URL(request.url, "http://localhost").pathname;
  const file = normalize(join(dist, path === "/" ? "index.html" : path));
  try {
    assert(file.startsWith(dist + sep));
    const body = await readFile(file);
    response.writeHead(200, { "content-type": types[extname(file)] ?? "application/octet-stream" });
    response.end(body);
  } catch {
    response.writeHead(404).end();
  }
});
await new Promise((done) => server.listen(0, "127.0.0.1", done));
const base = `http://127.0.0.1:${server.address().port}/`;

const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1000, height: 720 } });
const problems = [];
page.on("console", (m) => ["error", "warning"].includes(m.type()) && problems.push(m.text()));
page.on("pageerror", (error) => problems.push(error.message));

const status = () => page.locator("#status").textContent();
const expectStatus = (text) => page.waitForFunction(
  (wanted) => document.querySelector("#status")?.textContent === wanted, text, { timeout: 5000 });
const loaded = () => page.locator(".page img[src]").count();
const settle = () => page.waitForTimeout(400);
const shot = async (name) => shots && page.screenshot({ path: join(shots, `web-${name}.png`) });

try {
  await page.goto(base);
  await page.waitForSelector("#view[data-ready]");
  assert.equal(await page.locator("#view .card").count(), 3);
  await page.getByRole("searchbox", { name: "Search titles" }).fill("hujan");
  assert.deepEqual(await page.locator("#view .card").allTextContents(), ["Hujan di AtapRustoon"]);
  await page.getByRole("searchbox").fill("");
  await shot("browse");

  await page.getByRole("link", { name: /The Paper Lighthouse/ }).click();
  await page.getByRole("button", { name: "Add to library" }).click();
  await page.getByRole("button", { name: "Remove from library" }).waitFor();
  await page.getByRole("link", { name: "Chapter 1" }).click();
  await expectStatus("Page 1 of 8");
  assert.equal(await page.locator(".page").count(), 8);
  await settle();
  assert.ok((await loaded()) <= 4, `too many pages decoded at the start: ${await loaded()}`);

  // Scroll a quarter into page 5.
  await page.evaluate(() => {
    for (const i of [1, 2, 3, 4]) document.querySelectorAll(".page")[i].scrollIntoView();
  });
  await settle();
  await page.evaluate(() => {
    const figure = document.querySelectorAll(".page")[4];
    const bar = document.querySelector(".toolbar").offsetHeight;
    window.scrollTo(0, figure.getBoundingClientRect().top + window.scrollY - bar + figure.offsetHeight / 4);
  });
  await expectStatus("Page 5 of 8");
  await settle();
  assert.ok((await loaded()) <= 7, `distant pages were not released: ${await loaded()}`);
  await page.getByRole("button", { name: "Bookmark page" }).click();
  await page.mouse.wheel(0, 1);
  await settle();
  const before = await page.evaluate(() => {
    const figure = document.querySelectorAll(".page")[4];
    return figure.getBoundingClientRect().top / figure.offsetHeight;
  });
  await shot("reader");

  await page.reload();
  await expectStatus("Page 5 of 8");
  await settle();
  const after = await page.evaluate(() => {
    const figure = document.querySelectorAll(".page")[4];
    return figure.getBoundingClientRect().top / figure.offsetHeight;
  });
  assert.ok(Math.abs(before - after) < 0.01, `scroll position moved: ${before} -> ${after}`);
  await page.getByRole("button", { name: "Remove bookmark" }).waitFor();

  await page.keyboard.press("Escape");
  await page.getByRole("link", { name: "Settings" }).click();
  await page.getByLabel("Reading mode").selectOption("Horizontal");
  await page.getByLabel("Direction").selectOption("RightToLeft");
  await page.goto(`${base}#/read/paper-lighthouse/ch1`);
  await expectStatus("Page 5 of 8");
  await page.keyboard.press("ArrowLeft");
  await expectStatus("Page 6 of 8");
  await page.mouse.click(900, 400);
  await expectStatus("Page 5 of 8");
  await page.keyboard.press("End");
  await expectStatus("Page 8 of 8");
  await page.keyboard.press("ArrowLeft");
  await expectStatus("Page 1 of 8");
  assert.match(page.url(), /ch2$/);
  assert.equal(await loaded(), 1);
  await shot("paged");

  await page.goto(`${base}#/history`);
  assert.match(await page.locator("#view .card").textContent(), /Chapter 2, page 1 of 8/);
  await page.goto(`${base}#/library`);
  assert.match(await page.locator("#view .card").textContent(), /The Paper Lighthouse/);
  await page.goto(`${base}#/title/missing`);
  await page.getByRole("alert").filter({ hasText: "not found" }).waitFor();

  // The same cases every platform runs, through the WASM bindings.
  const failures = await page.evaluate(async (text) => {
    const { Session } = await import("./pkg/rustoon_web.js");
    const session = new Session();
    const failed = [];
    for (const line of text.split("\n").filter((l) => l && !l.startsWith("#"))) {
      const [at, count, mode, direction, side, expected] = line.split("\t");
      session.save_settings(JSON.stringify({
        mode: mode === "vertical" ? "Vertical" : "Horizontal",
        direction: direction === "rtl" ? "RightToLeft" : "LeftToRight",
      }));
      const step = JSON.parse(session.step(Number(at), Number(count), side === "right"));
      const actual = step.kind === "page" ? String(step.index) : step.kind.split("_")[0];
      if (actual !== expected) failed.push(`${line} -> ${actual}`);
    }
    return failed;
  }, cases);
  assert.deepEqual(failures, []);

  // A backup made here restores into a clean browser profile.
  await page.goto(`${base}#/settings`);
  const [download] = await Promise.all([
    page.waitForEvent("download"),
    page.getByRole("button", { name: "Save backup" }).click(),
  ]);
  const backupFile = await download.path();
  const clean = await browser.newContext();
  const other = await clean.newPage();
  other.on("console", (m) => ["error", "warning"].includes(m.type()) && problems.push(m.text()));
  await other.goto(`${base}#/settings`);
  await other.waitForSelector("#view[data-ready]");
  await other.getByLabel("Restore backup").setInputFiles(backupFile);
  await other.getByRole("status").filter({ hasText: "Restored 1 titles" }).waitFor();
  await other.goto(`${base}#/library`);
  assert.match(await other.locator("#view .card").textContent(), /The Paper Lighthouse/);
  await clean.close();

  // On a phone nothing may spill sideways and the reader keeps most of the screen.
  const context = await browser.newContext(devices["Pixel 7"]);
  const phone = await context.newPage();
  phone.on("console", (m) => ["error", "warning"].includes(m.type()) && problems.push(m.text()));
  phone.on("pageerror", (error) => problems.push(error.message));
  await phone.goto(base);
  await phone.waitForSelector("#view[data-ready]");
  const fits = async (where) => {
    const spill = await phone.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    assert.ok(spill <= 0, `${where} is ${spill}px wider than the phone screen`);
  };
  for (const hash of ["#/browse", "#/title/long-strip", "#/settings", "#/read/long-strip/ch1"]) {
    await phone.goto(`${base}${hash}`);
    await phone.waitForTimeout(400);
    await fits(hash);
  }
  const bar = await phone.locator(".toolbar").evaluate((node) => node.offsetHeight / window.innerHeight);
  assert.ok(bar < 0.14, `the reader toolbar covers ${Math.round(bar * 100)}% of a phone screen`);
  if (shots) await phone.screenshot({ path: join(shots, "web-phone.png") });
  await context.close();

  // The not-found check above is the only expected complaint, and it is shown, not logged.
  assert.deepEqual(problems, []);
  console.log("web smoke test passed");
} catch (error) {
  await shot("failure");
  console.error(problems);
  throw error;
} finally {
  await browser.close();
  server.close();
}
