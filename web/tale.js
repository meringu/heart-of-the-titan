// Scenes: the game draws the pictures, the page tells what they show. The opening plays when the game is first opened.
import { $, h } from "./util.js";
import * as keep from "./keep.js";
import * as sound from "./sound.js";
import { app, order } from "./app.js";

/** The captions, one for each picture. `beats` is how loud the Titan's heart is in each, `pace` the time between two beats. */
export const TALES = {
  opening: {
    last: "Climb down",
    music: 0,
    pace: 1300,
    beats: [0, 0, 0.45, 0.6, 0.75],
    lines: [
      "This is the Hill. The village has stood in its shade for as long as anyone remembers.",
      "This winter the ground began to shake. Roofs fell in, and nobody knew why.",
      "A well-digger dug deeper than anyone before and hit something hard. It cracked, and under it something was beating.",
      "The Hill is a Titan, and the hard layer is its shell. It lay down here long ago, and now it is waking up.",
      "If it gets up, the village is gone. So you climb down the well, to find its heart and stop it.",
    ],
  },
  stopped: {
    last: "Go on",
    music: 0,
    pace: 0,
    beats: [],
    lines: [
      "The ground lies still, and no more roofs fall in the village.",
      "The climbers go home over the shell before evening. People stand in their doorways and count them.",
      "In spring the birds nest in the crack again.",
      "It is only a hill now. The village called it the Hill all along.",
    ],
  },
  sang: {
    last: "Go on",
    music: 1,
    pace: 1900,
    beats: [0.6, 0.35],
    lines: [
      "You sing the song from the first line, past the place where it broke off, to the end.",
      "The heart slows down. The dream of the sea is over, and Old Mother sleeps.",
      "In the night she gets up without waking. She lifts each foot over each roof.",
      "In the morning there is a valley where the Hill was, and her footprints lead north, after the others.",
      "Hush is still singing.",
    ],
  },
};

const FADE = 280;
/** A tap that comes twice, or a key that is held, turns one picture. */
const GUARD = 350;
const reading = (text) => 2000 + 350 * text.split(" ").length;

/** The scene that is on: { tale, shot, since, timer, beat, end }. */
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
  const { lines } = TALES[on.tale];
  if (on.shot < lines.length - 1 && !document.hidden) on.timer = setTimeout(() => turn(on.shot + 1), reading(lines[on.shot]));
}

function turn(shot) {
  const t = TALES[on.tale];
  if (shot >= t.lines.length) return finish();
  clear();
  on.shot = shot;
  on.since = performance.now();
  $("fade").classList.add("on");
  $("tale").classList.add("turning");
  on.fading = setTimeout(() => {
    order({ t: "tale", tale: on.tale, shot });
    $("tale-text").textContent = t.lines[shot];
    $("tale-next").textContent = shot === t.lines.length - 1 ? on.last : "Next";
    $("tale-next").classList.toggle("last", shot === t.lines.length - 1);
    [...$("tale-dots").children].forEach((e, i) => (e.className = i < shot ? "done" : i === shot ? "here" : ""));
    $("tale-dots").ariaLabel = `Picture ${shot + 1} of ${t.lines.length}`;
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

/** Shows a scene. Gives true when it was seen or skipped, and false when another screen came in between. */
export function playTale(tale, last = TALES[tale].last) {
  dropTale();
  return new Promise((end) => {
    app.show("tale");
    on = { tale, last, end, shot: 0 };
    $("tale-text").textContent = "";
    $("tale-dots").replaceChildren(...TALES[tale].lines.map(() => h("i")));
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

/** Shows a scene again, from the menu. */
export async function watch(tale) {
  for (const d of document.querySelectorAll("dialog[open]")) d.close();
  if (!(await playTale(tale, "Back to the menu"))) return;
  if (tale === "opening") keep.learn("opening");
  app.menu();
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
