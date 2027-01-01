// Brings the page and the game together: screens, the loop that runs with every picture, and runs from start to end.
import { $, box, open, plural } from "./util.js";
import { hang } from "./icons.js";
import { hero, setCatalog } from "./text.js";
import { AUTO, ULT, controls } from "./controls.js";
import { cleanCode } from "./lobby.js";
import * as keep from "./keep.js";
import * as sound from "./sound.js";
import { drawChoice, play, refresh, setupMenu, showHero, startTrial } from "./menu.js";
import { backToRoom, enter, leaveRoom, setupRoom } from "./room.js";
import { drawNumbers, drawRun, resetRun, resize, toast } from "./run.js";
import { offerKey, offerOpen, placeOpen } from "./offer.js";
import { openPack, setupPack } from "./pack.js";
import { drawEnd } from "./end.js";
import { dropTale, opening, playTale, setupTale, taleMusic, watch } from "./tale.js";
import { setupBook } from "./book.js";
import { app, order, post } from "./app.js";

const QUALITY = "heart-of-the-titan/quality-chosen";
const url = new URLSearchParams(location.search);

// ---- screens ----

app.show = (name) => {
  if (name !== "tale") dropTale();
  app.view = name;
  for (const id of ["menu", "room", "hud", "tale", "end"]) $(id).hidden = id !== name;
  document.documentElement.dataset.view = name;
  if (name !== "hud") thumb.stop();
};

app.menu = () => {
  app.show("menu");
  showHero();
  drawChoice();
};

function closeDialogs() {
  for (const d of document.querySelectorAll("dialog[open]")) d.close();
}

// ---- a run ----

let hud = null;
let run = null;
/** When the ending shows, once the run is over. */
let ending = 0;
let paid = null;

/** `r` has id, mode, setup, me, leader, people, `trial` for a trial, and `back` after a reload among friends. */
app.begin = (r) => {
  closeDialogs();
  const p = r.setup.picks[r.me];
  run = r;
  app.song = r.setup.song;
  keep.startRun({ id: r.id, mode: r.mode, code: r.code, me: r.me, hero: p.kind, form: p.form, depth: r.setup.depth, song: r.setup.song, day: r.day, trial: r.trial });
  // What this phone still knows of the run helps when nobody else has more of it.
  const saved = r.back && keep.savedRun();
  if (saved) app.game.remember(saved.bytes);
  order({ t: "play", setup: r.setup, me: r.me, people: r.people, leader: r.leader, back: !!r.back });
  enterRun();
};

/** Goes on with the saved run, alone. */
app.resume = () => {
  const saved = keep.savedRun();
  const r = keep.progress().run;
  if (!saved || !app.game.load(saved.bytes, saved.me)) {
    keep.dropRun();
    app.menu();
    return toast("echo", "Your saved run couldn't be opened", `You still get ${plural(r?.echoes ?? 0, "echo", "echoes")} for it.`);
  }
  run = { ...r, resumed: true };
  app.song = !!r.song;
  keep.resumeRun(saved.tick);
  enterRun();
};

function enterRun() {
  ending = 0;
  paid = null;
  hud = null;
  thumb.stop();
  resetRun();
  app.show("hud");
  document.activeElement?.blur();
  stayAwake();
}

/** The run is over, or given up. */
app.finish = async (gaveUp) => {
  if (gaveUp) paid = keep.endRun(hud);
  closeDialogs();
  if (!gaveUp && hud.phase === "won") {
    awake?.release();
    // The run stays on behind the scene and the end screen, so friends aren't left alone.
    if (!(await playTale(hud.tally.ending === 2 ? "sang" : "stopped"))) return;
  }
  drawEnd(hud, paid, { gaveUp, practice: run.mode === "daily" && !paid?.scored });
  if (gaveUp && app.lobby) leaveRoom();
  if (gaveUp) showHero();
  app.show("end");
  awake?.release();
  $("again").focus({ preventScroll: true });
};

