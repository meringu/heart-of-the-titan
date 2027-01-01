// What stays between runs: one JSON object in localStorage, and the run that is on, beside it.
import { box } from "./util.js";
import { cat } from "./text.js";
import { TRIALS, openTrials, pays } from "./trials.js";

const PREFIX = "heart-of-the-titan/";
const PROGRESS = PREFIX + "progress";
const SAVED = PREFIX + "run";
const TALENTS = 12;
const HISTORY = 20;
export const MOST_DEPTH = 20;
/** The name of the game file changes with every version. A saved run only goes on with the rules it began with. */
export const VERSION = document.querySelector('link[href*="_bg.wasm"]')?.href.match(/([0-9a-f]{8,})_bg/)?.[1] ?? "";

const obj = (x) => (x && typeof x === "object" && !Array.isArray(x) ? x : {});
const list = (x) => (Array.isArray(x) ? x.filter((v) => typeof v === "string") : []);
const whole = (x, max = 1e9) => (Number.isFinite(x) ? Math.min(Math.max(Math.floor(x), 0), max) : 0);

/** Whatever was stored, made complete. Fields this version doesn't know are kept. */
function complete(raw) {
  const p = obj(raw);
  const seen = obj(p.seen);
  return {
    ...p,
    v: whole(p.v) || 1,
    echoes: whole(p.echoes),
    /** Heroes that were bought. Those with a price of 0 are always open. */
    heroes: list(p.heroes),
    /** Forms that were bought, by hero: { Ember: [1, 2] }. */
    forms: obj(p.forms),
    talents: Array.from({ length: TALENTS }, (_, i) => whole(p.talents?.[i], 9)),
    /** The deepest depth that is open. 0 until the first win. */
    depth: whole(p.depth, MOST_DEPTH),
    /** Names of feats that are done. */
    feats: list(p.feats),
    /** How many memories are known. They are found in order. */
    memories: whole(p.memories),
    seen: { gifts: list(seen.gifts), relics: list(seen.relics), foes: list(seen.foes) },
    /** By hero: { runs, wins, rooms, depth, fastest, hit, kills, forms: { form: deepest win } }. */
    records: obj(p.records),
    /** By day: { run, hero, form, depth, score, won, rooms }. No score while the try is still on. */
    daily: obj(p.daily),
    /** The last runs, newest first: { hero, form, depth, omen, mode, trial, how, world, step, rooms, fought, gifts, relics, arts }. */
    history: (Array.isArray(p.history) ? p.history : []).filter((r) => r && typeof r === "object").slice(0, HISTORY),
    /** By trial: { tries, won, score, rooms, fastest }. */
    trials: obj(p.trials),
    /** The run that is on, with what it has already paid. */
    run: p.run && typeof p.run === "object" && p.run.id ? p.run : null,
    /** The last runs that were paid, so none is paid twice. */
    paid: list(p.paid),
    hints: list(p.hints),
    /** Endings that were reached: stopped, sang. */
    endings: list(p.endings),
    /** What was chosen in the menu last. */
    choice: { hero: "Ember", forms: {}, skins: {}, depth: 0, bots: [], ...obj(p.choice) },
  };
}

function read() {
  try {
    return complete(JSON.parse(box.get(PROGRESS)));
  } catch {
    return complete(null);
  }
}

/** What the first rank of each talent cost in progress of version 1. Rank n cost n times that. */
const FIRST_PRICES = [20, 25, 30, 150, 15, 30, 30, 35, 25, 30, 25, 150];
/** Brings progress of version 1 up to date: ranks a talent doesn't have now are paid back, once. Needs the catalogue. */
export function bringUp() {
  if (now.v >= 2) return;
  change((p) => {
    if (p.v >= 2) return;
    p.v = 2;
    cat.talents.forEach((t, i) => {
      for (; p.talents[i] > t.ranks; p.talents[i]--) p.echoes += FIRST_PRICES[i] * p.talents[i];
    });
  });
}

let now = read();
export const progress = () => now;

/** Changes what is stored. It is read again first, because another tab may have changed it. */
export function change(how) {
  now = read();
  const result = how(now);
  box.set(PROGRESS, JSON.stringify(now));
  return result;
}
addEventListener("storage", (e) => e.key === PROGRESS && (now = read()));

export function forgetEverything() {
  for (const k of ["progress", "run", "settings", "quality", "quality-chosen"]) box.remove(PREFIX + k);
  now = read();
}

// ---- what is open ----

export const heroOpen = (id) => now.heroes.includes(id) || !cat.heroes.find((k) => k.id === id).price;
export const formOpen = (id, form) => form === 0 || !!now.forms[id]?.includes?.(form);

/** Whether a run has ended before. What a first run doesn't need stays out of sight until then. */
export const played = () => now.paid.length > 0 || Object.keys(now.records).length > 0;
/** Moss asks for a win with this hero, Gilded for one at depth 5 or deeper. */
export const GILDED = 5;
export function skinOpen(id, skin) {
  const r = obj(now.records[id]);
  return skin === 0 || (skin === 1 ? r.wins > 0 : r.wins > 0 && r.depth >= GILDED);
}
export const trialsDone = () => TRIALS.filter((t) => now.trials[t.id]?.won).length;

