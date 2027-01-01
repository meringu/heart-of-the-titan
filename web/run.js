// What shows while a run is on: the Titan's heart, health, buttons, labels in the room, numbers, news and hints.
import { $, changes, h, number } from "./util.js";
import { icon } from "./icons.js";
import { ROOMS, art, cat, foe, gift, goal, hero, omen, plain, relic, reward, spirit, stageText, stop } from "./text.js";
import * as keep from "./keep.js";
import * as sound from "./sound.js";
import { alone, app } from "./app.js";
import { drawOffer, forgetOffer, offerOpen, wasMine } from "./offer.js";

const put = changes();
const still = matchMedia("(prefers-reduced-motion: reduce)");
const mouse = matchMedia("(pointer: fine)");
let size = [innerWidth, innerHeight];
let memories = [];
let since = {};

export function resetRun() {
  put.forget();
  forgetOffer();
  marks.clear();
  memories = [];
  since = { walked: 0, behind: 0, room: -1, hits: 0, waves: 0, warned: -Infinity, cast: false, full: false };
  hint = null;
  live.length = 0;
  for (const id of ["marks", "toasts", "friends-bars"]) $(id).replaceChildren();
  for (const id of ["card", "memory", "notice", "boss", "task"]) $(id).hidden = true;
  toastsEnd = 0;
  $("hint").textContent = "";
  $("fade").classList.remove("on");
}

// ---- the frame ----

export function drawRun(hud, thumb) {
  const me = hud.heroes[hud.me];
  const now = performance.now();
  drawNotice(hud);
  if (hud.replaying > 0) return;

  const fresh = keep.followRun(hud);
  memories.push(...fresh.memories);
  for (const name of fresh.feats) {
    const f = cat.feats.find((x) => x.name === name);
    toast("feat", `Feat: ${name}`, `${stop(f.text)} ${f.pays} echoes`);
  }
  for (const n of hud.news) news(n, hud);

  // The Titan.
  $("wake").firstElementChild.style.scale = 1 + (still.matches ? 0 : hud.beat * 0.13);
  put("wake", Math.round(hud.wake * 200), (v) => $("wake").style.setProperty("--full", v / 200));
  put("stage", hud.stage, (v) => {
    $("hud").dataset.stage = v;
    $("stage-name").textContent = cat.stages[v];
    $("wake").ariaLabel = `The Titan is ${cat.stages[v].toLowerCase()}`;
    [...$("stage-bar").children].forEach((e, i) => e.classList.toggle("on", i <= v));
  });
  put("world", hud.world, (v) => {
    $("world").textContent = cat.worlds[v];
    document.documentElement.dataset.world = v;
  });
  put("step", `${hud.world} ${hud.step} ${hud.rooms > 0}`, () => {
    $("dots").replaceChildren(
      ...Array.from({ length: cat.rooms + 1 }, (_, i) => h(`i${i < hud.step ? ".done" : i === hud.step && hud.rooms ? ".here" : ""}${i === cat.rooms ? ".boss" : ""}`)),
    );
    $("dots").ariaLabel = !hud.rooms ? "In the entrance" : hud.step >= cat.rooms ? "At the boss" : `Room ${hud.step + 1} of ${cat.rooms}`;
  });
  put("travel", hud.phase === "travel", (v) => $("fade").classList.toggle("on", v));

  // Our hero.
  put("hero", me.kind, (k) => {
    $("hud").style.setProperty("--hero", hero(k).color);
    $("skill").replaceChildren(icon("Skill"), h("span"));
    $("ult").replaceChildren(icon("Ultimate"), h("span"));
    $("skill").ariaLabel = hero(k).skill[0];
    $("ult").ariaLabel = hero(k).ultimate[0];
  });
  put("low", me.hp < me.max * 0.3 && !me.down, (v) => $("hud").classList.toggle("low", v));
  put("health", `${me.hp} ${me.max} ${me.shield}`, () => {
    const [bar, over, text] = $("health").children;
    const hp = Math.max(me.hp, 0);
    const all = Math.max(me.max, hp + me.shield);
    bar.style.scale = `${hp / all} 1`;
    over.style.scale = `${me.shield / all} 1`;
    over.style.translate = `${(hp / all) * 100}% 0`;
    text.children[0].textContent = number.format(hp);
    text.children[1].textContent = ` of ${number.format(me.max)}${me.shield > 0 ? ` +${me.shield}` : ""}`;
    $("health").ariaLabel = `${hp} of ${me.max} health${me.shield > 0 ? `, ${me.shield} shield` : ""}`;
  });
  put("marrow", hud.marrow, (v) => {
    $("purse").firstElementChild.replaceChildren(icon("marrow"), number.format(v));
    $("purse").ariaLabel = `${v} marrow`;
  });
  button("skill", hud.skill, hud.skill_seconds > 0 ? String(Math.ceil(hud.skill_seconds)) : "", hud.skill >= 1);
  button("ult", hud.ult, hud.ult >= 1 ? "" : `${Math.floor(hud.ult * 100)}%`, hud.ult >= 1);
  put("ult-full", hud.ult >= 1, (v) => v && sound.play("ready", 0.7));
  put("build", (hud.phase === "clear" || hud.phase === "begin") && !hud.offer && !(hud.entrance && !hud.gifts.length && !hud.relics.length), (v) => ($("build").hidden = !v));
  put("gifts", hud.gifts.length + hud.relics.length + (hud.arts?.length ?? 0), (v) => ($("build").lastElementChild.textContent = `Bag ${v}`));

  drawFriends(hud);
  drawBoss(hud);
  drawTask(hud, now);
  drawOffer(hud, thumb);
  put("choosing", offerOpen(), (v) => $("hud").classList.toggle("choosing", v));
  drawMarks(hud);
  drawMemory(hud, now);
  drawHints(hud, thumb, now);
  for (const n of hud.numbers) addNumber(n, now);
}