/** Shows memories that were just found, while the run waits. */
app.recall = async (from, count) => {
  order({ t: "pause", on: true });
  if (!(await playTale("memory", undefined, from, count))) return;
  order({ t: "told" });
  app.show("hud");
  order({ t: "pause", on: false });
  document.activeElement?.blur();
};

const music = () => {
  if (app.view === "tale") return [taleMusic(), "tale", 0];
  if (app.view !== "hud" || !hud?.playing) return [3, "menu", 0];
  const fight = hud.phase === "fight";
  return [hud.world, hud.boss ? "boss" : fight ? "fight" : "peace", hud.stage];
};

let saveAt = 0;
let replayed = false;

function runFrame(now) {
  if (hud.lost && paid === null && !ending) thumb.stop();
  drawRun(hud, thumb);
  if (hud.replaying > 0) return void (replayed = true);
  if (replayed) {
    replayed = false;
    // The run waits until the player is ready.
    if (run.resumed) openPack(hud, true);
  }
  if ((hud.phase === "won" || hud.phase === "lost") && !ending) {
    ending = now + (hud.phase === "won" ? 3400 : 2600);
    paid = keep.endRun(hud);
    if (document.querySelector("dialog[open]")) closeDialogs();
  }
  if (ending) return void (now > ending && app.finish(false));
  if (now > saveAt && hud.phase !== "fight") {
    saveAt = now + (hud.tick < 20 ? 300 : 4000);
    keep.saveRun(app.game, hud);
  }
}

function saveNow() {
  if (app.view === "hud" && hud?.playing && !ending) keep.saveRun(app.game, hud);
}

// ---- controls ----

let awake;
async function stayAwake() {
  const lock = await navigator.wakeLock?.request("screen").catch(() => undefined);
  if (app.view !== "hud") return void lock?.release();
  awake?.release();
  awake = lock;
}

const thumb = controls($("touch"), $("stick"), (m) => {
  if (app.view !== "hud" || hud?.replaying > 0) return;
  order({ t: "input", ...m });
  post();
});

const pack = (paused) => app.view === "hud" && hud?.playing && !ending && !(hud.replaying > 0) && openPack(hud, paused);

document.addEventListener("keydown", (e) => {
  if (app.view !== "hud" || document.querySelector("dialog[open]") || e.ctrlKey || e.metaKey || e.altKey) return;
  const onButton = document.activeElement?.tagName === "BUTTON" && (e.code === "Space" || e.code === "Enter");
  if (onButton) return;
  if (!e.repeat && offerOpen() && offerKey(e.code)) return e.preventDefault();
  if (e.code === "KeyP" || e.code === "Escape") return e.preventDefault(), pack(true);
  if (e.code === "KeyG" && !e.repeat) return e.preventDefault(), pack(false);
  thumb.key(e, true);
});
document.addEventListener("keyup", (e) => app.view === "hud" && thumb.key(e, false));

for (const [id, act] of [["skill", AUTO], ["ult", ULT]]) {
  $(id).addEventListener("pointerdown", (e) => (e.preventDefault(), thumb.push({ act })));
  $(id).addEventListener("click", (e) => e.detail === 0 && thumb.push({ act }));
}
$("pause").addEventListener("click", () => pack(true));
$("build").addEventListener("click", () => pack(false));
$("memory").querySelector("button").addEventListener("click", () => ($("memory").hidden = true));
$("retry").addEventListener("click", () => location.reload());
$("stop-here").addEventListener("click", () => app.finish(true));

$("again").addEventListener("click", () => {
  if (app.lobby) return backToRoom();
  app.menu();
  if (run.mode === "trial") startTrial(run.trial);
  else if (run.mode === "daily") $("daily").click();
  else $("play").click();
});
$("done").addEventListener("click", () => {
  if (app.lobby) leaveRoom();
  app.menu();
});

// Keys and thumbs that are let go while another window is in front are never heard of.
addEventListener("blur", () => {
  thumb.stop();
  thumb.push();
});

document.addEventListener("pointerup", () => sound.wake());
document.addEventListener("keydown", () => sound.wake());

// ---- dialogs and settings ----

