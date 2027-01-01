// Scenes: the game draws the pictures, the page tells what they show. The opening plays when the game is first opened,
// and a memory in a quiet moment of the run that found it.
import { $, h } from "./util.js";
import * as keep from "./keep.js";
import * as sound from "./sound.js";
import { app, order } from "./app.js";
import { cat, hero } from "./text.js";
import { myPick } from "./menu.js";

/** The captions, one for each picture. `{name}` is the hero in it. `beats` is how loud the Titan's heart is in each, `pace` the time between two beats. */
export const TALES = {
  opening: {
    last: "Climb down",
    music: 0,
    pace: 1300,
    beats: [0, 0, 0.45, 0.6, 0, 0.75],
    lines: [
      "This is the Hill. There's been a village next to it for as long as anyone can remember.",
      "This winter the ground started shaking. Roofs fell in, and nobody knew why.",
      "Then a well-digger dug deeper than ever before and hit something hard. It cracked, and there was a heartbeat coming from underneath.",
      "The Hill is a Titan, and it's waking up.",
      "If it stands up, the village is gone. Someone has to go down there and stop it, and {name} said yes.",
      "Climb down the well, find the Titan's heart and stop it.",
    ],
  },
  stopped: {
    last: "Go on",
    music: 0,
    pace: 0,
    beats: [],
    lines: [
      "The shaking has stopped. No more roofs fall in.",
      "You and the other climbers walk home before dark. Everyone's out on their doorsteps to count you in.",
      "In spring the birds come back and nest in the crack in the shell.",
      "Now it really is just a hill.",
    ],
  },
  sang: {
    last: "Go on",
    music: 1,
    pace: 1900,
    beats: [0.6, 0.35],
    lines: [
      "You sing the song from the beginning. This time it doesn't stop halfway through.",
      "Her heart slows down. The bad dream is over, and Old Mother is fast asleep.",
      "That night she gets up without waking, and steps carefully over every roof.",
      "In the morning the Hill is gone. Her footprints lead north, the way the other Titans went.",
      "Hush is still singing.",
    ],
  },
  memory: { last: "Back to the run", music: 1, pace: 0, beats: [] },
};

const FADE = 280;
/** A tap that comes twice, or a key that is held, turns one picture. */
const GUARD = 350;
const reading = (text) => 2000 + 350 * text.split(" ").length;

/** The scene that is on: { tale, from, lines, shot, since, timer, beat, end }. `from` is the number of its first picture. */
let on = null;
export const taleMusic = () => TALES[on?.tale]?.music ?? 0;

function clear() {
  clearTimeout(on.timer);
  clearTimeout(on.fading);
  clearInterval(on.beat);
}

/** Leaves the scene without going where it leads, because another screen comes up. */
export function dropTale() {
  if (!on) return;
  clear();
  const { end } = on;
  on = null;
  $("fade").classList.remove("on");
  end(false);
}

function finish() {
  if (!on) return;
  clear();
  const { end } = on;
  on = null;
  $("fade").classList.remove("on");
  end(true);
}

function wait() {
  clearTimeout(on.timer);
  const { lines } = on;
  if (on.shot < lines.length - 1 && !document.hidden) on.timer = setTimeout(() => turn(on.shot + 1), reading(lines[on.shot]));
}

function turn(shot) {
  const t = TALES[on.tale];
  const { lines, from } = on;
  if (shot >= lines.length) return finish();
  clear();
  on.shot = shot;
  on.since = performance.now();
  $("fade").classList.add("on");
  $("tale").classList.add("turning");
  on.fading = setTimeout(() => {
    order({ t: "tale", tale: on.tale, shot: from + shot });
    $("tale-name").textContent = on.tale === "memory" ? `Memory ${from + shot + 1} of ${cat.memories.length}: ${cat.memories[from + shot].name}` : "";
    $("tale-text").textContent = lines[shot];
    $("tale-next").textContent = shot === lines.length - 1 ? on.last : "Next";
    $("tale-next").classList.toggle("last", shot === lines.length - 1);
    [...$("tale-dots").children].forEach((e, i) => (e.className = i < shot ? "done" : i === shot ? "here" : ""));
    $("tale-dots").ariaLabel = `Picture ${shot + 1} of ${lines.length}`;
    $("fade").classList.remove("on");
    $("tale").classList.remove("turning");
    const loud = t.beats[shot];
    if (loud) {
      sound.play("beat", loud);
      on.beat = setInterval(() => document.hidden || sound.play("beat", loud), t.pace);
    }
    wait();
  }, FADE);
}

const next = () => on && performance.now() - on.since > FADE + GUARD && turn(on.shot + 1);

/**
 * Shows a scene. Gives true when it was seen or skipped, and false when another screen came in between. Of the memories it
 * shows `count`, beginning with number `from`.
 */
export function playTale(tale, last = TALES[tale].last, from = 0, count = 1) {
  dropTale();
  return new Promise((end) => {
    app.show("tale");
    const lines = tale === "memory" ? cat.memories.slice(from, from + count).map((m) => m.text) : TALES[tale].lines.map((x) => x.replace("{name}", hero(myPick().kind).name));
    on = { tale, last, end, from, lines, shot: 0 };
    $("tale-name").textContent = $("tale-text").textContent = "";
    $("tale-skip").hidden = lines.length < 2;
    $("tale-dots").replaceChildren(...(lines.length > 1 ? lines : []).map(() => h("i")));
    turn(0);
    $("tale-next").focus({ preventScroll: true });
  });
}

/** The opening, once. Gives false when the player went somewhere else instead. */
export async function opening(last) {
  if (keep.knows("opening")) return true;
  if (!(await playTale("opening", last))) return false;
  keep.learn("opening");
  return true;
}

/** Shows a scene again, from the menu, and memories from the book. */
export async function watch(tale, from, count) {
  for (const d of document.querySelectorAll("dialog[open]")) d.close();
  const memory = tale === "memory";
  if (!(await playTale(tale, memory ? "Back to the book" : "Back to the menu", from, count))) return;
  if (tale === "opening") keep.learn("opening");
  app.menu();
  if (memory) app.book("Memories");
}

export function setupTale() {
  $("tale").addEventListener("click", (e) => (e.target.closest("#tale-skip") ? finish() : next()));
  document.addEventListener("keydown", (e) => {
    if (!on || e.repeat || e.ctrlKey || e.metaKey || e.altKey) return;
    if (e.code === "Escape") return e.preventDefault(), finish();
    // A button with the focus is pressed by the browser.
    if (["Space", "Enter"].includes(e.code) && document.activeElement?.tagName !== "BUTTON") e.preventDefault(), next();
  });
  // Nobody reads while the page is out of sight.
  document.addEventListener("visibilitychange", () => on && $("tale-text").textContent && wait());
}
