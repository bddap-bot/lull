import assert from "node:assert/strict";
import { createReadStream, mkdirSync } from "node:fs";
import { createServer } from "node:http";
import { basename } from "node:path";
import { after, afterEach, before, test } from "node:test";
import { chromium, devices, webkit } from "playwright-core";

// LULL_URL tests a published build; without it, dist/ is served.
const steam = "uioverride-lull.steamscreensavers.host";
const types = { ".js": "text/javascript", ".html": "text/html", ".wasm": "application/wasm" };
const server = createServer((request, response) => {
  const name = basename(new URL(request.url, "http://dist").pathname) || "index.html";
  const file = createReadStream(new URL(`../dist/${name}`, import.meta.url));
  file.once("error", () => response.writeHead(404).end());
  file.once("open", () => {
    response.setHeader("content-type", types[/\.\w+$/.exec(name)?.[0]] ?? "application/octet-stream");
    file.pipe(response);
  });
});
let address;
const browsers = [];
before(async () => {
  await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
  address = process.env.LULL_URL ?? `http://localhost:${server.address().port}/`;
});
afterEach(() => Promise.all(browsers.splice(0).map((browser) => browser.close())));
after(() => server.close());

async function launch(engine, options) {
  const browser = await engine.launch(options);
  browsers.push(browser);
  return browser;
}
const inChromium = () =>
  launch(chromium, {
    ...(process.env.CHROMIUM ? { executablePath: process.env.CHROMIUM } : { channel: "chromium" }),
    args: [
      ...(process.env.CHROMIUM_FLAGS ?? "--use-angle=swiftshader --enable-unsafe-swiftshader").split(" "),
      `--host-resolver-rules=MAP ${steam} 127.0.0.1`,
    ],
  });

// WebKit's optimizing compiler now and then breaks the forest's trees while they are built:
// https://github.com/bddap-bot/lull/issues/15. What goes to the forest there is begun again on another
// page, and the first is given up. Any other error fails.
const knownTrap = /^Out of bounds memory access/;
let trapped;
async function pastTheTrap(body) {
  for (let again = 4; ; again--) {
    const trap = new Promise((resolve) => { trapped = again > 0 ? resolve : undefined; });
    const run = body();
    const met = await Promise.race([run.then(() => false), trap.then(() => true)]).finally(() => { trapped = undefined; });
    if (!met) return;
    run.catch(() => {});
    console.log("WebKit's known trap: beginning again");
  }
}

async function open(browser, device, { url = address, piece = "dice", script, deviceScaleFactor = 1 } = {}) {
  const context = await browser.newContext({ ...device, deviceScaleFactor });
  const page = await context.newPage();
  // What is left of a page after that fails at whatever it is still asked for.
  let lost = false;
  page.on("pageerror", (error) => {
    if (lost) return;
    if (!trapped || browser.browserType() !== webkit || !knownTrap.test(error.message)) assert.fail(error);
    lost = true;
    trapped();
  });
  page.on("console", (message) => { if (!lost && message.type() === "error" && !message.text().startsWith("Ignored attempt to cancel a touchcancel event with cancelable=false")) assert.fail(message.text()); });
  await page.addInitScript(() => {
    globalThis.galleryChanged = () => { globalThis.playing = true; };
    globalThis.hold = false;
    const nextFrame = requestAnimationFrame.bind(window);
    window.requestAnimationFrame = (draw) =>
      nextFrame(function turn(now) {
        if (hold) return nextFrame(turn);
        draw(now);
      });
  });
  if (script) await page.addInitScript(script);
  await page.goto(`${url}?piece=${piece}`);
  await page.waitForFunction(() => globalThis.playing || document.getElementById("controls")?.dataset.sound, null, {
    timeout: 90000,
    polling: 100,
  });
  return page;
}
const opacity = (page) => page.evaluate(() => getComputedStyle(document.getElementById("controls")).opacity);
// Looked for by the clock, since a slow machine may draw too few frames before the control fades.
const shown = (page) =>
  page.waitForFunction(() => getComputedStyle(document.getElementById("controls")).visibility === "visible", null, { polling: 50 });