function button(id, full, text, ready) {
  put(id, Math.round(full * 60), (v) => $(id).style.setProperty("--full", v / 60));
  put(id + "-ready", ready, (v) => $(id).classList.toggle("ready", v));
  put(id + "-text", text, (v) => ($(id).lastElementChild.textContent = v));
}

function drawFriends(hud) {
  const others = hud.heroes.map((x, i) => [x, i]).filter(([x, i]) => i !== hud.me && !x.empty);
  const bars = $("friends-bars");
  put("friends", others.map(([x]) => x.kind).join(), () => {
    bars.replaceChildren(...others.map(([x]) => h("div", { "--hero": hero(x.kind).color }, icon(x.kind), h("div", null, h("b"), h("span.bar", null, h("i"))))));
    findBase();
  });
  others.forEach(([x, i], n) => {
    const e = bars.children[n];
    put(`f${i}`, x.down ? "down" : x.choosing ? "choosing" : x.person ? "" : "bot", (v) => {
      e.className = v;
      e.lastElementChild.firstElementChild.textContent = v ? `${hero(x.kind).name}: ${v}` : hero(x.kind).name;
    });
    put(`fh${i}`, Math.round((Math.max(x.hp, 0) / x.max) * 40), (v) => (e.querySelector("i").style.scale = `${v / 40} 1`));
  });
}

function drawBoss(hud) {
  const b = hud.boss;
  put("boss", b?.foe ?? "", (v) => {
    $("boss").hidden = !v;
    if (v) $("boss").firstElementChild.textContent = foe(v).name;
    findBase();
  });
  if (!b) return;
  const [bar, over] = $("boss").lastElementChild.children;
  put("boss-hp", Math.ceil(b.hp * 200), (v) => {
    bar.style.scale = `${v / 200} 1`;
    $("boss").lastElementChild.ariaLabel = `${Math.ceil(v / 2)}% health`;
  });
  put("boss-shield", Math.ceil(Math.min(b.shield, 1) * 100), (v) => (over.style.scale = `${v / 100} 1`));
}

