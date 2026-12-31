#!/usr/bin/env node
import { spawn } from "node:child_process";
import { once } from "node:events";
import { appendFileSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { parseArgs } from "node:util";

const usage = `usage: measure-web.mjs [options] CHROMIUM [-- CHROMIUM_FLAG...]
  --url URL       gallery build to measure (default: the live one)
  --size WxH      drawing size, repeatable (default: 1280x720 and 1920x1080)
  --seconds N     length of each sample (default: 30)
  --samples N     samples of each size, one after another in one page (default: 1)
  --jsonl FILE    append raw samples and startup measurements
  --epoch N       start at these nonnegative Unix seconds, then advance normally
  --cost          break the frame's cost down instead, without a frame-rate limit`;

const { values: options, positionals } = parseArgs({
  allowPositionals: true,
  options: {
    url: { type: "string", default: "https://bddap-bot.github.io/lull/" },
    size: { type: "string", multiple: true, default: ["1280x720", "1920x1080"] },
    seconds: { type: "string", default: "30" },
    samples: { type: "string", default: "1" },
    cost: { type: "boolean", default: false },
    jsonl: { type: "string" },
    epoch: { type: "string" },
  },
});
const [chromium, ...chromiumFlags] = positionals;
const seconds = Number(options.seconds);
const sampleCount = Number(options.samples);
const epoch = options.epoch === undefined ? undefined : Number(options.epoch);
if (
  !chromium ||
  !(seconds > 0) ||
  !(Number.isInteger(sampleCount) && sampleCount > 0) ||
  (epoch !== undefined && (!(epoch >= 0) || !Number.isFinite(new Date(epoch * 1000).getTime()))) ||
  !options.size.every((size) => /^[1-9]\d*x[1-9]\d*$/.test(size))
) {
  console.error(usage);
  process.exit(2);
}
const sizes = options.size.map((size) => size.split("x").map(Number));
for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"]) process.once(signal, () => process.exit(1));

async function openPage({ width, height, flags, inject }) {
  const profile = mkdtempSync(join(tmpdir(), "lull-measure-"));
  const browser = spawn(
    chromium,
    [
      `--user-data-dir=${profile}`,
      "--remote-debugging-port=0",
      "--no-first-run",
      "--disable-background-networking",
      `--window-size=${width},${height}`,
      "--window-position=0,0",
      ...flags,
      ...chromiumFlags,
      "about:blank",
    ],
    { stdio: "ignore", detached: true },
  );
  const discard = () => {
    try {
      if (browser.pid) process.kill(-browser.pid, "SIGKILL");
    } catch (error) {
      if (error.code !== "ESRCH") throw error;
    }
    rmSync(profile, { recursive: true, force: true, maxRetries: 5 });
  };
  const exited = new Promise((resolve) => browser.once("exit", resolve));
  process.once("exit", discard);
  await once(browser, "spawn");

  let endpoint;
  for (let tries = 0; !endpoint; tries++) {
    if (tries === 300) throw new Error("the browser opened no debugging port");
    await sleep(100);
    try {
      const [port, path] = readFileSync(join(profile, "DevToolsActivePort"), "utf8").split("\n");
      if (path) endpoint = `ws://127.0.0.1:${port}${path}`;
    } catch (error) {
      if (error.code !== "ENOENT") throw error;
    }
  }
  const socket = new WebSocket(endpoint);
  await new Promise((resolve, reject) => {
    socket.onopen = resolve;
    socket.onerror = reject;
  });
  const waiting = new Map();
  let nextId = 0;
  socket.onmessage = ({ data }) => {
    const { id, result, error } = JSON.parse(data);
    const call = waiting.get(id);
    if (!call) return;
    waiting.delete(id);
    error ? call.reject(new Error(error.message)) : call.resolve(result);
  };
  socket.onclose = () => {
    for (const call of waiting.values()) call.reject(new Error("the browser went away"));
  };
  const send = (method, params = {}, sessionId) =>
    new Promise((resolve, reject) => {
      waiting.set(++nextId, { resolve, reject });
      socket.send(JSON.stringify({ id: nextId, method, params, sessionId }));
    });

  const { targetInfos } = await send("Target.getTargets");
  const { targetId } = targetInfos.find(({ type }) => type === "page");
  const { sessionId } = await send("Target.attachToTarget", { targetId, flatten: true });
  const page = {
    send: (method, params) => send(method, params, sessionId),
    async evaluate(expression) {
      const { result, exceptionDetails } = await page.send("Runtime.evaluate", {
        expression,
        awaitPromise: true,
        returnByValue: true,
      });
      if (exceptionDetails) throw new Error(exceptionDetails.exception?.description ?? exceptionDetails.text);
      return result.value;
    },
    async click() {
      const at = { x: width / 2, y: height / 2, button: "left", clickCount: 1 };
      await page.send("Input.dispatchMouseEvent", { type: "mousePressed", ...at });
      await page.send("Input.dispatchMouseEvent", { type: "mouseReleased", ...at });
    },
    async cpuSeconds() {
      const { processInfo } = await send("SystemInfo.getProcessInfo");
      return Object.fromEntries(processInfo.map(({ id, type, cpuTime }) => [`${type} ${id}`, cpuTime]));
    },
    async residentMebibytes() {
      const { processInfo } = await send("SystemInfo.getProcessInfo");
      const resident = {};
      for (const { id, type } of processInfo) {
        try {
          const kibibytes = /^VmRSS:\s+(\d+)/m.exec(readFileSync(`/proc/${id}/status`, "utf8"))?.[1] ?? 0;
          resident[type] = (resident[type] ?? 0) + kibibytes / 1024;
        } catch (error) {
          if (!["ENOENT", "ESRCH"].includes(error.code)) throw error;
        }
      }
      return resident;
    },
    async close() {
      await send("Browser.close").catch(() => {});
      await exited;
      process.off("exit", discard);
      discard();
    },
  };
  page.version = (await send("Browser.getVersion")).product;
  await page.send("Page.enable");
  await page.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
  await page.send("Page.addScriptToEvaluateOnNewDocument", { source: inject });
  const { errorText } = await page.send("Page.navigate", { url: options.url });
  if (errorText) throw new Error(`${options.url}: ${errorText}`);
  for (let tries = 0; !(await page.evaluate("globalThis.lullFirstFrame !== undefined")); tries++) {
    const error = await page.evaluate("globalThis.lullError");
    if (error) throw new Error(error);
    if (tries === 600) throw new Error("the page drew no frames");
    await sleep(100);
  }
  const drawn = await page.evaluate("[lullGl.drawingBufferWidth, lullGl.drawingBufferHeight]");
  if (drawn[0] !== width || drawn[1] !== height) throw new Error(`the page drew at ${drawn.join("x")}`);
  page.startup = await page.evaluate("globalThis.lullFirstFrame");
  page.variant = await page.evaluate("globalThis.lullVariant");
  page.size = [width, height];
  return page;
}

function instrument(variant, epoch) {
  if (epoch !== undefined) {
    const began = performance.now();
    Date.now = () => Math.floor(epoch * 1000 + performance.now() - began);
  }
  globalThis.lullVariant = variant ?? "refresh limited";
  const intervals = [];
  const work = [];
  let last;
  let framebuffer = null;
  let drew = false;
  const nextFrame = window.requestAnimationFrame.bind(window);
  window.requestAnimationFrame = (draw) =>
    nextFrame((now) => {
      drew = false;
      const began = performance.now();
      draw(now);
      closeQuery();
      // The page also looks at gamepads once a frame.
      if (!drew) return;
      globalThis.lullFirstFrame ??= performance.now();
      if (last !== undefined) intervals.push(now - last);
      last = now;
      work.push(performance.now() - began);
      if (variant) collect();
    });

  const getContext = HTMLCanvasElement.prototype.getContext;
  const bindFramebuffer = WebGLRenderingContext.prototype.bindFramebuffer;
  WebGLRenderingContext.prototype.bindFramebuffer = function (target, next) {
    framebuffer = next ?? null; // Macroquad names the screen by leaving it out.
    return bindFramebuffer.call(this, target, next);
  };
  HTMLCanvasElement.prototype.getContext = function (...args) {
    globalThis.lullGl = getContext.apply(this, args);
    const instancing = lullGl.getExtension("ANGLE_instanced_arrays");
    const drawElements = instancing.drawElementsInstancedANGLE;
    instancing.drawElementsInstancedANGLE = function (mode, vertices, type, offset, instances) {
      if (framebuffer === null) drew = true;
      if (variant) count(vertices * instances);
      drawElements.call(this, mode, vertices, type, offset, instances);
    };
    if (variant) {
      timer = lullGl.getExtension("EXT_disjoint_timer_query");
      if (!timer) {
        globalThis.lullError = "this browser offers no GPU timer queries";
        throw new Error(lullError);
      }
    }
    return lullGl;
  };

  let timer;
  let program;
  let open;
  const pending = [];
  const passes = new Map();
  const linked = [];
  const gl = WebGLRenderingContext.prototype;
  const original = {};
  const wrap = (name, wrapper) => {
    original[name] = gl[name];
    gl[name] = wrapper;
  };
  function closeQuery() {
    if (!open) return;
    timer.endQueryEXT(timer.TIME_ELAPSED_EXT);
    pending.push(open);
    open = undefined;
  }
  function collect() {
    if (lullGl.getParameter(timer.GPU_DISJOINT_EXT)) {
      for (const { query } of pending.splice(0)) timer.deleteQueryEXT(query);
    }
    while (pending.length && timer.getQueryObjectEXT(pending[0].query, timer.QUERY_RESULT_AVAILABLE_EXT)) {
      const { query, pass } = pending.shift();
      pass.nanoseconds += timer.getQueryObjectEXT(query, timer.QUERY_RESULT_EXT);
      pass.timed++;
      timer.deleteQueryEXT(query);
    }
  }
  function count(vertices) {
    if (!passes.has(program)) {
      const uniforms = lullGl.getProgramParameter(program, lullGl.ACTIVE_UNIFORMS);
      const names = Array.from({ length: uniforms }, (_, i) => lullGl.getActiveUniform(program, i).name);
      const label = names.sort().join(" ");
      passes.set(program, { id: linked.indexOf(program), label, draws: 0, triangles: 0, nanoseconds: 0, queries: 0, timed: 0 });
    }
    const pass = passes.get(program);
    pass.draws++;
    pass.triangles += vertices / 3;
    if (open?.pass === pass) return;
    closeQuery();
    pass.queries++;
    open = { pass, query: timer.createQueryEXT() };
    timer.beginQueryEXT(timer.TIME_ELAPSED_EXT, open.query);
  }
  if (variant) {
    wrap("linkProgram", function (next) {
      linked.push(next);
      original.linkProgram.call(this, next);
    });
    wrap("useProgram", function (next) {
      program = next;
      original.useProgram.call(this, next);
    });
  }
  if (variant === "no fill") {
    wrap("viewport", function (x, y) {
      original.viewport.call(this, x, y, 1, 1);
    });
  }
  if (variant === "flat shaders") {
    wrap("shaderSource", function (shader, source) {
      if (source.includes("gl_FragColor")) {
        // The branch is never taken, but it keeps every uniform and input live as in the real shader.
        source =
          source.replace(/void\s+main\s*\(\s*\)/, "void shade()") +
          "\nvoid main(){if(gl_FragCoord.x<-1.0)shade();else gl_FragColor=vec4(0.2,0.3,0.4,1.0);}";
      }
      original.shaderSource.call(this, shader, source);
    });
  }

  globalThis.lullReset = () => {
    intervals.length = work.length = 0;
    for (const pass of passes.values()) {
      pass.draws = pass.triangles = pass.nanoseconds = pass.queries = pass.timed = 0;
    }
  };
  globalThis.lullSample = () => ({ intervals, work, passes: [...passes.values()] });
}

function summary(values) {
  const sorted = [...values].sort((a, b) => a - b);
  const at = (q) => sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * q))];
  const mean = sorted.reduce((sum, value) => sum + value, 0) / sorted.length;
  const middle = 0.5 * sorted.length;
  const median = (sorted[Math.floor(middle)] + sorted[Math.ceil(middle) - 1]) / 2;
  return { mean, median, p95: at(0.95), p99: at(0.99), max: sorted.at(-1) };
}
const SETTLE_MILLISECONDS = 3000;
const ms = (value) => value.toFixed(2);