const gone = (page) =>
  page.waitForFunction(() => getComputedStyle(document.getElementById("controls")).visibility === "hidden", null, { timeout: 15000 });
const isFull = (page) => page.evaluate(() => document.fullscreenElement !== null);
const heard = (page) => page.evaluate(() => document.getElementById("controls").dataset.sound);
async function tapPiece(page) {
  const { width, height } = page.viewportSize();
  await page.touchscreen.tap(width / 2, height / 3);
  await shown(page);
}
// Two quick taps, so that a slow machine does not find the control faded again.
async function tapControl(page, control) {
  const { x, y, width, height } = await control.boundingBox();
  await tapPiece(page);
  await page.touchscreen.tap(x + width / 2, y + height / 2);
}
async function assertBare(page) {
  await page.evaluate(() => { hold = true; });
  await page.waitForTimeout(200);
  const left = await page.screenshot();
  await page.evaluate(() => { for (const el of document.querySelectorAll("#controls,#guide,#chooser")) el.style.display = "none"; });
  assert.ok(left.equals(await page.screenshot()), "something is drawn over the piece");
  await page.evaluate(() => { for (const el of document.querySelectorAll("#controls,#guide,#chooser")) el.style.display = ""; hold = false; });
}

async function fingers(page) {
  const session = await page.context().newCDPSession(page);
  return (type, ...points) =>
    session.send("Input.dispatchTouchEvent", { type, touchPoints: points.map(([x, y], id) => ({ x, y, id })) });
}
// Neither a drag, a pinch, a double tap nor a long press may do anything but show the control.
async function assertStill(page) {
  await page.evaluate(() => {
    globalThis.menus = 0;
    addEventListener("contextmenu", (event) => { if (!event.defaultPrevented) menus++; });
  });
  const touch = await fingers(page);
  await touch("touchStart", [200, 200]);
  for (let y = 200; y <= 600; y += 50) await touch("touchMove", [200, y]);
  await touch("touchEnd");
  await touch("touchStart", [150, 400], [250, 400]);
  for (let far = 0; far <= 100; far += 20) await touch("touchMove", [150 - far, 400], [250 + far, 400]);
  await touch("touchEnd");
  for (let tap = 0; tap < 2; tap++) await page.touchscreen.tap(200, 400);
  const button = await page.locator("#fullscreen").boundingBox();
  for (const point of [[200, 400], [button.x + 20, button.y + 20]]) {
    await touch("touchStart", point);
    await page.waitForTimeout(900);
    await touch("touchCancel");
  }
  assert.deepEqual(
    await page.evaluate(() => [visualViewport.scale, visualViewport.offsetTop, scrollY, String(getSelection()), menus]),
    [1, 0, 0, "", 0],
  );
}

const phone = devices["Pixel 7"];
test("a phone goes full screen and back by touch alone", { timeout: 180000 }, async () => {
  const browser = await inChromium();
  const page = await open(browser, phone, {
    script: () => {
      globalThis.wakeLocks = 0;
      const request = WakeLock.prototype.request;
      WakeLock.prototype.request = async function (type) {
        const lock = await request.call(this, type);
        wakeLocks++;
        lock.addEventListener("release", () => wakeLocks--);
        return lock;
      };
    },
  });
  assert.equal(await opacity(page), "0");
  await page.locator("#guide").waitFor({ state: "hidden" });
  await assertBare(page);
  assert.equal(await heard(page), "waiting");

  // Where the control will be, a first touch only reveals it.
  const at = await page.locator("#fullscreen").boundingBox();
  // It rests a moment, so that the piece asks for its sound before the browser counts a gesture.
  const touch = await fingers(page);
  await touch("touchStart", [at.x + at.width / 2, at.y + at.height / 2]);
  await page.waitForFunction(() => document.getElementById("controls").dataset.sound === "on");
  await page.waitForTimeout(300);
  await touch("touchEnd");
  await shown(page);
  assert.equal(await isFull(page), false);
  await page.waitForFunction(() => soundContext.state === "running" && document.getElementById("controls").dataset.sound === "on");

  await tapControl(page, page.locator("#fullscreen"));
  await page.waitForFunction(() => document.fullscreenElement !== null);
  await page.waitForFunction(() => wakeLocks === 1);
  await assertStill(page);
  await gone(page);
  await assertBare(page);

  await tapControl(page, page.locator("#fullscreen"));
  await page.waitForFunction(() => document.fullscreenElement === null);
  await page.waitForFunction(() => wakeLocks === 0);
  await gone(page);
  await assertBare(page);
});

