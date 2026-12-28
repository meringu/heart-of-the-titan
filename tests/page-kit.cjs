// What the checks of the page share: a server, pages with the stand-in for the game, and progress to begin with.
const { chromium } = require("playwright");
const http = require("http"), fs = require("fs"), path = require("path"), assert = require("assert");
const mock = require("./mock.cjs");
const catalog = require("./catalog.cjs");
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
  hints: ["opening", "gift", "walk", "attack", "skill", "ground", "ult", "door", "waking"],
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


/** Has seen the opening and left before the first run was over. */
const NEW = { v: 2, hints: ["opening"] };

const PHONE = [390, 844];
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
/** One more page in a context, which shares its storage and can talk to the others. Whoever plays there knows the opening. */
async function tab(c, url) {
  const p = await c.newPage();
  p.on("pageerror", (e) => errors.push(e.message));
  await p.addInitScript({ content: mock.script() });
  await p.addInitScript(() => {
    if (!localStorage.getItem("heart-of-the-titan/progress")) localStorage.setItem("heart-of-the-titan/progress", JSON.stringify({ v: 2, hints: ["opening"] }));
  });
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


module.exports = { chromium, assert, mock, catalog, errors, server, b, page, tab, progress, SIZES, PHONE, PLAYED, NEW, GIFTS, FIGHT, CLEAR, mark, door, task, GOALS, PAST, TRIED, RUN, SAVE };