/** What this room asks for, in the place where a boss's health would be. */
function drawTask(hud, now) {
  const t = hud.task?.fate === "open" && !hud.boss ? hud.task : null;
  const [name, bar, , text] = $("task").children;
  put("task", t?.goal ?? "", (id) => {
    $("task").hidden = !id;
    text.textContent = "";
    put("task-text", null, findBase);
    if (!id) return;
    $("task").className = id;
    name.replaceChildren(icon(id), goal(id).name, h("span"));
    // What to do, the first times a goal comes up.
    const known = "goal " + id;
    if (keep.progress().hints.includes(known)) return;
    text.textContent = stop(goal(id).text);
    since.goal = now + 12_000;
    keep.change((p) => p.hints.push(known));
  });
  if (!t) return;
  if (text.textContent && now > since.goal) text.textContent = "";
  put("task-text", text.textContent, () => {
    $("hud").style.setProperty("--task", $("task").offsetHeight + "px");
    findBase();
  });
  put("task-seconds", t.seconds ?? "", (v) => (name.lastElementChild.textContent = v === "" ? "" : `${v} s`));
  put("task-part", Math.round(t.part * 100), (v) => {
    bar.firstElementChild.style.scale = `${v / 100} 1`;
    bar.ariaLabel = t.goal === "Quiet" ? `${v}% of the noise you can make` : `${v}% done`;
    $("task").classList.toggle("near", t.goal === "Quiet" && v >= 75);
  });
  put("task-hp", typeof t.hp === "number" ? Math.ceil(t.hp * 100) : "", (v) => {
    $("lantern").hidden = v === "";
    if (v === "") return;
    $("lantern").ariaLabel = `Lantern: ${v}% health`;
    $("lantern").lastElementChild.style.scale = `${v / 100} 1`;
  });
}

/** The door of the entrance opens when everyone has chosen: first the leader an omen for all, then each a gift. */
function choosers(hud) {
  if (hud.phase !== "begin" || hud.offer || hud.marks.some((m) => m.t !== "friend")) return "";
  const first = hud.heroes.findIndex((x) => !x.empty);
  if (!hud.omen) return first === hud.me ? "" : `${hero(hud.heroes[first].kind).name} chooses the omen for this run`;
  return hud.gifts.length && hud.heroes.some((x, i) => i !== hud.me && !x.empty) ? "The door opens once everyone has picked a gift" : "";
}

function drawNotice(hud) {
  const again = hud.replaying > 0;
  const text = hud.lost
    ? "You've lost the connection to the others. They can keep playing, and a bot takes over your hero."
    : again
      ? "Catching up to where you left off"
      : hud.waiting
        ? "Waiting for the others"
        : choosers(hud);
  put("notice", text, (v) => {
    $("notice").hidden = !v;
    $("notice").firstElementChild.textContent = v;
    $("notice").querySelector("progress").hidden = !again;
    $("notice").querySelector(".row").hidden = !hud.lost;
    $("hud").classList.toggle("replaying", again);
  });
  if (!again) return;
  since.behind = Math.max(since.behind, hud.replaying + hud.tick);
  put("behind", Math.round((hud.tick / since.behind) * 100), (v) => ($("notice").querySelector("progress").value = v / 100));
}

// ---- labels in the room ----

const marks = new Map();
const SIGNS = { fire: "rest", merchant: "shop", shrine: "event", nerve: "nerve", omen: "omen", gift: "gift" };
const REWARDS = { art: "art", relic: "relic", marrow: "marrow", life: "heart", improve: "improve" };

function markText(m, hud) {
  switch (m.t) {
    case "door":
      if (m.hidden) return ["Hidden", ""];
      if (m.goal && m.room === "fight") return [goal(m.goal).name, reward(m)];
      return m.room === "boss" ? [foe(m.foe)?.name ?? ROOMS.boss, reward(m)] : [ROOMS[m.room], reward(m)];
    case "fire":
      return ["Fire", ""];
    case "merchant":
      return ["Merchant", ""];
    case "shrine":
      return ["Event", ""];
    case "nerve":
      return ["Nerve", ""];
    case "omen":
      return ["Omen", ""];
    case "gift":
      return [m.spirit ? `${spirit(m.spirit).name}'s gift` : "Gift", ""];
    case "friend": {
      const x = hud.heroes[m.hero];
      return [hero(x.kind).name, x.down ? (x.helped > 0 ? "Getting up" : "Stand here to help") : ""];
    }
  }
  return ["", ""];
}

