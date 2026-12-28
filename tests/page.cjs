// Checks the page around the game with a stand-in for the game: node tests/page.cjs. Needs Playwright.
// With a folder and part of a name it takes pictures of those screens. With - in place of the folder it runs the checks of that name.
const { chromium } = require("playwright");
const http = require("http"), fs = require("fs"), path = require("path"), assert = require("assert");
const mock = require("./mock.cjs");
const pictures = process.argv[2];
const only = process.argv[3];
if (pictures && pictures !== "-") fs.mkdirSync(pictures, { recursive: true });
const root = path.join(__dirname, "..");
const TYPES = { js: "text/javascript", html: "text/html", css: "text/css", svg: "image/svg+xml", woff2: "font/woff2" };
const server = http.createServer((q, s) => {
  const f = q.url.split("?")[0];
  fs.readFile(path.join(root, f === "/" ? "index.html" : f), (e, b) => {
    s.writeHead(e ? 404 : 200, { "content-type": TYPES[f.split(".").pop()] ?? "text/html" });
    s.end(b);
  });
}).listen(0);
const SIZES = [[360, 640], [390, 844], [844, 390], [1280, 800]];
const errors = [];

/** Progress of someone who has played for a while. */
const PLAYED = {
  v: 2, echoes: 214, heroes: ["Rill", "Knell"], forms: { Ember: [1], Gale: [1, 2] }, talents: [2, 1, 0, 1, 0, 1, 0, 0, 2, 0, 0, 0], depth: 6, memories: 9,
  feats: ["Inside", "Through the shell", "Out of breath", "Swallowed", "Stopped", "Untouched"],
  seen: { gifts: ["CinderAttack", "Bellows", "Pyre", "Steam"], relics: ["OldBoot", "Cork", "Lens"], foes: ["Mite", "Spitter", "Tusker", "Hermit", "Gnat", "Choir", "Antibody"] },
  records: { Ember: { runs: 14, wins: 3, rooms: 24, depth: 4, fastest: 702, hit: 1240, kills: 388 }, Gale: { runs: 3, wins: 0, rooms: 11, hit: 310, kills: 120 } },
  hints: ["walk", "attack", "skill", "ground", "ult", "door", "waking"],
  choice: { hero: "Ember", forms: { Ember: 1 }, depth: 3, bots: ["Fern", null] },
  paid: [],
};

const GIFTS = [["CinderAttack", 0, 2, 32], ["RotSkill", 2, 0, 14], ["StormUltimate", 1, 0, 48], ["Bellows", 1, 1, 26], ["Tinder", 0, 0, 40], ["Pyre", 2, 0, 25], ["Firedamp", 2, 0, 70]]
  .map(([id, rarity, level, value]) => ({ id, rarity, level, value }));
const FIGHT = { phase: "fight", offer: null, world: 1, step: 2, rooms: 9, wake: 0.47, stage: 2, beat: 0.4, skill: 0.4, skill_seconds: 2.6, ult: 0.72, marrow: 134, gifts: GIFTS, relics: ["OldBoot", "Cork"],
  tally: { fought: 341, kills: 143, elites: 2, nerves: 1, flawless: 3, echoes: 36, score: 1530, feats: [0, 1], met: ["Mite", "Gnat"] } };
const CLEAR = { ...FIGHT, phase: "clear", skill: 1, skill_seconds: 0 };
const mark = (o) => ({ room: null, reward: null, spirit: null, foe: null, hero: null, goal: null, hidden: false, held: 0, ...o });
const door = (x, room, o) => mark({ t: "door", x, y: 0.28, room, ...o });
const task = (goal, o) => ({ task: { goal, fate: "open", part: 0.4, hp: null, seconds: null, ...o }, room: "fight", step: 2 });
const GOALS = ["Hold", "Nests", "Light", "Hunt", "Quiet"].map((g) => "goal " + g);
/** Runs that ended, newest first. */
const PAST = [
  { hero: "Ember", form: 1, depth: 4, omen: "GlassBones", mode: "solo", how: "stopped", world: 3, step: 5, rooms: 24, fought: 702, gifts: GIFTS, relics: ["OldBoot", "Cork"], arts: ["FlyingSparks"] },
  { hero: "Knell", form: 0, depth: 0, omen: "LoudHearts", mode: "trial", trial: "bells", how: "fell", world: 1, step: 3, rooms: 10, fought: 301, gifts: [], relics: [], arts: [] },
  { hero: "Gale", form: 2, depth: 2, omen: "ManyTasks", mode: "daily", how: "left", world: 0, step: 2, rooms: 3, fought: 96, gifts: GIFTS.slice(0, 2), relics: [], arts: [] },
];
const TRIED = { tinder: { tries: 2, won: true, score: 5120, rooms: 24, fastest: 655 }, garden: { tries: 1, won: false, score: 1240, rooms: 11 } };