test("every choice is within reach of a thumb", { timeout: 180000 }, async () => {
  const page = await open(await inChromium(), { ...phone, viewport: { width: 320, height: 568 } });
  const pressed = () => page.evaluate(() => [...document.querySelectorAll("#controls [aria-pressed=true]")].map((b) => b.dataset.key));
  await tapPiece(page);
  await page.waitForFunction(() => document.getElementById("controls").dataset.sound === "on");
  for (const box of await page.locator("#controls button").evaluateAll((all) => all.map((b) => b.getBoundingClientRect().toJSON()))) {
    assert.ok(box.left >= 0 && box.right <= 320 && box.width >= 44 && box.height >= 44, JSON.stringify(box));
  }
  for (const [key, name] of [["Digit1", "Forest"], ["Digit4", "Nacre"], ["Digit5", "Ember"], ["Digit6", "Vale"], ["Digit7", "Loam"], ["Digit8", "Washday"], ["Digit3", "Ribbons"], ["KeyS", "Shuffle"], ["Digit2", "Dice"]]) {
    await tapControl(page, page.locator("#controls button", { hasText: name }));
    await page.waitForFunction((key) => document.querySelector(`[data-key=${key}]`).ariaPressed === "true", key);
    assert.deepEqual(await pressed(), [key, "KeyM"]);
  }
  await tapControl(page, page.locator("[data-key=KeyM]"));
  await page.waitForFunction(() => document.getElementById("controls").dataset.sound === "off");
  await tapPiece(page);
  await page.waitForTimeout(500);
  assert.equal(await heard(page), "off", "touching the piece undid the choice of silence");
});

test("the keyboard still works, and a click on the control starts sound", { timeout: 180000 }, async () => {
  const page = await open(await inChromium(), { viewport: { width: 640, height: 360 } }, { script: () => { const began = performance.now(); Date.now = () => 1700006400000 + performance.now() - began; } });
  await page.keyboard.press("f");
  await page.waitForFunction(() => document.fullscreenElement !== null);
  await page.keyboard.press("f");
  await page.waitForFunction(() => document.fullscreenElement === null);
  await page.keyboard.press("4");
  await page.waitForFunction(() => document.querySelector("[data-key=Digit4]").ariaPressed === "true");
  await page.keyboard.press("1");
  await page.waitForFunction(() => document.querySelector("[data-key=Digit1]").ariaPressed === "true");
  await page.keyboard.press("s");
  await page.waitForFunction(() => document.querySelector("[data-key=KeyS]").ariaPressed === "true");
  // Coming back from full screen can move the pointer over the page, which shows the controls too.
  await gone(page);
  await page.keyboard.press("h");
  await shown(page);
  await page.keyboard.press("h");
  assert.equal(await page.evaluate(() => document.documentElement.classList.contains("revealed")), false);
  await gone(page);
  assert.equal(await heard(page), "waiting");
  const { x, y } = await page.locator("#fullscreen").boundingBox();
  await page.mouse.move(300, 100);
  await shown(page);
  await page.mouse.click(x + 20, y + 20);
  await page.waitForFunction(() => document.fullscreenElement !== null);
  await page.waitForFunction(() => soundContext.state === "running" && document.getElementById("controls").dataset.sound === "on");
  await page.keyboard.press("m");
  await page.waitForFunction(() => document.getElementById("controls").dataset.sound === "off");
  await page.keyboard.press("Space");
  await page.waitForFunction(() => document.getElementById("controls").dataset.sound === "on");
});

