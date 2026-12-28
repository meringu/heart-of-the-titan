// The rules' own texts come from the game's catalogue. Here is how the page puts them into sentences.
import { h, plural } from "./util.js";

/** The rules count how awake the Titan is, and how full an ultimate is, in parts of 1000. People read percent. */
const percent = (text) => text.replace(/(\d+) of 1000/g, (_, n) => `${n / 10}%`);
const readable = (x) =>
  typeof x === "string" ? percent(x)
  : Array.isArray(x) ? x.map(readable)
  : x && typeof x === "object" ? Object.fromEntries(Object.entries(x).map(([k, v]) => [k, readable(v)]))
  : x;

/** @type {any} */
export let cat = null;
const maps = {};

export function setCatalog(c) {
  cat = c = readable(c);
  for (const k of ["heroes", "gifts", "relics", "foes", "spirits", "arts", "omens", "goals"]) maps[k] = new Map((c[k] ?? []).map((x) => [x.id, x]));
}
export const hero = (id) => maps.heroes.get(id);
export const gift = (id) => maps.gifts.get(id);
export const relic = (id) => maps.relics.get(id);
export const foe = (id) => maps.foes.get(id);
export const art = (id) => maps.arts.get(id);
export const omen = (id) => maps.omens.get(id);
export const goal = (id) => maps.goals.get(id);
export const spirit = (id) => maps.spirits.get(id);

export const RARITY = ["Common", "Rare", "Epic"];
export const PLACES = [
  ["Attack", "Attack"],
  ["Skill", "Skill"],
  ["Ultimate", "Ultimate"],
  ["Walk", "Walk"],
  ["Always", "Always on"],
  ["Legend", "Legend"],
  ["Bond", "Bond"],
];
export const placeName = (p) => PLACES.find(([id]) => id === p)[1];

/** "2 time(s)" becomes "2 times". */
const count = (text, n) => text.replace(/\(s\)/g, n === 1 ? "" : "s").replace("{} of 1000", "{}%");
const shown = (text, n) => (text.includes("{} of 1000") ? n / 10 : n);

/** A text of the catalogue with its number in it. */
export const plain = (text, n) => count(text, n).replace("{}", shown(text, n));

/** The same as elements, the number in bold. With `was`, it shows the old number and the new one. */
export function rich(text, n, was) {
  const [a, b] = count(text, n).split("{}");
  [n, was] = [shown(text, n), was === undefined ? was : shown(text, was)];
  if (b === undefined) return [a];
  const same = was === undefined || was === n;
  const value = same
    ? h("b", null, String(n))
    : h("span.change", null, h("s", null, String(was)), h("span.off", null, " becomes "), h("span", { ariaHidden: "true" }, "→"), h("b", null, String(n)));
  return [a, value, b];
}

/** What a gift belongs to: its spirit, or both of a bond. */
export const family = (g) => (g.other ? `${spirit(g.spirit).name} and ${spirit(g.other).name}` : spirit(g.spirit).name);

/** What a gift asks for before a spirit offers it. */
export function needs(g) {
  if (g.place === "Bond") return `Needs 2 gifts from ${spirit(g.spirit).name} and 2 from ${spirit(g.other).name}`;
  if (g.place === "Legend") return `Needs 4 other gifts from ${spirit(g.spirit).name}`;
  return "";
}

/** What each stage does. */
export const stageText = (n) => cat.stage_texts[n];

/** The arts of a hero, and which forms can learn one when not all can. */
export const artsOf = (kind) => cat.arts.filter((a) => a.hero === kind);
export function artForms(a) {
  const names = hero(a.hero).forms.map((f) => f.name).filter((_, i) => a.forms & (1 << i));
  return names.length < 3 ? `For ${names.join(" and ")}` : "";
}

/** For each omen, which parts of its text give (+), take (-) or do neither (=), in their order. */
const SIGNS = {
  ClosedDoors: "-+", PackedChests: "-+", HalfAwake: "-+", TwoVoices: "-+", GlassBones: "+-", ShallowSleep: "-+", Crowds: "-+",
  Giants: "+-", DryWounds: "-+", QuickBlood: "+-", IdleHands: "+-", BareHands: "+-", LoudHearts: "+-", NoRest: "-+",
  HeavyPockets: "+-", ThinShells: "+-", ThickShells: "-+", ManyTasks: "=+-", UneasyGround: "-+-", OwnWay: "+-",
};
/** The text of an omen in parts: [sign, text]. In one part without a sign when it reads differently than expected. */
export function omenParts(o) {
  const signs = SIGNS[o.id] ?? "";
  const big = (s) => s[0].toUpperCase() + s.slice(1);
  for (const cut of [/\. /, /\. |, and /, /,? and /]) {
    const parts = o.text.split(cut);
    if (parts.length === signs.length) return parts.map((p, i) => [signs[i], stop(big(p))]);
  }
  return [["=", stop(o.text)]];
}


export const ROOMS = { fight: "Fight", elite: "Elite", rest: "Fire", shop: "Merchant", event: "Event", boss: "Boss" };

export function reward(m) {
  switch (m.reward) {
    case "gift":
      return `${spirit(m.spirit).name}'s gift`;
    case "relic":
      return "Relic";
    case "marrow":
      return "Marrow";
    case "life":
      return "More health";
    case "improve":
      return "Improve a gift";
    case "art":
      return "Art";
  }
  return "";
}

export const place = (world, step) =>
  step >= cat.rooms ? `${cat.worlds[world]}, the boss` : `${cat.worlds[world]}, room ${step + 1} of ${cat.rooms}`;

/** The numbers of a hero's form, as pairs. */
export function numbers(kind, form) {
  const f = hero(kind).forms[form];
  const tidy = (n) => String(Math.round(n * 10) / 10);
  return [
    ["Health", tidy(f.health)],
    ["Damage", tidy(f.damage)],
    ["Attacks", `${tidy(f.attacks)} a second`],
    ["Reach", plural(+tidy(f.reach), "step")],
    ["Walks", `${plural(+tidy(f.speed), "step")} a second`],
    ["Skill ready", `every ${tidy(f.skill)} seconds`],
  ];
}

/** How a run in the history ended. */
export const HOW = { stopped: "Stopped the heart", sang: "Sang to the heart", fell: "Fell", left: "Turned back" };

export const stop = (s) => (/[.!?]$/.test(s) ? s : s + ".");

export const ENDINGS = {
  1: [
    "The ground lies still, and no more roofs fall in the village.",
    "The climbers go home over the shell before evening. People stand in their doorways and count them.",
    "In spring the birds nest in the crack again.",
    "It is only a hill now. The village called it the Hill all along.",
  ],
  2: [
    "You sing the song from the first line, past the place where it broke off, to the end.",
    "The heart slows down. The dream of the sea is over, and Old Mother sleeps.",
    "In the night she gets up without waking. She lifts each foot over each roof.",
    "In the morning there is a valley where the Hill was, and her footprints lead north, after the others.",
    "Hush is still singing.",
  ],
};