hang();
setupMenu();
setupRoom();
setupPack();
setupBook();
setupTale();
$("watch-opening").addEventListener("click", () => watch("opening"));
for (const b of document.querySelectorAll("[data-open]")) {
  b.addEventListener("click", () => open($(b.dataset.open + "-dialog") ? b.dataset.open + "-dialog" : b.dataset.open));
}
for (const which of ["sound", "music"]) {
  const input = $("volume-" + which);
  const draw = () => {
    input.style.setProperty("--at", sound.volume[which] / 10);
    input.nextElementSibling.textContent = sound.volume[which] || "Off";
  };
  input.value = sound.volume[which];
  input.addEventListener("input", () => (sound.setVolume(which, +input.value), draw()));
  if (which === "sound") input.addEventListener("change", () => sound.play("take"));
  draw();
}

// Where closedby isn't there yet, a tap beside a dialog closes it.
if (!("closedBy" in HTMLDialogElement.prototype)) {
  for (const d of document.querySelectorAll("dialog[closedby=any]")) {
    d.addEventListener("click", (e) => {
      if (e.target !== d) return;
      const r = d.getBoundingClientRect();
      const inside = r.top <= e.clientY && e.clientY <= r.bottom && r.left <= e.clientX && e.clientX <= r.right;
      if (!inside && e.detail) d.close();
    });
  }
}

// ---- coming and going ----

document.addEventListener("visibilitychange", () => {
  if (!app.game) return;
  if (document.hidden) saveNow();
  order({ t: document.hidden ? "hide" : "show" });
  post();
  thumb.stop();
  if (document.hidden || app.view !== "hud") return;
  stayAwake();
  const alone = hud && !hud.heroes?.some((x, i) => i !== hud.me && x.person);
  if (alone && hud.phase === "fight" && !document.querySelector("dialog[open]")) pack(true);
});
addEventListener("pagehide", () => {
  saveNow();
  app.lobby?.leave();
});
// A page brought back from the browser's memory has lost its connections.
addEventListener("pageshow", (e) => e.persisted && app.lobby && location.reload());

// A link to a room opened in the tab the game is already in.
addEventListener("hashchange", () => {
  const code = cleanCode(location.hash);
  if (!app.game || code.length !== 5 || code === app.lobby?.code) return;
  saveNow();
  closeDialogs();
  enter(code, false);
});

// The browser can take the picture away, for example when memory is short. Only a new page gets it back.
$("game").addEventListener("webglcontextlost", () => {
  saveNow();
  if (app.view === "hud" && !hud?.replaying) order({ t: "pause", on: true });
  $("broken").firstElementChild.textContent = `Your browser has stopped the graphics. Reload the page to get them back${app.view === "hud" ? ". Your run is saved" : ""}.`;
  $("broken").hidden = false;
});
$("reload").addEventListener("click", () => location.reload());

// ---- picture quality ----

const RATIOS = [1, 1.5, 2, 2.5];
const BEST = 3;
/** The quality this phone could keep up with, and the day that was found out. */
const FOUND = "heart-of-the-titan/quality-found";
const TRY_AGAIN = 14;
const today = () => Math.floor(Date.now() / 864e5);
/** The first visit tries the best. Later ones begin with what worked, and now and then try one better. */
function firstQuality() {
  const [found, day] = (box.get(FOUND) ?? "").split(" ").map(Number);
  if (!(found >= 0 && found < BEST && day > 0)) return BEST;
  return today() - day < TRY_AGAIN ? found : found + 1;
}
const asked = url.get("quality") ?? box.get(QUALITY);
let fixed = asked !== null;
let quality = fixed ? Math.min(Math.max(Number(asked) || 0, 0), BEST) : firstQuality();
let slow = 0;
/** Seconds of good frames. Until there are a few, a quality that is too much goes at once. */
let good = 0;
/** Fewer dots, which nobody sees at once and which costs no pause. `before` is what a frame took without. */
let coarse = false;
let before = 0;
const still = matchMedia("(prefers-reduced-motion: reduce)");
let side = false;
/** Tells the game how to draw. With `side` the right half of the picture is covered, and `calm` keeps the camera still. */
const sendLook = () => order({ t: "look", quality, ratio: Math.min(devicePixelRatio, RATIOS[quality]) * (coarse ? 0.8 : 1), side, calm: still.matches });
still.addEventListener("change", () => app.game && sendLook());
function setQuality(q) {
  quality = q;
  coarse = false;
  slow = good = before = 0;
  sendLook();
  // Says which one it is now.
  const auto = $("picture").options[0];
  auto.text = fixed ? "Automatic" : `Automatic (now ${[...$("picture").options].find((o) => o.value === String(q)).text.split(" (")[0].toLowerCase()})`;
}
function lookBeside() {
  const now = app.view === "hud" && placeOpen() && innerWidth >= innerHeight;
  if (now !== side) (side = now), sendLook();
}
/**
 * Steps down when frames take too long: fewer dots first, then less light. When fewer dots don't help, the picture isn't
 * what takes the time, and it stays as it is. Called ten times a second.
 */