test("a screensaver never has the control", { timeout: 180000, skip: process.env.LULL_URL && "a published build has one address" }, async () => {
  const page = await open(await inChromium(), phone, { url: `http://${steam}:${server.address().port}/` });
  await page.evaluate(() => { hold = true; });
  await page.waitForTimeout(200);
  const before = await page.screenshot();
  await page.touchscreen.tap(200, 700);
  await page.mouse.move(100, 100);
  await page.mouse.move(200, 750);
  await page.mouse.click(200, 750);
  await page.waitForTimeout(500);
  assert.ok(before.equals(await page.screenshot()), "a pointer drew something over the piece");
  assert.deepEqual(await page.evaluate(() => [document.querySelectorAll("button").length, document.documentElement.classList.contains("revealed")]), [0, false]);
});

// This is WebKit under an iPhone's profile, not Safari on an iPhone, so it is given what Safari lacks and has.
test("an iPhone is told the way to the Home Screen", { timeout: 240000 }, async () => {
  const browser = await launch(webkit, {});
  const as = (standalone) =>
    open(browser, devices["iPhone 15"], {
      script: `delete Element.prototype.requestFullscreen;
        delete Document.prototype.fullscreenEnabled;
        Object.defineProperty(navigator, "standalone", { value: ${standalone} });`,
    });
  const hint = "#home-screen-hint";
  const start = async (page) => {
    await tapPiece(page);
    assert.equal(await page.locator("#fullscreen").isVisible(), false);
    await page.waitForFunction(() => document.getElementById("controls").dataset.sound === "on");
  };

  const app = await as(true);
  await start(app);
  assert.equal(await app.locator(hint).isVisible(), false);
  await app.context().close();

  const tab = await as(false);
  assert.equal(await tab.locator(hint).isVisible(), false);
  await tab.locator("#guide").waitFor({ state: "hidden" });
  await assertBare(tab);
  await start(tab);
  await tapPiece(tab);
  assert.equal(await tab.locator(hint).isVisible(), true);
  const { x, width } = await tab.locator(hint).boundingBox();
  assert.ok(x >= 0 && x + width <= tab.viewportSize().width);
  await gone(tab);
  await assertBare(tab);
});

test("a page that loses the graphics card begins again, but only once in a while", { timeout: 180000 }, async () => {
  const page = await open(await inChromium(), { viewport: { width: 320, height: 180 } });
  const lose = () => page.evaluate(() => gl.getExtension("WEBGL_lose_context").loseContext());
  const chosen = () => page.waitForFunction(() => document.querySelector("#controls [data-index='2']")?.ariaPressed === "true", null, { timeout: 90000 });
  await page.keyboard.press("3");
  await chosen();
  await Promise.all([page.waitForEvent("load"), lose()]);
  await chosen();
  await lose();
  await page.getByText("The graphics card gave up").waitFor();
});