/** The top of the room: labels begin below the friends' bars, and messages below the labels of the doors. */
let base = 72;
const findBase = () => (base = Math.max(...["top", "friends-bars", "boss", "task"].map((id) => ($(id).childElementCount ? $(id).getBoundingClientRect().bottom : 0))) + 6);

function place(e, x, y, m, away, held) {
  e.box.style.translate = `${x.toFixed(1)}px ${y.toFixed(1)}px`;
  e.box.classList.toggle("away", away);
  if (away) e.box.lastElementChild.style.rotate = `${Math.round((Math.atan2((m.y - 0.5) * size[1], (m.x - 0.5) * size[0]) * 180) / Math.PI) - 90}deg`;
  e.box.firstElementChild.style.scale = `${held} 1`;
}

/** Doors side by side, each as near to its own door as the others leave it. */
function rowOfDoors(doors, w) {
  const wide = Math.min(100, Math.floor((w - 10) / Math.max(doors.length, 1)) - 6);
  const step = wide + 6;
  const at = doors.map((m) => Math.min(Math.max(m.x * w, wide / 2 + 6), w - wide / 2 - 6));
  const order = at.map((_, i) => i).sort((a, b) => doors[a].x - doors[b].x);
  for (let n = 1; n < order.length; n++) at[order[n]] = Math.max(at[order[n]], at[order[n - 1]] + step);
  // Pushing goes to the right only, so the row moves back to where its doors are.
  const off = at.reduce((sum, x, i) => sum + x - doors[i].x * w, 0) / Math.max(at.length, 1);
  const crowded = order.some((i, n) => n && at[i] - at[order[n - 1]] <= step + 0.5);
  let least = wide / 2 + 6;
  if (crowded) for (const i of order) (at[i] = Math.max(at[i] - off, least)), (least = at[i] + step);
  let most = w - wide / 2 - 6;
  for (const i of order.reverse()) (at[i] = Math.min(at[i], most)), (most = at[i] - step);
  return { wide, at };
}

function drawMarks(hud) {
  const quiet = hud.offer && !hud.offer.station;
  const seen = new Set();
  const placed = [];
  const [w, tall] = size;
  const counts = {};
  const top = Math.max(toastsEnd, base);
  const doors = quiet ? [] : hud.marks.filter((m) => m.t === "door");
  const row = rowOfDoors(doors, w);
  put("wide", row.wide, (v) => {
    $("marks").style.setProperty("--wide", v + "px");
    for (const e of marks.values()) e.h = e.box.offsetHeight;
  });
  let doorsEnd = 0;
  for (const m of quiet ? [] : [...doors, ...hud.marks.filter((m) => m.t !== "door")]) {
    const friend = m.t === "friend" ? hud.heroes[m.hero] : null;
    const away = m.x < 0 || m.x > 1 || m.y < 0 || m.y > 1;
    // A friend is labelled while they need help or are out of sight.
    if (friend && !friend.down && !away) continue;
    // What a goal is about can be seen in the room, so its sign is only for finding it.
    if (m.t === "goal" && !away) continue;
    if (m.t === "nerve" && hud.phase !== "clear") continue;
    const [a, b] = markText(m, hud);
    const same = `${m.t} ${m.hero ?? ""} ${a} ${b}`;
    const key = `${same} ${(counts[same] = (counts[same] ?? 0) + 1)}`;
    seen.add(key);
    let e = marks.get(key);
    if (!e) {
      const sign = m.hidden ? "event" : m.t === "goal" ? (m.goal ?? hud.task?.goal) : ["door", "gift"].includes(m.t) ? (m.spirit ?? REWARDS[m.reward] ?? m.room ?? SIGNS[m.t]) : friend ? friend.kind : SIGNS[m.t];
      const tint = friend ? hero(friend.kind).color : m.spirit ? cat.spirits.find((s) => s.id === m.spirit).color : null;
      const box = h(`div.mark.${m.t}${m.room ? "." + m.room : ""}`, tint ? { "--tint": tint } : null,
        h("i.held"), icon(sign), a ? h("div", null, h("b", null, a), b ? h("small", null, b) : null) : null, icon("down", "way"));
      $("marks").append(box);
      e = { box, w: box.offsetWidth, h: box.offsetHeight };
      marks.set(key, e);
    }
    if (m.t === "door") {
      const x = row.at[doors.indexOf(m)];
      const y = Math.min(Math.max(m.y * tall - e.h, base), tall * 0.72);
      doorsEnd = Math.max(doorsEnd, y < tall * 0.4 ? y + e.h : 0);
      placed.push({ px: x, py: y, w: row.wide, h: e.h });
      place(e, x - row.wide / 2, y, m, away, m.held);
      continue;
    }
    // The arrow at the end of a label shows while the place is out of sight.
    const half = (e.w + (away ? 24 : 0)) / 2 + 8;
    const px = Math.min(Math.max(m.x * w, half), w - half);
    let py = Math.min(Math.max(m.y * tall - e.h, top), tall * 0.72);
    for (const o of placed) if (Math.abs(o.px - px) < o.w / 2 + half - 4 && Math.abs(o.py - py) < (o.h + e.h) / 2 + 4) py = o.py + (o.h + e.h) / 2 + 5;
    placed.push({ px, py, w: half * 2 - 16, h: e.h });
    place(e, px - half + 8, py, m, away, friend ? friend.helped : m.held);
  }
  // Messages come below the doors' labels, a boss's health and what a goal asks for.
  put("toasts", Math.round(Math.max(doorsEnd, $("task").hidden && $("boss").hidden ? 0 : base - 6)), (v) => {
    $("toasts").style.top = v ? `${v + 8}px` : "";
    $("toasts").classList.toggle("doors", v > 0);
    measure();
  });
  for (const [key, e] of marks) if (!seen.has(key)) e.box.remove(), marks.delete(key);
}