function watchSpeed(ms) {
  if (fixed || quality === 0 || before < 0 || document.hidden) return;
  if (ms <= 18.5) {
    slow = 0;
    good += 0.1;
    return;
  }
  // A new phone is measured in the menu, where a short pause bothers nobody.
  if (++slow < (good < 5 && app.view === "menu" ? 15 : 40)) return;
  slow = 0;
  if (!coarse) {
    before = ms;
    coarse = true;
    sendLook();
  } else if (ms > before * 0.93) {
    coarse = false;
    before = -1;
    sendLook();
  } else {
    setQuality(quality - 1);
    box.set(FOUND, `${quality} ${today()}`);
  }
}
$("picture").value = fixed ? String(quality) : "auto";
$("picture").addEventListener("change", (e) => {
  fixed = e.target.value !== "auto";
  if (fixed) box.set(QUALITY, e.target.value);
  else box.remove(QUALITY);
  setQuality(fixed ? +e.target.value : firstQuality());
});

// ---- the loop ----

let frames = 0;
function tick(now) {
  requestAnimationFrame(tick);
  post();
  const h = JSON.parse(app.game.hud());
  if (app.view === "hud" && h.playing) {
    hud = h;
    if (!(h.replaying > 0)) for (const [name, volume] of h.sounds) sound.play(name, volume);
    runFrame(now);
    drawNumbers(now);
  }
  lookBeside();
  sound.playMusic(...music());
  if (++frames % 6 === 0 && frames > 90) watchSpeed(h.ms);
  window.titan = h;
  if (frames === 12) {
    // Nothing in the picture can be used with a keyboard or read aloud. The page has it all.
    $("game").tabIndex = -1;
    $("loading").classList.add("gone");
    setTimeout(() => ($("loading").hidden = true), 700);
  }
}

/** A run that can't go on any more still pays. */
function payLeftovers(code) {
  const r = keep.progress().run;
  if (!r || keep.savedRun() || (r.code && r.code === code)) return;
  keep.dropRun();
  drawChoice();
  if (r.echoes) toast("echo", "Your last run is over", `${hero(r.hero).name}'s run couldn't be continued. You still get ${plural(r.echoes, "echo", "echoes")} for it.`);
}

async function ready() {
  app.game = window.wasmBindings;
  setCatalog(JSON.parse(app.game.catalog()));
  keep.bringUp();
  resize();
  setQuality(quality);
  refresh();
  app.menu();
  const code = cleanCode(location.hash);
  payLeftovers(code);
  requestAnimationFrame(tick);
  // A reload during a run goes back to it. The others know this phone by its token.
  if (code.length === 5) return enter(code, false);
  // The first visit begins with the story, and goes from there straight into the first run.
  if (keep.knows("opening") || keep.savedRun()) return;
  if (!keep.played()) play();
  else if (await opening("Go to the menu")) app.menu();
}
if (window.gameLoaded) ready();
else addEventListener("TrunkApplicationStarted", ready, { once: true });
