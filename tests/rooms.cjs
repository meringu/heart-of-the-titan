// Plays a run between browser pages: node tests/rooms.cjs [local|real] [dist]
// Needs `trunk build` first, and Playwright. "real" connects through the public relays, as phones do.
const { chromium } = require("playwright");
const http = require("http"), fs = require("fs"), path = require("path"), assert = require("assert");
const real = process.argv[2] === "real";
const dist = process.argv[3] ?? path.join(__dirname, "../dist");
const TYPES = { js: "text/javascript", html: "text/html", wasm: "application/wasm", css: "text/css", svg: "image/svg+xml" };
const server = http.createServer((q, s) => {
  const f = q.url.split("?")[0];
  fs.readFile(path.join(dist, f === "/" ? "index.html" : f), (e, b) => {
    s.writeHead(e ? 404 : 200, { "content-type": TYPES[f.split(".").pop()] ?? "text/html" });
    s.end(b);
  });
}).listen(0);
const launch = () => chromium.launch({ args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"] });
const hud = (p) => p.evaluate(() => window.titan);
const until = (p, what, f, ms = 40_000) => p.waitForFunction(f, null, { timeout: ms }).catch(() => assert.fail("never happened: " + what));

/** Walks straight ahead until cards come up, as they do beside the omens and the first gift. */
async function walk(p, what) {
  await p.bringToFront();
  await p.keyboard.down("KeyW");
  await until(p, what, () => !!window.titan.offer);
  await p.keyboard.up("KeyW");
}

/** Takes the first card until there is nothing more to choose. */
async function choose(p) {
  while (await p.evaluate(() => !!window.titan.offer)) {
    // Cards don't listen right after they come up.
    await p.waitForTimeout(900);
    const card = p.locator("#offer .card:enabled").first();
    if (await card.count()) await card.click().catch(() => {});
    await p.waitForTimeout(500);
  }
}

(async () => {
  const base = `http://localhost:${server.address().port}/?quality=0${real ? "" : "&net=local"}`;
  const first = await launch();
  const browsers = [first, real ? await launch() : first];
  const shared = await first.newContext({ viewport: { width: 240, height: 420 } });
  const pages = [];
  for (const b of browsers) {
    const c = real ? await b.newContext({ viewport: { width: 240, height: 420 } }) : shared;
    const p = await c.newPage();
    p.on("pageerror", (e) => console.log("page error:", e.message));
    pages.push(p);
  }
  const [host, guest] = pages;
  // The host knows the opening. A guest who is new comes straight into the room.
  await host.addInitScript(() => (localStorage["heart-of-the-titan/progress"] ??= JSON.stringify({ v: 2, hints: ["opening"] })));
  await host.goto(base);
  await until(host, "the menu", () => !document.getElementById("menu").hidden && document.getElementById("loading").hidden);
  await host.click("#friends");
  await host.click("#host");
  const link = await host.evaluate(() => location.href);
  let t = Date.now();
  await guest.goto(link);
  await until(guest, "a seat in the room", () => document.getElementById("seats").textContent.includes("You") && document.getElementById("net-status").textContent.includes("2 phones"));
  console.log("joined after", Date.now() - t, "ms with loading");
  await until(guest, "the end of loading", () => document.getElementById("loading").hidden);
  await guest.click("#room-heroes label:has(input[value=Gale])");
  await until(host, "the guest's hero", () => document.getElementById("seats").textContent.includes("Gale"));
  await host.click("#start");
  for (const p of pages) await until(p, "a run", () => window.titan.playing && window.titan.tick > 40);
  assert((await Promise.all(pages.map(hud))).every((h) => h.entrance && !h.offer), "the run begins in the entrance, with nothing to choose yet");
  await walk(host, "the omens");
  await choose(host);
  await until(guest, "the omen", () => !!window.titan.omen);
  for (const p of pages) {
    await walk(p, "the gifts");
    await choose(p);
  }
  for (const p of pages) await until(p, "an open door", () => window.titan.gifts.length > 0 && window.titan.marks.some((m) => m.t === "door"));
  let [a, b] = [await hud(host), await hud(guest)];
  assert(a.leader && !b.leader && a.me !== b.me && b.heroes[b.me].kind === "Gale");
  assert(Math.abs(a.tick - b.tick) < 25, `ticks ${a.tick} and ${b.tick}`);
  assert(a.heroes[b.me].person && b.heroes[a.me].person);
  console.log("in step at", a.tick, b.tick);

  await guest.reload();
  await until(guest, "the run again after a reload", () => window.titan?.playing && window.titan.tick > 100 && !window.titan.replaying && !window.titan.waiting);
  await until(host, "the guest as a person again", () => window.titan.heroes.filter((h) => h.person).length === 2);
  [a, b] = [await hud(host), await hud(guest)];
  assert(Math.abs(a.tick - b.tick) < 40 && a.leader && !b.leader, `after the reload: ${a.tick} and ${b.tick}`);
  console.log("back after a reload at", a.tick, b.tick);

  await until(guest, "the run in the progress", () => localStorage.getItem("heart-of-the-titan/progress").includes('"mode":"friends"'));
  assert((await hud(guest)).gifts.length > 0, "the gifts are there after the reload");

  await host.close({ runBeforeUnload: false });
  await until(guest, "the guest leading", () => window.titan.leader && window.titan.heroes.filter((h) => h.person).length === 1);
  const from = (await hud(guest)).tick;
  await guest.waitForTimeout(1500);
  b = await hud(guest);
  assert(b.tick > from && a.desyncs === 0 && b.desyncs === 0);
  console.log("carried on alone at", b.tick);
  process.exit(0);
})().catch((e) => (console.error(e.message), process.exit(1)));