let described = false;
async function describe(page) {
  if (described) return;
  described = true;
  const renderer = await page.evaluate(`(() => {
    const info = lullGl.getExtension("WEBGL_debug_renderer_info");
    return lullGl.getParameter(info.UNMASKED_RENDERER_WEBGL) + ", " + lullGl.getParameter(lullGl.SAMPLES) + " samples";
  })()`);
  console.log(`${options.url}\n${page.version}\n${renderer}\n`);
}

async function sample(page) {
  const before = await page.cpuSeconds();
  const began = performance.now();
  await page.evaluate("lullReset()");
  await sleep(seconds * 1000);
  // A frame may take longer than the sample where there is no graphics card.
  while ((await page.evaluate("lullSample().intervals.length")) === 0) {
    if (performance.now() - began > (seconds + 60) * 1000) throw new Error("nothing is drawn");
    await sleep(250);
  }
  const result = await page.evaluate("lullSample()");
  const elapsed = (performance.now() - began) / 1000;
  const after = await page.cpuSeconds();
  result.cpu = {};
  for (const [name, time] of Object.entries(after)) {
    const type = name.split(" ")[0];
    result.cpu[type] = (result.cpu[type] ?? 0) + (time - (before[name] ?? 0)) / elapsed;
  }
  result.memory = await page.residentMebibytes();
  if (options.jsonl) appendFileSync(options.jsonl, JSON.stringify({
    url: options.url, epoch, size: page.size, variant: page.variant, startup: page.startup,
    ...result,
  }) + "\n");
  return result;
}