// ---- numbers that fly up ----

const pen = $("numbers").getContext("2d");
const live = [];
const FONTS = { hit: 17, slow: 13, critical: 25, hurt: 20, heal: 18 };
const PAINT = { hit: "#f6ead6", slow: "#cbb3a4", critical: "#ffb74d", hurt: "#ff6673", heal: "#9fe67d" };
let dirty = false;

export function resize() {
  size = [innerWidth, innerHeight];
  const k = Math.min(devicePixelRatio, 1.5);
  if (!$("hud").hidden) findBase();
  $("numbers").width = size[0] * k;
  $("numbers").height = size[1] * k;
  pen.scale(k, k);
  pen.textAlign = "center";
  pen.lineJoin = "round";
}
addEventListener("resize", resize);

function addNumber(n, now) {
  if (live.length >= 40) live.shift();
  const sign = n.t === "heal" ? "+" : n.t === "hurt" ? "−" : "";
  live.push({ x: n.x * size[0], y: n.y * size[1], dx: (Math.random() - 0.5) * 34, at: now, t: n.t, text: sign + n.n });
}

export function drawNumbers(now) {
  if (!live.length && !dirty) return;
  pen.clearRect(0, 0, ...size);
  const life = 760;
  while (live.length && now - live[0].at > life) live.shift();
  dirty = live.length > 0;
  for (const n of live) {
    const t = Math.max((now - n.at) / life, 0);
    const pop = still.matches || n.t === "slow" ? 1 : t < 0.14 ? 0.6 + t * 4.6 : 1.244 - Math.min((t - 0.14) * 1.6, 0.244);
    pen.globalAlpha = Math.min(1, (1 - t) * 3) * (n.t === "slow" ? 0.75 : 1);
    pen.font = `800 ${(FONTS[n.t] ?? 17) * pop}px "Alegreya Sans", sans-serif`;
    pen.lineWidth = 3.5;
    pen.strokeStyle = "#1a0810";
    pen.fillStyle = PAINT[n.t] ?? PAINT.hit;
    const x = n.x + n.dx * t;
    const y = n.y - (still.matches ? 0 : 46 * (1 - (1 - t) ** 2));
    pen.strokeText(n.text, x, y);
    pen.fillText(n.text, x, y);
  }
  pen.globalAlpha = 1;
}

// ---- news ----

/** Where the toasts end, so labels in the room can stay below them. */
let toastsEnd = 0;
const measure = () => (toastsEnd = $("toasts").childElementCount ? $("toasts").getBoundingClientRect().bottom + 6 : 0);