const pay = (p, price) => p.echoes >= price && ((p.echoes -= price), true);
export const buyHero = (id) =>
  change((p) => !p.heroes.includes(id) && pay(p, cat.heroes.find((k) => k.id === id).price) && p.heroes.push(id));
export const buyForm = (id, form) =>
  change((p) => {
    const own = Array.isArray(p.forms[id]) ? p.forms[id] : [];
    if (own.includes(form) || !pay(p, cat.heroes.find((k) => k.id === id).forms[form].price)) return false;
    p.forms[id] = [...own, form];
    return true;
  });
export const buyTalent = (n) =>
  change((p) => p.talents[n] < cat.talents[n].ranks && pay(p, cat.talents[n].prices[p.talents[n]]) && ++p.talents[n]);
export const songKnown = () => now.memories >= cat.memories.length;

// ---- the run that is on ----

/** The run this tab plays. Another tab may have begun one of its own since. */
let mine = null;

/** `run` is { id, mode, code, me, hero, form, depth, song, day, trial }. The same id again goes on counting where it was. */
export function startRun(run) {
  mine = run.id;
  savedTick = stored()?.id === run.id ? stored().tick : -1;
  change((p) => {
    if (p.run?.id === run.id || p.paid.includes(run.id)) return;
    if (p.run) settle(p, whole(p.run.echoes), "left");
    p.run = { ...run, world: 0, step: 0, rooms: 0, echoes: 0, memories: 0, found: [], feats: [] };
    if (run.mode === "daily" && !p.daily[run.day]) {
      p.daily[run.day] = { run: run.id, hero: run.hero, form: run.form, depth: run.depth };
      const days = Object.keys(p.daily).sort((a, b) => b - a);
      for (const old of days.slice(30)) delete p.daily[old];
    }
  });
}

/** Hints and scenes that were shown. */
export const knows = (id) => now.hints.includes(id);
export const learn = (id) => knows(id) || change((p) => p.hints.includes(id) || p.hints.push(id));
/** Whether an ending was reached. Its feat tells it for wins from before endings were kept. */
export const reached = (ending) => now.endings.includes(ending) || now.feats.includes(cat.feats[ending === "sang" ? 5 : 4].name);

/** What a run is remembered by. */
const built = (hud) => ({
  fought: hud.tally.fought, omen: hud.omen ?? null, relics: [...hud.relics], arts: [...(hud.arts ?? [])],
  gifts: hud.gifts.map((g) => ({ id: g.id, rarity: g.rarity, level: g.level, value: g.value })),
});

let written = "";
/**
 * Notes what the run has brought so far. Feats and memories count at once, echoes when the run ends.
 * Returns what is new: { feats: [names], memories: [numbers] }.
 */
export function followRun(hud) {
  const t = hud.tally;
  const key = [now.run?.id, hud.rooms, t.echoes, t.memories, t.feats.length, t.met.length, hud.relics.length, hud.arts?.length, hud.omen, hud.tick >= (now.run?.tick ?? 0), hud.gifts.map((g) => g.id + g.level)].join();
  const fresh = { feats: [], memories: [] };
  if (now.run?.id !== mine || !mine || key === written) return fresh;
  written = key;
  change((p) => {
    const r = p.run;
    if (!r || r.id !== mine || p.paid.includes(r.id)) return;
    // A run that is caught up from an earlier point has nothing new to say yet.
    if (hud.tick >= (r.tick ?? 0)) Object.assign(r, { tick: hud.tick, world: hud.world, step: hud.step, rooms: hud.rooms, echoes: t.echoes, score: t.score, ...built(hud) });
    for (; r.memories < t.memories; r.memories++) {
      if (p.memories < cat.memories.length) {
        fresh.memories.push(p.memories);
        r.found.push(p.memories++);
      }
    }
    for (const n of t.feats) {
      const f = cat.feats[n];
      if (!f || p.feats.includes(f.name)) continue;
      p.feats.push(f.name);
      p.echoes += f.pays;
      r.feats.push(f.name);
      fresh.feats.push(f.name);
    }
    const see = (kind, ids) => {
      for (const id of ids) if (!p.seen[kind].includes(id)) p.seen[kind].push(id);
    };
    see("foes", t.met);
    see("gifts", hud.gifts.map((g) => g.id));
    see("relics", hud.relics);
  });
  return fresh;
}