test("WebKit draws every piece", { timeout: 180000 }, () => pastTheTrap(async () => {
  const page = await open(await launch(webkit, {}), devices["iPhone 15"]);
  // The first report precedes loading. The next follows a submitted frame.
  await page.evaluate(() => {
    const report = window.galleryChanged;
    let previous;
    window.galleryChanged = (index, ...args) => {
      if (index === previous) window.drawn = index;
      previous = index;
      report(index, ...args);
    };
  });
  await page.locator("#guide").waitFor({ state: "hidden" });
  mkdirSync("webkit-frames", { recursive: true });
  const pieces = (await (await fetch(new URL("pieces", address))).text()).trim().split("\n");
  for (const [i, piece] of pieces.entries()) {
    await page.keyboard.press(`${i + 1}`);
    await page.waitForFunction((key) => document.querySelector(`[data-key=${key}]`).ariaPressed === "true", `Digit${i + 1}`);
    await page.waitForFunction((index) => window.drawn === index, i);
    const frame = await page.screenshot({ path: `webkit-frames/${piece}.png` });
    const colors = await page.evaluate(async (png) => {
      const image = new Image();
      image.src = `data:image/png;base64,${png}`;
      await image.decode();
      const { width, height } = image;
      const context = Object.assign(document.createElement("canvas"), { width, height }).getContext("2d");
      context.drawImage(image, 0, 0);
      return new Set(new Uint32Array(context.getImageData(0, 0, width, height).data.buffer)).size;
    }, frame.toString("base64"));
    // Loam opens on a mist that has from 800 to 4000, by the season. A flat frame has a few.
    assert.ok(colors > 250, `${piece} drew ${colors} colors`);
  }
}));

test("Nacre opens directly, owns its sound, and participates in hourly selection", { timeout: 180000 }, async () => {
  const page = await open(await inChromium(), { viewport: { width: 320, height: 180 } }, {
    piece: "nacre",
    script: () => {
      const began = performance.now();
      globalThis.wall = 1700326800000;
      Date.now = () => wall + performance.now() - began;
      globalThis.activeSources = new Set();
      const start = AudioBufferSourceNode.prototype.start;
      AudioBufferSourceNode.prototype.start = function (...args) {
        if (this.buffer?.duration > 1) {
          activeSources.add(this);
          this.addEventListener("ended", () => activeSources.delete(this));
        }
        return start.apply(this, args);
      };
      const disconnect = AudioNode.prototype.disconnect;
      AudioNode.prototype.disconnect = function (...args) {
        activeSources.delete(this);
        return disconnect.apply(this, args);
      };
      let report;
      Object.defineProperty(window, "galleryChanged", {
        get: () => report,
        set: (fn) => { report = (...args) => { globalThis.selection = args; fn(...args); }; },
      });
    },
  });
  assert.equal(await page.evaluate(() => selection[0]), 3);
  assert.equal(await heard(page), "waiting");
  assert.equal(await page.evaluate(() => activeSources.size), 0);
  await page.keyboard.press("Space");
  await page.waitForFunction(() => activeSources.size > 0);
  assert.ok(await page.evaluate(() => [...activeSources].every((s) => !s.loop && Math.abs(s.buffer.duration - 10) < 0.001)));
  await page.keyboard.press("2");
  await page.waitForFunction(() => selection[0] === 1 && activeSources.size === 1 && [...activeSources][0].loop && Math.abs([...activeSources][0].buffer.duration - 96) < 0.001, null, { timeout: 15000, polling: 50 });
  await page.keyboard.press("4");
  await page.waitForFunction(() => selection[0] === 3 && activeSources.size > 0 && [...activeSources].every((s) => !s.loop));
  await page.keyboard.press("m");
  await page.waitForFunction(() => activeSources.size === 0, null, { timeout: 3000, polling: 50 });
  await page.evaluate(() => { wall = 1700323200000; });
  await page.waitForTimeout(300);
  assert.deepEqual(await page.evaluate(() => selection), [3, 0, 2]);
  await page.keyboard.press("s");
  // The forest comes last: it keeps its loops going in silence.
  for (const [hour, piece] of [5, 7, 4, 2, 6, 3, 1, 0].entries()) {
    const seconds = 1700323200 + hour * 3600;
    await page.evaluate((seconds) => { wall = seconds * 1000; }, seconds);
    await page.waitForFunction((piece) => selection[0] === piece && selection[1] === 1, piece);
    assert.equal(await page.evaluate(() => activeSources.size), 0);
    assert.equal(await heard(page), "off");
  }
});

