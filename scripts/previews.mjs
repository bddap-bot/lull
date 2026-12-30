import { copyFileSync, existsSync, readFileSync } from "node:fs";
import { basename } from "node:path";
import { chromium } from "playwright-core";

const browser = await chromium.launch({
  ...(process.env.CHROMIUM ? { executablePath: process.env.CHROMIUM } : { channel: "chromium" }),
  args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"],
});
try {
  const page = await browser.newPage({ viewport: { width: 640, height: 360 } });
  page.setDefaultTimeout(120000);
  await page.route("**/*", (route) => {
    const name = basename(new URL(route.request().url()).pathname);
    if (name.endsWith(".jpg")) return route.abort();
    return route.fulfill({ path: `dist/${name}` });
  });
  await page.goto("http://localhost/index.html?piece=forest");
  await page.addStyleTag({ content: "body > :not(canvas) { display:none !important }" });
  const pieces = readFileSync("dist/pieces", "utf8").trim().split("\n");
  for (const [i, piece] of pieces.entries()) {
    // One that takes a graphics card to draw brings its own.
    const own = `src/pieces/${piece}/preview.jpg`;
    if (existsSync(own)) {
      copyFileSync(own, `dist/${piece}.jpg`);
      continue;
    }
    await page.waitForSelector(`#controls [data-index="${i}"]`, { state: "attached" });
    await page.evaluate(index => document.querySelector(`#controls [data-index="${index}"]`).click(), i);
    await page.waitForFunction(index => document.querySelector(`#controls [data-index="${index}"]`).ariaPressed === "true", i);
    // Vale develops its land in tiles and lifts the mist over several seconds.
    await page.setViewportSize(piece === "vale" ? { width: 384, height: 216 } : { width: 640, height: 360 });
    await page.evaluate(async (vale) => {
      const until = performance.now() + (vale ? 25000 : 0);
      for (let i = 0; i < (vale ? 1650 : 12) || performance.now() < until; i++) {
        await new Promise(requestAnimationFrame);
      }
    }, piece === "vale");
    await page.screenshot({ path: `dist/${piece}.jpg`, quality: 90 });
  }
} finally {
  await browser.close();
}
