// The rules' own texts come from the game's catalogue. Here is how the page puts them into sentences.
import { h, plural } from "./util.js";

/** @type {any} */
export let cat = null;
const maps = {};

export function setCatalog(c) {
  cat = c;
  for (const k of ["heroes", "gifts", "relics", "foes", "spirits"]) maps[k] = new Map(c[k].map((x) => [x.id, x]));
}
export const hero = (id) => maps.heroes.get(id);
export const gift = (id) => maps.gifts.get(id);
export const relic = (id) => maps.relics.get(id);
export const foe = (id) => maps.foes.get(id);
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
const count = (text, n) => text.replace(/\(s\)/g, n === 1 ? "" : "s");

/** A text of the catalogue with its number in it. */
export const plain = (text, n) => count(text, n).replace("{}", n);

/** The same as elements, the number in bold. With `was`, it shows the old number and the new one. */
export function rich(text, n, was) {
  const [a, b] = count(text, n).split("{}");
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

/** What each stage does. The catalogue's own words, where it has them. */
const STAGE_TEXT = [
  "The plain rules",
  "Creatures are faster",
  "One more creature comes in every wave, and stones fall from above",
  "Creatures hit harder, and elites come more often",
  "Antibodies come for you in every room",
];
export const stageText = (n) => cat.stage_texts?.[n] ?? STAGE_TEXT[n];

export const ROOMS = { fight: "Fight", elite: "Elite", rest: "Rest", shop: "Merchant", event: "Event", boss: "Boss" };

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
    "The heart slows down. The dream of the sea is over, and Old Mother sleeps the way she used to.",
    "In the night she gets up without waking. She lifts each foot over each roof.",
    "In the morning there is a valley where the Hill was, and her footprints lead north, after the others.",
    "Hush is still singing.",
  ],
};
