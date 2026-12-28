// What makes a phone stutter: node tests/smooth.cjs [dist]. Needs `trunk build` first, and Playwright.
// Counts what the game makes anew while a run is played. How long a frame takes depends on the computer, this doesn't.
const { chromium } = require("playwright");
const http = require("http"), fs = require("fs"), path = require("path"), assert = require("assert");
const dist = process.argv[2] ?? path.join(__dirname, "../dist");
const TYPES = { js: "text/javascript", html: "text/html", wasm: "application/wasm", css: "text/css", svg: "image/svg+xml" };
const server = http.createServer((q, s) => {
  const f = q.url.split("?")[0];
  fs.readFile(path.join(dist, f === "/" ? "index.html" : f), (e, b) => {
    s.writeHead(e ? 404 : 200, { "content-type": TYPES[f.split(".").pop()] ?? "text/html" });
    s.end(b);
  });
}).listen(0);

(async () => {
  const b = await chromium.launch({ args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"] });
  const p = await (await b.newContext({ viewport: { width: 200, height: 400 } })).newPage();
  p.on("pageerror", (e) => console.log("page error:", e.message));
  await p.addInitScript(() => {
    localStorage["heart-of-the-titan/progress"] = JSON.stringify({ v: 2, hints: ["opening"], paid: ["a"], choice: { hero: "Ember", bots: ["Knell", "Gale"] } });
    const count = (window.count = { frames: 0, bytes: 0, big: 0, made: {} });
    const gl = WebGL2RenderingContext.prototype;
    for (const k of ["createBuffer", "createTexture", "createFramebuffer", "createVertexArray", "linkProgram"]) {
      const f = gl[k];
      gl[k] = function (...x) { return (count.made[k] = (count.made[k] ?? 0) + 1), f.apply(this, x); };
    }
    const data = gl.bufferData;
    gl.bufferData = function (...x) {
      const n = typeof x[1] === "number" ? x[1] : (x[1]?.byteLength ?? 0);
      if (n > 40_000) count.big++;
      return data.apply(this, x);
    };
    const part = gl.bufferSubData;
    gl.bufferSubData = function (...x) { return (count.bytes += x[4] || x[2].byteLength), part.apply(this, x); };
    const step = () => (count.frames++, requestAnimationFrame(step));
    requestAnimationFrame(step);
  });
  await p.goto(`http://localhost:${server.address().port}/?quality=2`);
  await p.waitForFunction(() => window.titan && document.getElementById("loading").hidden);
  await p.click("#play");
  await p.waitForFunction(() => window.titan.playing && window.titan.tick > 40);
  const before = await p.evaluate(() => structuredClone(count));
  await p.keyboard.down("w");
  await p.waitForFunction((n) => count.frames > n + 200, before.frames, { timeout: 60_000 });
  const now = await p.evaluate(() => count);
  const frames = now.frames - before.frames;
  const made = Object.fromEntries(Object.entries(now.made).map(([k, n]) => [k, n - (before.made[k] ?? 0)]));
  const big = now.big - before.big;
  console.log(`${frames} frames: ${big} large buffers, ${Math.round((now.bytes - before.bytes) / frames / 1000)} kB sent for each frame, made anew: ${JSON.stringify(made)}`);
  assert(!made.linkProgram, "shaders are made ready while someone plays");
  assert(big < 20, "large buffers come and go");
  console.log("nothing large is made anew while playing");
  process.exit(0);
})().catch((e) => (console.error(e.message), process.exit(1)));