export function toast(sign, title, text = "", kind = "") {
  const e = h("div.toast" + (kind ? "." + kind : ""), null, icon(sign), h("div", null, h("b", null, title), text ? h("p", null, text) : null));
  $("toasts").append(e);
  while ($("toasts").children.length > 2) $("toasts").firstElementChild.remove();
  measure();
  setTimeout(() => e.classList.add("gone"), text ? 4200 : 2600);
  setTimeout(() => (e.remove(), measure()), text ? 4600 : 3000);
}

let cardTimer;
function titleCard(small, title, text) {
  const [a, b, c] = $("card").children;
  [a.textContent, b.textContent, c.textContent] = [small, title, text];
  $("card").hidden = false;
  for (const x of $("card").getAnimations({ subtree: true })) (x.currentTime = 0), x.play();
  clearTimeout(cardTimer);
  cardTimer = setTimeout(() => ($("card").hidden = true), 3200);
}

function news(n, hud) {
  const who = (i) => hero(hud.heroes[i].kind).name;
  switch (n.t) {
    case "goal": {
      const g = goal(n.goal);
      return toast(n.goal, n.reached ? "Goal complete" : "Goal missed", g ? `${g.name}.` : "", n.reached ? "good" : "bad");
    }
    case "omen":
      return void (wasMine(n) || titleCard("Omen", omen(n.omen).name, stop(omen(n.omen).text)));
    case "stolen":
      return toast("marrow", `${n.amount} marrow stolen`, "", "bad");
    case "stage":
      if (n.calmed) return toast("calm", `Calmer: the Titan is ${cat.stages[n.stage].toLowerCase()}`, stop(stageText(n.stage)), "good");
      navigator.vibrate?.([60, 80, 60]);
      return toast("heart", `The Titan is ${cat.stages[n.stage].toLowerCase()}`, stop(stageText(n.stage)), "bad");
    case "world":
      return titleCard(`World ${n.world + 1} of ${cat.worlds.length}`, cat.worlds[n.world], "");
    case "boss":
      return titleCard("Boss", foe(n.foe).name, stop(foe(n.foe).text));
    case "clear":
      // The end of the last boss is the end of the run.
      if (hud.room === "boss" && hud.world >= cat.worlds.length - 1) return;
      return toast("check", "Room clear", "", "good");
    case "took":
      return took(n, hud, who);
    case "marrow": {
      const e = $("purse").lastElementChild;
      e.textContent = `+${n.amount}`;
      e.getAnimations().forEach((a) => a.cancel());
      e.animate([{ opacity: 1, translate: "0 0" }, { opacity: 1, translate: "8px 0", offset: 0.7 }, { opacity: 0, translate: "12px 0" }], 1300);
      return;
    }
    case "down":
      navigator.vibrate?.(160);
      if (n.hero !== hud.me) return toast("heart", `${who(n.hero)} is down`, "Stand next to them to help them up.", "bad");
      if (hud.heroes.some((x, i) => i !== hud.me && !x.empty && !x.down)) toast("heart", "You're down", "A friend can help you up by standing next to you.", "bad");
      return;
    case "up":
      return toast("heart", n.hero === hud.me ? "You're back up" : `${who(n.hero)} is back up`, "", "good");
  }
}

/** Tells what friends took and what came by chance. What this player just chose needs no news. */
function took(n, hud, who) {
  const what = n.gift ? gift(n.gift) : n.relic ? relic(n.relic) : n.art ? art(n.art) : null;
  if (!what) return;
  const sign = n.relic ? "relic" : n.art ? "art" : what.spirit;
  if (n.hero !== hud.me) return void (hud.heroes[n.hero].person && toast(sign, `${who(n.hero)}: ${what.name}`));
  if (wasMine(n)) return;
  if (n.art) return toast(sign, `Art: ${what.name}`, stop(plain(what.text, what.value)), "good");
  if (n.relic) return toast(sign, `Relic: ${what.name}`, stop(what.text), "good");
  const own = hud.gifts.find((g) => g.id === n.gift);
  toast(sign, `${n.improved ? "Upgraded" : "Gift"}: ${what.name}`, own ? stop(plain(what.text, own.value)) : "", "good");
}