async function frameIntervals() {
  let headed = false;
  for (const [width, height] of sizes) {
    const page = await openPage({ width, height, flags: [], inject: `(${instrument})(undefined, ${epoch})` });
    await describe(page);
    await page.click();
    await sleep(SETTLE_MILLISECONDS);
    if (!headed) {
      console.log("| Size | Frames | Interval mean ms | median | p95 | p99 | max | fps | Script ms | First frame submitted ms | Memory MiB |");
      console.log("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |");
      headed = true;
    }
    for (let taken = 0; taken < sampleCount; taken++) {
      const { intervals, work, memory: resident } = await sample(page);
      const { mean, median, p95, p99, max } = summary(intervals);
      const memory = Object.entries(resident).map(([type, held]) => `${type} ${held.toFixed(0)}`);
      console.log(
        `| ${width}x${height} | ${intervals.length} | ${ms(mean)} | ${ms(median)} | ${ms(p95)} | ${ms(p99)} | ${ms(max)} | ${(1000 / mean).toFixed(1)} | ${ms(summary(work).mean)} | ${ms(page.startup)} | ${memory.join(", ")} |`,
      );
    }
    await page.close();
  }
}

async function costs() {
  const flags = ["--disable-gpu-vsync", "--disable-frame-rate-limit"];
  for (const [width, height] of sizes) {
    const samples = {};
    for (const variant of ["as shipped", "flat shaders", "no fill", "sound on"]) {
      const inject = `(${instrument})(${JSON.stringify(variant)}, ${epoch})`;
      const page = await openPage({ width, height, flags, inject });
      await describe(page);
      if (variant === "sound on") await page.click();
      await sleep(SETTLE_MILLISECONDS);
      samples[variant] = await sample(page);
      await page.close();
    }
    const full = samples["as shipped"];
    const frames = full.intervals.length;
    // Programs used while loading, or only now and then, are not in every sample.
    const parts = ["as shipped", "flat shaders", "no fill"];
    const drawn = full.passes.filter(({ id }) => parts.every((v) => samples[v].passes.find((pass) => pass.id === id)?.timed));
    if (!drawn.length) throw new Error("the page made no draw call this script counts");
    const gpu = (variant, id) => {
      const { intervals, passes } = samples[variant];
      const pass = passes.find((pass) => pass.id === id);
      return ((pass.nanoseconds / pass.timed) * pass.queries) / intervals.length / 1e6;
    };
    const fps = (1000 / summary(full.intervals).mean).toFixed(1);
    console.log(`${width}x${height}: ${fps} fps without a limit, ${ms(summary(full.work).mean)} ms of script a frame\n`);
    console.log("| Program, by its uniforms | Draws | Triangles | GPU ms | Vertices | Fill | Shader |");
    console.log("| --- | --- | --- | --- | --- | --- | --- |");
    for (const { id, label, draws, triangles } of drawn) {
      const [all, flat, vertices] = parts.map((v) => gpu(v, id));
      console.log(
        `| ${label} | ${(draws / frames).toFixed(1)} | ${Math.round(triangles / frames)} | ${ms(all)} | ${ms(vertices)} | ${ms(flat - vertices)} | ${ms(all - flat)} |`,
      );
    }
    console.log("\n| Sound | fps | Script ms | CPU cores in use |");
    console.log("| --- | --- | --- | --- |");
    for (const [label, { intervals, work, cpu }] of [["off", full], ["on", samples["sound on"]]]) {
      const cores = Object.entries(cpu).map(([type, used]) => `${type} ${used.toFixed(2)}`);
      console.log(
        `| ${label} | ${(1000 / summary(intervals).mean).toFixed(1)} | ${ms(summary(work).mean)} | ${cores.join(", ")} |`,
      );
    }
    console.log();
  }
}

await (options.cost ? costs() : frameIntervals());