/** `how` is stopped, sang, fell or left. */
function settle(p, echoes, how) {
  const r = p.run;
  p.run = null;
  box.remove(SAVED);
  if (!r || p.paid.includes(r.id)) return null;
  p.echoes += echoes;
  p.paid = [...p.paid, r.id].slice(-40);
  const { hero, form, depth, omen, mode, trial, world, step, rooms, fought, gifts, relics, arts } = r;
  p.history = [{ hero, form, depth, omen, mode, trial, how, world, step, rooms, fought, gifts, relics, arts }, ...p.history].slice(0, HISTORY);
  if (trial && TRIALS.some((t) => t.id === trial)) {
    const old = obj(p.trials[trial]);
    const won = how === "stopped" || how === "sang";
    const best = { tries: whole(old.tries) + 1, won: !!old.won || won, score: Math.max(whole(old.score), whole(r.score)), rooms: Math.max(whole(old.rooms), whole(rooms)) };
    if (won || old.fastest) best.fastest = Math.min(old.fastest || Infinity, won ? whole(fought) : Infinity);
    p.trials[trial] = best;
    if (won && !old.won) {
      const n = TRIALS.findIndex((t) => t.id === trial);
      const done = TRIALS.filter((t) => p.trials[t.id]?.won).length;
      p.echoes += r.finished = pays(n);
      r.next = openTrials(done) > openTrials(done - 1) ? TRIALS[openTrials(done) - 1].name : null;
    }
  }
  const day = p.daily[r.day];
  if (r.mode === "daily" && day?.run === r.id && day.score === undefined) Object.assign(day, { score: r.score ?? 0, rooms: r.rooms, won: false });
  return r;
}

/** Pays a run and forgets it. Returns null if it was paid before. */
export function endRun(hud) {
  followRun(hud);
  return change((p) => {
    const t = hud.tally;
    const won = hud.phase === "won";
    if (!p.run || p.run.id !== mine) return null;
    Object.assign(p.run, { world: hud.world, step: hud.step, rooms: hud.rooms, score: t.score, ...built(hud) });
    const echoes = Math.max(t.echoes, whole(p.run.echoes));
    const r = settle(p, echoes, won ? (t.ending === 2 ? "sang" : "stopped") : hud.phase === "lost" ? "fell" : "left");
    if (!r) return null;
    const ending = t.ending === 2 ? "sang" : "stopped";
    if (won && !p.endings.includes(ending)) p.endings.push(ending);
    const me = hud.heroes[hud.me];
    const old = obj(p.records[r.hero]);
    const looks = [1, 2].filter((i) => skinOpen(r.hero, i));
    const best = { runs: whole(old.runs) + 1, wins: whole(old.wins) + won, rooms: Math.max(whole(old.rooms), hud.rooms) };
    best.kills = Math.max(whole(old.kills), me.kills);
    best.hit = Math.max(whole(old.hit), me.best_hit);
    if (won || old.depth !== undefined) best.depth = Math.max(whole(old.depth), won ? hud.depth : 0);
    if (won || old.fastest) best.fastest = Math.min(old.fastest || Infinity, won ? t.fought : Infinity);
    best.forms = { ...obj(old.forms) };
    if (won) best.forms[r.form] = Math.max(whole(best.forms[r.form]), hud.depth);
    p.records[r.hero] = best;
    const skins = [1, 2].filter((i) => !looks.includes(i) && skinOpen(r.hero, i));
    let opened = null;
    if (won && !["daily", "trial"].includes(r.mode) && hud.depth >= p.depth && p.depth < MOST_DEPTH) opened = p.depth = Math.min(hud.depth + 1, MOST_DEPTH);
    const day = p.daily[r.day];
    const scored = r.mode === "daily" && day?.run === r.id;
    if (scored) Object.assign(day, { score: t.score, won, rooms: hud.rooms, world: hud.world });
    return { ...r, echoes, opened, scored, won, skins };
  });
}

/** Pays the run that is on with what it had when it was last looked at. */
export const dropRun = () => change((p) => (p.run ? settle(p, whole(p.run.echoes), "left") && true : null));

// ---- the saved run ----

const encode = (bytes) => {
  let s = "";
  for (let i = 0; i < bytes.length; i += 0x8000) s += String.fromCharCode.apply(null, bytes.subarray(i, i + 0x8000));
  return btoa(s);
};
const decode = (text) => Uint8Array.from(atob(text), (c) => c.charCodeAt(0));

const stored = () => {
  try {
    return JSON.parse(box.get(SAVED));
  } catch {
    return null;
  }
};
let savedTick = -1;
/** Writes the run down. localStorage is written at once, which also works while the page is closing. */
export function saveRun(game, hud) {
  if (!mine || read().run?.id !== mine || hud.waiting || hud.lost || hud.replaying > 0 || hud.tick < 20 || hud.tick <= savedTick) return;
  const bytes = game.save();
  if (!bytes.length) return;
  savedTick = hud.tick;
  box.set(SAVED, JSON.stringify({ id: mine, version: VERSION, me: hud.me, tick: hud.tick, data: encode(bytes) }));
}

/** This tab goes on with the run that is stored. */
export function resumeRun(tick) {
  mine = now.run.id;
  savedTick = tick;
}

/** The saved run, if it can go on: { bytes, me, tick }. */
export function savedRun() {
  try {
    const s = stored();
    if (!s || s.id !== now.run?.id || s.version !== VERSION) return null;
    return { bytes: decode(s.data), me: s.me, tick: s.tick };
  } catch {
    return null;
  }
}