/** A memory waits for a calm moment. Alone, the run stops for its scene. Friends play on, so it only shows as a text. */
function drawMemory(hud, now) {
  const quiet = hud.phase === "clear" && !hud.offer;
  if (!$("memory").hidden) {
    if (!quiet || now > since.memory) $("memory").hidden = true;
  } else if (!quiet || !memories.length) {
    since.quiet = now;
  } else if (now - since.quiet > 1500 && alone(hud) && !app.lobby) {
    app.recall(memories[0], memories.splice(0).length);
  } else if (!alone(hud) || app.lobby) {
    const n = memories.shift();
    const m = cat.memories[n];
    const [a, b, c] = $("memory").firstElementChild.children;
    [a.textContent, b.textContent, c.textContent] = [`Memory ${n + 1} of ${cat.memories.length}`, m.name, m.text];
    $("memory").hidden = false;
    since.memory = now + 6000 + m.text.length * 75;
  }
}

// ---- hints in the first run ----

const fighting = (d) => d.phase === "fight" && !d.heroes[d.me].down;
const doors = (d) => d.marks.some((m) => m.t === "door");
/**
 * In their order: name, text for a thumb, text for a keyboard, when it is needed, when it has done its work, and for how
 * many seconds it shows at most. A hint is known once it has done its work or had its time.
 */
const HINTS = [
  ["walk", "Drag anywhere to walk", "Walk with WASD or the arrow keys", () => true, () => since.walked > 1200, Infinity],
  ["door", "Walk into a door to carry on. The sign shows what's behind it", null, doors, (d) => d.phase === "travel", 30],
  ["attack", "Let go to attack. You can't walk and attack at the same time", "Stand still to attack the nearest creature", fighting, (d) => d.heroes[d.me].damage > 100, 30],
  ["ground", "Shapes on the ground show where a hit will land. Walk out of them", null, (d, now) => fighting(d) && now - since.warned < (hint ? 9000 : 2500), () => false, 5],
  ["skill", "Flick in a direction to use your skill, or just tap", "Click or press Space to use your skill", (d) => fighting(d) && (d.waves < since.waves || d.rooms > 1), () => since.cast, 20],
  ["ult", "Your ultimate is ready! Tap the star button", "Your ultimate is ready! Press E", (d) => fighting(d) && d.ult >= 1, (d) => since.full && d.ult < 1, 20],
  ["waking", "The heart at the top left shows how awake the Titan is. The fuller it gets, the harder the run", null, (d) => d.stage >= 1, () => false, 7],
];
let hint = null;

function drawHints(hud, thumb, now) {
  const dt = Math.min(now - (since.last ?? now), 100);
  since.last = now;
  if (thumb.walking() && !hud.offer) since.walked += dt;
  // Waves count from the first hit in a room, when its first wave has come.
  const hits = hud.heroes[hud.me].damage;
  if (hud.rooms !== since.room) (since.room = hud.rooms), (since.hits = hits), (since.waves = -1);
  if (since.waves < 0 && hits > since.hits) since.waves = hud.waves;
  if (hud.sounds.some(([name]) => name === "foe-warn")) since.warned = now;
  since.cast ||= hud.phase === "fight" && hud.skill < 1;
  since.full ||= hud.ult >= 1;

  const calm = !hud.offer && !["won", "lost", "song"].includes(hud.phase);
  if (hint) {
    const [id, , , when, done, most] = hint.of;
    const over = done(hud) || now > hint.at + most * 1000;
    if (calm && !over && when(hud, now)) return;
    // What was just read stays for a moment, unless cards come up.
    if (calm && over && now < hint.at + 1200) return;
    if (over) keep.learn(id);
    hint = null;
    $("hint").textContent = "";
    since.rest = now + 900;
    return;
  }
  if (!calm || now < (since.rest ?? 0)) return;
  const next = HINTS.find(([id, , , when]) => !keep.knows(id) && when(hud, now));
  if (!next) return;
  // Someone who found out alone needs no hint.
  if (next[4](hud)) return void keep.learn(next[0]);
  hint = { of: next, at: now };
  $("hint").textContent = (mouse.matches && next[2]) || next[1];
}
