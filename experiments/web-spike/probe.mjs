// Loads the spike in headless Chromium, records console output and a screenshot,
// clicks once and records a second screenshot to prove input reaches GPUI.
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { extname, join, normalize } from "node:path";
import { chromium } from "playwright";

const root = process.cwd();
const types = { ".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm" };
const server = createServer(async (req, res) => {
  const path = normalize(req.url === "/" ? "/index.html" : req.url.split("?")[0]);
  try {
    const body = await readFile(join(root, path));
    res.writeHead(200, { "content-type": types[extname(path)] ?? "application/octet-stream" });
    res.end(body);
  } catch {
    res.writeHead(404).end();
  }
});
await new Promise((done) => server.listen(8080, done));

const out = process.argv[2] ?? ".";
const browser = await chromium.launch({
  args: ["--enable-unsafe-swiftshader", "--use-angle=swiftshader", "--ignore-gpu-blocklist"],
});
const page = await browser.newPage({ viewport: { width: 640, height: 360 } });
page.on("console", (message) => console.log(`console ${message.type()}: ${message.text()}`));
page.on("pageerror", (error) => console.log(`pageerror: ${error.message}`));
await page.goto("http://localhost:8080/");
await page.waitForTimeout(8000);
await page.screenshot({ path: join(out, "web-before-click.png") });
await page.mouse.click(60, 22);
await page.waitForTimeout(1000);
await page.screenshot({ path: join(out, "web-after-click.png") });
await page.keyboard.press("a");
await page.keyboard.press("ArrowRight");
await page.mouse.move(320, 250);
await page.mouse.wheel(0, 400);
await page.waitForTimeout(1500);
await page.screenshot({ path: join(out, "web-after-input.png") });
console.log(`accessibility tree: ${JSON.stringify(await page.locator("body").ariaSnapshot())}`);
console.log(`canvases: ${await page.locator("canvas").count()}`);
await browser.close();
server.close();
