// Every screen of the page, and whether what is on it fits.
const path = require("path");
const { assert, page, PLAYED, NEW, FIGHT, CLEAR, mark, door, task, GOALS, PAST, TRIED, RUN, SAVE } = require("./page-kit.cjs");

/** Every screen: how to get there from the menu. In the page, `mock.set` changes what the game says. */
const SCREENS = {
  "menu-first": { progress: NEW },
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
  "omen-hurry": { omens: true, party: 2, run: {}, then: () => ((mock.hud.heroes[1].person = true), mock.set({ offer: { ...mock.hud.offer, n: 1, cards: ["TwoVoices", "UneasyGround", "TwoVoices"].map((omen) => mock.card({ t: "omen", omen })) } })) },
  "omen-wait": { party: 2, run: { offer: null, omen: null }, then: () => (mock.hud.heroes[1].choosing = true) },
  "first-late": { party: 3, run: {}, then: () => ((mock.hud.heroes[1].person = true), (mock.hud.heroes[2].choosing = true)) },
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
  hint: { run: FIGHT, more: { hints: ["opening"] } },
  ...Object.fromEntries([["opening", 0], ["opening", 4], ["opening", 5], ["sang", 3], ["stopped", 1]].map(([tale, shot]) => [`tale-${tale}-${shot}`, { more: { endings: ["stopped", "sang"] }, go: async (p) => {
    await p.click("#book");
    await p.click('#tabs button:text-is("Memories")');
    await p.locator(".watch button").nth(["opening", "stopped", "sang"].indexOf(tale)).click();
    for (let n = 0; n <= shot; n++) {
      if (n) await p.click("#tale-next");
      await p.waitForFunction(([tale, shot]) => mock.tale?.join() === [tale, shot].join(), [tale, n]);
      await p.waitForTimeout(700);
    }
  } }])),
  // The longest captions.
  ...Object.fromEntries([3, 15].map((n) => [`tale-memory-${n}`, { more: { memories: 24 }, go: async (p) => {
    await p.click("#book");
    await p.click('#tabs button:text-is("Memories")');
    await p.locator(".memories button").nth(n).click();
    await p.waitForFunction((n) => mock.tale?.join() === `memory,${n}`, n);
    await p.waitForTimeout(700);
  } }])),
  "book-endings": { more: { endings: ["stopped", "sang"] }, go: async (p) => (await p.click("#book"), await p.click('#tabs button:text-is("Memories")')) },
  "opening-first": { fresh: true, go: (p) => p.waitForTimeout(700) },
  "entrance-first": { fresh: true, start: (p) => p.click("#tale-skip"), run: {} },
  "entrance-guest": { party: 3, run: { entrance: true, phase: "begin", rooms: 0, offer: null, omen: null }, then: () => mock.set({ me: 1 }) },
  "entrance-wait": { party: 3, run: { entrance: true, phase: "begin", rooms: 0, offer: null, omen: "GlassBones", gifts: [{ id: "CinderAttack", rarity: 0, level: 0, value: 20 }] } },
  entrance: { party: 3, run: { entrance: true, phase: "begin", rooms: 0, offer: null, marks: [door(0.5, "fight", { y: 0.16, reward: "gift", spirit: "Cinder" }), mark({ t: "gift", x: 0.62, y: 0.4 }), mark({ t: "omen", x: 0.35, y: 0.5 })] } },
  "gift-first": { more: { hints: ["opening"] }, run: {} },
  "end-lost": { run: { ...FIGHT, tally: { ...FIGHT.tally, feats: [0, 1, 23], memories: 1 } }, then: () => mock.set({ phase: "lost" }), wait: 4600 },
  "end-stopped": { party: 3, run: { ...FIGHT, world: 3, step: 5, rooms: 24, depth: 6 }, then: () => mock.set({ phase: "won", tally: { ending: 1, echoes: 248, feats: [0, 1, 2, 3, 4, 8, 9] } }), wait: 3900 },
  "end-felled": { more: { echoes: 200 }, run: { ...FIGHT, omen: "Giants" }, then: () => mock.set({ phase: "lost", tally: { felled: "Angler", feats: [0, 1] } }), wait: 4600 },
  "end-trial": { more: { trials: { tinder: TRIED.tinder } }, start: async (p) => (await p.click("#daily"), await p.click('#runs-tabs button:text-is("Trials")'), await p.click(".trials li:nth-child(2) button")), run: { ...FIGHT, world: 3, step: 5, rooms: 24 }, then: () => mock.set({ phase: "won", tally: { ending: 1, echoes: 150, feats: [0, 1] } }), wait: 3900 },
  "end-sang": { run: { ...FIGHT, world: 3, step: 5, rooms: 24 }, then: () => mock.set({ phase: "won", tally: { ending: 2, echoes: 180, feats: [5] } }), wait: 3900 },
};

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
  // The pictures of memories end higher up, because their captions have a name.
  const picture = document.querySelector("#tale:not([hidden]) .caption")?.getBoundingClientRect();
  if (picture && innerHeight > innerWidth && picture.top < innerHeight * (document.getElementById("tale-name").textContent ? 0.6 : 0.66)) out.push(`the caption begins at ${Math.round((picture.top / innerHeight) * 100)}% of the screen`);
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

const LANES = 3;
/** Goes through the screens of that name at these sizes, and takes pictures of them when there is a folder for them. */
async function screens(sizes, only, pictures) {
  const bad = [];
  const wanted = Object.entries(SCREENS).filter(([name]) => name.match(only ?? ""));
  // Most of the time goes into waiting for the page, so a few are looked at side by side.
  const look = async (size, lane) => {
    for (const [name, s] of wanted.filter((_, i) => i % LANES === lane)) {
      const stored = s.fresh ? null : { progress: s.progress ?? { ...PLAYED, ...s.more, ...(s.saved ? { run: RUN } : {}) }, ...(s.saved ? { run: SAVE() } : {}) };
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
      if (/^end-(stopped|sang|trial)/.test(name)) await p.click("#tale-skip"), await p.waitForTimeout(1600);
      if (s.go) await s.go(p);
      await p.waitForTimeout(350);
      const f = await p.evaluate(faults, size[0] !== 1280);
      for (const x of f) bad.push(`${name} at ${size.join("×")}: ${x}`);
      if (pictures) await p.screenshot({ path: path.join(pictures, `${name}-${size.join("x")}.png`) });
      await p.context().close();
    }
  };
  await Promise.all(sizes.flatMap((size) => Array.from({ length: LANES }, (_, lane) => look(size, lane))));
  assert(!bad.length, "the layout is broken:\n" + bad.join("\n"));
  console.log(`${wanted.length} screens fit at ${sizes.map((s) => s.join("×")).join(" and ")}`);
}

module.exports = { SCREENS, screens };