for (const engine of [chromium, webkit]) {
  test(`${engine.name()} pad browses every piece and returns to shuffle`, { timeout: 300000 }, () => pastTheTrap(async () => {
    const page = await open(engine === chromium ? await inChromium() : await launch(engine, {}), {
      viewport: { width: 480, height: 270 },
    }, {
      script: () => {
        window.leaves = 0;
        window.leaveGallery = () => leaves++;
        window.pad = { mapping: "standard", buttons: Array.from({ length: 16 }, () => ({ pressed: false })), axes: [0, 0] };
        navigator.getGamepads = () => [pad];
      },
    });
    const tap = (button) => page.evaluate(async (button) => {
      for (const pressed of [true, true, false]) {
        pad.buttons[button].pressed = pressed;
        await new Promise(requestAnimationFrame);
      }
    }, button);
    const selected = (key) => page.waitForFunction(
      key => document.querySelector(`[data-key=${key}]`).ariaPressed === "true", key);
    assert.ok(await page.locator("#guide").isVisible());
    await page.locator("#guide").waitFor({ state: "hidden" });
    await assertBare(page);
    await tap(14);
    await selected("Digit1");
    const pieces = (await (await fetch(new URL("pieces", address))).text()).trim().split("\n");
    for (const [i, name] of pieces.entries()) {
      await tap(0);
      await page.locator("#chooser").waitFor();
      if (i) await tap(15);
      const card = page.locator("#cards [aria-current=true]");
      assert.equal((await card.textContent()).toLowerCase(), name);
      assert.equal(await card.locator("img").getAttribute("src"), name + ".jpg");
      assert.ok(await card.locator("img").evaluate(async image => { await image.decode(); return image.naturalWidth; }));
      await tap(0);
      await selected(`Digit${i + 1}`);
      assert.ok(await page.locator("#chooser").isHidden());
    }
    await tap(15);
    await selected("Digit1");
    await tap(0);
    await tap(13);
    assert.equal(await page.locator("#cards [aria-current=true]").textContent(), "Nacre");
    await tap(1);
    assert.ok(await page.locator("#chooser").isHidden());
    assert.equal(await page.evaluate(() => leaves), 0);
    await tap(1);
    assert.equal(await page.evaluate(() => leaves), 1);
    await tap(3);
    await selected("KeyS");
    await assertBare(page);
    await page.keyboard.press("Enter");
    const highlighted = page.locator("#cards [aria-current=true]");
    const before = await highlighted.textContent();
    await page.keyboard.press("ArrowRight");
    const next = await highlighted.textContent();
    assert.notEqual(before, next);
    await page.keyboard.press("Enter");
    await selected("Digit" + (1 + pieces.indexOf(next.toLowerCase())));
    assert.ok(await page.locator("#chooser").isHidden());
  }));
}

// Vale draws the landscape to the screen from texture unit zero. During a
// dissolve it draws both sizes. Wait for the coarse layer to go away.
function watchPictures() {
  const gl = WebGLRenderingContext.prototype;
  let unit = 0, screen = true, picture;
  const sizes = new WeakMap();
  window.paint = { allocations: 0, sizes: [] };
  for (const method of ["activeTexture", "bindFramebuffer", "bindTexture", "texImage2D"]) {
    const original = gl[method];
    gl[method] = function (...args) {
      if (method === "activeTexture") unit = args[0] - this.TEXTURE0;
      if (method === "bindFramebuffer") screen = !args[1];
      if (method === "bindTexture" && !unit) {
        picture = args[1];
        if (screen && sizes.has(picture)) paint.sizes.push(sizes.get(picture));
      }
      if (method === "texImage2D") {
        paint.allocations++;
        if (!unit && picture) sizes.set(picture, [args[3], args[4]]);
      }
      return original.apply(this, args);
    };
  }
}