/** Every screen: how to get there from the menu. In the page, `mock.set` changes what the game says. */
const SCREENS = {
  "menu-first": { fresh: true },
  menu: {},
  "menu-locked": { go: (p) => p.locator("#heroes input[value=Thorn]").check({ force: true }) },
  "menu-saved": { saved: true },
  details: { go: (p) => p.evaluate(() => document.getElementById("about").click()) },
  setup: { go: (p) => p.click("#setup") },
  friends: { go: (p) => p.click("#friends") },
  room: { go: async (p) => (await p.click("#friends"), await p.click("#host"), await p.waitForFunction(() => document.querySelector("#seats li:not(.empty)") && document.querySelector("#net-status").textContent.includes("Waiting"))) },
  daily: { go: (p) => p.click("#daily"), more: { daily: { [Math.floor(Date.now() / 86_400_000)]: { run: "x", hero: "Gale", form: 1, depth: 2, score: 3120, won: true, rooms: 24 }, [Math.floor(Date.now() / 86_400_000) - 2]: { run: "y", hero: "Knell", form: 0, depth: 0, score: 810, won: false, rooms: 7 } } } },
  talents: { go: (p) => p.click("#talents") },
  ...Object.fromEntries(["Creatures", "Gifts", "Arts", "Omens", "Rooms", "Relics", "Memories", "Feats", "Records"].map((t) => [`book-${t.toLowerCase()}`, { go: async (p) => {
    await p.click("#book");
    await p.click(`#tabs button:text-is("${t}")`);
    if (["Gifts", "Arts"].includes(t)) await p.click("#page details:first-of-type summary");
  } }])),
  how: { go: (p) => p.click("nav [data-open=how]") },
  settings: { go: (p) => p.click("#menu [data-open=settings]") },
  ask: { saved: true, go: (p) => p.click("#play") },
  "details-looks": { more: { records: { ...PLAYED.records, Ember: { ...PLAYED.records.Ember, depth: 5, forms: { 0: 1, 1: 5 } } }, choice: { ...PLAYED.choice, skins: { Ember: 2 } } }, go: async (p) => (await p.click("#about"), await p.locator("#hero-more").evaluate((e) => e.scrollIntoView())) },
  "details-shut": { go: async (p) => (await p.locator("#heroes input[value=Fern]").check({ force: true }), await p.click("#about"), await p.locator("#hero-more").evaluate((e) => e.scrollIntoView())) },
  trials: { more: { trials: TRIED }, go: async (p) => (await p.click("#daily"), await p.click('#runs-tabs button:text-is("Trials")')) },
  history: { more: { history: PAST }, go: async (p) => (await p.click("#book"), await p.click('#tabs button:text-is("Records")'), await p.locator("#page details summary").first().click(), await p.locator("#page details").first().evaluate((e) => e.scrollIntoView())) },
  first: { run: {} },
  omen: { omens: true, run: {} },
  "omen-long": { omens: true, run: {}, then: () => mock.set({ offer: { ...mock.hud.offer, n: 1, cards: [mock.card({ t: "omen", omen: "TwoVoices" }), mock.card({ t: "omen", omen: "UneasyGround" })] } }) },
  "omen-wait": { party: 2, run: { offer: null, omen: null }, then: () => (mock.hud.heroes[1].choosing = true) },
  "first-late": { party: 3, run: {}, then: () => (mock.hud.heroes[2].choosing = true) },
  art: { run: CLEAR, then: () => mock.set({ offer: { kind: "art", spirit: null, event: null, station: false, leave: true, reroll: false, cards: mock.arts("Ember").slice(0, 3).map((art) => mock.card({ t: "art", art })) } }) },
  ...Object.fromEntries([["Hold", {}], ["Nests", { part: 0.67 }], ["Light", { hp: 0.7 }], ["Hunt", { seconds: 23 }], ["Quiet", { part: 0.82 }]].flatMap(([g, o]) => [
    [`task-${g.toLowerCase()}`, { run: { ...FIGHT, ...task(g, o) } }],
    [`task-${g.toLowerCase()}-later`, { more: { hints: [...PLAYED.hints, ...GOALS] }, run: { ...FIGHT, ...task(g, o), marks: [mark({ t: "goal", x: 1.5, y: 0.4, goal: g })] } }],
  ])),
  "task-news": { more: { hints: [...PLAYED.hints, ...GOALS] }, run: { ...FIGHT, ...task("Hunt", { fate: "reached" }) }, then: () => mock.set({ news: [{ t: "goal", goal: "Hunt", reached: true }, { t: "goal", goal: "Light", reached: false }, { t: "stolen", amount: 12 }] }) },
  doors4: { party: 3, run: { ...CLEAR, marks: [door(0.12, "fight", { reward: "gift", spirit: "Cinder", goal: "Quiet" }), door(0.38, "fight", { reward: "art", goal: "Light", held: 0.5 }), door(0.62, "elite", { reward: "relic" }), door(0.88, null, { hidden: true })] }, then: () => mock.set({ news: [{ t: "clear" }, { t: "goal", goal: "Quiet", reached: true }] }) },
  "doors-near": { run: { ...CLEAR, marks: [door(0.44, "fight", { reward: "gift", spirit: "Storm" }), door(0.5, "event"), door(0.56, "boss", { foe: "RootMother" })] }, then: () => mock.set({ news: [{ t: "clear" }] }) },
  fight: { run: FIGHT, then: () => mock.set({ numbers: [[0.4, 0.4, 32, "hit"], [0.6, 0.42, 128, "critical"], [0.5, 0.56, 18, "hurt"], [0.45, 0.6, 30, "heal"], [0.7, 0.5, 9, "slow"]].map(([x, y, n, t]) => ({ x, y, n, t })) }), wait: 130 },
  low: { run: { ...FIGHT, stage: 4, wake: 0.97, ult: 1, skill: 1, skill_seconds: 0 }, then: () => ((mock.hud.heroes[0].hp = 61), (mock.hud.heroes[0].shield = 90), mock.set({ news: [{ t: "stage", stage: 4, calmed: false }] })) },
  friends3: { party: 3, run: { ...FIGHT, marks: [mark({ t: "friend", x: 0.7, y: 0.6, hero: 1 }), mark({ t: "friend", x: 1.4, y: 0.4, hero: 2 })] }, then: () => (Object.assign(mock.hud.heroes[1], { down: true, hp: 0, helped: 0.4 }), Object.assign(mock.hud.heroes[2], { hp: 300, choosing: true }), mock.set({ news: [{ t: "down", hero: 1 }] })) },
  boss: { run: { ...FIGHT, room: "boss", step: 5, boss: { foe: "Hermit", hp: 0.64, shield: 0.2, phase: 1 } }, then: () => mock.set({ news: [{ t: "boss", foe: "Hermit" }] }), wait: 900 },
  world: { run: { ...FIGHT, step: 0 }, then: () => mock.set({ news: [{ t: "world", world: 1 }] }), wait: 900 },
  doors: { run: { ...CLEAR, marks: [mark({ t: "door", x: 0.2, y: 0.3, room: "fight", reward: "gift", spirit: "Cinder", held: 0.6 }), mark({ t: "door", x: 0.52, y: 0.27, room: "elite", reward: "relic" }), mark({ t: "door", x: 0.86, y: 0.3, room: "rest" }), mark({ t: "nerve", x: 0.3, y: 0.62 })] }, then: () => mock.set({ news: [{ t: "clear" }] }) },
  "doors-away": { run: { ...CLEAR, marks: [mark({ t: "door", x: 0.3, y: -0.4, room: "event" }), mark({ t: "door", x: 0.7, y: -0.4, room: "boss", foe: "RootMother" })], tally: { ...FIGHT.tally, memories: 1 } } },
  news: { run: CLEAR, then: () => mock.set({ news: [{ t: "took", hero: 0, gift: null, relic: "HunterKnot", improved: false }, { t: "took", hero: 0, gift: "Bellows", relic: null, improved: true }, { t: "marrow", amount: 45 }] }) },
  spirit: { run: CLEAR, then: () => mock.set({ rerolls: 2, offer: { kind: "spirit", spirit: "Marrow", event: null, station: false, leave: true, reroll: true, cards: [mock.card({ gift: "MarrowAttack", rarity: 2, value: 10, replaces: "CinderAttack" }), mock.card({ gift: "Splinters", rarity: 1, value: 63 }), mock.card({ gift: "Ossify", rarity: 2, value: 220 })] } }) },
  spirit4: { run: CLEAR, then: () => mock.set({ rerolls: 0, offer: { kind: "spirit", spirit: "Blood", event: null, station: false, leave: true, reroll: true, cards: [mock.card({ gift: "BloodUltimate", rarity: 1, value: 84, replaces: "StormUltimate" }), mock.card({ gift: "FirstBlood", rarity: 2, value: 50 }), mock.card({ gift: "Trophy", value: 5 }), mock.card({ gift: "BloodSkill", value: 45, replaces: "RotSkill" })] } }) },
  relics: { run: CLEAR, then: () => mock.set({ offer: { kind: "boss", spirit: null, event: null, station: false, leave: true, reroll: false, cards: ["FrozenTear", "WaspNest", "BottledStorm"].map((relic) => mock.card({ t: "relic", relic })) } }) },
  improve: { run: CLEAR, then: () => mock.set({ offer: { kind: "improve", spirit: null, event: null, station: false, leave: true, reroll: false, cards: [["CinderAttack", 38, 32], ["RotSkill", 18, 14], ["Firedamp", 91, 70]].map(([gift, value, now]) => mock.card({ t: "improve", gift, value, now, rarity: 1, level: 1 })) } }) },
  rest: { run: { ...CLEAR, marks: [mark({ t: "fire", x: 0.5, y: 0.4 })] }, then: () => mock.set({ offer: { kind: "rest", spirit: null, event: null, station: true, leave: false, reroll: false, cards: [mock.card({ t: "heal", amount: 45 }), mock.card({ t: "calm", amount: 180 }), mock.card({ t: "improve", gift: "Tinder", value: 52, now: 40, level: 1 })] } }) },
  shop: { run: CLEAR, then: () => mock.set({ offer: { kind: "shop", spirit: null, event: null, station: true, leave: false, reroll: false, cards: [mock.card({ t: "relic", relic: "FourthLeaf", price: 98 }), mock.card({ t: "relic", relic: "OiledCloak", price: 141, can: false }), mock.card({ gift: "RimeWalk", rarity: 1, value: 13, price: 66 }), mock.card({ gift: "Glaze", rarity: 1, value: 35, price: 71 }), mock.card({ t: "heal", amount: 35, price: 42 }), mock.card({ t: "calm", amount: 110, price: 47 })] } }) },
  event: { run: CLEAR, then: () => mock.set({ offer: { kind: "event", spirit: null, event: 10, station: true, leave: false, reroll: false, cards: [0, 1, 2].map((choice) => mock.card({ t: "choice", choice })) } }) },
  nerve: { run: CLEAR, then: () => mock.set({ offer: { kind: "nerve", spirit: null, event: null, station: true, leave: false, reroll: false, cards: [mock.card({ t: "nerve" })] } }) },
  song: { run: { ...FIGHT, phase: "song", world: 3, step: 5 }, then: () => mock.set({ offer: { kind: "song", spirit: null, event: null, station: false, leave: false, reroll: false, cards: [mock.card({ t: "stop" }), mock.card({ t: "sing" })] } }) },
  pause: { run: FIGHT, go: (p) => p.click("#pause") },
  build: { run: CLEAR, go: async (p) => (await p.click("#build"), await p.click("#pack-body summary")) },
  "build-full": { run: { ...CLEAR, omen: "UneasyGround", arts: ["FlyingSparks"] }, go: (p) => p.click("#build") },
  "pause-omen": { run: { ...FIGHT, omen: "ShallowSleep", depth: 12 }, go: (p) => p.click("#pause") },
  broken: { run: FIGHT, go: (p) => p.evaluate(() => document.getElementById("game").dispatchEvent(new Event("webglcontextlost"))) },
  replaying: { run: { ...FIGHT, replaying: 3000, tick: 2200 } },
  lost: { run: { ...FIGHT, lost: true } },
  hint: { run: FIGHT, more: { hints: [] } },
  "end-lost": { run: { ...FIGHT, tally: { ...FIGHT.tally, feats: [0, 1, 23], memories: 1 } }, then: () => mock.set({ phase: "lost" }), wait: 4600 },
  "end-stopped": { party: 3, run: { ...FIGHT, world: 3, step: 5, rooms: 24, depth: 6 }, then: () => mock.set({ phase: "won", tally: { ending: 1, echoes: 248, feats: [0, 1, 2, 3, 4, 8, 9] } }), wait: 5400 },
  "end-felled": { more: { echoes: 200 }, run: { ...FIGHT, omen: "Giants" }, then: () => mock.set({ phase: "lost", tally: { felled: "Angler", feats: [0, 1] } }), wait: 4600 },
  "end-trial": { more: { trials: { tinder: TRIED.tinder } }, start: async (p) => (await p.click("#daily"), await p.click('#runs-tabs button:text-is("Trials")'), await p.click(".trials li:nth-child(2) button")), run: { ...FIGHT, world: 3, step: 5, rooms: 24 }, then: () => mock.set({ phase: "won", tally: { ending: 1, echoes: 150, feats: [0, 1] } }), wait: 5400 },
  "end-sang": { run: { ...FIGHT, world: 3, step: 5, rooms: 24 }, then: () => mock.set({ phase: "won", tally: { ending: 2, echoes: 180, feats: [5] } }), wait: 5400 },
};

