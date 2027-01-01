// A long session: node tests/session.cjs [dist]. Needs `trunk build` first, and Playwright.
// Watches every scene and looks at every hero in every colour. A hero who comes last must still be seen, in the menu and in a run.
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

const SCENES = { opening: 6, stopped: 9, sang: 9, memory: 24 };
const OTHERS = ["Ember", "Cairn", "Gale", "Rill", "Knell", "Wisp", "Thorn"];
const pick = (kind, form, skin) => ({ kind, form, skin, talents: Array(12).fill(0), skill: 1 });

(async () => {
  const browser = await chromium.launch({ args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"] });
  const p = await (await browser.newContext({ viewport: { width: 300, height: 420 } })).newPage();
  await p.addInitScript(() => (localStorage["heart-of-the-titan/progress"] = JSON.stringify({ v: 2, hints: ["opening"] })));
  await p.goto(`http://localhost:${server.address().port}/?quality=0`);
  await p.waitForFunction(() => window.wasmBindings && (document.getElementById("loading")?.hidden ?? true), null, { timeout: 60_000 });
  await p.addStyleTag({ content: "body > *:not(canvas):not(:has(canvas)) { visibility: hidden !important }" });
  const order = (o) => p.evaluate((o) => window.wasmBindings.order(JSON.stringify(o)), o);
  const wait = (ms) => p.waitForTimeout(ms);
  /** How many dots have the gold of Fern's third look. */
  const gold = async () => {
    const png = (await p.screenshot()).toString("base64");
    return p.evaluate(async (png) => {
      const image = await createImageBitmap(await (await fetch("data:image/png;base64," + png)).blob());
      const c = new OffscreenCanvas(image.width, image.height).getContext("2d");
      c.drawImage(image, 0, 0);
      const d = c.getImageData(0, 0, image.width, image.height).data;
      let n = 0;
      for (let i = 0; i < d.length; i += 4) n += d[i] > 150 && d[i + 1] > 0.55 * d[i] && d[i + 1] < 0.85 * d[i] && d[i + 2] < 0.3 * d[i];
      return n;
    }, png);
  };

  await order({ t: "look", quality: 0, ratio: 1 });
  await wait(2000);
  for (const [tale, shots] of Object.entries(SCENES)) {
    for (let shot = 0; shot < shots; shot++) {
      await order({ t: "tale", tale, shot });
      // Some models only come in after a moment.
      await wait(650);
    }
  }
  await order({ t: "told" });
  for (const hero of OTHERS) for (const form of [0, 1, 2]) for (const skin of [1, 2]) {
    await order({ t: "menu", hero, form, skin });
    await wait(130);
  }
  const seen = {};
  await order({ t: "menu", hero: "Fern", form: 2, skin: 0 });
  await wait(900);
  seen.menuGreen = await gold();
  await order({ t: "menu", hero: "Fern", form: 2, skin: 2 });
  await wait(900);
  seen.menu = await gold();
  const play = (skin) => order({ t: "play", setup: { seed: 7, picks: [pick("Fern", 2, skin), null, null], depth: 0, song: false, omen: null, first: false }, me: 0, people: [true, false, false], leader: 0, back: false });
  await play(0);
  await wait(1500);
  seen.runGreen = await gold();
  await play(2);
  await wait(1500);
  seen.run = await gold();
  console.log(seen);
  assert(seen.menu > seen.menuGreen + 1500, "the hero can be seen in the menu");
  assert(seen.run > seen.runGreen + 150, "the hero can be seen in a run");
  console.log("everyone can be seen after a long session");
  process.exit(0);
})().catch((e) => (console.error(e.message), process.exit(1)));