// Count fine edges in the background before the browser discards the WebGL buffer.
async function detail(page, frames, vale, pending = false) {
  return page.evaluate(async ({ frames, vale, pending }) => {
    const canvas = document.querySelector("canvas");
    for (let frame = 1; frame <= frames; frame++) {
      paint.sizes.length = 0;
      await new Promise(requestAnimationFrame);
      if (frame < (vale ? 3 : frames)) continue;
      const { width, height } = canvas;
      if (width !== innerWidth || height !== innerHeight) continue;
      if (vale && (!paint.sizes.length || !paint.sizes.every(size => size?.[0] >= width && size[1] >= height))) continue;
      const ctx = document.createElement("canvas").getContext("2d");
      ctx.canvas.width = width;
      ctx.canvas.height = height;
      ctx.drawImage(canvas, 0, 0);
      const { data } = ctx.getImageData(0, Math.floor(height / 6), width, Math.floor(height / 2));
      let edges = 0;
      for (let i = 5; i < data.length - 4; i += 4) {
        if (Math.abs(data[i - 4] - 2 * data[i] + data[i + 4]) > 12) edges++;
      }
      return edges * 4 / data.length;
    }
    if (pending) return 0;
    throw Error(`No finished picture in ${frames} frames at ${innerWidth}x${innerHeight}, layers ${JSON.stringify(paint.sizes)}`);
  }, { frames, vale, pending });
}

for (const deviceScaleFactor of [2, 3]) {
  test(`phone turns and browser bar resizes at DPR ${deviceScaleFactor}`, { timeout: 900000 }, async () => {
    const portrait = { width: 320, height: 568 };
    const landscape = { width: portrait.height, height: portrait.width };
    const pieces = (await (await fetch(new URL("pieces", address))).text()).trim().split("\n");
    const page = await open(await inChromium(), { viewport: portrait, isMobile: true, hasTouch: true }, {
      piece: pieces[0], deviceScaleFactor, script: watchPictures,
    });
    const restarted = [];
    for (const [index, piece] of pieces.entries()) {
      await page.keyboard.press(String(index + 1));
      await page.waitForFunction(i => document.querySelector(`#controls [data-index="${i}"]`).ariaPressed === "true", index);
      const vale = piece === "vale";
      const before = await detail(page, vale ? 2400 : 12, vale);
      assert.ok(before > 0.0001, `${piece} initial detail ${before}`);
      await page.setViewportSize(landscape);
      const target = before * (vale ? 0.25 : 0.05);
      const turned = await detail(page, vale ? 480 : 15, vale);
      assert.ok(turned >= target, `${piece} turn: ${before} -> ${turned}`);
      // A picture that was due anyway may begin just now. Every small resize beginning one is a restart.
      for (let left = 6, began = true; began; left--) {
        const allocations = await page.evaluate(() => paint.allocations);
        await page.setViewportSize({ ...landscape, height: landscape.height + (left % 2 ? 6 : 3) });
        const resized = await detail(page, 5, vale);
        assert.ok(resized >= turned * (vale ? 0.5 : 0.05), `${piece} resize: ${turned} -> ${resized}`);
        began = await page.evaluate(() => paint.allocations) !== allocations;
        if (began && left === 1) {
          restarted.push(piece);
          break;
        }
      }

      // Change height throughout the return to portrait, including while tiles are rendering.
      let back;
      for (let step = 0; step < 32; step++) {
        await page.setViewportSize({ ...portrait, height: portrait.height + (step % 2 ? 81 : 0) });
        back = await detail(page, 15, vale, true);
        if (back >= target && step >= 7) break;
      }
      assert.ok(back >= target, `${piece} repeated resizes: ${before} -> ${back}`);
      await page.setViewportSize(portrait);
    }
    assert.deepEqual(restarted, [], "small resizes restarted painting");
  });
}