const b = { at: null };
async function page(size, stored, still = true) {
  const phone = size[0] !== 1280;
  const c = await b.at.newContext({ viewport: { width: size[0], height: size[1] }, hasTouch: phone, isMobile: phone, deviceScaleFactor: 1 });
  const p = await c.newPage();
  p.on("pageerror", (e) => errors.push(e.message));
  p.on("console", (m) => m.type() === "error" && errors.push(m.text()));
  await p.addInitScript({ content: mock.script(still) });
  if (stored) {
    await p.addInitScript((s) => {
      if (!sessionStorage.stored) for (const [k, v] of Object.entries(s)) localStorage.setItem("heart-of-the-titan/" + k, JSON.stringify(v));
      sessionStorage.stored = 1;
    }, stored);
  }
  await p.goto(`http://localhost:${server.address().port}/?net=local`);
  await p.waitForFunction(() => document.getElementById("loading").hidden);
  return p;
}
/** One more page in a context, which shares its storage and can talk to the others. */
async function tab(c, url) {
  const p = await c.newPage();
  p.on("pageerror", (e) => errors.push(e.message));
  await p.addInitScript({ content: mock.script() });
  await p.goto(url);
  await p.waitForFunction(() => document.getElementById("loading").hidden);
  return p;
}
const progress = (p) => p.evaluate(() => JSON.parse(localStorage.getItem("heart-of-the-titan/progress")));

const RUN = { id: "solo-1", mode: "solo", me: 0, hero: "Ember", form: 1, depth: 3, world: 1, step: 2, rooms: 9, echoes: 36, memories: 0, found: [], feats: [] };
const SAVE = (hud = {}) => ({ id: "solo-1", version: "", me: 0, tick: 900, data: Buffer.from(JSON.stringify({ setup: {}, hud: {
  playing: true, replaying: 0, phase: "clear", room: "fight", depth: 3, beat: 0, pulse: 60, waves: 0, me: 0, rerolls: 0, boss: null, marks: [], leaving: 0, waiting: false, lost: false, leader: true, desyncs: 0, at: [0, 0], ms: 16, quality: 2, ...CLEAR, tick: 900,
  tally: { memories: 0, ending: 0, ...FIGHT.tally },
  heroes: [{ kind: "Ember", form: 1, empty: false, person: true, hp: 410, max: 520, shield: 0, down: false, helped: 0, choosing: false, kills: 20, falls: 0, damage: 9000, taken: 200, healing: 40, best_hit: 160 }], ...hud } })).toString("base64") });

/** What is wrong with how the page is laid out right now. */
function faults(touch) {
  const out = [];
  const name = (e) => `${e.tagName.toLowerCase()}${e.id ? "#" + e.id : e.className?.baseVal === undefined && e.className ? "." + e.className.split(" ")[0] : ""} "${(e.ariaLabel || e.textContent).trim().slice(0, 30)}"`;
  const top = [...document.querySelectorAll("dialog[open]")].at(-1);
  const scope = top ?? document.body;
  const seen = (e) => e.checkVisibility({ checkVisibilityCSS: true, checkOpacity: true }) && !e.closest(".off, #loading, #touch, #numbers");
  if (document.documentElement.scrollWidth > innerWidth) out.push(`the page is ${document.documentElement.scrollWidth} wide`);
  for (const e of scope.querySelectorAll("*")) {
    if (e.closest("svg") || !seen(e)) continue;
    const r = e.getBoundingClientRect();
    if (!r.width || !r.height) continue;
    const css = getComputedStyle(e);
    const text = [...e.childNodes].some((n) => n.nodeType === 3 && n.data.trim());
    // Text wider than what holds it.
    if (text && css.overflowX !== "auto" && e.scrollWidth > e.clientWidth + 1 && css.display !== "inline") out.push(`${name(e)} is cut off: ${e.scrollWidth} in ${e.clientWidth}`);
    if (text && !["auto", "scroll"].includes(css.overflowY) && css.display !== "inline" && e.scrollHeight > e.clientHeight + 6 && css.overflowY === "hidden") out.push(`${name(e)} is cut off below`);
    const inScroller = e.parentElement.closest(".tabs, .table");
    if (text && !inScroller && (r.left < -1 || r.right > innerWidth + 1)) out.push(`${name(e)} leaves the screen sideways: ${Math.round(r.left)} to ${Math.round(r.right)}`);
    let held = e.parentElement;
    while (held && !["auto", "scroll"].includes(getComputedStyle(held).overflowY)) held = held.parentElement;
    if (text && !held && (r.top < -1 || r.bottom > innerHeight + 1)) out.push(`${name(e)} leaves the screen: ${Math.round(r.top)} to ${Math.round(r.bottom)}`);
    if (touch && e.matches("button, input, select, summary, a") && !e.closest("label:has(input[type=radio])") && (r.width < 43.5 || r.height < 43.5)) out.push(`${name(e)} is ${Math.round(r.width)}×${Math.round(r.height)}`);
    if (touch && e.matches("label:has(input[type=radio])") && (r.width < 41.5 || r.height < 43.5)) out.push(`${name(e)} is ${Math.round(r.width)}×${Math.round(r.height)}`);
  }
  // Things that stand still in a run must not lie on each other.
  const parts = [...document.querySelectorAll("#wake, #where, #pause, #friends-bars, #boss, #toasts > *, #mine, #skill, #ult, #hint, #memory, #offer, #task, .mark")].filter((e) => !top && e.closest("#hud, #toasts") && !document.getElementById("hud").hidden && seen(e));
  for (const [i, a] of parts.entries()) {
    for (const o of parts.slice(i + 1)) {
      const [x, y] = [a.getBoundingClientRect(), o.getBoundingClientRect()];
      if (a.id === "friends-bars" && o.matches(".toast")) continue;
      // The sheet of a place covers what is behind it.
      if ([a, o].some((e) => e.matches(".mark")) && [a, o].some((e) => e.id === "offer")) continue;
      if (x.width && y.width && Math.min(x.right, y.right) - Math.max(x.left, y.left) > 2 && Math.min(x.bottom, y.bottom) - Math.max(x.top, y.top) > 2) out.push(`${name(a)} lies on ${name(o)}`);
    }
  }
  return out;
}

async function screens() {
  const bad = [];
  const look = async (size) => {
    for (const [name, s] of Object.entries(SCREENS)) {
      if (only && !name.match(only)) continue;
      const stored = s.fresh ? null : { progress: { ...PLAYED, ...s.more, ...(s.saved ? { run: RUN } : {}) }, ...(s.saved ? { run: SAVE() } : {}) };
      const p = await page(size, stored);
      if (s.run) {
        if (s.party) await p.evaluate(() => (document.getElementById("setup").click(), (document.getElementById("bot-2").value = "Knell"), document.getElementById("bot-2").dispatchEvent(new Event("change")), document.getElementById("setup-dialog").close()));
        if (s.omens) await p.evaluate(() => (mock.omens = true));
        await (s.start ? s.start(p) : p.click("#play"));
        await p.waitForFunction(() => !document.getElementById("hud").hidden);
        await p.evaluate((o) => mock.set(o), s.run);
        await p.waitForTimeout(60);
        if (s.then) await p.evaluate(s.then);
        await p.waitForTimeout(s.wait ?? 900);
      }
      if (s.go) await s.go(p);
      await p.waitForTimeout(350);
      const f = await p.evaluate(faults, size[0] !== 1280);
      for (const x of f) bad.push(`${name} at ${size.join("×")}: ${x}`);
      if (pictures) await p.screenshot({ path: path.join(pictures, `${name}-${size.join("x")}.png`) });
      await p.context().close();
    }
  };
  await Promise.all(SIZES.map(look));
  assert(!bad.length, "the layout is broken:\n" + bad.join("\n"));
  console.log(`${Object.keys(SCREENS).length} screens fit at ${SIZES.length} sizes`);
}

const PHONE = [390, 844];
const spiritOffer = () => mock.set({ phase: "clear", offer: { ...structuredClone(mock.first), kind: "spirit", spirit: "Cinder", leave: true } });
const picks = (p) => p.evaluate(() => mock.orders.filter((o) => o.t === "input" && o.pick).map((o) => o.pick));

/** No card is taken by a thumb that was already there, or right after the fight. */
async function thumbs() {
  const p = await page(PHONE, { progress: PLAYED }, false);
  await p.tap("#play");
  await p.waitForTimeout(900);
  await p.locator("#offer .card").first().tap();
  assert.deepEqual(await picks(p), [1], "a tap takes the first card");
  const cdp = await p.context().newCDPSession(p);
  const touch = (type, x, y) => cdp.send("Input.dispatchTouchEvent", { type, touchPoints: type === "touchEnd" ? [] : [{ x, y }] });
  await touch("touchStart", 195, 720);
  await touch("touchMove", 195, 690);
  await p.evaluate(spiritOffer);
  await p.waitForTimeout(1000);
  await touch("touchMove", 195, 700);
  await touch("touchEnd");
  await p.waitForTimeout(100);
  assert.deepEqual(await picks(p), [1], "a thumb that was already down takes nothing");
  await p.evaluate(() => (mock.hud.offer = null));
  await p.waitForTimeout(100);
  await p.evaluate(spiritOffer);
  await p.waitForTimeout(80);
  const at = await p.locator("#offer .card").nth(1).evaluate((e) => ((r) => [r.x + 60, r.y + 30])(e.getBoundingClientRect()));
  await p.touchscreen.tap(...at);
  await p.waitForTimeout(100);
  assert.deepEqual(await picks(p), [1], "a tap right after the fight takes nothing");
  await p.waitForTimeout(800);
  await p.touchscreen.tap(...at);
  await p.waitForTimeout(100);
  assert.deepEqual(await picks(p), [1, 2], "a tap a moment later does");
  assert.equal(await p.locator(".toast").count(), 0, "what the player chose is no news");
  await p.evaluate(spiritOffer);
  await p.waitForTimeout(900);
  await p.click("#offer footer button");
  assert.deepEqual(await picks(p), [1, 2, 14]);
  // A place in the room leaves space for walking away.
  await p.evaluate(() => mock.set({ offer: { kind: "rest", spirit: null, event: null, station: true, leave: false, reroll: false, cards: [mock.card({ t: "heal", amount: 45 })] } }));
  await p.waitForTimeout(100);
  await touch("touchStart", 195, 300);
  await touch("touchMove", 195, 270);
  await p.waitForTimeout(120);
  await touch("touchMove", 195, 250);
  await p.waitForTimeout(50);
  assert(await p.evaluate(() => mock.last("input").my > 0.5), "walking works while a place is open");
  await touch("touchEnd");
  await p.context().close();
  console.log("cards are only taken on purpose");
}

async function keys() {
  const p = await page([1280, 800], { progress: PLAYED }, false);
  await p.click("#play");
  await p.keyboard.press("2");
  assert.deepEqual(await picks(p), [], "not at once");
  await p.waitForTimeout(800);
  await p.keyboard.press("2");
  assert.deepEqual(await picks(p), [2]);
  await p.keyboard.down("KeyW");
  assert(await p.evaluate(() => mock.last("input").my === 1));
  await p.keyboard.up("KeyW");
  await p.keyboard.press("Space");
  assert.equal(await p.evaluate(() => mock.last("input").act), 2);
  await p.keyboard.press("KeyP");
  assert(await p.evaluate(() => mock.hud.paused && document.getElementById("pack-dialog").open), "P pauses");
  await p.keyboard.press("Escape");
  await p.waitForTimeout(100);
  assert(await p.evaluate(() => !mock.hud.paused && !document.querySelector("dialog[open]")), "Escape goes on");
  await p.context().close();
  console.log("the keyboard works");
}

/** Echoes, feats and memories are paid once, whatever happens to the page. */
async function paying() {
  const start = { ...PLAYED, echoes: 100 };
  const p = await page(PHONE, { progress: start }, false);
  await p.tap("#play");
  await p.evaluate((o) => mock.set({ ...o, tally: { ...o.tally, memories: 1, feats: [0, 10, 13] } }), CLEAR);
  await p.waitForTimeout(200);
  let k = await progress(p);
  assert.equal(k.memories, 10, "a memory counts at once");
  assert(k.feats.includes("Collector"), "so does a feat");
  assert.equal(k.echoes, 120, "and its pay");
  await p.waitForTimeout(300);
  await p.reload();
  await p.waitForFunction(() => document.getElementById("loading").hidden);
  assert(await p.isVisible("#resume"), "the run can go on after a reload");
  assert.match(await p.textContent("#resume"), /Ember, The Lungs, room 3 of 5/);
  await p.tap("#resume");
  await p.waitForTimeout(200);
  assert(await p.evaluate(() => mock.loaded));
  k = await progress(p);
  assert.deepEqual([k.memories, k.echoes], [10, 120], "nothing is paid again");
  await p.evaluate(() => mock.set({ tally: { memories: 2, echoes: 48 } }));
  await p.waitForTimeout(100);
  assert.equal((await progress(p)).memories, 11, "a second memory counts");
  await p.evaluate(() => mock.set({ phase: "lost", tally: { echoes: 48 } }));
  await p.waitForTimeout(100);
  assert.equal((await progress(p)).echoes, 168, "the run is paid when it ends");
  await p.reload();
  await p.waitForFunction(() => document.getElementById("loading").hidden);
  k = await progress(p);
  assert.deepEqual([k.echoes, k.run], [168, null], "and only once, also when the page closes before the end screen");
  assert(!(await p.isVisible("#resume")));
  assert.equal(k.records.Ember.runs, 15);

  await p.tap("#play");
  await p.evaluate((o) => mock.set({ ...o, tally: { echoes: 9 } }), FIGHT);
  await p.waitForTimeout(100);
  await p.tap("#pause");
  await p.tap("#give-up");
  await p.tap("#ask-yes");
  await p.waitForFunction(() => !document.getElementById("end").hidden);
  assert.equal((await progress(p)).echoes, 177, "giving up pays too");
  await p.tap("#done");
  assert.equal((await progress(p)).echoes, 177);

  // A saved run from other rules can't go on, but it pays.
  await p.tap("#play");
  await p.evaluate((o) => mock.set({ ...o, tally: { echoes: 21 } }), CLEAR);
  await p.waitForTimeout(200);
  await p.evaluate(() => addEventListener("pagehide", () => {
    const s = JSON.parse(localStorage.getItem("heart-of-the-titan/run"));
    localStorage.setItem("heart-of-the-titan/run", JSON.stringify({ ...s, version: "other" }));
  }));
  await p.reload();
  await p.waitForFunction(() => document.getElementById("loading").hidden);
  assert.equal((await progress(p)).echoes, 198);
  assert(!(await p.isVisible("#resume")));
  await p.context().close();

  // Winning opens the next depth.
  const w = await page(PHONE, { progress: { ...PLAYED, choice: { ...PLAYED.choice, depth: 6 } } }, false);
  await w.tap("#play");
  assert.equal(await w.evaluate(() => mock.setup.depth), 6);
  await w.evaluate((o) => mock.set({ ...o, phase: "won", tally: { ending: 1 } }), FIGHT);
  await w.waitForTimeout(100);
  assert.equal((await progress(w)).depth, 7);
  await w.context().close();
  console.log("runs pay once");
}

async function buying() {
  const p = await page(PHONE, { progress: { ...PLAYED, echoes: 140 } }, false);
  await p.locator("#heroes input[value=Wisp]").check({ force: true });
  assert.match(await p.textContent("#play"), /Open Wisp/);
  await p.tap("#play");
  let k = await progress(p);
  assert.deepEqual([k.echoes, k.heroes.includes("Wisp")], [10, true]);
  assert.match(await p.textContent("#play"), /Go in/);
  await p.locator("#forms input[value='1']").check({ force: true });
  assert(await p.isDisabled("#play"), "too few echoes for a form");
  assert.deepEqual(await p.evaluate(() => [mock.menu.hero, mock.menu.form]), ["Wisp", 1], "but it can be looked at");
  await p.context().close();

  const t = await page(PHONE, { progress: { ...PLAYED, echoes: 155 } }, false);
  await t.tap("#talents");
  await t.locator("#talent-list button").first().tap();
  k = await progress(t);
  assert.deepEqual([k.echoes, k.talents[0]], [5, 3]);
  await t.keyboard.press("Escape");
  await t.tap("#play");
  assert.equal(await t.evaluate(() => mock.setup.picks[0].talents[0]), 3);
  assert.equal(await t.evaluate(() => mock.setup.picks[1].kind), "Fern", "the bot comes along");
  await t.context().close();

  // Whatever is stored, the page starts.
  for (const progress of [[], { v: 9, echoes: "x", choice: { hero: "Nobody", depth: 99 }, seen: 3, daily: null }, { forms: { Ember: 4 }, talents: [1] }]) {
    const p = await page(PHONE, { progress });
    assert(await p.isEnabled("#play"));
    await p.context().close();
  }
  console.log("echoes buy heroes, forms and talents");
}

async function daily() {
  const p = await page(PHONE, { progress: PLAYED }, false);
  const go = async () => {
    await p.tap("#daily-body .big");
    await p.waitForTimeout(100);
  };
  await p.tap("#daily");
  await go();
  const asked = JSON.parse(await p.evaluate(() => window.wasmBindings.daily(Math.floor(Date.now() / 86_400_000))));
  asked.picks[0].skin = 0;
  assert.deepEqual(await p.evaluate(() => mock.setup), asked, "the setup is used as it is");
  await p.evaluate((o) => mock.set({ ...o, phase: "lost", tally: { score: 900 } }), FIGHT);
  await p.waitForFunction(() => !document.getElementById("end").hidden);
  const day = Math.floor(Date.now() / 86_400_000);
  assert.equal((await progress(p)).daily[day].score, 900);
  assert.match(await p.textContent("#end-body"), /Daily run\. Points: 900/);
  await p.tap("#again");
  await go();
  await p.evaluate((o) => mock.set({ ...o, phase: "lost", tally: { score: 2000 } }), FIGHT);
  await p.waitForFunction(() => !document.getElementById("end").hidden);
  assert.equal((await progress(p)).daily[day].score, 900, "only the first try counts");
  assert.match(await p.textContent("#end-body"), /Practice/);
  await p.context().close();
  console.log("the daily run is scored once");
}

/** The table of a room, with phones that vanish, come back and disagree. No connections are needed for this. */
async function tables() {
  const p = await page(PHONE, { progress: PLAYED });
  const wrong = await p.evaluate(async () => {
    const { Lobby, isTable } = await import("/web/lobby.js");
    const out = [];
    const check = (ok, what) => ok || out.push(what);
    const pick = (kind) => ({ kind, form: 0, talents: Array(12).fill(0), skill: 2, skin: 0 });
    const plan = { depth: 0, bots: [], song: false };
    const net = new Map();
    const queue = [];
    const run = () => {
      while (queue.length) {
        const [from, to, m] = queue.shift();
        if (net.get(to)?.known.has(from)) net.get(to).lobby.hear(structuredClone(m), from);
      }
    };
    const phone = (id, token, hosting) => {
      const l = new Lobby();
      Object.assign(l, { token, hosting, plan, me: { token, pick: pick("Gale"), version: "" }, peers: new Map(), began: [], calls: [] });
      l.table = { seats: [null, null, null], host: null, plan, match: null };
      if (hosting) (l.table.host = token), (l.table.seats[0] = { token, pick: pick("Ember") });
      l.events = { table() {}, start: (r) => l.began.push(r), left: (n) => l.calls.push("left " + n), joined: (n) => l.calls.push("joined " + n) };
      l.room = { leave() {} };
      l.sendTalk = (m, to) => [...net.get(id).known].filter((x) => !to || x === to).forEach((x) => queue.push([id, x, structuredClone(m)]));
      net.set(id, { lobby: l, known: new Set() });
      return l;
    };
    const meet = (a, b) => {
      for (const [x, y] of [[a, b], [b, a]]) {
        const { lobby, known } = net.get(x);
        known.add(y);
        lobby.sendTalk({ hello: lobby.me }, y);
        if (lobby.hosting) lobby.sendTalk({ table: lobby.table }, y);
      }
      run();
    };

    // The host's tab dies and is opened again before anyone notices.
    let a = phone("a1", "ta", true);
    const g = phone("b1", "tb", false);
    meet("a1", "b1");
    a.start();
    run();
    check(g.began.length === 1 && g.slot() === 1, "the guest is in the run");
    net.delete("a1");
    a = phone("a2", "ta", false);
    meet("a2", "b1");
    check(g.hosting && !a.hosting, "the guest decides now");
    check(a.began.length === 1 && a.began[0].back && a.slot() === 0, "the reopened host is back in its seat");
    check(g.calls.join() === "left 0,joined 0", "the guest's game hears of both: " + g.calls);
    check(g.peerAt(0) === "a2", "messages go to the new connection");

    // Someone waits at a full room, and gets the first seat that is free after the run.
    const c = phone("c1", "tc", false);
    const d = phone("d1", "td", false);
    for (const x of ["a2", "b1"]) meet(x, "c1"), meet(x, "d1");
    meet("c1", "d1");
    check(c.slot() < 0 && d.slot() < 0 && !c.began.length, "newcomers wait while a run is on");
    g.again();
    run();
    check([c, d].filter((x) => x.slot() === 2).length === 1, "one of them gets the third seat");
    const waits = c.slot() < 0 ? c : d;
    const gone = waits === c ? "d1" : "c1";
    net.delete(gone);
    for (const { lobby } of [...net.values()]) if (lobby.peers.has(gone)) lobby.gone(gone);
    run();
    check(waits.slot() === 2, "the other gets it when it is free again");

    // Everyone with a seat goes: whoever waited begins a new table, with a seat.
    net.clear();
    const h1 = phone("h1", "ha", true);
    const w = phone("w1", "wa", false);
    h1.table.seats = ["ha", "x", "y"].map((token) => ({ token, pick: pick("Ember") }));
    h1.table.match = { setup: { seed: 5, picks: [pick("Ember"), pick("Ember"), pick("Ember")], depth: 0, song: false }, people: [true, true, true], leader: 0 };
    meet("h1", "w1");
    check(w.slot() < 0 && w.table.host === "ha", "the room is full");
    w.gone("h1");
    check(w.hosting && w.slot() === 0 && !w.table.match, "a new table begins");
    w.start();
    check(w.began.length === 1, "and a run can start at it");
    w.table.seats = [null, null, null];
    w.start();
    check(w.began.length === 1, "without a seat nothing starts");

    // A slow reload makes a second table. The one with the run counts, whatever the tokens are.
    for (const [mine, theirs] of [["a", "z"], ["z", "a"]]) {
      net.clear();
      const host = phone("h", theirs, true);
      host.table.seats[1] = { token: mine, pick: pick("Gale") };
      host.connected = () => true;
      host.start();
      delete host.connected;
      const late = phone("l", mine, true);
      meet("h", "l");
      check(host.hosting && !late.hosting, "the run's host stays");
      check(late.began.length === 1 && late.began[0].back && late.slot() === 1, "the late phone goes back into the run");
      check(host.table.match && host.began.length === 1, "the run is still on");
    }

    // Tables that no phone would send.
    const good = { seats: [{ token: "a", pick: pick("Ember") }, null, null], host: "a", plan, match: { setup: { seed: 1, picks: [pick("Ember"), null, null], depth: 0, song: false }, people: [true, false, false], leader: 0 } };
    check(isTable(good) && isTable({ ...good, match: null }), "a good table is fine");
    const bad = [null, 3, {}, { ...good, seats: [null] }, { ...good, seats: [{ token: "a", pick: { kind: "X" } }, null, null] }, { ...good, plan: null }, { ...good, plan: { ...plan, bots: ["X"] } },
      ...[{ leader: 3 }, { leader: 1 }, { people: [true] }, { setup: null }, { setup: { ...good.match.setup, picks: [] } }, { setup: { ...good.match.setup, seed: -1 } }, { setup: { ...good.match.setup, depth: 99 } },
        { setup: { ...good.match.setup, picks: [{ ...pick("Ember"), talents: [1, 2] }, null, null] } }].map((x) => ({ ...good, match: { ...good.match, ...x } }))];
    bad.forEach((t, i) => check(!isTable(t), "a bad table counts: " + i));
    return out;
  });
  assert.deepEqual(wrong, []);
  await p.context().close();

  // The same through real pages: no goodbye from the host.
  const c = await b.at.newContext({ viewport: { width: 390, height: 844 } });
  const home = `http://localhost:${server.address().port}/?net=local`;
  const host = await tab(c, home);
  await host.click("#friends");
  await host.click("#host");
  await host.waitForFunction(() => document.querySelector("#seats li:not(.empty)"));
  // A link opened in a tab that shows the game already.
  const guest = await tab(c, home);
  await guest.evaluate((hash) => (location.hash = hash), new URL(host.url()).hash);
  await guest.waitForFunction(() => document.querySelector("#net-status").textContent.includes("2 phones"));
  await host.click("#start");
  await guest.waitForFunction(() => !document.getElementById("hud").hidden);
  await host.evaluate((o) => mock.set({ ...o, tick: 700 }), CLEAR);
  await host.waitForFunction(() => localStorage.getItem("heart-of-the-titan/run"));
  await host.evaluate(() => {
    const say = BroadcastChannel.prototype.postMessage;
    BroadcastChannel.prototype.postMessage = function (m) {
      if (!m.bye) say.call(this, m);
    };
  });
  await host.reload();
  await host.waitForFunction(() => window.mock.last("play")?.back === true);
  assert(await host.evaluate(() => mock.remembered > 0), "the game gets the saved run before it goes back");
  await guest.waitForFunction(() => mock.orders.some((o) => o.t === "left" && o.slot === 0) && mock.orders.some((o) => o.t === "joined" && o.slot === 0));

  // Leaving while the room is still opening.
  await guest.goto(home + "&again");
  await guest.waitForFunction(() => document.getElementById("loading").hidden);
  await guest.evaluate((code) => {
    document.getElementById("join-code").value = code;
    document.getElementById("join").requestSubmit();
    document.getElementById("leave").click();
  }, new URL(host.url()).hash.slice(1));
  await guest.waitForTimeout(600);
  assert(await guest.evaluate(() => !document.getElementById("menu").hidden && !mock.last("play")), "a room left early stays closed");
  await c.close();
  console.log("rooms survive lost connections");
}

/** What the browser does to a page, and two tabs with one storage. */
async function browser() {
  const c = await b.at.newContext({ viewport: { width: 1280, height: 800 } });
  const home = `http://localhost:${server.address().port}/?net=local`;
  const p = await tab(c, home);
  await p.click("#play");
  await p.evaluate((o) => mock.set({ ...o, tick: 900, tally: { echoes: 30, feats: [] } }), CLEAR);
  await p.waitForTimeout(200);
  await p.keyboard.down("KeyW");
  assert.equal(await p.evaluate(() => mock.last("input").my), 1);
  await p.evaluate(() => dispatchEvent(new Event("blur")));
  assert.equal(await p.evaluate(() => mock.last("input").my), 0, "a key that is held when the window loses the focus lets go");
  await p.keyboard.up("KeyW");

  await p.waitForFunction(() => localStorage.getItem("heart-of-the-titan/run"));

  // Two tabs with a run each.
  const q = await tab(c, home);
  assert(await q.isVisible("#resume"));
  await q.click("#play");
  await q.click("#ask-yes");
  await q.waitForFunction(() => !document.getElementById("hud").hidden);
  assert.equal((await progress(q)).echoes, 30, "the other tab's run is paid when a new one begins");
  await q.evaluate((o) => mock.set({ ...o, tick: 500, tally: { echoes: 7, feats: [] } }), CLEAR);
  await p.evaluate(() => mock.set({ tick: 5000, rooms: 12, tally: { echoes: 99 } }));
  await q.waitForTimeout(150);
  const other = (await progress(q)).run.id;
  await p.evaluate(() => mock.set({ phase: "lost" }));
  await p.waitForTimeout(150);
  let k = await progress(q);
  assert.deepEqual([k.echoes, k.run.id, k.run.echoes], [30, other, 7], "a run is only paid as itself");
  assert.equal(await q.evaluate(() => JSON.parse(localStorage.getItem("heart-of-the-titan/run")).id), other, "and only saved as itself");
  await p.close();

  // Going back to an earlier point of the run takes nothing away.
  await q.evaluate(() => mock.set({ tick: 200, rooms: 3, tally: { echoes: 2 } }));
  await q.waitForTimeout(150);
  await q.evaluate(() => dispatchEvent(new Event("pagehide")));
  k = await progress(q);
  assert.deepEqual([k.run.echoes, k.run.rooms], [7, 9]);
  assert((await q.evaluate(() => JSON.parse(localStorage.getItem("heart-of-the-titan/run")).tick)) >= 500, "the longer save stays");

  // The picture is lost.
  await q.evaluate(() => document.getElementById("game").dispatchEvent(new Event("webglcontextlost")));
  assert(await q.isVisible("#reload"));
  assert(await q.evaluate(() => mock.hud.paused));
  await q.close();

  // Storage that can be read but takes nothing new.
  await c.addInitScript(() => (Storage.prototype.setItem = () => { throw new Error("full"); }));
  const full = await tab(c, home);
  const has = +(await full.textContent("#menu .echoes")).trim();
  await full.click("#talents");
  await full.locator("#talent-list button:enabled").first().click();
  assert(+(await full.textContent("#menu .echoes")).trim() < has, "echoes are spent");
  await full.keyboard.press("Escape");
  await full.click("#talents");
  assert.equal(await full.evaluate(() => document.querySelectorAll("#talent-list .pips .on").length), 1, "and what they bought stays while the page is open");
  await c.close();
  console.log("the page copes with the browser");
}

async function friends() {
  const c = await b.at.newContext({ viewport: { width: 390, height: 844 } });
  const host = await tab(c, `http://localhost:${server.address().port}/?net=local`);
  await host.click("#friends");
  await host.click("#host");
  await host.waitForFunction(() => document.querySelector("#seats li:not(.empty)"));
  const guest = await tab(c, host.url());
  await guest.waitForFunction(() => document.querySelector("#net-status").textContent.includes("2 phones"));
  await guest.locator("#room-heroes input[value=Gale]").check({ force: true });
  await host.waitForFunction(() => document.getElementById("seats").textContent.includes("Gale"));
  assert(await guest.isDisabled("#start"));
  await host.click("#room-setup");
  await host.selectOption("#bot-1", "Fern");
  await host.click("#setup-dialog .big");
  await guest.waitForFunction(() => document.getElementById("seats").textContent.includes("Fern"));
  await host.click("#start");
  for (const p of [host, guest]) await p.waitForFunction(() => !document.getElementById("hud").hidden);
  const [x, y] = [await host.evaluate(() => mock.last("play")), await guest.evaluate(() => mock.last("play"))];
  assert.deepEqual(x.setup, y.setup, "both start from the same setup");
  assert.deepEqual(x.setup.picks.map((q) => q.kind), ["Ember", "Gale", "Fern"]);
  assert.deepEqual([x.me, y.me, x.leader, y.leader, x.people], [0, 1, 0, 0, [true, true, false]]);

  await host.evaluate(() => (mock.out = [new Uint8Array([1, 7, 8, 9])]));
  await guest.waitForFunction(() => mock.received.length);
  assert.deepEqual(await guest.evaluate(() => mock.received[0]), [0, 7, 8, 9], "messages arrive with the seat of who sent them");

  await guest.reload();
  await guest.waitForFunction(() => window.mock.last("play")?.back === true);
  assert.equal(await guest.evaluate(() => mock.last("play").me), 1, "a reload goes back to the same seat");
  await host.waitForFunction(() => mock.orders.some((o) => o.t === "left") && mock.orders.at(-1) && mock.orders.some((o) => o.t === "joined"));

  for (const p of [host, guest]) await p.evaluate((o) => mock.set({ ...o, phase: "lost", tally: { ...o.tally, feats: [], echoes: 30 } }), FIGHT);
  for (const p of [host, guest]) await p.waitForFunction(() => !document.getElementById("end").hidden);
  await host.click("#again");
  await guest.click("#again");
  await host.waitForFunction(() => !document.getElementById("start").disabled);
  await host.click("#start");
  await guest.waitForFunction(() => !document.getElementById("hud").hidden);
  const again = await guest.evaluate(() => mock.last("play"));
  assert(!again.back && again.setup.seed !== x.setup.seed, "a second run starts");

  // The host leaves for good: the guest plays on, and can go on alone after a reload.
  await guest.evaluate((o) => mock.set({ ...o, tick: 500 }), CLEAR);
  await host.close({ runBeforeUnload: false });
  await guest.waitForFunction(() => mock.orders.some((o) => o.t === "left" && o.slot === 0));
  await guest.waitForTimeout(100);
  await guest.reload();
  await guest.waitForSelector("#alone:not([hidden])");
  await guest.click("#alone");
  await guest.waitForFunction(() => mock.loaded && !document.getElementById("hud").hidden);
  await c.close();
  console.log("friends play together");
}

/** Omens, arts, looks, trials and the history, and that a new player sees none of them in the menu. */
async function more() {
  const calm = await page(PHONE, null, false);
  assert.equal((await calm.textContent("#daily")).trim(), "Daily");
  await calm.tap("#about");
  assert.equal((await calm.textContent("#hero-more")).trim(), "", "a first-time player sees no looks and arts");
  await calm.keyboard.press("Escape");
  await calm.tap("#daily");
  assert.equal(await calm.locator("#runs-tabs button:visible").count() > 1, false, "and no trials");
  await calm.keyboard.press("Escape");
  await calm.tap("#book");
  assert.doesNotMatch(await calm.textContent("#tabs"), /Arts|Omens|Rooms/);
  await calm.context().close();

  // Every omen says what it gives and what it takes. The rules count to 1000, the page in percent.
  const p = await page(PHONE, { progress: PLAYED }, false);
  const texts = await p.evaluate(async () => {
    const { cat, omenParts } = await import("/web/text.js");
    return { parts: cat.omens.map((o) => [o.id, omenParts(o).map((x) => x[0]).join("")]), all: JSON.stringify(cat) };
  });
  for (const [id, signs] of texts.parts) assert(signs.includes("+") && signs.includes("-"), `${id} is split into what it gives and takes: ${signs}`);
  assert.doesNotMatch(texts.all, /of 1000/, "parts of 1000 are for the rules, not for people");
  await p.evaluate(() => (mock.omens = true));
  await p.tap("#play");
  await p.evaluate(() => (mock.hud.offer.n = 7));
  await p.waitForTimeout(900);
  await p.locator("#offer .card").nth(1).tap();
  await p.waitForTimeout(100);
  assert.deepEqual(await p.evaluate(() => mock.orders.filter((o) => o.pick).map((o) => [o.pick, o.offer])), [[2, 7]], "a pick names its offer");
  assert.equal(await p.evaluate(() => mock.hud.omen), "ManyTasks");
  assert.equal((await p.textContent("#offer h2")).trim(), "Choose your first gift");

  // The merchant shows help first. A number key takes what stands at that place.
  const shop = (n) => mock.set({ phase: "clear", rerolls: 1, offer: { n, kind: "shop", spirit: null, event: null, station: true, leave: false, reroll: false, cards: [mock.card({ t: "relic", relic: "Cork", price: 9 }), mock.card({ t: "relic", relic: "Lens", price: 9 }), mock.card({ t: "calm", amount: 110, price: 9 })] } });
  await p.evaluate(shop, 8);
  await p.waitForTimeout(500);
  assert.match(await p.locator("#offer .card").first().textContent(), /Calm the Titan.*11%/);
  await p.keyboard.press("1");
  await p.waitForTimeout(60);
  assert.deepEqual(await p.evaluate(() => ((o) => [o.pick, o.offer])(mock.orders.filter((o) => o.pick).at(-1))), [3, 8]);
  for (const [button, pick] of [[0, 14], [1, 15]]) {
    await p.evaluate(() => (mock.hud.offer = null));
    await p.waitForTimeout(60);
    await p.evaluate((n) => mock.set({ phase: "clear", rerolls: 1, offer: { ...structuredClone(mock.first), n, kind: "spirit", spirit: "Cinder", leave: true, reroll: true } }), 20 + pick);
    await p.waitForTimeout(800);
    await p.locator("#offer footer button").nth(button).tap();
    await p.waitForTimeout(60);
    assert.deepEqual(await p.evaluate(() => ((o) => [o.pick, o.offer])(mock.orders.filter((o) => o.pick).at(-1))), [pick, 20 + pick]);
  }
  await p.context().close();

  // On a wide screen the game leaves room for the sheet of a place.
  const w = await page([844, 390], { progress: PLAYED }, false);
  await w.tap("#play");
  await w.evaluate(shop, 3);
  await w.waitForFunction(() => mock.last("look").side === true);
  await w.evaluate(() => (mock.hud.offer = null));
  await w.waitForFunction(() => mock.last("look").side === false);
  assert.equal(await w.evaluate(() => mock.last("look").calm), false);
  await w.emulateMedia({ reducedMotion: "reduce" });
  await w.waitForFunction(() => mock.last("look").calm === true);
  await w.context().close();

  // Looks: won by winning, kept by hero, and sent with the pick.
  const l = await page(PHONE, { progress: { ...PLAYED, records: { ...PLAYED.records, Ember: { ...PLAYED.records.Ember, wins: 0, depth: 0 } } } }, false);
  const win = async (o) => {
    await l.evaluate((o) => mock.set({ ...o, phase: "won", tally: { ...o.tally, ending: 1, feats: [] } }), { ...FIGHT, tick: 900, ...o });
    await l.waitForFunction(() => !document.getElementById("end").hidden);
  };
  await l.tap("#about");
  assert.equal(await l.locator("#hero-more input:enabled").count(), 1);
  await l.keyboard.press("Escape");
  await l.tap("#play");
  await win({ depth: 5, omen: "Giants", arts: ["FlyingSparks"] });
  assert.match(await l.textContent("#end-body"), /New look: Moss.*New look: Gilded/);
  await l.tap("#done");
  await l.tap("#about");
  await l.locator("#hero-more input[value='2']").check({ force: true });
  assert.equal(await l.evaluate(() => mock.menu.skin), 2);
  await l.keyboard.press("Escape");
  await l.locator("#heroes input[value=Gale]").check({ force: true });
  assert.equal(await l.evaluate(() => mock.menu.skin), 0, "looks are per hero");
  await l.locator("#heroes input[value=Ember]").check({ force: true });
  await l.tap("#play");
  assert.equal(await l.evaluate(() => mock.setup.picks[0].skin), 2);
  let k = await progress(l);
  assert.equal(k.history.length, 1);
  assert.deepEqual([k.history[0].how, k.history[0].omen, k.history[0].arts, k.history[0].gifts.length, k.history[0].rooms], ["stopped", "Giants", ["FlyingSparks"], 7, 9]);
  assert.equal(k.records.Ember.forms[1], 5, "the deepest win is kept by form");
  await l.context().close();

  // Ranks that talents don't have any more are paid back, once.
  const old = await page(PHONE, { progress: { ...PLAYED, v: 1, echoes: 10, talents: [5, 5, 3, 1, 4, 4, 4, 4, 4, 4, 4, 1] } });
  const back = [20 * 9, 25 * 12, 30 * 3, 0, 15 * 7, 0, 30 * 7, 35 * 7, 25 * 7, 30 * 7, 25 * 7, 0].reduce((a, b) => a + b);
  for (let i = 0; i < 2; i++) {
    const k = await progress(old);
    assert.deepEqual([k.v, k.echoes, k.talents], [2, 10 + back, [3, 2, 2, 1, 2, 4, 2, 2, 2, 2, 2, 1]]);
    await old.reload();
    await old.waitForFunction(() => document.getElementById("loading").hidden);
  }
  await old.context().close();

  // Whoever knows every memory reads what an event gives them instead of one.
  for (const [memories, text] of [[9, /Look through them.*A memory, and 30 marrow/], [24, /Look through them.*80 marrow/]]) {
    const e = await page(PHONE, { progress: { ...PLAYED, memories } }, false);
    await e.tap("#play");
    await e.evaluate(() => mock.set({ phase: "clear", offer: { n: 4, kind: "event", spirit: null, event: 3, station: true, leave: false, reroll: false, cards: [0, 1].map((choice) => mock.card({ t: "choice", choice })) } }));
    await e.waitForTimeout(100);
    assert.match(await e.textContent("#offer ul"), text);
    await e.evaluate((o) => mock.set({ ...o, tick: 900 }), CLEAR);
    await e.waitForTimeout(500);
    await e.reload();
    await e.waitForFunction(() => document.getElementById("loading").hidden);
    await e.tap("#resume");
    await e.waitForTimeout(100);
    await e.evaluate(() => mock.set({ phase: "clear", offer: { n: 4, kind: "event", spirit: null, event: 3, station: true, leave: false, reroll: false, cards: [0, 1].map((choice) => mock.card({ t: "choice", choice })) } }));
    await e.waitForTimeout(100);
    assert.match(await e.textContent("#offer ul"), text, "also after a reload");
    await e.context().close();
  }

  // The history holds twenty runs.
  const y = await page(PHONE, { progress: { ...PLAYED, history: Array(20).fill(PAST[1]) } }, false);
  await y.tap("#play");
  await y.evaluate((o) => mock.set({ ...o, phase: "lost" }), FIGHT);
  await y.waitForFunction(() => !document.getElementById("end").hidden);
  k = await progress(y);
  assert.deepEqual([k.history.length, k.history[0].how], [20, "fell"]);
  await y.context().close();

  // Trials.
  const r = await page(PHONE, { progress: { ...PLAYED, echoes: 0, depth: 0 } }, false);
  const trials = async () => (await r.tap("#daily"), await r.tap('#runs-tabs button:text-is("Trials")'));
  const go = async (n) => (await r.tap(`.trials li:nth-child(${n}) button`), await r.waitForFunction(() => !document.getElementById("hud").hidden));
  await trials();
  assert.equal(await r.locator(".trials li").count(), 3);
  await go(1);
  const setup = await r.evaluate(() => mock.setup);
  assert.deepEqual([setup.seed, setup.omen, setup.depth, setup.picks[0].kind, setup.picks[0].talents.some(Boolean), setup.picks[1]], [52011, "ThinShells", 0, "Ember", false, null]);
  // 50 echoes for each run, and 20 for the first time it is won.
  for (const echoes of [70, 120]) {
    await r.evaluate((o) => mock.set({ ...o, phase: "won", tally: { ...o.tally, ending: 1, echoes: 50, feats: [] } }), FIGHT);
    await r.waitForFunction(() => !document.getElementById("end").hidden);
    k = await progress(r);
    assert.equal(k.trials.tinder.won, true);
    assert.equal(k.depth, 0, "trials open no depth");
    await r.tap("#done");
    await trials();
    assert.equal(await r.locator(".trials li").count(), 4, "finishing one opens the next, once");
    assert.equal(k.echoes, echoes, "a trial pays for finishing it once");
    if (echoes === 70) await go(1);
  }
  await r.context().close();
  console.log("omens, arts, looks, trials and the history work");
}

(async () => {
  b.at = await chromium.launch();
  if (pictures === "-") for (const check of [thumbs, keys, paying, buying, daily, tables, browser, friends, more].filter((f) => f.name.match(only ?? ""))) await check();
  else if (pictures) await screens();
  else for (const check of [thumbs, keys, paying, buying, daily, tables, browser, friends, more, screens]) await check();
  assert.deepEqual([...new Set(errors)], [], "errors in the page");
  process.exit(0);
})().catch((e) => (console.error(e.message ?? e, [...new Set(errors)]), process.exit(1)));
